# Vault smoke passed

## Start here · The Sound of First Light

You're producing a six-minute radio piece about a harbor waking up. Open [[First Light|the production board]] and try **Backlinks**. Then open **Graph** from that board. The amber dot is your starting point.

### What to check

- A fresh snapshot has 19 notes, 56 links, 2 unresolved references and no skipped files. Both unresolved references live in [[Link Lab]].
- On the board, **Incoming** shows six sources including `Producer Notes`. **Outgoing** shows five destinations including `Consent`. Both filters also keep the board itself.
- Search for `Log` to see two dots. Hover to distinguish the recording log from the editing log. Clear the search, zoom in, drag the background and choose **Fit**.
- Follow [[Listening Walk]] through the harbor, or compare the original [[Testcc3f33|external edit]] with the [[Testcc3f33-copy|saved copy]].

### Make a change

Find `Quiet Room` in the explorer. It starts with no arrows or backlinks. Add a blank line and the following text to the end of that note, then save.

```md
[[First Light]]
```

Reopen Graph. Expect one more arrow and one more backlink on the board. Remove the line and save to restore the baseline. To test **Rebuild**, make the same change in another editor while Graph stays open, then select **Rebuild**. The snapshot updates without reopening the vault.
