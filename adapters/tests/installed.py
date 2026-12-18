"""Run with python -I after installing the wheel in a clean environment."""
import sys
from pathlib import Path
import hiss_pygame as hiss

assert Path(hiss.__file__).resolve().is_relative_to(Path(sys.prefix).resolve())
with hiss.Hiss() as game:
    score = game.protect(40)
    score.value += 2
    assert score.value == 42
    assert game.tick(16) == hiss.Drift.WARMUP
    assert game.debugger_present() is False
