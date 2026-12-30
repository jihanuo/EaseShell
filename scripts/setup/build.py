"""Wrap only the verified portable release files. The release key never enters CI."""
from pathlib import Path
import os, sys, hashlib, subprocess, json, tempfile, zipfile, urllib.request

root = Path(__file__).resolve().parents[2]
os.chdir(root)
version = json.loads(Path("package.json").read_bytes())["version"]
name = "EaseShell-v" + version + "-windows-x64"
out = root / "artifacts"
package = out / (name + ".zip")
setup = out / (name + "-Setup.exe")
tool = root / ".local/nsis.zip"
tool.parent.mkdir(exist_ok=True)
if not tool.is_file():
    with urllib.request.urlopen("https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/nsis-3.11.zip",timeout=120) as r:
        tool.write_bytes(r.read())
if hashlib.sha256(tool.read_bytes()).hexdigest() != "c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1":
    raise RuntimeError("Unverified NSIS archive")
with tempfile.TemporaryDirectory(dir=root/".local") as tmp:
    stage = Path(tmp)
    with zipfile.ZipFile(tool) as z:
        z.extractall(stage)
    with zipfile.ZipFile(package) as z:
        required = {"easeshell.exe", "WebView2Loader.dll", "LICENSE.txt","README.txt","THIRD_PARTY_NOTICES.txt"}
        if set(z.namelist()) not in (required, required | {"libunwind.dll"}) or z.testzip():
            raise RuntimeError("Unexpected release contents")
        z.extractall(stage / "files")
    subprocess.run([stage / "nsis-3.11/makensis.exe", "/INPUTCHARSET", "UTF8", "/V3",
                    "/DINPUT="+str(stage / "files"), "/DVER="+version, "/DOUTPUT="+str(setup),
                    "scripts/setup/setup.nsi"],check=True)
(out / "SHA256SUMS.txt").write_text("".join(
    hashlib.sha256(p.read_bytes()).hexdigest()+"  "+p.name+"\n" for p in [setup,package]
),encoding="ascii",newline="\n")
print(setup.name,setup.stat().st_size)
