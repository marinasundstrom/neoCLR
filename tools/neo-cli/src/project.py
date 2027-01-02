"""Conventional projects, using the SDK's compiler, discovery plugins and runners."""
import argparse
import hashlib
import json
import os
import shutil
from pathlib import Path
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET


def sources(folder, work_root):
    if not folder.is_dir():
        raise ValueError(f"Missing source directory: {folder}")
    files = []
    for directory, subdirs, names in os.walk(folder):
        current = Path(directory)
        subdirs[:] = [name for name in subdirs if name not in ("bin", "obj", "artifacts")
                      and current / name != work_root]
        files.extend(current / name for name in names if name.endswith(".rvn"))
    files.sort()
    if not files:
        raise ValueError(f"No Raven sources in {folder}")
    return files


def write_generated(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        if path.read_bytes() == content:
            return
    except FileNotFoundError:
        pass
    with tempfile.TemporaryDirectory(dir=path.parent) as temp:
        prepared = Path(temp) / path.name
        prepared.write_bytes(content)
        os.replace(prepared, path)


def project(directory, name, files, kind, props=None, reference=None):
    directory.mkdir(parents=True, exist_ok=True)
    root = ET.Element("Project", Sdk="Microsoft.NET.Sdk")
    ET.SubElement(root, "Import", Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props")
    if props:
        ET.SubElement(root, "Import", Project=str(props))
    group = ET.SubElement(root, "PropertyGroup")
    for key, value in (("TargetFramework", "net10.0"), ("OutputType", kind),
                       ("EnableDefaultCompileItems", "false")):
        ET.SubElement(group, key).text = value
    items = ET.SubElement(root, "ItemGroup")
    for path in files:
        ET.SubElement(items, "Compile", Include=str(path))
    if reference:
        item = ET.SubElement(items, "Reference", Include=reference.stem)
        ET.SubElement(item, "HintPath").text = str(reference)
    path = directory / (name + ".rvnproj")
    write_generated(path, ET.tostring(root, encoding="utf-8", xml_declaration=True))
    return path


def build(sdk, path, entry=None, library_dir=None):
    environment = dict(os.environ, NEO_BUILD_OUTPUT_LABEL="managed")
    if entry:
        environment["NeoSuiteEntryPoint"] = str(entry)
    command = ["dotnet", sdk / "sdk/tools/rvnc/rvnc.dll", "neoclr", "--project", path]
    if library_dir:
        command.extend(["--suite-library", library_dir])
    result = subprocess.run(command,
                            stdout=subprocess.PIPE, text=True, env=environment)
    prefix = "Build output: "
    legacy = "Native build output: "
    lines = result.stdout.splitlines(keepends=True)
    for line in lines:
        print(prefix + line[len(legacy):] if line.startswith(legacy) else line, end="")
    sys.stdout.flush()
    result.check_returncode()
    for line in reversed(result.stdout.splitlines()):
        if line.startswith((prefix, legacy)):
            output = Path(line.partition(": ")[2])
            if output.is_file():
                return output.resolve()
    raise ValueError(f"Compiler did not report an assembly for {path}")


def stage_binary(assembly, destination):
    """Export the assembly and the private files named by its compiler manifest."""
    if destination == assembly.parent:
        return assembly
    manifest = assembly.with_suffix(".deps.json")
    files = []
    if manifest.is_file():
        for dep in json.loads(manifest.read_text(encoding="utf-8"))["dependencies"]:
            name = dep["path"]
            if Path(name).name != name or name in (".", "..") or "\\" in name:
                raise ValueError(f"Invalid staged dependency in {manifest}: {name}")
            files.append(assembly.parent / name)
        files.append(manifest)
    files.append(assembly)
    destination.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".staging-", dir=destination) as temp:
        staging = Path(temp)
        for source in files:
            shutil.copy2(source, staging / source.name)
        for source in files:
            os.replace(staging / source.name, destination / source.name)
    return destination / assembly.name


def stable_suite_entry(work_root, content):
    directory = work_root / "suite-entries" / hashlib.sha256(content).hexdigest()
    entry = directory / "Main.rvn"
    write_generated(entry, content)
    return entry


def suite_worker(action, framework, sdk, work_root, work, suite_files, props, assembly, suite_project):
    suite = "Test" if action == "test" else "Benchmark"
    register = f"RegisterDiscovered{suite}s(suite)"
    execute = ("return await TestRunner.RunAsync(suite, arguments)" if action == "test"
               else "await suite.RunAsync(arguments)\n    return 0")
    content = f"""import Neo.{framework}.*
import System.Concurrency.Tasks.*
async func Main(arguments: string[]) -> Task<int> {{
    let suite = {suite}Suite()
    {register}
    {execute}
}}
""".encode("utf-8")
    if suite_project:
        return build(sdk, suite_project, stable_suite_entry(work_root, content))
    entry = work / "Main.rvn"
    write_generated(entry, content)
    return build(sdk, project(work, suite + "Worker", [*suite_files, entry], "Exe", props, assembly))


def main():
    action = sys.argv[1]
    parser = argparse.ArgumentParser(prog="neo " + action, allow_abbrev=False)
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--project", type=Path, default=Path.cwd(), help="project directory or Raven manifest")
    if action == "build":
        selection.add_argument("--solution", type=Path, help="build the Raven projects listed in a .slnx file")
    parser.add_argument("--source-dir", default="src")
    parser.add_argument("--artifacts-dir", type=Path,
                        help="shared output directory, relative to the selected solution or project")
    parser.add_argument("--interpreter", action="store_true")
    if action != "build":
        parser.add_argument("--instructions", type=int, help="host instruction budget per worker process")
    framework = {"test": "Testing", "benchmark": "Benchmarking"}.get(action)
    if action == "benchmark":
        parser.add_argument("--output", type=Path, help="write the benchmark JSON report here")
    if framework:
        selection.add_argument("--suite-project", type=Path, help="existing suite with its own entry point")
        parser.add_argument("--" + action + "-dir", default=action)
    opts, forwarded = parser.parse_known_args(sys.argv[2:])
    if action == "run" and forwarded and forwarded[0] != "--":
        parser.error("Pass application arguments after --")
    if forwarded[:1] == ["--"]:
        forwarded = forwarded[1:]
    # Match the repository suite workers, including calibrated interpreter batches.
    budget = ["--instructions", "2000000000"] if framework else []
    if getattr(opts, "instructions", None) is not None:
        if opts.instructions <= 0:
            parser.error("--instructions requires a positive count")
        budget = ["--instructions", str(opts.instructions)]
    if action == "build" and forwarded:
        parser.error("unexpected build arguments")
    interactive_tests = action == "test" and sys.stdout.isatty() and "--list" not in forwarded
    if action == "test":
        os.environ["NEO_TEST_BUILD"] = "1"
    if interactive_tests:
        print("Preparing tests…", flush=True)
    sdk = Path(os.environ["NeoClrBundleRoot"])
    host = sdk / "bin" / ("neoclr.exe" if os.name == "nt" else "neoclr")
    if action == "build" and opts.solution:
        solution = opts.solution.resolve(strict=True)
        document = ET.parse(solution).getroot()
        if solution.suffix.lower() != ".slnx" or document.tag != "Solution":
            raise ValueError(f"Expected a .slnx Solution: {solution}")
        members = []
        for element in document.iter("Project"):
            path = solution.parent / element.attrib["Path"].replace("\\", "/")
            if not path.is_file() or not (path.name == "raven.toml" or path.suffix == ".rvnproj"):
                raise ValueError(f"Expected a Raven project: {path}")
            members.append(path.resolve())
        if not members:
            raise ValueError(f"No Raven projects in {solution}")
        outputs = [build(sdk, path) for path in dict.fromkeys(members)]
        shared = (solution.parent / (opts.artifacts_dir or "artifacts") / "bin").resolve()
        project_names = [assembly.stem.casefold() for assembly in outputs]
        if len(set(project_names)) != len(project_names):
            raise ValueError("Shared solution output requires distinct assembly names")
        for assembly in outputs:
            output = stage_binary(assembly, shared / assembly.stem / "neoclr")
            print(f"Solution output: {output}", flush=True)
        return 0
    existing = getattr(opts, "suite_project", None)
    selected = (existing or opts.project).resolve(strict=True)
    root = selected if selected.is_dir() else selected.parent
    manifest = None if selected.is_dir() else selected
    if manifest is None:
        if (root / "raven.toml").is_file():
            manifest = root / "raven.toml"
        else:
            projects = sorted(root.glob("*.rvnproj"))
            if len(projects) > 1:
                parser.error("Multiple projects. Select a manifest with --project.")
            manifest = next(iter(projects), None)
    work_root = ((root / opts.artifacts_dir).resolve() if opts.artifacts_dir is not None
                 else root / "obj" / "neo")
    suite_project = None
    if framework and not existing:
        props = sdk / "sdk/frameworks" / ("Neo." + framework + ".props")
        if not props.is_file():
            raise ValueError(f"The selected SDK does not provide {props.name}. Select a framework-enabled SDK.")
        suite_dir = (root / getattr(opts, action + "_dir")).resolve()
        projects = sorted(suite_dir.glob("*.rvnproj"))
        if len(projects) > 1:
            parser.error("Multiple suite projects. Select one with --suite-project.")
        suite_project = next(iter(projects), None)
        suite_files = [] if suite_project else sources(suite_dir, work_root)
    if not framework and not manifest and not (root / opts.source_dir).is_dir():
        parser.error("No raven.toml or .rvnproj file or source directory. Use --project <path> or --source-dir.")
    work = None
    generates_project = not existing and (not suite_project if framework else not manifest)
    if generates_project and action == "test":
        # Separate selections can build concurrently. Keep paths stable for
        # subsequent invocations, including after a source file is added.
        inputs = [str(root), str(selected), str((root / opts.source_dir).resolve()), str(suite_dir), str(sdk)]
        key = hashlib.sha256(json.dumps(inputs).encode()).hexdigest()
        work = work_root / "test-projects" / key
    elif generates_project or action == "benchmark":
        work_root.mkdir(parents=True, exist_ok=True)
        work = Path(tempfile.mkdtemp(prefix=action + "-", dir=work_root))
    src = root / opts.source_dir
    mode = "interpreter" if opts.interpreter else "jit"
    if not framework:
        if not manifest:
            manifest = project(work / "app", "App", sources(src.resolve(), work_root), "Exe")
            assembly = build(sdk, manifest)
            if opts.artifacts_dir is None:
                assembly = stage_binary(assembly, root / "bin" / "neoclr")
                print(f"Application output: {assembly}", flush=True)
        else:
            assembly = build(sdk, manifest)
        if action == "build":
            return 0
        return subprocess.call([host, "run", assembly, "--execution", mode, *budget, "--", *forwarded])

    if existing:
        if not manifest:
            raise ValueError(f"No Raven suite project at {selected}")
        worker = build(sdk, manifest)
    else:
        library = None
        if (action == "test" and not suite_project and manifest and
                (sdk / "sdk/tools/rvnc/neoclr-test-project-v1").is_file() and opts.source_dir == "src"):
            library = build(sdk, manifest, library_dir=work / "app" / "bin" / "neoclr")
        elif not suite_project and selected.is_file():
            library = build(sdk, selected)
        elif not suite_project and src.is_dir():
            app = project(work / "app", "App", sources(src.resolve(), work_root), "Library")
            library = build(sdk, app)
        worker = suite_worker(action, framework, sdk, work_root, work, suite_files, props, library, suite_project)
    cmd = [str(host), "run", str(worker), "--execution", mode, *budget]
    if action == "test":
        if interactive_tests:
            print("Starting test worker…", flush=True)
        # The reporter owns the labels. Pass the terminal capability to the worker
        # without changing its arguments (older SDK workers accept the same command).
        color = (sys.stdout.isatty() and not os.getenv("NO_COLOR")
                 and os.getenv("TERM") != "dumb" and "--list" not in forwarded
                 and (os.name != "nt" or os.getenv("WT_SESSION") or os.getenv("TERM")))
        env = dict(os.environ, NEO_TEST_COLOR="1" if color else "0",
                   NEO_TEST_PROGRESS="1" if interactive_tests else "0")
        return subprocess.call([*cmd, "--", *forwarded], env=env)
    if "--list" in forwarded:
        return subprocess.call([*cmd, "--", *forwarded])
    runner = sdk / "sdk/frameworks/benchmark-runner/runner.py"
    if not runner.is_file():
        raise ValueError(f"Missing SDK benchmark runner: {runner}")
    inventory = subprocess.check_output([*cmd, "--", "--list"], text=True).splitlines()
    if inventory[:1] != ["NEOBENCH/1 CASES"] or inventory[-1:] != ["NEOBENCH/1 END"]:
        raise ValueError("Invalid benchmark inventory")
    path = work / "manifest.json"
    files = [*worker.parent.glob("*.dll"), *worker.parent.glob("*.deps.json")]
    path.write_text(json.dumps(dict(schemaVersion=1, commands={mode: cmd}, cases=inventory[1:-1],
        inputs={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in files},
        benchmarkConfig=dict(modes=[mode], measurement="steady-state"))))
    if opts.output:
        report = opts.output.resolve()
    elif opts.artifacts_dir is not None:
        report = work / "results.json"
    else:
        report = root / "bin" / "benchmarks" / work.name / "results.json"
    print(f"Benchmark report: {report}", flush=True)
    return subprocess.call([sys.executable, runner, "--manifest", path, "--output", report, *forwarded])


if __name__ == "__main__":
    try:
        sys.exit(main())
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
    except (OSError, ValueError, KeyError, ET.ParseError) as error:
        sys.exit(str(error))
