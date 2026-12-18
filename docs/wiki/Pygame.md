# Python, pygame and pygame-ce

Use Python 3.10 or later. In your game environment, install [hiss-anticheat](https://pypi.org/project/hiss-anticheat/). The first example needs no display or pygame installation.

```sh
python -m pip install hiss-anticheat
```

```python
from hiss_pygame import Hiss

with Hiss() as game:
    score = game.protect(100)
    score.value += 25
    print(score.value)
```

Expect 125. Wheels bundle the native library. Source builds require Rust and a linker. For a local core build, pass its directory to `Hiss("target/release")`.

## Verify assets before loading them

After the [signing exercise](Signing.md), run this from `hiss-lab`. The public key file here belongs to the local test fixture. Embed the trusted hex value when distributing the game.

```python
from pathlib import Path
from hiss_pygame import Build, Hiss, HissError

key = Path("hiss.key.pub").read_text().strip()
with Hiss() as game:
    try:
        flags = game.verify("assets", key)
    except HissError as error:
        raise SystemExit(f"Verification failed: {error}")
    if flags & Build.MODIFIED:
        print("Changed files")
    if flags & Build.EXTRA:
        print("Unexpected files")
    if flags != Build.CLEAN:
        raise SystemExit("Repair the asset folder before continuing")
```

The edited fixture should print both messages and stop. A malformed manifest raises an exception before any flags are available.

## Connect a game loop

Install one of `pygame` or `pygame-ce` in the same environment. Press Space to increment the score. Close the window to release the native handles.

```python
import pygame
from hiss_pygame import Drift, Hiss

pygame.display.init()
screen = pygame.display.set_mode((480, 240))
clock = pygame.time.Clock()
with Hiss() as game:
    score = game.protect(0)
    running = True
    while running:
        elapsed_ms = clock.tick(60)
        status = game.tick(elapsed_ms)
        for event in pygame.event.get():
            if event.type == pygame.QUIT:
                running = False
            elif event.type == pygame.KEYDOWN and event.key == pygame.K_SPACE:
                score.value += 1
        color = "darkgreen" if status in (Drift.WARMUP, Drift.OK) else "maroon"
        screen.fill(color)
        pygame.display.set_caption(f"Score {score.value} | {status.name}")
        pygame.display.flip()
pygame.quit()
```

Call the clock once per frame. Use `elapsed_ms / 1000` for physics that expects seconds, and pass the original milliseconds to Hiss.

## Object lifetime

- Create one session per game loop on the game thread. The context owns all protected values until it exits. Reuse them across frames.
- `protect(0)` stores a signed 64-bit integer. Use `protect(0.0)` for fractional values. A failed native read raises `HissError`.
- `debugger_present()` returns `True`, `False` or `None` when unavailable.
- `Hiss(max_ratio=1.10)` uses the default drift threshold. See [Interpreting checks](Checks.md) for what each status means.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
