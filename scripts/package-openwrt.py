"""Build a Wakey IPK in an isolated, checksum-pinned OpenWrt 24.10.4 SDK."""
import argparse
import hashlib
from pathlib import Path
import os
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
SDKS = {
    "armsr/armv8": "321f4d4d61e02e54795fcb0ca25243955fc425ac7a71b0d86a83c7b16c5fc4ac",
    "mediatek/filogic": "b9762b8e1c8e114b0e6a252b98e94e6e4a1d2496beb9f6044c26227a8d78dee0",
    "rockchip/armv8": "bf2fd432f5573b4616fdf3c8afd04bb76c9ac6aa00af1f1f87120c207bdd64ce",
    "bcm27xx/bcm2711": "517cf1d2acad2ebe5e0ea9c24af50fefa7938a5c8928e6247e9f6d7be54a67a2",
    "bcm27xx/bcm2712": "6b66f394fe04636424553c18fb32a6246b8fea30d26ce41dc6004a24eec0878f",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("board", choices=SDKS)
    parser.add_argument("--cache", type=Path, default=ROOT / "target/sdk")
    parser.add_argument("--out", type=Path, default=ROOT / "target/ipk")
    args = parser.parse_args()
    board = args.board
    os.umask(0o022)
    name = f"openwrt-sdk-24.10.4-{board.replace('/', '-')}_gcc-13.3.0_musl.Linux-x86_64.tar.zst"
    args.cache.mkdir(parents=True, exist_ok=True)
    archive = (args.cache / name).resolve()
    if not archive.exists():
        url = f"https://downloads.openwrt.org/releases/24.10.4/targets/{board}/{name}"
        partial = archive.with_suffix(".partial")
        urllib.request.urlretrieve(url, partial)
        partial.rename(archive)
    with archive.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SDKS[board]:
            raise RuntimeError(f"SDK checksum mismatch: {name}")
    target = "aarch64-unknown-linux-musl"
    env = dict(os.environ, CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="rust-lld")
    subprocess.run(["cargo", "build", "--release", "--locked", "-p", "wakey-bridge", "--target", target],
                   cwd=ROOT, env=env, check=True)
    binary = ROOT / "target" / target / "release/wakey-bridge"
    with tempfile.TemporaryDirectory(prefix="wakey-sdk-") as tmp:
        sdk = Path(tmp)
        subprocess.run(["tar", "--zstd", "-xf", archive, "--strip-components=1"], cwd=sdk, check=True)
        staging = sdk / "package/wakey"
        shutil.copytree(ROOT / "deploy/openwrt/wakey", staging)
        shutil.copy2(binary, staging / "files/wakey-bridge")
        for goal in ["defconfig", "package/wakey/compile"]:
            subprocess.run(["make", "-j2", goal], cwd=sdk, check=True)
        ipk, = (sdk / "bin/packages").glob("aarch64_*/base/wakey_*.ipk")
        with tarfile.open(ipk) as pkg:
            with tarfile.open(fileobj=pkg.extractfile("./data.tar.gz")) as data:
                header = data.extractfile("./usr/bin/wakey-bridge").read(20)
                if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\xb7\x00":
                    raise RuntimeError("expected little-endian AArch64 ELF")
        args.out.mkdir(parents=True, exist_ok=True)
        print(shutil.copy2(ipk, args.out / ipk.name))


if __name__ == "__main__":
    main()
