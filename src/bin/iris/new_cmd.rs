use crate::cli::NewCmd;
use crate::style;
use std::path::{Path, PathBuf};

fn templates_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("iris").join("templates")
}

fn list_templates() -> Vec<String> {
    let dir = templates_dir();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn copy_template_dir(src: &Path, dst: &Path, pkg_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_template_dir(&src_path, &dst_path, pkg_name)?;
        } else {
            let bytes = std::fs::read(&src_path)?;
            if let Ok(text) = String::from_utf8(bytes.clone()) {
                let rendered = text.replace("{{name}}", pkg_name);
                std::fs::write(&dst_path, rendered)?;
            } else {
                std::fs::write(&dst_path, bytes)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn execute_new(cmd: NewCmd) -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(&cmd.name);
    if dir.exists() {
        return Err(format!("directory '{}' already exists", dir.display()).into());
    }

    let pkg_name = dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&cmd.name)
        .to_string();

    if let Some(template_name) = cmd.template {
        let template_path = templates_dir().join(&template_name);
        if !template_path.is_dir() {
            let available = list_templates();
            if available.is_empty() {
                return Err(format!(
                    "template '{template_name}' not found in {} (no templates installed)",
                    templates_dir().display()
                )
                .into());
            }
            return Err(format!(
                "template '{template_name}' not found. Available templates: {}",
                available.join(", ")
            )
            .into());
        }
        copy_template_dir(&template_path, &dir, &pkg_name)?;
        if !dir.join("iris.toml").exists() {
            let manifest = default_manifest(&pkg_name);
            std::fs::write(dir.join("iris.toml"), manifest)?;
        }
    } else {
        std::fs::create_dir_all(&dir)?;
        let manifest = default_manifest(&pkg_name);
        std::fs::write(dir.join("iris.toml"), manifest)?;
    }

    println!("{} {}", style::bold_green("created"), dir.display());
    Ok(())
}

fn default_manifest(pkg_name: &str) -> String {
    format!(
        "[package]\n\
name = \"{pkg_name}\"\n\
version = \"0.1.0\"\n\
\n\
[build]\n\
target = \"native\"\n\
opt_level = 2\n\
output = \"bin/{pkg_name}\"\n\
linker_args = []\n\
lto = false\n\
\n\
[debug]\n\
debug_info = true\n\
warn_perf = false\n\
verbose = false\n\
checks = true\n"
    )
}
