//! VPROJ v1 editable project container. No scripts are executed during packaging.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_casefold::UnicodeCaseFold;
use std::{collections::{BTreeMap, BTreeSet}, fs, io::{Read, Write}, path::{Path, PathBuf}};
use zip::{ZipArchive, ZipWriter, CompressionMethod, write::SimpleFileOptions};
use crate::GameError;
const MAX_FILE: u64 = 128 * 1024 * 1024;
const MAX_TOTAL: u64 = 2 * 1024 * 1024 * 1024;
const MAX_MANIFEST: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 20_000;
// Stage 1 used the alpha compatibility baseline; this is a package capability,
// not a claim that the engine has already been released as Alpha 1.
pub const PACKAGE_ENGINE_BASELINE: &str = "0.1.0-alpha.1";
fn err(e: impl std::fmt::Display) -> GameError { GameError::InvalidContent(e.to_string()) }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Format { pub format: String, pub format_version: u32 }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project { pub id: String, pub name: String, pub version: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Engine { pub name: String, pub min_version: String }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry { #[serde(rename="type")] pub kind: String, pub path: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record { pub path: String, pub size: u64, pub sha256: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest { pub package: Format, pub project: Project, pub engine: Engine, pub entry: Entry, pub files: Vec<Record> }
#[derive(Debug, Clone)]
pub struct Progress { pub completed: usize, pub total: usize, pub path: String }
fn safe_name(name: &str) -> Result<(), GameError> {
    for part in name.split('/') {
        let base = part.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
        let reserved = matches!(base.as_str(), "CON"|"PRN"|"AUX"|"NUL"|"CONIN$"|"CONOUT$") || ["COM","LPT"].iter().any(|p| base.strip_prefix(*p).is_some_and(|s| s.chars().count()==1 && "123456789¹²³".contains(s)));
        if part.is_empty() || matches!(part,"."|"..") || part.ends_with('.') || part.ends_with(' ') || reserved || part.chars().any(|c| c.is_control() || "\\:<>\"|?*".contains(c)) { return Err(err(format!("Unsafe path: {name}"))); }
    } Ok(())
}
fn unique_paths<'a>(names: impl IntoIterator<Item=&'a str>) -> Result<(),GameError> {
    let mut seen = BTreeMap::<String,(String,bool)>::new();
    for name in names { safe_name(name)?; let parts: Vec<_> = name.split('/').collect();
        for i in 1..=parts.len() { let prefix=parts[..i].join("/"); let file=i==parts.len(); let key=prefix.as_str().case_fold().collect::<String>();
            if let Some((old,kind))=seen.get(&key) { if old!=&prefix || *kind!=file || file { return Err(err(format!("Conflicting path: {name}"))); } }
            else {seen.insert(key,(prefix,file));}
        }
    } Ok(())
}
fn limited(reader: impl Read, limit:u64) -> Result<Vec<u8>,GameError> { let mut bytes=Vec::new(); reader.take(limit+1).read_to_end(&mut bytes).map_err(err)?; if bytes.len() as u64>limit {return Err(err("File exceeds size limit"));} Ok(bytes) }
fn digest(bytes:&[u8])->String {format!("{:x}",Sha256::digest(bytes))}
fn info(bytes:&[u8], names:&BTreeSet<String>) -> Result<(String,String,Entry),GameError> {
    let data:toml::Table=toml::from_str(std::str::from_utf8(bytes).map_err(err)?).map_err(err)?;
    let get=|key:&str| data.get(key).and_then(toml::Value::as_str).filter(|s|!s.trim().is_empty()).map(str::to_owned).ok_or_else(||err(format!("Missing project {key}")));
    let entry=if names.contains("campaign.toml") {Entry{kind:"campaign".into(),path:"campaign.toml".into()}} else {let path=get("entry_scene")?;safe_name(&path)?;if !names.contains(&path){return Err(err("Missing entry scene"));} Entry{kind:"scene".into(),path}};
    Ok((get("id")?,get("name")?,entry))
}
pub fn check_compatibility(m:&Manifest)->Result<(),GameError>{
    if m.package.format!="VPROJ" || m.package.format_version!=1 || m.engine.name!="Veles TD Studio" {return Err(err("Unsupported package format or engine"));}
    let required=semver::Version::parse(&m.engine.min_version).map_err(err)?;
    let supported=semver::Version::parse(PACKAGE_ENGINE_BASELINE).map_err(err)?;
    if required>supported {return Err(err(format!("Requires engine {} (package baseline {})",required,supported)));} Ok(())
}
fn is_link(meta:&fs::Metadata)->bool {
    #[cfg(windows)] { use std::os::windows::fs::MetadataExt; if meta.file_attributes() & 0x400 != 0 {return true;} }
    meta.file_type().is_symlink()
}
fn collect(root:&Path, dir:&Path, files:&mut BTreeMap<String,PathBuf>)->Result<(),GameError>{
    for entry in fs::read_dir(dir).map_err(err)? { let path=entry.map_err(err)?.path(); let meta=fs::symlink_metadata(&path).map_err(err)?;
        if is_link(&meta){return Err(err(format!("Links are not supported: {}",path.display())));}
        let leaf=path.file_name().and_then(|s|s.to_str()).ok_or_else(||err("Non UTF-8 path"))?;
        if matches!(leaf,".git"|"target"|"builds"|"saves"|"__pycache__"){continue;}
        if meta.is_dir(){collect(root,&path,files)?;continue;}
        if !meta.is_file(){return Err(err("Non-regular file"));}
        if leaf.starts_with("campaign-progress-") || leaf.ends_with(".log"){continue;}
        let relative=path.strip_prefix(root).map_err(err)?;let name=relative.components().map(|c|c.as_os_str().to_str().ok_or_else(||err("Non UTF-8 path"))).collect::<Result<Vec<_>,_>>()?.join("/");
        safe_name(&name)?; if name=="manifest.toml"{return Err(err("Root manifest.toml is reserved"));}
        if meta.len()>MAX_FILE {return Err(err("File too large"));} files.insert(name,path);
        if files.len()>=MAX_FILES {return Err(err("Too many files"));}
    } Ok(())
}
pub fn pack_project(root:&Path, output:&Path, version:&str, min_engine:&str, mut progress:impl FnMut(Progress))->Result<Manifest,GameError>{
    let root=root.canonicalize().map_err(err)?;
    let parent=output.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize().map_err(err)?;
    if parent.starts_with(&root) || !output.extension().and_then(|s|s.to_str()).is_some_and(|s|s.eq_ignore_ascii_case("vproj")){return Err(err("Output must be a .vproj outside project"));}
    semver::Version::parse(version).map_err(err)?; semver::Version::parse(min_engine).map_err(err)?;
    let mut files=BTreeMap::new();collect(&root,&root,&mut files)?;unique_paths(std::iter::once("manifest.toml").chain(files.keys().map(String::as_str)))?;
    let names=files.keys().cloned().collect(); let (id,name,entry)=info(&limited(fs::File::open(root.join("project.toml")).map_err(err)?,MAX_MANIFEST)?,&names)?;
    let mut m=Manifest{package:Format{format:"VPROJ".into(),format_version:1},project:Project{id,name,version:version.into()},engine:Engine{name:"Veles TD Studio".into(),min_version:min_engine.into()},entry,files:vec![]};
    check_compatibility(&m)?;
    let out=fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(err)?;
    let result=(||{let mut zip=ZipWriter::new(out);let opts=SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);let mut total=0;
        for (i,(path,source)) in files.iter().enumerate(){let bytes=limited(fs::File::open(source).map_err(err)?,MAX_FILE)?;total+=bytes.len() as u64;if total>MAX_TOTAL{return Err(err("Project too large"));}
            m.files.push(Record{path:path.clone(),size:bytes.len() as u64,sha256:digest(&bytes)});zip.start_file(path,opts).map_err(err)?;zip.write_all(&bytes).map_err(err)?;progress(Progress{completed:i+1,total:files.len(),path:path.clone()});}
        let manifest=toml::to_string(&m).map_err(err)?;if manifest.len() as u64>MAX_MANIFEST || total+manifest.len() as u64>MAX_TOTAL{return Err(err("Manifest or package too large"));}
        zip.start_file("manifest.toml",opts).map_err(err)?;zip.write_all(manifest.as_bytes()).map_err(err)?;zip.finish().map_err(err)?.sync_all().map_err(err)?;
        // Re-read metadata after writing so a concurrent source edit cannot leave an inconsistent package.
        verify_package(output, |_| {})?;Ok(m)
    })();if result.is_err(){let _=fs::remove_file(output);}result
}
fn open_checked(path:&Path)->Result<(ZipArchive<fs::File>,Manifest),GameError>{
    let mut zip=ZipArchive::new(fs::File::open(path).map_err(err)?).map_err(err)?;if zip.len()>MAX_FILES{return Err(err("Too many entries"));}
    let mut sizes=BTreeMap::new();let mut total=0;
    for i in 0..zip.len(){let f=zip.by_index(i).map_err(err)?;let name=f.name().to_owned();safe_name(&name)?;
        if f.is_dir() || f.unix_mode().is_some_and(|m| !matches!(m & 0o170000,0|0o100000)) || f.size()>MAX_FILE || sizes.insert(name,f.size()).is_some(){return Err(err("Invalid ZIP entry"));}total+=f.size();if total>MAX_TOTAL{return Err(err("Package too large"));}}
    unique_paths(sizes.keys().map(String::as_str))?;
    let raw=limited(zip.by_name("manifest.toml").map_err(err)?,MAX_MANIFEST)?;let m:Manifest=toml::from_str(std::str::from_utf8(&raw).map_err(err)?).map_err(err)?;
    check_compatibility(&m)?; unique_paths(std::iter::once("manifest.toml").chain(m.files.iter().map(|r|r.path.as_str())))?;
    sizes.remove("manifest.toml");if sizes.len()!=m.files.len(){return Err(err("Manifest file count mismatch"));}
    for r in &m.files {if sizes.get(&r.path)!=Some(&r.size)||r.sha256.len()!=64||!r.sha256.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f')){return Err(err(format!("Invalid record: {}",r.path)));}}
    let raw=limited(zip.by_name("project.toml").map_err(err)?,MAX_MANIFEST)?;let (id,name,entry)=info(&raw,&sizes.keys().cloned().collect())?;
    if id!=m.project.id || name!=m.project.name || entry!=m.entry{return Err(err("Manifest and project disagree"));}Ok((zip,m))
}
/// Read metadata and validate archive structure, without verifying every digest.
pub fn read_manifest(path:&Path)->Result<Manifest,GameError>{Ok(open_checked(path)?.1)}
fn verify_into(path:&Path,dest:Option<&Path>,mut progress:impl FnMut(Progress))->Result<Manifest,GameError>{
    let (mut zip,m)=open_checked(path)?;if let Some(d)=dest{fs::create_dir(d).map_err(err)?;}
    let result=(||{for (i,r) in m.files.iter().enumerate(){let bytes=limited(zip.by_name(&r.path).map_err(err)?,r.size)?;if bytes.len() as u64!=r.size || digest(&bytes)!=r.sha256{return Err(err(format!("Checksum mismatch: {}",r.path)));}
        if let Some(d)=dest{let target=d.join(&r.path);fs::create_dir_all(target.parent().ok_or_else(||err("Missing parent"))?).map_err(err)?;fs::OpenOptions::new().write(true).create_new(true).open(target).map_err(err)?.write_all(&bytes).map_err(err)?;}
        progress(Progress{completed:i+1,total:m.files.len(),path:r.path.clone()});} Ok(m)})();
    if result.is_err(){if let Some(d)=dest{let _=fs::remove_dir_all(d);}}result
}
pub fn verify_package(path:&Path,progress:impl FnMut(Progress))->Result<Manifest,GameError>{verify_into(path,None,progress)}
pub fn unpack_project(path:&Path,dest:&Path,progress:impl FnMut(Progress))->Result<Manifest,GameError>{verify_into(path,Some(dest),progress)}
