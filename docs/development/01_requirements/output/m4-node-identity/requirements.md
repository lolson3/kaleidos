# Durable node identity - requirements

## Inputs

The owner accepted the next step from [shared project model](../../../04_validation/output/shared-project-model/validation.md). Follow [0006](../../../../decisions/0006-shared-project-model.md) and the [transition](../../../../architecture/ARCHITECTURE.md#from-the-current-build).

## Result

1. Compare a file-carried ID with a path map. Preserve plain-vault browsing, existing bytes and legacy records without migration on open.
2. Let a user explicitly adopt a note. Persist opaque vault and node IDs independently of the session, path, title and contents. Verify restart, external move, edit and index rebuild.
3. Detect copied identities and path reuse. Avoid ambiguous writes or assigning prior history to a replacement. Keep earlier evidence readable.
4. Exercise the adoption UI, graph and history alongside existing checks. Document limitations. Full tab migration, semantic edges, conversation persistence and batch adoption are separate work.

The representation is a design choice. The owner was offered portable metadata or a mapping with manual reconciliation.

## Check

[Review](check.md).
