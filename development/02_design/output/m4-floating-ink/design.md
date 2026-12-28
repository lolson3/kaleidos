# Floating node text - design

## Inputs

[Requirements](../../../01_requirements/output/m4-floating-ink/requirements.md) and [check](../../../01_requirements/output/m4-floating-ink/check.md).

## Result

Store glyph coverage in a transparent atlas. Blend filtered ink without writing depth for empty space. Keep the shell continuous. Inspect overlapping notes and check submission order.

Use a single material opacity and tint on all six faces, keeping ink independent.

Keep stroke opacity constant along each edge, including behind text.

## Check

[Review](check.md).
