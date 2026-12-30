# Second Slint CI fix

Replace `native/desktop/ui/main.slint` with the file in this archive.

The latest Native Desktop run found a second Slint compile error: Slint does not allow setting both `width` and `min-width`, or both `height` and `min-height`, on this Window. The redundant `min-width` and `min-height` declarations have been removed.

Commit message:

```text
fix(desktop): remove conflicting Slint window dimensions
```

Push the commit and check the new Native Desktop run.
