"""Exercise the installed SDK and runtime commands against a fresh copy of Echo."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def verify(sdk, sample):
    suffix = ".exe" if os.name == "nt" else ""
    neo = sdk / "bin" / ("neo" + suffix)
    host = sdk / "bin" / ("neoclr" + suffix)
    guest = ["two words", "", "café", "--execution", "--interpreter", "--"]
    expected = "\n".join(guest) + "\n"

    with tempfile.TemporaryDirectory() as directory:
        project = Path(directory) / "project with spaces"
        shutil.copytree(sample, project, ignore=shutil.ignore_patterns("bin", "obj"))
        # Exercise XML fallback independently of the default manifest.
        (project / "raven.toml").unlink(missing_ok=True)
        # Different project and assembly names ensure Raven decides the output path.
        (project / "Echo.rvnproj").rename(project / "Example.rvnproj")

        def run(*args, check=True):
            return subprocess.run(args, cwd=project, check=check, text=True,
                                  encoding="utf-8", capture_output=True)

        def echo(*args):
            result = run(*args, check=False)
            assert result.returncode == 0, (result.args, result.stdout, result.stderr)
            # Raven reports the build output before handing control to the host.
            output = result.stdout
            if output.startswith(("Build output: ", "Native build output: ")):
                _, _, output = output.partition("\n")
            assert output == expected, repr(result.stdout)

        run(neo, "build")
        assembly = project / "bin/neoclr/Echo.dll"
        assert assembly.is_file()
        shutil.rmtree(project / "bin")
        echo(neo, "run", "--", *guest)
        echo(neo, assembly, "--", *guest)
        echo(host, "run", "--interpreter", assembly, "--", *guest)
        (project / "Second.rvnproj").touch()
        ambiguous = run(neo, "run", check=False)
        assert ambiguous.returncode and "--project" in ambiguous.stderr
        echo(neo, "run", "--project", "Example.rvnproj", "--interpreter", "--", *guest)
        (project / "Main.rvn").write_text("func Main() -> int => 37\n")
        exit_test = run(neo, "run", "--project", "Example.rvnproj", "--interpreter", check=False)
        assert exit_test.returncode == 37, (exit_test.returncode, exit_test.stderr)
    print("Echo project and assembly launches, arguments and exit status passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sdk", type=Path, help="directory containing bin, lib and sdk")
    parser.add_argument("--sample", type=Path, default=Path(__file__).resolve().parents[1] / "samples/cli-arguments")
    args = parser.parse_args()
    verify(args.sdk.resolve(), args.sample.resolve())
