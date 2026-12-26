"""Run the provider and Neo.Web defaults against isolated appsettings files."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as working:
    root = Path(working)
    (root / "appsettings.toml").write_text(
        'BaseOnly = "base"\nFlavor = "base"\nPriority = "file"\nenabled = true\n'
        '[[servers]]\nname = "first"\n')
    (root / "appsettings.Development.toml").write_text('Flavor = "development"\nPriority = "development"\n')
    (root / "appsettings.json").write_text('{"JsonOnly": "explicit"}')
    subprocess.run(sys.argv[1:], cwd=root, env=dict(os.environ, Priority="environment"), check=True)
