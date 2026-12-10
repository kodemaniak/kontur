# Kontur for VS Code

Local architecture preview for Kontur DSL workspaces.

Download a matching native VSIX from the [development pre-release](https://github.com/kodemaniak/kontur/releases/tag/dev) and use **Extensions: Install from VSIX...**. Repeat to update.

This extension is packaged for Linux and macOS (x64 and arm64). Its Rust executable and offline webview assets are bundled in the VSIX.

The preview is bound to the opened entry file. It supports the documented DSL and all eight Rust-projected views, with applicable environment/stage selection, for local `.dsl` and `.kontur` entries and reachable `!external` dependencies. Open editor snapshots take precedence over disk for loaded dependencies; trusted local workspace folders grant access to sibling files. Unsaved dependency edits, external file changes and missing-file creation update or recover the preview without saving source files. Single-click a visible item to select it and inspect claims/evidence; double-click or press Enter to open its mapped declaration in the correct file. Correlated members, assertions, referenced definitions and claim evidence have distinct source targets. Invalid input keeps the last valid diagram marked stale and disables navigation. Declared relationships remain non-navigable; derived-edge evidence is available from endpoint details. LSP, `!include`, remote loading and multi-entry sessions are not supported. The supported DSL is documented in the repository's `docs/dsl-subset.md` and `examples/migration/README.md`.

The Linux binary is built and smoke-tested on Ubuntu 26.04.1 x86-64 with glibc 2.43. Alpine/musl and Windows are not supported yet. macOS and Linux arm64 require native acceptance testing. The extension needs neither Cargo nor a separate Node.js installation at runtime.
