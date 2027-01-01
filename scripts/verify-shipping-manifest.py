"""Run project discovery through a staged neo SDK on PATH using the Shipping example."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def verify(sdk):
    env = os.environ.copy()
    for key in ("NeoClrBundleRoot", "NeoClrReleaseManifest", "RVNC"):
        env.pop(key, None)
    env["PATH"] = str(sdk / "bin") + os.pathsep + env["PATH"]
    cli = shutil.which("neo", path=env["PATH"])
    if not cli or Path(cli).parent != sdk / "bin":
        raise RuntimeError(f"No staged neo command in {sdk / 'bin'}")

    with tempfile.TemporaryDirectory() as scratch:
        project = Path(scratch) / "Shipping project"
        shutil.copytree(ROOT / "samples/shipping-manifest", project,
                        ignore=shutil.ignore_patterns("bin", "obj"))
        # Echo's XML project builds Main.rvn under a different assembly name.
        xml = project / "Fallback.rvnproj"
        shutil.copyfile(ROOT / "samples/cli-arguments/Echo.rvnproj", xml)
        output = project / "bin/neoclr"

        def run(*args, error=None):
            result = subprocess.run([cli, *args], env=env, cwd=project, text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            if error is not None:
                if result.returncode == 0 or error not in result.stdout:
                    raise RuntimeError(f"Expected {error!r} from neo {args}: {result.stdout}")
            elif result.returncode:
                raise RuntimeError(f"neo {args} failed: {result.stdout}")
            return result.stdout.splitlines()

        run("build")
        assert (output / "Shipping.dll").is_file() and not (output / "Echo.dll").exists()
        shutil.rmtree(output)
        assert run("run")[-1] == "201" and (output / "Shipping.dll").is_file()

        manifest = project / "raven.toml"
        manifest.write_text("[project\n", encoding="utf-8")
        run("run", error="raven.toml")
        run("build", "--project", xml.name)
        assert (output / "Echo.dll").is_file()
        assert run("run", "--project", xml.name)[-1] == "201"

        manifest.unlink()
        (project / "appsettings.toml").write_text("[server]\n", encoding="utf-8")
        shutil.rmtree(output)
        run("build")
        assert (output / "Echo.dll").is_file()
        assert run("run", "--interpreter")[-1] == "201"
        (project / "Second.rvnproj").touch()
        run("build", error="--project")
        xml.unlink()
        (project / "Second.rvnproj").unlink()
        run("run", error="No raven.toml or .rvnproj")
    print("Shipping returned 201 using TOML discovery, XML override and XML fallback.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sdk", type=Path, help="staged SDK containing bin, lib and sdk")
    verify(parser.parse_args().sdk.resolve())
