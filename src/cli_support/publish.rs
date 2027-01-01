//! Hand an existing managed executable to the platform's installed Native AOT kit.
use std::{env, path::PathBuf, process::Command};

const OPTIONS: &str = "-r <osx-arm64|linux-x64|win-x64> <executable-path> [-o <directory>] [--module <dependency>]... [--profile console|http] [--reflection-roots <file>]";

pub fn publish(program: &str, args: &[String]) -> Result<(), String> {
    let usage = format!("Usage: {program} publish {OPTIONS}");
    if matches!(args, [arg] if arg == "--help" || arg == "-h") {
        println!("{usage}");
        return Ok(());
    }
    let mut rid = None;
    let mut assembly = None;
    let mut options = Vec::new();
    let mut private = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-r" if rid.is_none() => rid = Some(iter.next().ok_or(usage.as_str())?.as_str()),
            "--module" => {
                let value = iter
                    .next()
                    .filter(|v| !v.starts_with('-'))
                    .ok_or(usage.as_str())?;
                private.push(PathBuf::from(value));
            }
            "-o" | "--profile" | "--reflection-roots" => {
                let value = iter
                    .next()
                    .filter(|v| !v.starts_with('-'))
                    .ok_or(usage.as_str())?;
                options.extend([arg, value]);
            }
            path if !path.starts_with('-') && assembly.is_none() => assembly = Some(path),
            _ => return Err(usage),
        }
    }
    let assembly = assembly.ok_or(usage.as_str())?;
    let rid = rid.ok_or(usage.as_str())?;
    let host_matches = match rid {
        "osx-arm64" => cfg!(all(target_os = "macos", target_arch = "aarch64")),
        "linux-x64" => cfg!(all(
            target_os = "linux",
            target_arch = "x86_64",
            target_env = "gnu"
        )),
        "win-x64" => cfg!(all(target_os = "windows", target_arch = "x86_64")),
        _ => return Err(format!("Unsupported publish RID {rid}. {usage}")),
    };
    if !host_matches {
        return Err(format!(
            "Publishing for {rid} requires the matching build host and native toolchain"
        ));
    }
    let executable = env::current_exe().map_err(|e| e.to_string())?;
    let bin = executable
        .parent()
        .ok_or("Cannot locate runtime installation")?;
    let sdk = bin.parent().ok_or("Cannot locate installed SDK")?;
    let kit = env::var_os("NEOCLR_NATIVE_BUILD_KIT")
        .map(PathBuf::from)
        .or_else(|| {
            [Some(sdk), sdk.parent()]
                .into_iter()
                .flatten()
                .find(|root| root.join("native-build-kit.json").is_file())
                .map(PathBuf::from)
        })
        .ok_or(
            "Install a matching native build kit and set NEOCLR_NATIVE_BUILD_KIT to its directory",
        )?;
    let libraries = if kit.join("bundle/lib/bundle.json").is_file() {
        kit.join("bundle/lib")
    } else {
        sdk.join("lib")
    };
    // Use the same framework load set when discovering private dependencies.
    // The publish driver supplies framework modules to the native linker itself.
    if libraries.join("bundle.json").is_file() {
        let framework = super::load_set(&libraries, &[], None, None)?;
        let mut modules = framework.modules;
        let shared_count = modules.len();
        modules.extend(private);
        super::extend_private_modules(assembly.as_ref(), &mut modules, &libraries)?;
        private = modules.split_off(shared_count);
    } else {
        super::extend_private_modules(assembly.as_ref(), &mut private, &libraries)?;
    }
    let driver = kit.join("scripts/build-native-project.py");
    if !driver.is_file() {
        return Err(format!(
            "Missing native publish driver: {}",
            driver.display()
        ));
    }
    let mut command = Command::new(if cfg!(windows) { "python" } else { "python3" });
    command
        .arg(driver)
        .args(["publish", "-r", rid, assembly])
        .args(options);
    for path in private {
        command.arg("--module").arg(path);
    }
    if !kit.join("native-build-kit.json").is_file() {
        // A development checkout provides the same driver and native host sources.
        command
            .arg("--bundle")
            .arg(sdk)
            .arg("--aot")
            .arg(bin.join(format!("neoclr-codegen{}", env::consts::EXE_SUFFIX)));
    }
    let status = command
        .status()
        .map_err(|e| format!("Cannot start native publisher: {e}"))?;
    if !status.success() {
        return Err(format!("Native publish failed ({status})"));
    }
    Ok(())
}
