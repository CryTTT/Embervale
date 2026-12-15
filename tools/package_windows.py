"""Build a portable Windows ZIP from a verified Publish-Game.ps1 output."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def notices(revision):
    lock = subprocess.check_output(["git", "show", revision + ":Cargo.lock"], cwd=ROOT)
    crates = tomllib.loads(lock.decode())["package"]
    registry = Path(os.getenv("CARGO_HOME", Path.home() / ".cargo")) / "registry" / "src"
    paths = [p for p in registry.glob("index.crates.io-*") if p.is_dir()]
    if not paths:
        raise FileNotFoundError("Cargo registry not found, use the build environment")
    content = [
        "Embervale for Windows",
        "Character models and animations from Adobe Mixamo, embedded for gameplay.",
        "Stone, wood, sky and valley terrain imagery from Poly Haven (CC0). See README.md for links.",
        "Nunito by The Nunito Project Authors, licensed under SIL OFL 1.1.",
        "Dependency notices include optional and build-time packages from Cargo.lock.",
    ]
    # Reuse identical license texts and preserve each dependency's attribution.
    licenses = {}
    for item in crates:
        if "source" not in item:
            continue
        label = item["name"] + "-" + item["version"]
        content.append("https://crates.io/crates/" + item["name"] + "/" + item["version"])
        root = next((r / label for r in paths if (r / label / "Cargo.toml").is_file()), None)
        if root is None:
            continue
        meta = tomllib.loads((root / "Cargo.toml").read_text("utf-8"))["package"]
        content.extend([meta.get("license", ""), ", ".join(meta.get("authors", []))])
        for file in sorted(root.iterdir()):
            if file.is_file() and file.name.upper().startswith(("LICEN", "NOTICE", "COPYING", "COPYRIGHT", "UNLICENSE")):
                text = file.read_text(encoding="utf-8", errors="replace").strip()
                if text:
                    licenses.setdefault(text, []).append(label + "/" + file.name)
    for text, labels in licenses.items():
        content.extend(["=" * 60, *labels, "", text, ""])
    return "\n".join(content)


def package(source, dest):
    report = (source / "Build.txt").read_text(encoding="utf-8-sig").splitlines()
    version = report[0].split()[1]
    rev = report[1].split()[1]
    if "local changes" in report[1] or not all(k in report[3] for k in ("--smoke", "--network-test")):
        raise ValueError("Use a verified build from a clean commit")
    files = {name: (source / name).read_bytes() for name in ("Embervale.exe", "Embervale.ico", "Build.txt", "README.md")}
    if sha(files["Embervale.exe"]) != report[2].split()[1].lower():
        raise ValueError("Game executable differs from Build.txt")
    for font in ("nunito", "jersey"):
        name = font + "-license.txt"
        files["Licenses/" + name] = (ROOT / "assets" / name).read_bytes()
    files["Licenses/Third-party.txt"] = notices(rev).encode("utf-8")
    dest.mkdir(parents=True, exist_ok=True)
    archive = dest / "Embervale-Windows-x64.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=6) as package:
        for name, data in files.items():
            package.writestr("Embervale/" + name, data)
    with zipfile.ZipFile(archive, "r") as package:
        for name, data in files.items():
            if package.read("Embervale/" + name) != data:
                raise ValueError("Could not verify " + name)
    digest = sha(archive.read_bytes())
    (dest / "SHA256SUMS.txt").write_text(
        f"{digest}  {archive.name}\n{sha(files['Embervale.exe'])}  Embervale/Embervale.exe\n", encoding="ascii"
    )
    print(f"Verified {version} from {rev}, {archive.stat().st_size:,} bytes, SHA256 {digest}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("Usage: python tools/package_windows.py dist releases")
    package(Path(sys.argv[1]), Path(sys.argv[2]))
