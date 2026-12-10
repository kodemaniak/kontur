## REMOVED Requirements

### Requirement: Storage failures do not interrupt local editing
**Reason**: The browser Playground is retired; source editing and persistence use VS Code's native document/workspace mechanisms.
**Migration**: No browser draft migration is promised. Preserve user DSL files and document the VS Code preview workflow.

### Requirement: Unpersisted drafts have a persistent accessible warning
**Reason**: This warning applies only to browser-managed Playground drafts, which are removed.
**Migration**: VS Code remains responsible for source-file editing and save state; the preview does not own editable copies.

### Requirement: Persistence recovery preserves source content and metadata
**Reason**: Browser draft restoration/export is not part of the VS Code product.
**Migration**: Retain representative DSL examples and fixtures in the repository; do not migrate browser storage data.
