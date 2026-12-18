"""Build the ctypes library for the wheel's host platform."""
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py


class BuildNative(build_py):
    def run(self):
        super().run()
        target = Path("target").resolve()
        subprocess.run(
            ["cargo", "build", "--locked", "--release", "-p", "hiss-core",
             "--target-dir", str(target)],
            check=True,
        )
        name = {"win32": "hiss_core.dll", "darwin": "libhiss_core.dylib"}.get(
            sys.platform, "libhiss_core.so"
        )
        self.copy_file(str(target / "release" / name), str(Path(self.build_lib) / "hiss_pygame"))


class NativeDistribution(Distribution):
    def has_ext_modules(self):
        return True


class NativeWheel(bdist_wheel):
    def get_tag(self):
        # ctypes uses the C ABI, so the same binary works across Python versions.
        return "py3", "none", super().get_tag()[2]


setup(distclass=NativeDistribution, cmdclass={"build_py": BuildNative, "bdist_wheel": NativeWheel})
