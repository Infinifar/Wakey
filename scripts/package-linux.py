"""Bundle the native binaries with the optional Qt Quick / Omarchy client."""
import argparse
from pathlib import Path
import tarfile

ROOT = Path(__file__).resolve().parents[1]
GUI = ROOT / "apps/linux"
RES = ROOT / "apps/android/app/src/main/res"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arch", choices=["arm64", "amd64"])
    parser.add_argument("binaries", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    prefix = "wakey-linux-" + args.arch
    with tarfile.open(args.out / (prefix + ".tar.gz"), "w:gz") as bundle:
        def add(path, name):
            bundle.add(path, arcname=f"{prefix}/{name}", recursive=False)
        for binary in ["wakey-bridge", "wakey-agent"]:
            path = args.binaries / binary
            with path.open("rb") as stream:
                header = stream.read(20)
            machine = {"arm64": 183, "amd64": 62}[args.arch]
            if header[:6] != b"\x7fELF\x02\x01" or int.from_bytes(header[18:20], "little") != machine:
                raise RuntimeError(f"Incorrect architecture for {binary}")
            add(path, "bin/" + binary)
        for file in ["install.py", "wakey-panel", "io.github.infinifar.Wakey.desktop"]:
            add(GUI / file, file)
        for src in sorted((GUI / "panel").iterdir()):
            if src.suffix in (".py", ".qml"):
                add(src, "panel/" + src.name)
        for src in sorted(RES.glob("values*/strings.xml")):
            add(src, "assets/res/" + src.parent.name + "/strings.xml")
        add(ROOT / "docs/images/launcher.png", "assets/launcher.png")
        add(ROOT / "deploy/desktop/wakey.service", "assets/wakey.service")
        add(ROOT / "devices.example.json", "devices.example.json")
        add(ROOT / "deploy/desktop/agent.example.json", "deploy/desktop/agent.example.json")
        add(ROOT / "docs/omarchy.md", "README.md")
        for file in ["control.md", "deployment.md", "mtls.md"]:
            add(ROOT / "docs" / file, "docs/" + file)
        add(ROOT / "LICENSE", "LICENSE")


if __name__ == "__main__":
    main()
