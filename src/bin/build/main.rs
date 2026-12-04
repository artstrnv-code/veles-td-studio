//! CLI entry point for exactly the same exporter as the Creator button.
use std::path::PathBuf;
fn main(){
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    if args.len()!=3 {eprintln!("Usage: veles-build PROJECT OUTPUT_DIRECTORY GAME.exe");std::process::exit(2);}
    let engine=PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let result=pvz2_engine::build_project::build_project(&engine,&PathBuf::from(&args[0]),&PathBuf::from(&args[1]),&args[2].to_string_lossy(),|msg|println!("{msg}"));
    if let Err(e)=result{eprintln!("Build failed: {e}");std::process::exit(1);}
}
