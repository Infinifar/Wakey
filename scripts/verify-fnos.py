"""Verify a fnpack 1.3.4 signed FPK against the expected developer certificate."""
import argparse
import base64
import hashlib
import json
import tarfile
from datetime import datetime, timezone
from pathlib import Path

from cryptography import x509
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding, rsa


def require(ok, message):
    if not ok:
        raise ValueError(message)


def verify(package, expected_cert):
    with tarfile.open(package, "r:gz") as archive:
        files = {}
        for entry in archive:
            if entry.isdir():
                continue
            require(entry.isfile() and entry.name not in files, "Unexpected or duplicate FPK member")
            files[entry.name] = archive.extractfile(entry).read()

    raw = files.pop("META-INF/checksums.json")
    header = json.loads(files.pop("META-INF/signature.json"))
    cert = x509.load_pem_x509_certificate(files.pop("META-INF/developer.crt"))
    fingerprint = cert.fingerprint(hashes.SHA256()).hex()
    require(cert == expected_cert and header["certificate_sha256"] == fingerprint,
            "Developer certificate mismatch")
    require(cert.issuer != cert.subject, "Self-signed developer certificate")
    if hasattr(cert, "not_valid_before_utc"):
        start, end = cert.not_valid_before_utc, cert.not_valid_after_utc
    else:  # Ubuntu 24.04 ships python3-cryptography 41.
        start = cert.not_valid_before.replace(tzinfo=timezone.utc)
        end = cert.not_valid_after.replace(tzinfo=timezone.utc)
    require(start <= datetime.now(timezone.utc) <= end, "Developer certificate outside validity period")
    public_key = cert.public_key()
    require(header["version"] == 1 and header["algorithm"] == "RSA-SHA256"
            and isinstance(public_key, rsa.RSAPublicKey), "Unsupported fnpack signature")

    # v1 signs the certificate fingerprint and the exact checksum bytes, including the prefix.
    message = b"FNPACK-SIGNATURE-V1\n" + fingerprint.encode("ascii") + b"\n" + raw
    public_key.verify(base64.b64decode(header["signature"], validate=True), message,
                      padding.PKCS1v15(), hashes.SHA256())
    checksums = json.loads(raw)
    require(checksums["version"] == 1 and checksums["hash"] == "sha256", "Unsupported checksums")
    listed = {item["path"]: item["sha256"] for item in checksums["files"]}
    actual = {path: hashlib.sha256(contents).hexdigest() for path, contents in files.items()}
    require(len(listed) == len(checksums["files"]) and listed == actual
            and {"app.tgz", "manifest"} <= listed.keys(), "FPK file list or SHA-256 mismatch")
    spki = public_key.public_bytes(serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
    print(f"Verified {package.name}: RSA-SHA256 and {len(actual)} file digests")
    print(f"Signer public key SHA-256: {hashlib.sha256(spki).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path)
    parser.add_argument("--cert", type=Path, required=True)
    args = parser.parse_args()
    try:
        verify(args.package, x509.load_pem_x509_certificate(args.cert.read_bytes()))
    except InvalidSignature:
        raise SystemExit("Invalid FPK signature")
    except (KeyError, ValueError, tarfile.TarError) as error:
        raise SystemExit(f"FPK verification failed: {error}")
