"""Collect notices from pinned local dependencies for Windows release archives."""
from html.parser import HTMLParser
import json
from pathlib import Path
import subprocess
import re

SUPPLEMENT = Path(__file__).parent / "licenses"


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8-sig").strip()


class RustCopyright(HTMLParser):
    def __init__(self):
        super().__init__()
        self.parts = []

    def handle_data(self, data):
        self.parts.append(data)

    def handle_endtag(self, tag):
        if tag in ("h1", "h2", "h3", "summary", "tr", "li", "p", "pre"):
            self.parts.append("\n")
        if tag == "td":
            self.parts.append("  ")


def license_files(folder):
    return sorted(p for p in folder.iterdir() if p.is_file() and
                  p.name.upper().startswith(("LICENSE", "LICENCE", "NOTICE", "COPYING", "COPYRIGHT", "THIRD_PARTY")))


def collect(target, llvm=None):
    meta = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", target,
    ]))
    crates = sorted((p for p in meta["packages"] if p["source"]), key=lambda p: (p["name"], p["version"]))
    paths = {p["name"]: Path(p["manifest_path"]).parent for p in crates}
    lock = json.loads(read(Path("package-lock.json")))["packages"]
    packages = [(d, p) for d, p in lock.items() if d and not p.get("dev")]
    sections = [
        "EaseShell | Third-party notices\n",
        "The following list includes indirect and build dependencies. Identical texts are grouped.",
        "Source for the unmodified Rust dependencies, including MPL-2.0 components, is linked below.",
        "The license of each dependency is independent of the license of EaseShell.\n",
    ]
    texts = {}

    def record(name, expression, url, files):
        if not files:
            raise RuntimeError("No license for " + name)
        refs = []
        for file in files:
            text = read(file)
            if not text:
                continue
            if text not in texts:
                texts[text] = len(texts) + 1
            refs.append(str(texts[text]))
        if not refs:
            raise RuntimeError("Empty license for " + name)
        sections.append(f"{name}  |  {expression}  |  [{', '.join(refs)}]\n{url}")

    sections.append("\nRust packages\n")
    for crate in crates:
        name, version = crate["name"], crate["version"]
        files = license_files(Path(crate["manifest_path"]).parent)
        if not files:
            if name.startswith("webview2-com"):
                files = [SUPPLEMENT / "webview2-rs.txt"]
            elif name in ("alloc-stdlib", "delegate"):
                files = [SUPPLEMENT / (name + ".txt")]
            elif crate["license"] == "Apache-2.0" or (name in ("tauri-plugin","tauri-plugin-updater") and crate["license"]=="Apache-2.0 OR MIT"):
                files = [paths["encoding_rs"] / "LICENSE-APACHE"]
            elif crate["license"] == "MPL-2.0":
                files = [paths["cssparser"] / "LICENSE"]
        record(f"{name} {version}", crate["license"],
               f"https://crates.io/api/v1/crates/{name}/{version}/download", files)
    sections.append("\nJavaScript packages\n")
    for directory, dep in sorted(packages):
        name = directory.split("node_modules/")[-1]
        version = dep["version"]
        record(f"{name} {version}", dep.get("license", "See notices"),
               f"https://www.npmjs.com/package/{name}/v/{version}", license_files(Path(directory)))
    sections.append("\nRuntime libraries\n")
    record("Microsoft WebView2 Loader 1.0.3800.47", "See license and notice",
           "https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47",
           [SUPPLEMENT / "webview2-loader.txt", SUPPLEMENT / "webview2-notice.txt"])
    if llvm:
        record("LLVM libunwind", "Apache-2.0 WITH LLVM-exception",
               "https://github.com/llvm/llvm-project/tree/main/libunwind", [llvm / "LICENSE.TXT"])
    rustdoc = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()) / "share/doc/rust"
    record("Rust standard library", "Apache-2.0 OR MIT", "https://github.com/rust-lang/rust",
           [rustdoc / "licenses/MIT.txt", rustdoc / "licenses/Apache-2.0.txt"])
    sections.append("\n" + read(Path("docs/PALETTES.md")))
    for text, index in texts.items():
        sections.append(f"\n{'=' * 70}\n[{index}]\n\n{text}")
    standard = RustCopyright()
    standard.feed(read(rustdoc / "COPYRIGHT-library.html"))
    sections.append(re.sub(r"\n\s*\n", "\n\n", "".join(standard.parts)))
    print(f"Collected {len(texts)} notices for {len(crates)} Rust and {len(packages)} npm packages.")
    return "\n".join(sections).encode("utf-8")
