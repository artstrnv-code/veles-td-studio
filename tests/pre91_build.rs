//! Export regression tests; can run headless on the developer machine.
use pvz2_engine::build_project::{compile_script,collect_dependencies,pack_assets,unpack_assets,validate_project};
use std::{path::{Path,PathBuf},fs};
struct Temp(PathBuf);
impl Temp {fn new()->Self{let p=std::env::temp_dir().join(format!("veles-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();Self(p)}}
impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
#[test] fn lua_bytecode_roundtrip(){let lua=mlua::Lua::new();let bytes=compile_script(&lua,b"return 42","test.lua").unwrap();assert!(bytes.starts_with(b"\x1bLua"));assert_eq!(lua.load(bytes.as_slice()).eval::<i64>().unwrap(),42);assert!(compile_script(&lua,b"return @","bad.lua").is_err());assert!(compile_script(&lua,&bytes,"binary.lua").is_err());}
#[cfg(feature = "pvz-playtest-tests")]
#[test] fn package_roundtrip(){let root=Path::new("projects/pvz_playtest");let files=collect_dependencies(root).unwrap();assert!(!files.iter().any(|p|p.starts_with("source_pam")||p.starts_with("reference")));let tmp=Temp::new();let package=tmp.0.join("game.vpak");pack_assets(root,&package).unwrap();let extracted=tmp.0.join("game");unpack_assets(&package,&extracted).unwrap();assert!(fs::read(extracted.join("components/armor.lua")).unwrap().starts_with(b"\x1bLua"));validate_project(&extracted).unwrap();assert!(unpack_assets(&package,&extracted).is_err());}
#[test] fn rejects_traversal(){use std::io::Write;let tmp=Temp::new();let package=tmp.0.join("bad.vpak");let mut zip=zip::ZipWriter::new(fs::File::create(&package).unwrap());zip.start_file("../escaped",zip::write::SimpleFileOptions::default()).unwrap();zip.write_all(b"bad").unwrap();zip.finish().unwrap();assert!(unpack_assets(&package,&tmp.0.join("out")).is_err());assert!(!tmp.0.join("escaped").exists());}

#[test]
fn neutral_package_roundtrip() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("projects/neutral_demo");
    validate_project(&root).unwrap();
    let tmp = Temp::new();
    let package = tmp.0.join("game.vpak");
    pack_assets(&root, &package).unwrap();
    let extracted = tmp.0.join("game");
    unpack_assets(&package, &extracted).unwrap();
    assert!(fs::read(extracted.join("scripts/counter.lua")).unwrap().starts_with(b"\x1bLua"));
    validate_project(&extracted).unwrap();
}
