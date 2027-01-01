use std::path::{Path, PathBuf};

fn same_path(left: &Path, right: &Path) -> bool {
    left == right || matches!((left.canonicalize(), right.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

pub struct LoadSet {
    pub modules: Vec<PathBuf>,
    pub system: PathBuf,
    pub object_root: PathBuf,
}

pub fn load_set(
    libraries: &Path,
    modules: &[&str],
    system: Option<&str>,
    object_root: Option<&str>,
) -> Result<LoadSet, String> {
    let catalog_path = libraries.join("bundle.json");
    let catalog = if (system.is_none() || object_root.is_none() || modules.is_empty())
        && catalog_path.is_file()
    {
        Some(
            serde_json::from_slice::<serde_json::Value>(
                &std::fs::read(&catalog_path)
                    .map_err(|e| format!("Cannot read installed class-library catalog: {e}"))?,
            )
            .map_err(|e| format!("Invalid installed class-library catalog: {e}"))?,
        )
    } else {
        None
    };
    let mut modules: Vec<PathBuf> = modules.iter().map(PathBuf::from).collect();
    if let Some(catalog) = &catalog {
        for name in catalog["assemblyNames"]
            .as_array()
            .ok_or("Missing installed assemblyNames")?
        {
            let path = libraries.join(format!(
                "{}.dll",
                name.as_str().ok_or("Invalid installed assembly name")?
            ));
            if !modules.iter().any(|module| same_path(module, &path)) {
                modules.push(path);
            }
        }
    }
    let system = system
        .map(PathBuf::from)
        .or_else(|| {
            catalog
                .as_ref()
                .and_then(|c| c["runtimeSeed"].as_str())
                .map(|name| libraries.join(name))
        })
        .ok_or(
            "Execution requires installed class libraries or an explicit --system runtime seed",
        )?;
    let object_root = object_root
        .map(PathBuf::from)
        .or_else(|| {
            catalog
                .as_ref()
                .map(|_| libraries.join("System.Runtime.dll"))
        })
        .ok_or(
            "Execution requires installed class libraries or an explicit --object-root dependency",
        )?;
    if !modules.iter().any(|module| same_path(module, &object_root)) {
        return Err("--object-root must also be supplied as --module".into());
    }
    Ok(LoadSet {
        modules,
        system,
        object_root,
    })
}
