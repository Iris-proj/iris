use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct IrisManifest {
    #[serde(default)]
    pub(crate) package: PackageSection,
    #[serde(default)]
    pub(crate) build: BuildSection,
    #[serde(default)]
    pub(crate) debug: DebugSection,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct PackageSection {
    pub(crate) name: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) entry: Option<String>,
    #[serde(default)]
    pub(crate) authors: Vec<String>,
    pub(crate) license: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct BuildSection {
    pub(crate) target: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_level")]
    pub(crate) opt_level: Option<String>,
    pub(crate) output: Option<String>,
    pub(crate) linker: Option<String>,
    #[serde(default)]
    pub(crate) linker_args: Vec<String>,
    pub(crate) lto: Option<bool>,
    pub(crate) pure: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct DebugSection {
    pub(crate) debug_info: Option<bool>,
    pub(crate) warn_perf: Option<bool>,
    pub(crate) verbose: Option<bool>,
    pub(crate) checks: Option<bool>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StringOrInt {
    String(String),
    Int(i64),
}

fn deserialize_opt_level<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<StringOrInt>::deserialize(deserializer)?;
    Ok(value.map(|v| match v {
        StringOrInt::String(s) => s,
        StringOrInt::Int(n) => n.to_string(),
    }))
}

impl IrisManifest {
    pub(crate) fn discover(start: &Path) -> Result<Option<(PathBuf, Self)>, String> {
        let mut dir = if start.is_file() {
            start.parent().map(Path::to_path_buf)
        } else {
            Some(start.to_path_buf())
        };
        while let Some(current) = dir {
            let candidate = current.join("iris.toml");
            if candidate.is_file() {
                let manifest = Self::load(&candidate)?;
                return Ok(Some((candidate, manifest)));
            }
            dir = current.parent().map(Path::to_path_buf);
        }
        Ok(None)
    }

    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        let src = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::parse(&src).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub(crate) fn parse(src: &str) -> Result<Self, String> {
        toml::from_str(src).map_err(|e| e.to_string())
    }

    pub(crate) fn resolve_entry(&self, manifest_path: &Path) -> Option<PathBuf> {
        let entry = self.package.entry.as_deref()?;
        let base = manifest_path.parent().unwrap_or_else(|| Path::new("."));
        let p = Path::new(entry);
        Some(if p.is_absolute() {
            p.to_path_buf()
        } else {
            base.join(p)
        })
    }

    pub(crate) fn resolve_output(&self, manifest_path: &Path) -> Option<PathBuf> {
        let out = self.build.output.as_deref()?;
        let base = manifest_path.parent().unwrap_or_else(|| Path::new("."));
        let p = Path::new(out);
        Some(if p.is_absolute() {
            p.to_path_buf()
        } else {
            base.join(p)
        })
    }
}
