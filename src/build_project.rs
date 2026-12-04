//! Portable project exporter. The package contains runtime data, not editor sources.
use crate::{GameError, campaign::Campaign, project::ProjectRuntime};
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}, process::Command, collections::BTreeSet};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions, CompressionMethod};
fn err(e: impl std::fmt::Display) -> GameError { GameError::InvalidContent(e.to_string()) }
const MAX_FILE: u64 = 128 * 1024 * 1024;
const MAX_TOTAL: u64 = 2 * 1024 * 1024 * 1024;
const MAX_FILES: usize = 20000;

/// Reject path traversal, platform-specific aliases and ambiguous archive paths.
fn safe_name(name: &str) -> bool {
    !name.is_empty() && name.split('/').all(|s| !s.is_empty() && s != "." && s != ".." && !s.ends_with('.') && !s.ends_with(' ') && !s.chars().any(|c| c.is_control() || "\\:<>\"|?*".contains(c)) && {
        let base=s.split('.').next().unwrap_or("").to_ascii_uppercase();
        !matches!(base.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9")
    })
}
fn archive_name(path: &Path) -> Result<String, GameError> {
    let name=path.to_str().ok_or_else(||err("non UTF-8 project path"))?.replace('\\', "/");
    if !safe_name(&name) { return Err(err(format!("invalid package path: {name}"))); } Ok(name)
}
/// Validate all campaign scenes using the real gameplay runtime, not a parallel parser.
pub fn validate_project(root: &Path) -> Result<(), GameError> {
    let campaign=Campaign::load(root)?;
    ProjectRuntime::load(root)?;
    for world in &campaign.worlds { for level in &world.levels {
        ProjectRuntime::load_with_scene(root,Some(&level.scene),false).map_err(|e|err(format!("{}: {e}",level.id)))?;
    }} Ok(())
}
/// Conservative dependency collection: include all runtime assets, definitions and scripts.
/// No reachability pruning: Lua may refer to entities by computed IDs.
pub fn collect_dependencies(root: &Path) -> Result<Vec<PathBuf>, GameError> {
    let root=root.canonicalize().map_err(err)?;
    let mut files=BTreeSet::from([PathBuf::from("project.toml"),PathBuf::from("campaign.toml")]);
    for dir in ["assets","entities","scenes","components","definitions","scripts"] {
        files.extend(crate::creator::list_files(&root,dir,None)?);
    }
    let manifest=crate::project::ProjectManifest::from_toml(&fs::read_to_string(root.join("project.toml")).map_err(err)?)?;
    for definition in manifest.definitions {
        let file=crate::scripting::project_file(&root,&definition)?;
        let def:crate::content::Definition=toml::from_str(&fs::read_to_string(file).map_err(err)?).map_err(err)?;
        files.insert(definition);
        if let Some(script)=def.script {files.insert(PathBuf::from(script));}
    }
    for path in crate::creator::list_files(&root,"entities",Some("toml"))? {
        let entity=crate::creator::EntityDocument::parse(&crate::creator::read_document(&root,&path)?)?;
        for spec in entity.components { files.insert(spec.path); }
    }
    if let Some(scene)=manifest.entry_scene {files.insert(scene);}
    if let Some(presentation)=manifest.presentation {files.insert(presentation.animation_catalog);files.insert(presentation.atlas);}
    for world in Campaign::load(&root)?.worlds {for level in world.levels {files.insert(level.scene);}}
    Ok(files.into_iter().collect())
}
/// Compile text without executing it. Bytecode is only for trusted authored projects.
pub fn compile_script(lua: &mlua::Lua, source: &[u8], name:&str) -> Result<Vec<u8>,GameError> {
    let function=lua.load(source).set_name(name).set_mode(mlua::chunk::ChunkMode::Text).into_function().map_err(err)?;
    Ok(function.dump(true))
}
/// A VPAK is a bounded ZIP container with relative UTF-8 project paths.
pub fn pack_assets(root:&Path, output:&Path) -> Result<usize,GameError> {
    let root=root.canonicalize().map_err(err)?;
    let files=collect_dependencies(&root)?;
    if files.len()>MAX_FILES {return Err(err("too many packaged files"));}
    let mut writer=ZipWriter::new(fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(err)?);
    let lua=mlua::Lua::new(); let mut total=0u64; let mut names=BTreeSet::new();
    let options=SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for relative in &files {
        let name=archive_name(relative)?;
        if !names.insert(name.to_lowercase()) {return Err(err("duplicate package path"));}
        let source=crate::scripting::project_file(&root,relative)?;
        if fs::metadata(&source).map_err(err)?.len()>MAX_FILE {return Err(err(format!("file too large: {name}")));}
        let mut bytes=fs::read(source).map_err(err)?;
        if relative.extension().and_then(|x|x.to_str())==Some("lua") {bytes=compile_script(&lua,&bytes,&name)?;}
        total=total.checked_add(bytes.len() as u64).ok_or_else(||err("package overflow"))?;
        if total>MAX_TOTAL {return Err(err("package exceeds unpacked limit"));}
        writer.start_file(name,options).map_err(err)?; writer.write_all(&bytes).map_err(err)?;
    }
    writer.finish().map_err(err)?.sync_all().map_err(err)?; Ok(files.len())
}
/// Extract into a fresh private directory, never over existing project/save files.
pub fn unpack_assets(package:&Path, destination:&Path) -> Result<(),GameError> {
    let mut archive=ZipArchive::new(fs::File::open(package).map_err(err)?).map_err(err)?;
    if archive.len()>MAX_FILES {return Err(err("too many package entries"));}
    fs::create_dir(destination).map_err(err)?;
    let result=(|| {
        let mut total=0u64;let mut names=BTreeSet::new();
        for i in 0..archive.len() {
            let mut entry=archive.by_index(i).map_err(err)?;
            let name=entry.name().to_owned();
            if !safe_name(&name) || !names.insert(name.to_lowercase()) || entry.is_dir() || entry.unix_mode().is_some_and(|m|m & 0o170000 == 0o120000) {return Err(err("unsafe package entry"));}
            if entry.size()>MAX_FILE {return Err(err("package entry too large"));}
            total=total.checked_add(entry.size()).ok_or_else(||err("package overflow"))?;
            if total>MAX_TOTAL {return Err(err("package too large"));}
            let target=destination.join(&name);
            if let Some(parent)=target.parent(){fs::create_dir_all(parent).map_err(err)?;}
            let mut out=fs::OpenOptions::new().write(true).create_new(true).open(target).map_err(err)?;
            let expected=entry.size();
            let copied=std::io::copy(&mut entry.by_ref().take(expected+1),&mut out).map_err(err)?;
            if copied!=expected {return Err(err("invalid package entry length"));}
        }
        if !destination.join("project.toml").is_file() || !destination.join("campaign.toml").is_file(){return Err(err("missing project or campaign manifest"));}
        Ok(())
    })();
    if result.is_err(){let _=fs::remove_dir_all(destination);} result
}
/// Create a new output directory; never replace an existing export.
/// Windows native build uses the developer's installed Cargo/MSVC toolchain.
pub fn build_project(engine:&Path, root:&Path, output:&Path, exe_name:&str, mut log:impl FnMut(String)) -> Result<(),GameError> {
    if !cfg!(all(target_os="windows",target_arch="x86_64")) {return Err(err("Windows x64 export requires a Windows x64 developer host"));}
    if !safe_name(exe_name) || exe_name.contains('/') || !exe_name.to_ascii_lowercase().ends_with(".exe") {return Err(err("enter a valid .exe filename"));}
    let root=root.canonicalize().map_err(err)?; let engine=engine.canonicalize().map_err(err)?;
    if !engine.join("Cargo.toml").is_file(){return Err(err("select the engine source directory"));}
    log("Validating campaign and all levels…".into()); validate_project(&root)?;
    if output.exists(){return Err(err("output already exists; select a new directory"));}
    let parent=output.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));fs::create_dir_all(parent).map_err(err)?;
    let parent=parent.canonicalize().map_err(err)?;
    if parent.starts_with(&root) {return Err(err("export directory must be outside the project"));}
    fs::create_dir(output).map_err(err)?;
    let output=output.canonicalize().map_err(err)?;
    let result=(|| {
        log("Compiling Lua and packing runtime files…".into());
        let count=pack_assets(&root,&output.join("game.vpak"))?;log(format!("Packed {count} files"));
        log("Checking extracted bytecode and runtime resources…".into());
        let check=output.join("verify");unpack_assets(&output.join("game.vpak"),&check)?;
        validate_project(&check)?;fs::remove_dir_all(&check).map_err(err)?;
        // Fixed target directory avoids depending on the user's Cargo target-dir settings.
        let target=engine.join("target/veles-export");
        let triple=if cfg!(target_env="gnu") {"x86_64-pc-windows-gnu"} else {"x86_64-pc-windows-msvc"};
        log("Compiling standalone Windows runtime (Cargo release)…".into());
        let cargo=std::env::var_os("CARGO").unwrap_or_else(||"cargo".into());
        let result=Command::new(cargo).current_dir(&engine).args(["build","--release","--no-default-features","--features","runtime","--bin","veles-game","--target",triple,"--target-dir"]).arg(&target).output().map_err(err)?;
        log(String::from_utf8_lossy(&result.stdout).into_owned());log(String::from_utf8_lossy(&result.stderr).into_owned());
        if !result.status.success(){return Err(err(format!("Cargo failed: {}",result.status)));}
        fs::copy(target.join(triple).join("release/veles-game.exe"),output.join(exe_name)).map_err(err)?;
        log(format!("Export ready: {}",output.display()));Ok(())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&output);} result
}
