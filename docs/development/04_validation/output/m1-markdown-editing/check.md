pass

1. Windows UI Automation created and edited a disposable note. React tests verified a nested draft preview before saving.
2. Rust reopened the saved file with a fresh vault. UI tests verified the BOM, CRLF, frontmatter and wikilinks through Ctrl+S. A native close request kept the editor open. Keep editing followed by Cancel and Discard restored the old preview.
3. An external write before Save left the external bytes intact. Save a copy persisted the draft under a new name. Rust tests rejected missing destinations and duplicate creation and checked staging cleanup.
4. Rust tests rejected stale sessions, oversized text, invalid paths, non-Markdown names and an external directory junction. Nine UI and five Rust tests passed.
