# Projection account setup

- The account list already supplied an optional type, but it was lost when a display name was present. Pass it through the in-memory report and suggest a category only on creation. Keep the saved schema and refresh behavior unchanged.
- Use the same link checks for the prefilled editor, quick add and batch imports. Require stable, distinct identities for the batch action. Keep contribution amounts optional and anchor a new month-end rule to today to avoid inventing deposits since a stale fetch.
- The minimum-width interaction test exposed an offscreen batch button with wider test fonts. Give the description a zero minimum width and check the button’s right edge before clicking. Synthetic captures cover manual setup, Fidelity discovery and customization.
