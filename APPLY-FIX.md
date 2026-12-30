# Slint CI syntax fix

Replace `native/desktop/ui/main.slint` in your repository with the file in this archive.

The CI failure was caused by CSS-style two-value `padding` declarations. Slint expects a single length value for this property, so the declarations were changed to valid single-value padding.

Then commit and push:

```text
fix(desktop): correct Slint padding syntax
```

The workflow should run again automatically after push.
