# License text sources

These files supplement notices found in the installed Cargo and npm packages. To regenerate the full notice file, run `python scripts/package.py` with the Windows build dependencies installed.

- [WebView2 SDK 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) supplies `LICENSE.txt` and `NOTICE.txt` for the x64 loader. The packaging script checks that the loader matches this version.
- [webview2-rs](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE) provides the license for the Rust bindings.
- [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib/blob/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE) and [delegate](https://github.com/kobzol/rust-delegate/blob/b129d4cbf4cc499eff7743365dcb0fe5d8d2e820/LICENSE-MIT) provide the licenses for their crate releases.

The generator groups identical license texts and links to sources of each unmodified crate, including MPL components. It includes build dependencies to avoid excluding code generated at build time.
