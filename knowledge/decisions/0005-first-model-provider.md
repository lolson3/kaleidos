---
status: accepted
date: 2026-12-24
---

# 0005. Support selectable model providers, starting with OpenAI

## Context

[M4](../../PROJECT.md#63-networked-conversations-and-single-agent) needs a first provider and a way to inspect what would leave the vault. The [context preview](../../development/01_requirements/output/m4-scoped-context/requirements.md) works offline.

## Decision

Give users a provider and model selector in Settings. Implement OpenAI first with the user's own locally stored key. Keep the integration open to Anthropic (Claude), xAI (Grok), other hosted APIs and locally hosted models.

Put provider-specific request formats, authentication, model limits and capability checks behind Rust adapters. Keep the context inspector, conversation records and edit review independent of provider-specific formats. Use the platform credential store for each provider's credentials. Keep secrets out of the vault, frontend state, context previews and logs.

## Rationale and consequences

Model access stays replaceable. Keep previewing local and free of credential setup. The provider integration must account for model limits and disclose what will be sent. A provider choice does not authorize transmitting files.

Local inference gives users a way to keep project content on their own machine. A failed local connection must never trigger an automatic request to a hosted provider. Switching providers preserves the project and requires no vault migration.

## Review

On 2026-12-24 the owner selected OpenAI first, then clarified that Settings should ultimately support multiple hosted APIs and local models. The owner deferred conversation topology and write approval policy until after reviewing the inspector.

[Decision 0006](0006-shared-project-model.md) subsequently resolved both questions.
