# Local external workspaces

This example shows Company importing Bookshop and directly importing the same Platform source that Bookshop imports transitively. Platform sits beside Bookshop: Bookshop imports `platform.dsl`, while Company imports `../bookshop/platform.dsl`. Company selects both workspaces' `orders` containers. Bookshop and Platform intentionally have the same display name, namespace and local IDs; source paths keep them distinct, and the two import spellings deduplicate to Platform's single identity. The relationship is declared in Company, and imported workspaces' own views do not change the selected view.

From the repository root, run:

```sh
cargo run --locked -p kontur-cli -- view examples/external-workspaces/company/company.dsl \
  --view company-orders --allow-root examples/external-workspaces/bookshop
cargo run --locked -p kontur-cli -- view examples/external-workspaces/bookshop/bookshop.dsl \
  --view bookshop-internal
```

The Company command needs `--allow-root` because Bookshop and Platform are outside Company's directory. Standalone Bookshop needs no extra root because Platform is beside it. Both work offline and emit schema-4 JSON with canonical entry-relative source IDs, workspace ownership, the entry workspace's direct import aliases and canonical source locations. The same canonical Platform file consequently has a different workspace ID depending on the selected entry. For CI, check out the required workspace files and pass each permitted sibling root explicitly; no Git reference is fetched or pinned by Kontur.

Every external path resolves from the canonical directory of the file declaring it; there is no entry-relative fallback. Additional allowed roots grant read permission but never change the path base. Direct imports are visible by their local aliases and are not re-exported: removing Company's `platform` import makes its `platform.orders` references fail even though Bookshop loaded that file. IDs remain entry-relative and preserve the same relative structure when the whole checkout moves, but moving one source changes its ID. The native CLI limits each file to 5 MiB, total distinct source text to 20 MiB, the composition to 128 distinct sources, and a dependency chain to 32 external edges. Root checks use canonicalized paths and are not a defense against hostile concurrent filesystem replacement.
