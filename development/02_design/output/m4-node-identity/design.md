# Durable node identity - design

## Inputs

[Requirements](../../../01_requirements/output/m4-node-identity/requirements.md), [check](../../../01_requirements/output/m4-node-identity/check.md) and the owner's selection of vault-local mapping only.

## Result

1. An embedded UUID travels with a move but alters source bytes and gets duplicated by a copy. Use [0007](../../../../knowledge/decisions/0007-vault-local-identity.md) instead. Rust reads a versioned JSON map inside the reserved directory. Publish changes by staged replacement. No writes on open or scan.
2. Use random UUIDs. File evidence (Windows volume and file index, Unix device and inode) checks continuity at the bound path. Never follow matching content. Offer explicit assignment and reconnection for missing or replaced bindings. Recheck displayed content and map version.
3. Verify current binding on save and restore. Refresh evidence on app file replacement. Fail closed on corrupt data and collisions. Record optional node IDs in new history and resolve moved targets again at restore. Keep legacy evidence in Activity.
4. Expose resolved IDs and unresolved counts to the graph, with a note-level control. Exercise temporary vaults, stale paths, copies, restart and restoration in Rust and mock the UI commands in Vitest. Run formatting, lints and build.

## Check

[Review](check.md).
