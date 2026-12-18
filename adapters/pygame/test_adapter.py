import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

os.environ["SDL_VIDEODRIVER"] = "dummy"
import pygame
from hiss_pygame import Hiss, HissError, Build, Drift

RELEASE = Path(__file__).resolve().parents[2] / "target" / "release"


class AdapterTest(unittest.TestCase):
    def test_clock_milliseconds(self):
        with Hiss(RELEASE) as game:
            clock = pygame.time.Clock()
            elapsed = 0
            while elapsed < 3200:
                dt = clock.tick(60)
                elapsed += dt
                status = game.tick(dt)
            self.assertEqual(status, Drift.OK)
            self.assertEqual(game.tick(5000), Drift.GAME_CLOCK_FAST)

    def test_game_loop(self):
        pygame.display.init()
        self.addCleanup(pygame.display.quit)
        pygame.display.set_mode((32, 32))
        clock = pygame.time.Clock()
        with Hiss(RELEASE) as game:
            self.assertFalse(game.debugger_present())
            score = game.protect(2**40)
            speed = game.protect(1.25)
            for _ in range(3):
                pygame.event.pump()
                self.assertEqual(game.tick(clock.tick(60)), Drift.WARMUP)
                score.value += 1
                speed.value += 0.25
            self.assertEqual(score.value, 2**40 + 3)
            self.assertEqual(speed.value, 2.0)
            with self.assertRaises(OverflowError):
                score.value = 2**63
        with self.assertRaises(RuntimeError):
            _ = score.value
        with self.assertRaises(RuntimeError):
            game.tick(16)

    def test_signed_assets(self):
        cli = RELEASE / ("hiss.exe" if sys.platform == "win32" else "hiss")
        with tempfile.TemporaryDirectory() as tmp, Hiss(RELEASE) as game:
            root = Path(tmp) / "assets"
            root.mkdir()
            asset = root / "level.txt"
            asset.write_text("abc")
            subprocess.run([cli, "keygen"], cwd=tmp, check=True)
            subprocess.run([cli, "sign", root], cwd=tmp, check=True)
            key = (Path(tmp) / "hiss.key.pub").read_text()
            self.assertEqual(game.verify(root, key), Build.CLEAN)
            asset.write_text("def")
            (root / "extra").touch()
            self.assertEqual(game.verify(root, key), Build.MODIFIED | Build.EXTRA)
            with self.assertRaises(HissError):
                game.verify(root, "bad key")
