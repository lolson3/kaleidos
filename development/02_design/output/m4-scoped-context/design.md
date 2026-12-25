# M4 scoped context - design

## Inputs

[Requirements](../../../01_requirements/output/m4-scoped-context/requirements.md), [check](../../../01_requirements/output/m4-scoped-context/check.md) and [context assembly](../../../../PROJECT.md#63-networked-conversations-and-single-agent).

## Result

1. Use Rust and the session-scoped vault handle. Consider root AGENTS.md, PROJECT.md, CONTEXT.md, ancestor CONTEXT.md files and explicitly selected Markdown notes. Do not follow embedded instructions or links. Check exact fixture paths and order.
2. Present checkboxes for open notes and suggested sources. Render literal excerpts and an expandable exact JSON preview. Show the reason for omissions and allow a manual reload. Test selection and refresh.
3. Limit inputs and serialized UTF-8 bytes, including JSON overhead. Share the remaining budget among remaining sources. Verify escaping and character boundaries, traversal rejection, linked folders, exclusions, stale sessions and zero writes. Use a concrete model tokenizer at the provider boundary later.
4. Add a Context view under vault navigation. Use existing tab and edit guards. Drop obsolete responses and isolate state by session. Test with mocked IPC and the Windows build.

## Check

[Review](check.md).
