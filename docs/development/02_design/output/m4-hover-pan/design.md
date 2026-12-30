# Pointer-targeted keyboard pan - design

## Inputs

[Requirements](../../../01_requirements/output/m4-hover-pan/requirements.md) and [check](../../../01_requirements/output/m4-hover-pan/check.md).

## Result

Forward plain movement keys from the mounted WebView viewport. Check the active native window and hit-test the pointer before focusing the child. Reconcile key state on transfer. Use paint requests paced by GPU presentation while moving, with elapsed-time velocity and shorter easing. Exercise motion tests, native focus transfer and local sample smoke.

## Check

[Review](check.md).
