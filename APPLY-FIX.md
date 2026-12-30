# Complete Slint syntax fix

Replace `native/desktop/ui/main.slint` in the repository with this file.

This patch fixes both previously reported classes of errors:
- Removes the conflicting `min-width` and `min-height` declarations.
- Replaces all CSS-style two-value `padding` declarations with valid single-value Slint padding.

Commit message:

```text
fix(desktop): correct Slint window and padding syntax
```

Push and check the latest **Native Desktop** workflow.
