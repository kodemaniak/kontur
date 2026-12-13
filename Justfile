set shell := ["bash", "-cu"]

vscode_vsix := `node --input-type=module -e 'import { vsixName } from "./apps/vscode/scripts/platform.mjs"; console.log("apps/vscode/" + vsixName)'`
code := env("CODE", "code")

default:
    @just --list

# Install locked Node.js build dependencies for both apps.
bootstrap:
    cd apps/preview && npm ci
    cd apps/vscode && npm ci

# Run formatting, Rust checks, and app verification suites.
verify: bootstrap
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo test --locked --workspace
    cd apps/preview && npm run verify
    cd apps/vscode && npm test

# Build the native VS Code extension package (VSIX).
vscode-build: bootstrap
    cd apps/vscode && npm run package

# Build and install/update the extension in VS Code using its CLI.
# Override the executable with: just CODE=/path/to/code vscode-install
vscode-install: vscode-build
    if "{{code}}" --list-extensions | grep -Fxq "kontur.kontur-vscode-preview"; then "{{code}}" --uninstall-extension "kontur.kontur-vscode-preview"; fi
    "{{code}}" --install-extension "{{vscode_vsix}}" --force

# Run VS Code typecheck, unit tests, package checks, and installed-VSIX tests.
vscode-test: bootstrap
    cd apps/vscode && npm test

# Run preview typecheck, unit tests, build, and browser tests.
preview-test: bootstrap
    cd apps/preview && npm run verify

# Run the local architecture example through the Rust CLI.
cli:
    cargo run --locked -p kontur-cli -- view examples/orders-payments/workspace.dsl --view orders-payments
