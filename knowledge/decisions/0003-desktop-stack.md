---
status: accepted
date: 2026-12-23
---

# 0003. Use Tauri 2 with React, TypeScript and Vite

## Context

The [desktop shell](../../development/02_design/output/m1-desktop-shell/design.md) needs a Windows host and a typed bridge to Rust.

## Decision

Use Tauri 2 for the host and React with TypeScript and Vite for the UI.

## Rationale and consequences

One read-only command exercises the boundary before vault access begins. The frontend needs a Node build step. Keep platform integration in the shell and leave editor and storage choices open.

## Review

The project owner approved the stack and desktop shell design on 2026-12-23.
