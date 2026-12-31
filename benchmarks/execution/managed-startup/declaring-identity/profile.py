"""Qualify reference resolution against full materialization with borrowed source rows."""
import runpy
from pathlib import Path

trial = runpy.run_path(str(Path(__file__).resolve().parents[1] / "source-rows/profile.py"))["trial"]
for case in ("base","constructor","binding","shifted","body","dependency"):
    for mode in ("full","audit"):
        trial(case,mode,identity=True)
for case in ("typed-error","competing-errors","untaken-target","unused-substitution","transitive-body","multiple"):
    for mode in ("full","audit"):
        trial(case,mode,bad=True,identity=True)
for mode in ("full","project"):
    trial("base",mode,alloc=True,identity=True)
for mode in ("project","full","full","project"):
    trial("base",mode,alloc=True,detail=True,identity=True)
for order in (("full","project"),("project","full"),("full","project")):
    for mode in order:
        trial("base",mode,identity=True)
