# Layered graph projections - requirements

## Inputs

Owner request for multiscale graph architecture and layered 2D implementation. Follow the [shared state decision](../../../../knowledge/decisions/0006-shared-project-model.md), [identity](../../../../knowledge/decisions/0007-vault-local-identity.md) and [OSRS baseline](../../../04_validation/output/osrs-primary-vault/validation.md).

## Result

1. Audit coupling and revise the brief and logical schema before implementation. Separate canonical facts, view definition, projection, spatial layout and renderer adapters. Keep depth relative and allow optional spatial dimensions.
2. Resolve nested groups, alternate parents, cycles, filtered relationships and collapse. Preserve direction, predicate and underlying edge identity in every aggregate. Keep internal and boundary evidence inspectable.
3. Deliver independent session views with 2D layers, drill-down, semantic zoom and information on cards. Keep direct note access, existing topology and inspection controls.
4. Test the actual OSRS fixture and adversarial small graphs for cross-branch connections, shared resources, re-projection, stable identities and independent views. No 3D engine, new domain storage or game-specific runtime logic.

## Check

[Review](check.md).
