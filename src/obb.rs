//! Android OBB importer.
//! The engine itself must not ship original PvZ2 data. Instead, the user can
//! point the importer at their own `.obb`, then the engine works from a local
//! prepared cache. This module handles container-level extraction only.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    path::{Component, Path, PathBuf},
};
use thiserror::Error;
use zip::ZipArchive;

#[derive(Debug, Error)]
pub enum ObbError {
    #[error("I/O: {0}")]
    Io(#[from] io::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("unsafe archive path: {0}")]
    UnsafePath(String),
    #[error("input is not a .obb file: {0}")]
    InvalidInput(String),
    #[error("manifest json: {0}")]
    ManifestJson(#[from] serde_json::Error),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObbEntryInfo {
    pub name: String,
    pub extension: Option<String>,
    pub is_dir: bool,
    pub size: u64,
    pub compressed_size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObbImportOptions {
    pub extract_all: bool,
    pub write_manifest: bool,
    pub allowed_extensions: BTreeSet<String>,
}

impl Default for ObbImportOptions {
    fn default() -> Self {
        Self {
            extract_all: false,
            write_manifest: true,
            allowed_extensions: [
                "rsb", "pam", "ptx", "png", "json", "rton", "wem", "bnk", "txt", "xml", "csv",
                "atlas",
            ]
            .into_iter()
            .map(|v| v.to_string())
            .collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObbImportReport {
    pub source_file: String,
    pub output_dir: String,
    pub total_entries: usize,
    pub extracted_entries: usize,
    pub directories: usize,
    pub extension_counts: BTreeMap<String, usize>,
    pub extracted_files: Vec<String>,
}

impl ObbImportReport {
    pub fn summary_lines(&self) -> Vec<String> {
        let mut lines = vec![
            format!("OBB source: {}", self.source_file),
            format!("Output dir: {}", self.output_dir),
            format!(
                "Entries: total={}, directories={}, extracted={}",
                self.total_entries, self.directories, self.extracted_entries
            ),
        ];
        if !self.extension_counts.is_empty() {
            lines.push("Extensions:".into());
            for (ext, count) in &self.extension_counts {
                lines.push(format!("  .{ext}: {count}"));
            }
        }
        lines
    }
}

pub fn scan_obb(path: impl AsRef<Path>) -> Result<Vec<ObbEntryInfo>, ObbError> {
    let path = path.as_ref();
    validate_obb_path(path)?;
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut result = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        result.push(entry_info(&entry));
    }
    Ok(result)
}

pub fn import_obb(
    path: impl AsRef<Path>,
    out_dir: impl AsRef<Path>,
    options: &ObbImportOptions,
) -> Result<ObbImportReport, ObbError> {
    let path = path.as_ref();
    let out_dir = out_dir.as_ref();
    validate_obb_path(path)?;
    fs::create_dir_all(out_dir)?;
    let raw_root = out_dir.join("raw");
    fs::create_dir_all(&raw_root)?;

    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut total_entries = 0usize;
    let mut directories = 0usize;
    let mut extracted = Vec::new();
    let mut extension_counts = BTreeMap::<String, usize>::new();

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        total_entries += 1;
        let info = entry_info(&entry);
        if info.is_dir {
            directories += 1;
            continue;
        }
        if !should_extract(&info, options) {
            continue;
        }
        let relative = sanitize_relative_path(&info.name)?;
        let destination = raw_root.join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = File::create(&destination)?;
        io::copy(&mut entry, &mut output)?;
        let ext = info.extension.clone().unwrap_or_else(|| "no_ext".into());
        *extension_counts.entry(ext).or_default() += 1;
        extracted.push(
            destination
                .strip_prefix(out_dir)
                .unwrap_or(&destination)
                .to_string_lossy()
                .replace('\\', "/"),
        );
    }

    extracted.sort();
    let report = ObbImportReport {
        source_file: path.to_string_lossy().into_owned(),
        output_dir: out_dir.to_string_lossy().into_owned(),
        total_entries,
        extracted_entries: extracted.len(),
        directories,
        extension_counts,
        extracted_files: extracted,
    };

    if options.write_manifest {
        let manifest_path = out_dir.join("obb_import_manifest.json");
        let manifest = serde_json::to_vec_pretty(&report)?;
        fs::write(manifest_path, manifest)?;
    }

    Ok(report)
}

fn should_extract(info: &ObbEntryInfo, options: &ObbImportOptions) -> bool {
    if options.extract_all {
        return true;
    }
    info.extension
        .as_ref()
        .is_some_and(|ext| options.allowed_extensions.contains(ext))
}

fn validate_obb_path(path: &Path) -> Result<(), ObbError> {
    if !path.exists() {
        return Err(ObbError::InvalidInput(format!(
            "file does not exist: {}",
            path.display()
        )));
    }
    if path
        .extension()
        .and_then(|v| v.to_str())
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("obb"))
    {
        return Err(ObbError::InvalidInput(path.display().to_string()));
    }
    Ok(())
}

fn entry_info<R: io::Read>(entry: &zip::read::ZipFile<'_, R>) -> ObbEntryInfo {
    let name = entry.name().to_string();
    let extension = Path::new(&name)
        .extension()
        .and_then(|v| v.to_str())
        .map(|v| v.to_ascii_lowercase());
    ObbEntryInfo {
        name,
        extension,
        is_dir: entry.is_dir(),
        size: entry.size(),
        compressed_size: entry.compressed_size(),
    }
}

fn sanitize_relative_path(input: &str) -> Result<PathBuf, ObbError> {
    let path = Path::new(input);
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(value) => result.push(value),
            Component::CurDir => {}
            _ => return Err(ObbError::UnsafePath(input.to_string())),
        }
    }
    if result.as_os_str().is_empty() {
        return Err(ObbError::UnsafePath(input.to_string()));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Cursor, Write},
        time::{SystemTime, UNIX_EPOCH},
    };
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn temp_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("pvz2_engine_{name}_{unique}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_sample_obb(path: &Path) {
        let cursor = Cursor::new(Vec::<u8>::new());
        let mut zip = ZipWriter::new(cursor);
        let options = SimpleFileOptions::default();
        zip.start_file("packages/main.rsb", options).unwrap();
        zip.write_all(b"RSB").unwrap();
        zip.start_file("animations/pea.pam", options).unwrap();
        zip.write_all(b"PAM").unwrap();
        zip.start_file("textures/pea.png", options).unwrap();
        zip.write_all(b"PNG").unwrap();
        let cursor = zip.finish().unwrap();
        fs::write(path, cursor.into_inner()).unwrap();
    }

    #[test]
    fn import_extracts_allowed_extensions_and_writes_manifest() {
        let root = temp_dir("obb_ok");
        let obb = root.join("main.obb");
        write_sample_obb(&obb);
        let out = root.join("cache");
        let report = import_obb(&obb, &out, &ObbImportOptions::default()).unwrap();
        assert_eq!(report.total_entries, 3);
        assert_eq!(report.extracted_entries, 3);
        assert!(out.join("raw/packages/main.rsb").exists());
        assert!(out.join("raw/animations/pea.pam").exists());
        assert!(out.join("raw/textures/pea.png").exists());
        assert!(out.join("obb_import_manifest.json").exists());
    }

    #[test]
    fn scan_reads_entry_metadata() {
        let root = temp_dir("obb_scan");
        let obb = root.join("main.obb");
        write_sample_obb(&obb);
        let entries = scan_obb(&obb).unwrap();
        assert_eq!(entries.len(), 3);
        assert!(
            entries
                .iter()
                .any(|entry| entry.name == "packages/main.rsb")
        );
    }

    #[test]
    fn unsafe_paths_are_rejected() {
        let cursor = Cursor::new(Vec::<u8>::new());
        let mut zip = ZipWriter::new(cursor);
        let options = SimpleFileOptions::default();
        zip.start_file("../evil.txt", options).unwrap();
        zip.write_all(b"bad").unwrap();
        let cursor = zip.finish().unwrap();
        let root = temp_dir("obb_bad");
        let obb = root.join("main.obb");
        fs::write(&obb, cursor.into_inner()).unwrap();
        let err = import_obb(&obb, root.join("cache"), &ObbImportOptions::default()).unwrap_err();
        assert!(matches!(err, ObbError::UnsafePath(_)));
    }
}
