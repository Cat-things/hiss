# Interpreting checks

Each API has its own return values. For example, 1 means a modified file from build verification, normal timing from the drift detector, or an attached debugger from the debugger check.

## Files

Check for errors first. A negative integer can appear to have multiple bits set. After a successful verification, test each bit independently.

| Bit | Native flag | Python flag | Meaning |
| --- | --- | --- | --- |
| 0 | No flags | `Build.CLEAN` | All listed files match and no extras were found |
| 1 | `HISS_VERIFY_MODIFIED` | `Build.MODIFIED` | Size or digest differs |
| 2 | `HISS_VERIFY_MISSING` | `Build.MISSING` | Listed file is absent |
| 4 | `HISS_VERIFY_EXTRA` | `Build.EXTRA` | Unlisted file exists |

A result of 5 means modified **and** extra. The native API reports categories. Run [hiss verify](Signing.md) to see paths. Python raises `HissError` on native errors. The web adapter returns changed paths and only checks listed files.

## Timing

Feed one unscaled delta per frame. The default detector starts evaluating after three seconds and uses a rolling window of about five seconds. It compares elapsed game time with monotonic time, then monotonic time with wall time. The default threshold is a ratio above 1.10. A backward wall-clock jump restarts the window.

| Code | Python status | First thing to check |
| --- | --- | --- |
| 0 | `WARMUP` | Keep the same detector alive across frames |
| 1 | `OK` | Neither ratio exceeded the threshold |
| 2 | `GAME_CLOCK_FAST` | Units, duplicate ticks, time scaling |
| 3 | `SYSTEM_CLOCK_FAST` | Monotonic time advanced too quickly relative to wall time |
| 4 | `INVALID_DELTA` | Input was negative or nonfinite |

At 60 FPS a typical tick is about 16.7 milliseconds in pygame and 0.0167 seconds in C or Unity. Pause and resume the game during QA. Check for spikes from loading screens or accumulated simulation steps. A shared change to all clocks can escape detection. Compare session progress against [server time](Heartbeats.md).

## Protected numbers

The core masks a value and checks a keyed checksum on read. Read through the wrapper before using the value. Treat a failed read as unavailable state and recover from an authoritative source. A previously valid snapshot can pass. Enforce currency balances, inventory and score rules on the backend.

## Debugger status

Native callers receive 1 when detected, 0 when absent and -1 when unavailable. Python returns true, false or None. Windows queries debugger APIs, Linux reads the process tracer field and macOS checks the process tracing flag. Expect different results in development and release environments.

A debugger can be a legitimate developer tool. Record the minimum signal needed for diagnosis. Avoid automatic penalties based on a single client report.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
