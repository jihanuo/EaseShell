"""Build a Windows x64 archive using an explicit file list, then verify its contents."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib
import zipfile

from notices import collect


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--no-build", action="store_true", help="Use an already-built release")
    parser.add_argument("--preview", nargs="?", const="monitor-dev", metavar="LABEL",
                        help="Place a named local preview and its checksum outside release artifacts")
    opts = parser.parse_args()
    if opts.preview is not None and not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", opts.preview):
        parser.error("Preview labels use lowercase letters, numbers and hyphens")
    os.chdir(Path(__file__).resolve().parent.parent)
    version = json.loads(Path("package.json").read_bytes())["version"]
    if (json.loads(Path("src-tauri/tauri.conf.json").read_bytes())["version"] != version or
            any(tomllib.loads(Path(folder, "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"] != version
                for folder in ("src-tauri", "crates/ease-core"))):
        raise RuntimeError("Version mismatch")
    host = next(l.split(": ", 1)[1] for l in subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
                if l.startswith("host: "))
    if host not in ("x86_64-pc-windows-gnullvm", "x86_64-pc-windows-msvc"):
        raise RuntimeError("A native Windows x64 toolchain is required")
    if not opts.no_build:
        subprocess.run(["npm.cmd", "run", "build"], check=True)
        env = dict(os.environ, CARGO_ENCODED_RUSTFLAGS=f"--remap-path-prefix={Path.home()}=/build")
        subprocess.run(["cargo", "build", "--locked", "--release", "-p", "easeshell",
                        "--features", "custom-protocol"], env=env, check=True)
    src = Path("target/release")
    loader = src / "WebView2Loader.dll"
    if host.endswith("msvc"):
        # MSVC statically links the loader. Keep the archive layout identical
        # using the x64 DLL from the exact crate selected by Cargo.lock.
        metadata = json.loads(subprocess.check_output([
            "cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", host,
        ]))
        crate, = [Path(p["manifest_path"]).parent for p in metadata["packages"]
                  if p["name"] == "webview2-com-sys"]
        loader = crate / "x64/WebView2Loader.dll"
    files = {
        "easeshell.exe": (src / "easeshell.exe").read_bytes(),
        "WebView2Loader.dll": loader.read_bytes(),
        "LICENSE.txt": Path("LICENSE").read_bytes(),
        "README.txt": b"\xef\xbb\xbf" + Path("scripts/windows-readme.txt").read_bytes(),
    }
    if digest(files["WebView2Loader.dll"]) != "86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5":
        raise RuntimeError("Verify the license and version of the new WebView2 loader before packaging")
    llvm = None
    if host.endswith("gnullvm"):
        llvm = Path(shutil.which("x86_64-w64-mingw32-clang.exe")).resolve().parent.parent
        files["libunwind.dll"] = (llvm / "bin/libunwind.dll").read_bytes()
    files["THIRD_PARTY_NOTICES.txt"] = collect(host, llvm)
    for name, data in files.items():
        for home in (str(Path.home()), Path.home().as_posix()):
            if any(home.encode(encoding) in data for encoding in ("utf-8", "utf-16-le")):
                raise RuntimeError(f"Local home directory found in {name}")
    out = Path("artifacts")
    if opts.preview:
        out = out / "preview"
        # Preserve the original --preview archive layout for existing monitor builds.
        if opts.preview != "monitor-dev":
            out = out / f"build-{opts.preview}"
        version += "-" + opts.preview
        out.mkdir(parents=True, exist_ok=True)
    out.mkdir(exist_ok=True)
    zip_path = out / f"EaseShell-v{version}-windows-x64.zip"
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name, data in files.items():
            archive.writestr(name, data)
    with zipfile.ZipFile(zip_path) as archive:
        if set(archive.namelist()) != set(files) or any(archive.read(k) != v for k, v in files.items()):
            raise RuntimeError("Invalid release archive")
    checksum = digest(zip_path.read_bytes())
    (out / "SHA256SUMS.txt").write_text(f"{checksum}  {zip_path.name}\n", encoding="ascii", newline="\n")
    print(zip_path, zip_path.stat().st_size, checksum)


if __name__ == "__main__":
    main()
