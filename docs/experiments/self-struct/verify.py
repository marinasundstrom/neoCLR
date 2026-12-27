"""Qualify a compiler built from the matching Raven experiment branch."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--compiler", required=True, type=Path)
parser.add_argument("--sdk", required=True, type=Path)
parser.add_argument("--legacy-compiler", type=Path,
                    help="Also build an invalid consumer with a compiler predating receiver constraints.")
args = parser.parse_args()
compiler = args.compiler.resolve()
sdk = args.sdk.resolve()
core = sdk / "lib/System.Runtime.dll"
source = Path(__file__).resolve().parent
env = dict(os.environ, NeoClrBundleRoot=str(sdk))

with tempfile.TemporaryDirectory() as temporary:
    work = Path(temporary)
    for project in ("library", "forwarding", "app", "invalid"):
        shutil.copytree(source / project, work / project, ignore=shutil.ignore_patterns("bin", "obj"))

    def build(project, *, check=True, driver=compiler):
        result = subprocess.run(["dotnet", driver, "neoclr", "--project", project],
                              cwd=work, env=env, text=True, capture_output=True)
        if check and result.returncode:
            raise RuntimeError(result.stdout + result.stderr)
        return result

    build("library/ReceiverContracts.rvnproj")
    library = work / "library/bin/neoclr/ReceiverContracts.dll"
    # Consumers receive only the compiled interface and helper.
    (work / "library/Contract.rvn").unlink()
    invalid = build("invalid/Invalid.rvnproj", check=False)
    diagnostic = invalid.stdout + invalid.stderr
    if invalid.returncode == 0 or not all(word in diagnostic for word in
                                          ("RAV0320", "InvalidReading", "Self", "struct", "ValueContract")):
        raise AssertionError(diagnostic)
    print("Class rejected at conformance", flush=True)

    build("forwarding/Forwarding.rvnproj")
    forwarder = work / "forwarding/bin/neoclr/Forwarding.dll"
    (work / "forwarding/Forward.rvn").unlink()
    shutil.copyfile(source / "InvalidDerived.rvn", work / "app/Main.rvn")
    invalid_derived = build("app/Consumer.rvnproj", check=False)
    diagnostic = invalid_derived.stdout + invalid_derived.stderr
    if invalid_derived.returncode == 0 or not all(word in diagnostic for word in
            ("RAV0320", "InvalidDerived", "Self", "struct", "ReadingContract")):
        raise AssertionError(diagnostic)
    print("Class rejected at derived-interface conformance", flush=True)

    shutil.copyfile(source / "app/Main.rvn", work / "app/Main.rvn")
    result = build("app/Consumer.rvnproj", check=False)
    if result.returncode:
        raise RuntimeError(result.stdout + result.stderr)
    for engine in ("interpreter", "jit"):
        run = subprocess.run([sdk / "bin/neoclr", "run", work / "app/bin/neoclr/Consumer.dll",
                              "--execution", engine, "--system", sdk / "lib/System.runtime.neox",
                              "--object-root", core, "--module", core, "--module", library, "--module", forwarder],
                             text=True, capture_output=True)
        if run.returncode or run.stdout != "42\n73\n91\n":
            raise AssertionError((engine, run.returncode, run.stdout, run.stderr))
        print(f"{engine}: forwarded 42 with ValueContract<E>, 73 with ValueContract<int>, and 91 with ReadingContract", flush=True)

    shutil.copyfile(source / "WrongArgument.rvn", work / "app/Main.rvn")
    wrong = build("app/Consumer.rvnproj", check=False)
    diagnostic = wrong.stdout + wrong.stderr
    if wrong.returncode == 0 or not all(word in diagnostic for word in
                                        ("RAV0320", "TextReading", "ValueContract<int>", "ForwardInt")):
        raise AssertionError(diagnostic)
    print("Imported forwarder rejected ValueContract<string>", flush=True)


    if args.legacy_compiler:
        shutil.copytree(source / "legacy", work / "legacy", ignore=shutil.ignore_patterns("bin", "obj"))
        build("legacy/Legacy.rvnproj", driver=args.legacy_compiler.resolve())
        for engine in ("interpreter", "jit"):
            run = subprocess.run([sdk / "bin/neoclr", "run", work / "legacy/bin/neoclr/Legacy.dll",
                                  "--execution", engine, "--system", sdk / "lib/System.runtime.neox",
                                  "--object-root", core, "--module", core, "--module", library],
                                 text=True, capture_output=True)
            if run.returncode == 0 or run.stdout or "struct receiver requirement" not in run.stderr:
                raise AssertionError((engine, run.returncode, run.stdout, run.stderr))
            print(f"{engine}: rejected the legacy class before Main", flush=True)
