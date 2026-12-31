//! Private assembly resolution for Raven's native app outputs.
use neoclr::metadata_container::{AssemblyImports, envelope_imports};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    io::{ErrorKind, Read},
    path::{Component, Path, PathBuf},
};

type Identity = [String; 5];

#[derive(Deserialize)]
struct Manifest {
    version: u32,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    identity: Identity,
    path: PathBuf,
}

fn imports(path: &Path) -> Result<Option<AssemblyImports>, String> {
    let mut file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut prefix = [0; 4];
    if file.read(&mut prefix).map_err(|e| e.to_string())? != 4 || &prefix != b"NEOX" {
        return Ok(None);
    }
    let mut bytes = prefix.to_vec();
    file.take(16 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let mut rows = envelope_imports(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(if rows.len() == 1 { rows.pop() } else { None })
}

fn identity(raw: &str) -> Result<Identity, String> {
    serde_json::from_str(raw).map_err(|_| format!("Invalid native assembly identity: {raw}"))
}

fn read_manifest(path: &Path) -> Result<Option<Manifest>, String> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut bytes = Vec::new();
    const MAX_BYTES: usize = 1024 * 1024;
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BYTES {
        return Err(format!(
            "Dependency manifest exceeds 1 MiB: {}",
            path.display()
        ));
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn safe_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !name.chars().any(char::is_control)
}

pub(crate) fn extend(
    input: &Path,
    modules: &mut Vec<PathBuf>,
    framework: &Path,
) -> Result<(), String> {
    // Preserve the loader/diagnostics for non-native input formats.
    if !input.is_file()
        || !matches!(
            input.extension().and_then(|s| s.to_str()),
            Some("dll" | "exe" | "neox")
        )
    {
        return Ok(());
    }
    let Some(app) = imports(input)? else {
        return Ok(());
    };
    // Legacy envelopes can describe an ordinary CLI assembly without Raven's
    // five-part native identity. Keep their existing explicit load-set contract.
    if !app.full_name.starts_with('[') {
        return Ok(());
    }
    let root = input.canonicalize().map_err(|e| e.to_string())?;
    let directory = root.parent().ok_or("Missing application directory")?;
    let sidecar = root.with_extension("deps.json");
    let mut pending = VecDeque::new();
    let mut listed = HashMap::new();
    if let Some(manifest) = read_manifest(&sidecar)? {
        if manifest.version != 1 {
            return Err(format!(
                "Unsupported dependency manifest version {}",
                manifest.version
            ));
        }
        for d in manifest.dependencies {
            let name = &d.identity[0];
            if !safe_name(name)
                || d.path.components().count() == 0
                || !d
                    .path
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
                || d.path.to_string_lossy().contains(['\\', ':'])
            {
                return Err(format!(
                    "Invalid private dependency path: {}",
                    d.path.display()
                ));
            }
            let path = directory.join(d.path);
            if listed.insert(name.clone(), path).is_some() {
                return Err(format!("Duplicate private dependency: {name}"));
            }
            pending.push_back(d.identity);
        }
    }
    let mut supplied = HashMap::new();
    let framework = framework.canonicalize().ok();
    for path in modules.iter() {
        if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
            supplied.insert(name.to_owned(), path.clone());
        }
    }
    let app_identity = identity(&app.full_name)?;
    if listed.contains_key(&app_identity[0]) {
        return Err("Application cannot be its own private manifest dependency".into());
    }
    let mut seen = HashSet::from([app_identity]);
    for r in app.references {
        pending.push_back(identity(&r)?);
    }
    while let Some(wanted) = pending.pop_front() {
        if !seen.insert(wanted.clone()) {
            continue;
        }
        let name = &wanted[0];
        if !safe_name(name) {
            return Err(format!("Invalid assembly name: {name}"));
        }
        let explicit = supplied.get(name);
        let path = if let Some(path) = listed.get(name) {
            let actual = path
                .canonicalize()
                .map_err(|e| format!("Manifest dependency {name} at {}: {e}", path.display()))?;
            if !actual.starts_with(directory) {
                return Err(format!("Dependency {name} escapes application directory"));
            }
            if explicit.is_some_and(|p| p.canonicalize().ok().as_ref() != Some(&actual)) {
                return Err(format!(
                    "Conflicting module supplied for manifest dependency {name}"
                ));
            }
            actual
        } else if let Some(path) = explicit {
            if framework.as_ref().is_some_and(|f| {
                path.canonicalize().ok().as_deref().and_then(Path::parent) == Some(f)
            }) {
                continue;
            }
            path.clone()
        } else {
            let path = directory.join(format!("{name}.dll"));
            if !path.try_exists().map_err(|e| e.to_string())? {
                // Explicit load sets may use renamed files or legacy bindings.
                // The authoritative loader will validate remaining imports.
                continue;
            }
            path
        };
        let Some(row) = imports(&path)? else {
            // Legacy explicit inputs are still bound and verified by the engine.
            if explicit.is_some() && !listed.contains_key(name) {
                continue;
            }
            return Err(format!(
                "Missing native assembly identity for {name} at {}",
                path.display()
            ));
        };
        if identity(&row.full_name)? != wanted {
            return Err(format!(
                "Assembly identity mismatch for {name} at {}",
                path.display()
            ));
        }
        if explicit.is_none() {
            modules.push(path.clone());
            supplied.insert(name.clone(), path);
        }
        for r in row.references {
            pending.push_back(identity(&r)?);
        }
    }
    Ok(())
}
