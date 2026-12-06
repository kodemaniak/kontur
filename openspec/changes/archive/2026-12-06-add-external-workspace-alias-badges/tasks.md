## 1. Composed result provenance

- [x] 1.1 Add a focused Rust contract test that fails for missing entry-workspace import aliases and verifies canonical target IDs, multiple aliases, and declaration order.
- [x] 1.2 Implement schema-4 composed result serialization for ordered direct import records; leave legacy schema-1 output unchanged.
- [x] 1.3 Run the Rust contract test and applicable Rust formatting, workspace tests, and Clippy checks; the changed Rust files pass `rustfmt --check`.

## 2. Checked TypeScript contract

- [x] 2.1 Add failing contract tests/fixtures for schema-4 alias validation, absent target workspaces, malformed records, and schema-3 rejection; retain schema-1 coverage.
- [x] 2.2 Update the TypeScript DTO and checked transport validator to accept schema 1 and composed schema 4 and reject invalid alias provenance.
- [x] 2.3 Exercise actual Rust service output through the TypeScript consumer, including direct aliases and preserved item identities/source locations.

## 3. Alias badge presentation

- [x] 3.1 Add failing Mermaid/presenter tests for alias-only badges on external elements and boundaries, no relationship-label changes, multiple aliases in declaration order, escaping, and accessible labels.
- [x] 3.2 Render checked alias provenance as subtle badges using the existing secure label path; preserve legacy and main-workspace presentation.
- [x] 3.3 Verify the rendered behavior in the browser preview and ensure restored composed results retain the same badges and accessible labels.

## 4. Verification

- [x] 4.1 Run `npm run verify` in `apps/preview` and the applicable Rust formatting, tests, and lint checks; changed Rust files pass `rustfmt --check`, while workspace `cargo fmt --check` reports pre-existing formatting differences in `loader.rs`.
- [x] 4.2 Update CLI, preview-service, and user documentation plus fixtures to describe schema 4 and the direct-import alias table.
