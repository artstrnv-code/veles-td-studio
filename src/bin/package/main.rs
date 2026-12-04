use std::path::Path;
use pvz2_engine::project_package as p;
fn main() {
    let a:Vec<String>=std::env::args().skip(1).collect();
    let log=|x:p::Progress| {if x.completed==x.total || x.completed%50==0 {eprintln!("{}/{} {}",x.completed,x.total,x.path);}};
    let r=match a.as_slice(){
        [cmd,root,out] if cmd=="pack"=>p::pack_project(Path::new(root),Path::new(out),p::PACKAGE_ENGINE_BASELINE,p::PACKAGE_ENGINE_BASELINE,log),
        [cmd,file,dest] if cmd=="unpack"=>p::unpack_project(Path::new(file),Path::new(dest),log),
        [cmd,file] if cmd=="verify"=>p::verify_package(Path::new(file),log),
        [cmd,file] if cmd=="info"=>p::read_manifest(Path::new(file)),
        _=>{eprintln!("veles-package pack PROJECT OUTPUT.vproj | unpack PACKAGE DEST | verify PACKAGE | info PACKAGE");std::process::exit(2);}
    };match r{Ok(m)=>println!("{}: {} files, version {}",m.project.name,m.files.len(),m.project.version),Err(e)=>{eprintln!("{e}");std::process::exit(1);}}
}
