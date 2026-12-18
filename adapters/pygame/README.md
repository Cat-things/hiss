# Hiss for Python

Hiss provides build integrity checks, protected numbers, debugger status and clock drift detection for pygame and pygame-ce. It runs in user space and makes no network requests.

Install [Hiss from PyPI](https://pypi.org/project/hiss-anticheat/) with Python 3.10+ alongside your preferred pygame distribution. Platform wheels include the Rust library. Building from source requires Cargo and a native linker.

```sh
python -m pip install hiss-anticheat
```

Pass the elapsed milliseconds from your pygame clock to Hiss once per frame.

```python
import pygame
from hiss_pygame import Hiss, Drift

pygame.display.init()
pygame.display.set_mode((640, 360))
clock = pygame.time.Clock()
with Hiss() as game:
    frames = game.protect(0)
    while True:
        status = game.tick(clock.tick(60))
        if any(event.type == pygame.QUIT for event in pygame.event.get()):
            break
        if status not in (Drift.WARMUP, Drift.OK):
            print(status.name)
        frames.value += 1
        pygame.display.flip()
pygame.quit()
```

Pass unscaled milliseconds once per frame. Use `game.verify(root, public_key_hex)` to check a signed build. Keep the signing key outside your game. Client checks can be bypassed, so validate important state on the server.

[Setup and signing guide](https://github.com/Cat-things/hiss#quickstart)
