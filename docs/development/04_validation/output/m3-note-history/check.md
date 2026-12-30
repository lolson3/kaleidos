pass

Validation repeated all 21 UI and 17 Rust tests, TypeScript production build, Rust formatting, Clippy with warnings denied, and git diff --check. The standard Windows debug executable built and ran.

1. Rust fixtures preserved BOM, CRLF and exact bytes on first edit, reopen and restore. Read-only timeline access created no directory. Graph scans excluded history.
2. On Windows, saving Demo.md in a disposable vault changed Initial script to Revised script. History and Activity showed the edit and subsequent restore, including path, time and human origin. Tests verified path isolation, pending entries and external gaps.
3. The desktop diff showed the original line removed and the revised line added. Before and Confirm restore returned the original text on disk. Both records remained visible. Tests also covered deletion and cancellation.
4. Stale edits, stale restores, an external directory junction and stale sessions were rejected. Simulated pending records with old, new and unrelated disk contents were never replayed.
5. The timeline remained readable with missing snapshot data. A test archive supplied verified bytes through the same interface. Corrupt or unavailable versions could not replace notes. A remaining intact side was independently restorable.
