"""Create a runnable Raven application in the current directory."""
import argparse
import json
import ntpath
from pathlib import Path, PureWindowsPath
import sys


def ask_for_tests():
    while True:
        answer = input("Include tests? [y/N] ").strip().lower()
        if answer in ("", "n", "no"):
            return False
        if answer in ("y", "yes"):
            return True
        print("Enter y or n.")


def project_field(value, prompt, default, interactive):
    if value is not None:
        return value
    if interactive:
        return input(f"{prompt} [{default}]: ").strip() or default
    return default


def reserved_project_name(name):
    if hasattr(ntpath, "isreserved"):
        return ntpath.isreserved(name)
    return PureWindowsPath(name).is_reserved()


def create_project():
    parser = argparse.ArgumentParser(prog="neo init", description=__doc__, allow_abbrev=False)
    parser.add_argument("--name", help="project name (defaults to the directory name)")
    parser.add_argument("--version", help="initial project version (defaults to 0.1.0)")
    parser.add_argument("--tests", action="store_true", help="include a Neo.Testing suite")
    parser.add_argument("--interactive", action="store_true", help="prompt for the name, version and test suite")
    opts = parser.parse_args()
    name = project_field(opts.name, "Project name", Path.cwd().name or "App", opts.interactive)
    if (not name.strip() or name.endswith((".", " ")) or reserved_project_name(name)
            or any(ord(c) < 32 or c in '<>:"/\\|?*' for c in name)):
        parser.error("Choose a project name that can be used as an assembly filename.")
    version = project_field(opts.version, "Initial version", "0.1.0", opts.interactive)
    if not version.strip() or not version.isprintable():
        parser.error("Choose a nonempty, single-line project version.")
    tests = opts.tests or (opts.interactive and ask_for_tests())
    existing = next(Path.cwd().glob("*.rvnproj"), None)
    if existing:
        raise ValueError(f"Directory already contains a Raven project: {existing.name}")

    greeting = '"Hello, Neo!"'
    manifest = f"""[project]
name = {json.dumps(name, ensure_ascii=False)}
version = {json.dumps(version, ensure_ascii=False)}
type = "executable"
target = "neoclr"

[build]
sources = ["src/*.rvn"]
"""
    message = "Greeting.Message()" if tests else greeting
    files = {
        Path("raven.toml"): manifest,
        Path("src/Main.rvn"): f"""import System.*

func Main() -> int {{
    Console.WriteLine({message})
    return 0
}}
""",
    }
    if tests:
        files[Path("src/Greeting.rvn")] = f"""public class Greeting {{
    static func Message() -> string => {greeting}
}}
"""
        files[Path("test/GreetingTests.rvn")] = f"""import System.*
import Neo.Testing.*

[Test]
func `the application greets the reader`() -> Result<unit, TestFailure> =>
    Assert.Equal({greeting}, Greeting.Message())
"""

    created_files = []
    created_dirs = []
    try:
        for path, content in files.items():
            parent = path.parent
            if parent.is_symlink():
                raise ValueError(f"Refusing to write through directory symlink: {parent}")
            if not parent.exists():
                parent.mkdir()
                created_dirs.append(parent)
            with path.open("x", encoding="utf-8", newline="\n") as output:
                created_files.append(path)
                output.write(content)
    except BaseException:
        for path in reversed(created_files):
            path.unlink()
        for directory in reversed(created_dirs):
            directory.rmdir()
        raise
    print(f"Created {name}. Run it with neo run.")
    if tests:
        print("Run the tests with neo test.")


if __name__ == "__main__":
    try:
        create_project()
    except EOFError:
        sys.exit("Project setup cancelled before all questions were answered.")
    except (ValueError, OSError) as error:
        sys.exit(str(error))
