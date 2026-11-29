# Archive badge evidence — 2026-11-29-close-out-old-homes

Owner-confirmed `gh repo view --json isArchived` outputs, one per repo (spec §6 badge rule).

## claudestacks — recorded 2026-11-29 (CLOSED)

```json
{"isArchived":true}
```

Command: `gh repo view airsstack/claudestacks --json isArchived` → `isArchived: true`.

## openrouter-rs — owner flip PENDING (OPEN)

```json
{"isArchived":false}
```

Command: `gh repo view airsstack/openrouter-rs --json isArchived` → `isArchived: false`
(re-verified 2026-11-29 during execution). The archive flip is an owner-side action;
file edits in this chain stand regardless. Re-run the command after the owner flips it
and append the `true` output here to close the last gate.
