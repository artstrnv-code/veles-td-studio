//! Project-local asset operations shared by desktop and headless authoring tools.
use crate::GameError;
use std::{fs, io, path::{Component, Path, PathBuf}};

fn invalid(message: impl Into<String>) -> GameError { GameError::InvalidContent(message.into()) }
fn io_error(e: io::Error) -> GameError { invalid(e.to_string()) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetEntry { pub path: PathBuf, pub directory: bool }

fn resolve(root: &Path, path: &Path) -> Result<PathBuf, GameError> {
    if !path.starts_with("assets") || path.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(invalid("asset path must be under assets/"));
    }
    let root = root.canonicalize().map_err(io_error)?;
    // Reject symlinks at every level, including the assets root. The browser
    // and importer must never treat a linked external directory as a destination.
    let mut checked = root.clone();
    for part in path.components() {
        checked.push(part.as_os_str());
        if fs::symlink_metadata(&checked).map_err(io_error)?.file_type().is_symlink() {
            return Err(invalid("asset symlinks are not supported"));
        }
    }
    let base = root.join("assets").canonicalize().map_err(io_error)?;
    let resolved = root.join(path).canonicalize().map_err(io_error)?;
    if !base.starts_with(&root) || !resolved.starts_with(&base) {
        return Err(invalid("asset path outside project assets"));
    }
    Ok(resolved)
}

pub fn asset_file(root: &Path, path: &Path) -> Result<PathBuf, GameError> {
    let file = resolve(root, path)?;
    if !file.is_file() { return Err(invalid("asset is not a file")); }
    Ok(file)
}

/// List only immediate children; do not follow directory symlinks.
pub fn asset_entries(root: &Path, folder: &Path) -> Result<Vec<AssetEntry>, GameError> {
    let folder_path = resolve(root, folder)?;
    let mut result = Vec::new();
    for entry in fs::read_dir(folder_path).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        let ty = entry.file_type().map_err(io_error)?;
        if ty.is_symlink() || entry.file_name().to_string_lossy().starts_with('.') { continue; }
        if ty.is_file() || ty.is_dir() {
            result.push(AssetEntry { path: folder.join(entry.file_name()), directory: ty.is_dir() });
        }
    }
    result.sort_by(|a,b| b.directory.cmp(&a.directory).then_with(|| a.path.cmp(&b.path)));
    Ok(result)
}

/// Copy a file to the current asset directory. Existing content is never replaced.
pub fn import_asset(root: &Path, folder: &Path, source: &Path) -> Result<PathBuf, GameError> {
    let dest_dir = resolve(root, folder)?;
    let name = source.file_name().ok_or_else(|| invalid("select an external file"))?;
    if name.to_string_lossy().starts_with('.') { return Err(invalid("hidden asset names are not supported")); }
    if !fs::metadata(source).map_err(io_error)?.is_file() { return Err(invalid("source must be a regular file")); }
    let mut input = fs::File::open(source).map_err(io_error)?;
    if !input.metadata().map_err(io_error)?.is_file() { return Err(invalid("source must be a regular file")); }
    let dest = dest_dir.join(name);
    let mut output = fs::OpenOptions::new().write(true).create_new(true).open(&dest).map_err(io_error)?;
    let result = io::copy(&mut input, &mut output).and_then(|_| output.sync_all());
    drop(output);
    if let Err(error) = result {
        let _ = fs::remove_file(dest);
        return Err(io_error(error));
    }
    Ok(folder.join(name))
}

/// Create one subfolder, without accepting traversal or overwriting content.
pub fn create_asset_folder(root: &Path, folder: &Path, name: &str) -> Result<PathBuf, GameError> {
    let path = Path::new(name);
    if name.trim().is_empty() || name.starts_with('.') || name.contains(&['/', '\\', ':'][..])
        || path.components().count() != 1 || !matches!(path.components().next(), Some(Component::Normal(_))) {
        return Err(invalid("enter a single folder name"));
    }
    fs::create_dir(resolve(root, folder)?.join(name)).map_err(io_error)?;
    Ok(folder.join(name))
}
