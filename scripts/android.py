"""Apply EaseShell's Android bridge to Tauri's generated Android project."""
import shutil
from pathlib import Path
from xml.etree import ElementTree as ET

root = Path(__file__).resolve().parents[1] / "src-tauri"
main = root / "gen/android/app/src/main"
manifest = main / "AndroidManifest.xml"
if not manifest.is_file():
    raise SystemExit("Run npm run tauri -- android init --ci first")

namespace = "http://schemas.android.com/apk/res/android"
ET.register_namespace("android", namespace)
a = "{" + namespace + "}"
tree = ET.parse(manifest)
app = tree.getroot().find("application")
app.set(a + "allowBackup", "false")
activity = next(x for x in app.findall("activity") if x.get(a + "name", "").endswith("MainActivity"))
activity.set(a + "windowSoftInputMode", "adjustResize")
activity.set(a + "launchMode", "singleTask")
if not any(x.get(a + "name") == "android.intent.action.SEND" for x in activity.findall("intent-filter/action")):
    target = ET.SubElement(activity, "intent-filter")
    ET.SubElement(target, "action", {a + "name": "android.intent.action.SEND"})
    ET.SubElement(target, "category", {a + "name": "android.intent.category.DEFAULT"})
    ET.SubElement(target, "data", {a + "mimeType": "*/*"})
ET.indent(tree, space="    ")
tree.write(manifest, encoding="utf-8", xml_declaration=True)
destination = main / "java/dev/easeshell/client"
destination.mkdir(parents=True, exist_ok=True)
shutil.copyfile(root / "android/DocumentsPlugin.kt", destination / "DocumentsPlugin.kt")
print("Configured the Android document picker and single-file share receiver.")
