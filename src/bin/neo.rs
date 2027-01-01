//! SDK entry point. Raven owns project evaluation; neoclr owns assembly execution.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

const USAGE: &str = "Usage:
  neo build [--project <path>]
  neo run [--project <path>] [--interpreter] [-- <app-argument>...]
  neo publish -r <RID> <compiled-assembly> [options]
  neo <assembly.dll|assembly.exe|assembly.neox> [-- <app-argument>...]

Build and run select raven.toml in the current directory, then a single .rvnproj.
Use --project <path> to select a project explicitly.";

fn current_project() -> Result<PathBuf, String> {
    let manifest = Path::new("raven.toml");
    if manifest.is_file() {
        return Ok(manifest.to_path_buf());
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
        1 => Ok(projects.pop().unwrap()),
        0 => Err("No raven.toml or .rvnproj file in this directory. Use --project <path>.".into()),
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

fn run() -> Result<i32, String> {
    let mut args = env::args_os().skip(1);
    let first = args.next().ok_or(USAGE)?;
    if first == "--help" || first == "-h" {
        println!("{USAGE}");
        return Ok(0);
    }
    if first == "publish" {
        let options: Result<Vec<_>, _> = args.map(|arg| arg.into_string()).collect();
        let options = options.map_err(|_| "Publish requires UTF-8 arguments")?;
        neoclr::cli_support::publish("neo", &options)?;
        return Ok(0);
    }
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let bin = exe.parent().ok_or("Cannot locate SDK bin directory")?;
    let host = bin.join(format!("neoclr{}", env::consts::EXE_SUFFIX));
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
        command.arg(first).args(args);
        return invoke(command).map_err(|e| format!("Cannot start {}: {e}", host.display()));
    }

    let mut project = None;
    let mut interpreter = false;
    let mut guest = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--project") if project.is_none() => {
                let path = args.next().ok_or("--project requires a project file")?;
                project = Some(PathBuf::from(path));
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
    let project = match project {
        Some(path) => path,
        None => current_project()?,
    };
    let sdk = bin.parent().ok_or("Cannot locate SDK root")?;
    let compiler = sdk.join("sdk/tools/rvnc/rvnc.dll");
    let mut command = Command::new("dotnet");
    command
        .env("NeoClrBundleRoot", sdk)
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

fn main() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
