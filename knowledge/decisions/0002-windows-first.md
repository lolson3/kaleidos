---
status: accepted
date: 2026-12-23
---

# 0002. Target Windows first

## Context

The [M1 shell requirements](../../development/01_requirements/output/m1-desktop-shell/requirements.md) need a defined platform for setup, launch and offline restart checks.

## Decision

Develop and validate on Windows first. Keep platform integration in the desktop shell and domain logic portable.

## Rationale and consequences

One target keeps the first [vault milestone](../../PROJECT.md#9-milestones-and-initial-acceptance-criteria) focused. Windows results establish no support claim for macOS or Linux. Revisit coverage before adding another platform.

## Review

The project owner selected Windows first on 2026-12-23.
