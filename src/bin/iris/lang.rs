use crate::cli::{LangAction, LangCmd};
use std::path::{Path, PathBuf};

pub(crate) fn langs_config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("iris").join("langs.conf")
}

pub(crate) fn load_custom_langs() -> Vec<(String, String)> {
    let path = langs_config_path();
    let Ok(content) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (ext, cmd) = line.split_once('=')?;
            Some((ext.trim().trim_start_matches('.').to_string(), cmd.trim().to_string()))
        })
        .collect()
}

pub(crate) fn save_custom_langs(langs: &[(String, String)]) -> Result<(), Box<dyn std::error::Error>> {
    let path = langs_config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out = String::new();
    for (ext, cmd) in langs {
        out.push_str(&format!("{ext}={cmd}\n"));
    }
    std::fs::write(path, out)?;
    Ok(())
}

pub(crate) fn find_custom_lang(input: &Path) -> Option<String> {
    let ext = input.extension()?.to_str()?;
    if ext == "paper" || ext == "ic" {
        return None;
    }
    load_custom_langs()
        .into_iter()
        .find(|(e, _)| e == ext)
        .map(|(_, cmd)| cmd)
}

pub(crate) fn execute_lang(cmd: LangCmd) -> Result<(), Box<dyn std::error::Error>> {
    match cmd.action {
        LangAction::Add(add) => {
            let ext = add.ext.trim_start_matches('.').to_string();
            let mut langs = load_custom_langs();
            if let Some(entry) = langs.iter_mut().find(|(e, _)| e == &ext) {
                entry.1 = add.compiler.clone();
            } else {
                langs.push((ext.clone(), add.compiler.clone()));
            }
            save_custom_langs(&langs)?;
            println!("Registered '.{}' -> {}", ext, add.compiler);
        }
        LangAction::List(_) => {
            let langs = load_custom_langs();
            if langs.is_empty() {
                println!("No custom languages registered.");
            } else {
                for (ext, compiler) in langs {
                    println!(".{ext} -> {compiler}");
                }
            }
        }
        LangAction::Remove(rem) => {
            let ext = rem.ext.trim_start_matches('.').to_string();
            let mut langs = load_custom_langs();
            let before = langs.len();
            langs.retain(|(e, _)| e != &ext);
            if langs.len() == before {
                println!("No custom language registered for '.{ext}'.");
            } else {
                save_custom_langs(&langs)?;
                println!("Removed '.{ext}'.");
            }
        }
    }
    Ok(())
}
