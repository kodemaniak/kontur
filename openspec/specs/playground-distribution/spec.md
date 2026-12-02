# Playground Distribution

## Purpose

Specify licensing material in static Playground artifacts and verification of that material at the publication boundary.

## Requirements

### Requirement: Static Playground artifacts carry required licensing material

The Playground build SHALL include Kontur's MIT license as `LICENSE.txt` and third-party material as `THIRD_PARTY_NOTICES.md` in its output directory. Notices SHALL cover distributed code from both JavaScript bundles and the Rust/WASM library using actual locked versions, required full license texts, copyright/NOTICE content and source references. Identical name/version entries SHALL be deduplicated without dropping distinct versions. For any distributed ELK code, the artifact SHALL use EPL-2.0 and include corresponding-source instructions and source for distributed modifications. Both Playground pages SHALL link to the licensing material. The complete artifact SHALL NOT be described as MIT-only.

#### Scenario: Inspect a successful build
- **WHEN** the documented locked Playground build completes
- **THEN** `dist` contains nonempty licensing files covering both browser bundles and the WASM binary
- **AND** required full texts accompany package identities and source references rather than only license names or URLs

#### Scenario: Browser bundles use different versions of a dependency
- **WHEN** the two locked npm trees distribute different versions of Mermaid
- **THEN** notices identify both versions and include their applicable license material

#### Scenario: A dependency's license material cannot be collected
- **WHEN** required license files or dependency metadata cannot be resolved during notice generation
- **THEN** the build fails with the affected package identity instead of emitting an apparently complete distribution

### Requirement: Verification checks the published artifact boundary

Local and CI verification SHALL check required licensing files and representative dependency/license content in the built Playground directory. The Pages workflow SHALL perform the same check on `_site/playground` before upload. Missing, empty or incomplete licensing material SHALL fail verification and prevent publication. Reused collection logic SHALL preserve the existing preview and VSIX notice-delivery contracts.

#### Scenario: A required notice is lost during assembly
- **WHEN** Pages assembly omits or empties `THIRD_PARTY_NOTICES.md` or `LICENSE.txt`
- **THEN** the pre-upload artifact check fails

#### Scenario: A notice file lacks required content
- **WHEN** a notice file exists but lacks checked dependency coverage or the required full license text
- **THEN** artifact verification fails rather than accepting file existence alone

#### Scenario: Existing packaged preview remains licensed
- **WHEN** shared notice collection is reused for the Playground and existing preview/VSIX builds run
- **THEN** the preview/VSIX still include their required notice content and source instructions
