"""Read the FNOS_CERTIFICATE secret on stdin and emit only a validated X.509 PEM."""
import base64
import re
import sys

from cryptography import x509
from cryptography.hazmat.primitives.serialization import Encoding


def decode(value):
    # A secret may contain pasted PEM, escaped newlines, or base64 of a PEM/DER file.
    value = value.strip().removeprefix(b"\xef\xbb\xbf").strip().strip(b"'\"")
    value = value.replace(b"\\r", b"\r").replace(b"\\n", b"\n")
    if b"PRIVATE KEY" in value:
        raise SystemExit("FNOS_CERTIFICATE contains a private key. Use the issued developer.crt.")
    if b"CERTIFICATE REQUEST" in value:
        raise SystemExit("FNOS_CERTIFICATE contains a CSR. Download the issued developer.crt from fnOS.")
    match = re.search(rb"-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----", value, re.S)
    if match:
        value = match[1]
    elif b"-----BEGIN" in value or b"-----END" in value:
        raise SystemExit("FNOS_CERTIFICATE has incomplete or unsupported PEM markers.")
    elif value.endswith((b".crt", b".cer", b".pem", b".csr")):
        raise SystemExit("FNOS_CERTIFICATE needs the contents of developer.crt, not a filename.")
    try:
        return base64.b64decode(b"".join(value.split()), validate=True)
    except ValueError:
        raise SystemExit("FNOS_CERTIFICATE must contain the issued certificate in PEM or Base64.")


def certificate(value):
    data = decode(value)
    if b"-----BEGIN" in data:
        data = decode(data)
    try:
        return x509.load_der_x509_certificate(data)
    except ValueError:
        try:
            x509.load_der_x509_csr(data)
        except ValueError:
            raise SystemExit("FNOS_CERTIFICATE is not a complete X.509 certificate. Check developer.crt.")
        raise SystemExit("FNOS_CERTIFICATE contains a CSR. Download the issued developer.crt from fnOS.")


if __name__ == "__main__":
    sys.stdout.buffer.write(certificate(sys.stdin.buffer.read()).public_bytes(Encoding.PEM))
