#!/usr/bin/env python3
"""Compatibility entry point for the original Linux SDK packaging command."""
from pathlib import Path
import subprocess
import sys

sys.exit(subprocess.call([
    sys.executable, Path(__file__).with_name("package-jit-sdk.py"),
    *sys.argv[1:], "--rid", "linux-x64",
]))
