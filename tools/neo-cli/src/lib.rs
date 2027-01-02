//! SDK entry point. Raven owns project evaluation; neoclr owns assembly execution.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const USAGE: &str = "Usage:
  neo [--sdk <directory>] <command>
  neo --version
  neo init [--name <project-name>] [--version <project-version>] [--tests] [--interactive]
  neo sdk info
  neo sdk doctor
  neo sdk use <directory>
  neo self update [--version X.Y.Z]
  neo test | benchmark [--project <directory>] [--help]
  neo build [--project <path> | --solution <file.slnx>]
  neo run [--project <path>] [--interpreter] [-- <app-argument>...]
  neo publish -r <RID> <compiled-assembly> [options]
  neo <assembly.dll|assembly.exe|assembly.neox> [-- <app-argument>...]

Build and run select raven.toml in the current directory, then a single .rvnproj.
Use --project <path> to select a project explicitly.";

fn current_project() -> Result<Option<PathBuf>, String> {
    let manifest = Path::new("raven.toml");
    if manifest.is_file() {
        return Ok(Some(manifest.to_path_buf()));
    }
    let mut projects = Vec::new();
    for entry in fs::read_dir(".").map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rvnproj"))
            && path.is_file()
        {
            projects.push(path);
        }
    }
    match projects.len() {
        1 => Ok(projects.pop()),
        0 => Ok(None),
        _ => Err("Multiple .rvnproj files in this directory. Use --project <path>.".into()),
    }
}

fn invoke(mut command: Command) -> io::Result<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(command.exec())
    }
    #[cfg(not(unix))]
    {
        Ok(command.status()?.code().unwrap_or(1))
    }
}

fn python() -> Command {
    Command::new(if cfg!(windows) { "python" } else { "python3" })
}

fn project_command(
    sdk: &Path,
    action: &std::ffi::OsStr,
    args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<i32, String> {
    let mut cmd = python();
    cmd.env("NeoClrBundleRoot", sdk)
        .arg("-c")
        .arg(include_str!("project.py"))
        .arg(action)
        .args(args);
    invoke(cmd).map_err(|e| format!("Cannot start Python 3 for project tooling: {e}"))
}

fn config_path() -> Result<PathBuf, String> {
    let home = env::var_os("NEO_CLI_HOME").map(PathBuf::from).or_else(|| {
        env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(|p| PathBuf::from(p).join(".neo"))
    });
    Ok(home
        .ok_or("Set NEO_CLI_HOME to a writable configuration directory")?
        .join("sdk-root"))
}

fn checked_sdk(root: PathBuf) -> Result<PathBuf, String> {
    if !root
        .join("bin")
        .join(format!("neoclr{}", env::consts::EXE_SUFFIX))
        .is_file()
    {
        return Err(format!("Missing neoCLR host in {}/bin", root.display()));
    }
    let canonical = root.canonicalize().map_err(|e| e.to_string())?;
    // MSBuild imports join SDK paths with forward slashes. Windows verbatim
    // paths disable slash normalization, so use the ordinary spelling when
    // Windows resolves it to exactly the same directory.
    #[cfg(windows)]
    if let Some(path) = canonical.to_str() {
        let ordinary = if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
            Some(PathBuf::from(format!(r"\\{unc}")))
        } else {
            path.strip_prefix(r"\\?\").map(PathBuf::from)
        };
        if let Some(path) = ordinary {
            if path.is_absolute() && path.canonicalize().is_ok_and(|p| p == canonical) {
                return Ok(path);
            }
        }
    }
    Ok(canonical)
}

fn installed_executable() -> Result<PathBuf, String> {
    env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|e| format!("Cannot resolve neo executable: {e}"))
}

fn resolve_sdk(explicit: Option<PathBuf>) -> Result<(PathBuf, &'static str), String> {
    if let Some(root) = explicit {
        return Ok((checked_sdk(root)?, "--sdk"));
    }
    if let Some(root) = env::var_os("NeoClrBundleRoot") {
        return Ok((checked_sdk(root.into())?, "NeoClrBundleRoot"));
    }
    if let Ok(path) = config_path() {
        match fs::read_to_string(path) {
            Ok(raw) => return Ok((checked_sdk(PathBuf::from(raw))?, "neo sdk use")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
    }
    let exe = installed_executable()?;
    if let Some(root) = exe.parent().and_then(Path::parent) {
        if let Ok(root) = checked_sdk(root.to_owned()) {
            return Ok((root, "next to the neo executable"));
        }
    }
    Err("Select an installed SDK with neo sdk use <directory> or --sdk <directory>".into())
}

fn run(version: &str) -> Result<i32, String> {
    let mut args = env::args_os().skip(1).collect::<Vec<_>>().into_iter();
    let mut first = args.next().ok_or(USAGE)?;
    let mut explicit_sdk = None;
    if first == "--sdk" {
        explicit_sdk = Some(PathBuf::from(
            args.next().ok_or("--sdk requires a directory")?,
        ));
        first = args.next().ok_or(USAGE)?;
    }
    if first == "--help" || first == "-h" {
        println!("{USAGE}");
        return Ok(0);
    }
    if first == "--version" || first == "-V" {
        println!("neo {}", version);
        return Ok(0);
    }
    if first == "init" {
        let mut command = python();
        command.arg("-c").arg(include_str!("init.py")).args(args);
        return invoke(command)
            .map_err(|e| format!("Cannot start Python 3 for project setup: {e}"));
    }
    if first == "self" {
        let mut command = python();
        command
            .arg("-c")
            .arg(include_str!("update.py"))
            .arg(version)
            .args(args);
        return invoke(command).map_err(|e| format!("Cannot start Python 3 for CLI updates: {e}"));
    }
    if first == "sdk" {
        let action = args.next();
        if action.as_deref() == Some(std::ffi::OsStr::new("doctor")) {
            if args.next().is_some() {
                return Err("Usage: neo sdk doctor".into());
            }
            println!("neo {version}");
            let (root, reason) = resolve_sdk(explicit_sdk).map_err(|error| {
                format!("{error}\nCheck NeoClrBundleRoot or run neo --sdk <directory> sdk doctor.")
            })?;
            println!("SDK root: {}", root.display());
            println!("Selected by: {reason}");
            let mut command = python();
            command.arg("-c").arg(include_str!("doctor.py")).arg(root);
            return invoke(command).map_err(|e| {
                format!("Cannot start Python for SDK checks. Install Python 3.9 or later: {e}")
            });
        }
        if action.as_deref() == Some(std::ffi::OsStr::new("info")) {
            if args.next().is_some() {
                return Err("Usage: neo sdk info".into());
            }
            let (root, reason) = resolve_sdk(explicit_sdk)?;
            println!("SDK root: {}", root.display());
            println!("Selected by: {reason}");
            if let Ok(version) = fs::read_to_string(root.join("sdk/VERSION")) {
                println!("Raven SDK version: {}", version.trim());
            }
            return Ok(0);
        }
        if action.as_deref() != Some(std::ffi::OsStr::new("use")) {
            return Err(
                "Usage: neo sdk info | neo sdk doctor | neo sdk use <sdk-directory>".into(),
            );
        }
        let path = config_path()?;
        let root = checked_sdk(PathBuf::from(args.next().ok_or("Expected SDK directory")?))?;
        if args.next().is_some() {
            return Err("Expected one SDK directory".into());
        }
        fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        let pending = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&pending, root.to_str().ok_or("SDK path must be UTF-8")?)
            .and_then(|_| fs::rename(&pending, &path))
            .map_err(|e| format!("Cannot save selected SDK: {e}"))?;
        println!("Selected SDK {}", root.display());
        return Ok(0);
    }
    if first == "publish"
        && args.len() == 1
        && args
            .clone()
            .next()
            .is_some_and(|x| x == "--help" || x == "-h")
    {
        println!(
            "Usage: neo publish -r <osx-arm64|linux-x64|win-x64> <executable-path> [-o <directory>] [--module <dependency>]... [--profile console|http] [--reflection-roots <file>]"
        );
        return Ok(0);
    }
    if args.len() == 1
        && args
            .clone()
            .next()
            .is_some_and(|x| x == "--help" || x == "-h")
        && ["test", "benchmark", "run", "build"]
            .iter()
            .any(|name| first == *name)
    {
        return project_command(Path::new(""), &first, args);
    }
    // A runtime-only install and a Cargo build both support sibling host commands.
    if explicit_sdk.is_none()
        && env::var_os("NeoClrBundleRoot").is_none()
        && !config_path().is_ok_and(|p| p.exists())
        && (first == "publish"
            || Path::new(&first).extension().is_some_and(|ext| {
                ["dll", "exe", "neox"]
                    .iter()
                    .any(|e| ext.eq_ignore_ascii_case(e))
            }))
    {
        let sibling =
            installed_executable()?.with_file_name(format!("neoclr{}", env::consts::EXE_SUFFIX));
        if sibling.is_file() {
            let mut command = Command::new(sibling);
            command.arg(first).args(args);
            return invoke(command).map_err(|e| e.to_string());
        }
    }
    let (sdk, _) = resolve_sdk(explicit_sdk)?;
    let host = sdk
        .join("bin")
        .join(format!("neoclr{}", env::consts::EXE_SUFFIX));
    if first == "publish" {
        let mut command = Command::new(&host);
        command
            .env("NeoClrBundleRoot", &sdk)
            .arg("publish")
            .args(args);
        return invoke(command).map_err(|e| format!("Cannot start native publisher: {e}"));
    }
    if first == "test" || first == "benchmark" {
        return project_command(&sdk, &first, args);
    }
    let project_run = first == "run";
    if !project_run && first != "build" {
        let extension = Path::new(&first).extension();
        if !extension.is_some_and(|ext| {
            ["dll", "exe", "neox"]
                .iter()
                .any(|kind| ext.eq_ignore_ascii_case(kind))
        }) {
            return Err(USAGE.into());
        }
        let mut command = Command::new(&host);
        command.env("NeoClrBundleRoot", &sdk).arg(first).args(args);
        return invoke(command).map_err(|e| format!("Cannot start {}: {e}", host.display()));
    }

    let rest: Vec<_> = args.collect();
    let options = rest.iter().take_while(|a| *a != "--").collect::<Vec<_>>();
    if (first == "build" && options.iter().any(|a| **a == "--solution"))
        || (project_run && options.iter().any(|a| **a == "--instructions"))
    {
        return project_command(&sdk, &first, rest.into_iter());
    }
    let explicit = options
        .windows(2)
        .find(|p| p[0] == "--project")
        .map(|p| PathBuf::from(p[1]));
    let selected = match explicit {
        Some(path) => Some(path),
        None => current_project()?,
    };
    if selected.as_ref().is_some_and(|p| p.is_dir()) || selected.is_none() {
        return project_command(&sdk, &first, rest.into_iter());
    }
    let project = selected.unwrap();
    let mut args = rest.into_iter();
    let mut saw_project = false;
    let mut interpreter = false;
    let mut guest = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--project") if !saw_project => {
                args.next().ok_or("--project requires a project file")?;
                saw_project = true;
            }
            Some("--interpreter") if project_run && !interpreter => interpreter = true,
            Some("--") if project_run => {
                guest.extend(args);
                break;
            }
            Some("--help" | "-h") => {
                println!("{USAGE}");
                return Ok(0);
            }
            _ => return Err(USAGE.into()),
        }
    }
    let compiler = sdk.join("sdk/tools/rvnc/rvnc.dll");
    let mut command = Command::new("dotnet");
    command
        .env("NeoClrBundleRoot", &sdk)
        .env("NEO_BUILD_OUTPUT_LABEL", "managed")
        .arg(&compiler)
        .args(["neoclr", "--project"])
        .arg(project);
    if project_run {
        command
            .arg("--run")
            .arg(host)
            .arg("--execution")
            .arg(if interpreter { "interpreter" } else { "jit" });
        if !guest.is_empty() {
            command.arg("--").args(guest);
        }
    }
    invoke(command).map_err(|e| {
        format!(
            "Cannot run Raven compiler {} with dotnet: {e}",
            compiler.display()
        )
    })
}

pub fn main(version: &str) {
    match run(version) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
