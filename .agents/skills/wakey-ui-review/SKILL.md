---
name: wakey-ui-review
description: Review Wakey Android, Windows, macOS, Linux/Omarchy, fnOS or LuCI visual changes and interactions before delivery.
---

Define the affected user journey and inspect a real render in light and dark modes. Include Chinese, English and a longer or RTL locale where supported. Check scaling, narrow widths, contrast, keyboard focus, empty/offline states and masking of secrets. Match the Android visual hierarchy while respecting native controls.

Run the appropriate checks. For fnOS use scripts/fnos_ui_smoke.py, for Qt scripts/panel_smoke.py, for Android run locale checks, lint and an emulator when available. Inspect Windows and macOS preview artifacts from the exact CI run. Check LuCI with Argon where applicable. Use synthetic data. No physical wake or power requests.

Compare before/after, fix regressions and rerender. If preview was requested, stop before replacing committed assets. State which images or interactions were actually reviewed and what remains untested.
