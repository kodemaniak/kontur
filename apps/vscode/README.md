# Kontur for VS Code

Local architecture preview for Kontur DSL workspaces.

This extension is initially packaged for Linux x64. Its Rust executable and offline webview assets are bundled in the VSIX.

The preview is bound to the opened entry file and its sole container view. It supports local `.dsl` and `.kontur` entries with reachable `!external` dependencies. Open editor snapshots take precedence over disk for loaded dependencies; trusted local workspace folders grant access to sibling files. Unsaved dependency edits, external file changes and missing-file creation update or recover the preview without saving source files. Single-click a person, container or system boundary to select it; double-click or press Enter to open its declaration in the correct file. Moving the cursor highlights the narrowest matching visible declaration. Invalid input keeps the last valid diagram marked stale and disables navigation. Relationships remain non-navigable; LSP, view selection, `!include`, remote loading and multi-entry sessions are not supported.

The Linux binary is built and smoke-tested on Ubuntu 26.04.1 x86-64 with glibc 2.43. Alpine/musl and other operating systems or architectures are not supported yet. The extension needs neither Cargo nor a separate Node.js installation at runtime.
