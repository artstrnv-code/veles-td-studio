//! Project runner and optional legacy demonstration with explicit exit codes.
//! Usage: `cargo run` (bundled examples),
//!        `cargo run -- projects/pvz_demo/content/peashooter.toml projects/pvz_demo/content/browncoat.toml`,
//!        `cargo run -- --scan-obb path/to/main.obb`, or
//!        `cargo run -- --import-obb path/to/main.obb [output_dir]`.
use pvz2_engine::obb::{ObbImportOptions, import_obb, scan_obb};
use std::{env, process::ExitCode};
use pvz2_engine::ENGINE_RELEASE;
#[cfg(feature = "pvz-demo")]
use pvz2_engine::{Game, GameApi, GameTick, WorldPosition, combat::WeaponSpec,
    diagnostics::{CheckReport, verify}, foundation::GameEvent, scripting::LuaRuntime};
#[cfg(feature = "pvz-demo")]
use std::fs;

#[cfg(feature = "pvz-demo")]
#[path = "../projects/pvz_demo/legacy_cli.rs"]
mod legacy_cli;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(code) = run_obb_cli(&args) {
        return code;
    }

    if args.first().is_some_and(|a| a == "--campaign") { return run_campaign_cli(&args); }
    if args.first().is_some_and(|a| a == "--project") {
        return run_project_cli(&args);
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("VelesTDstudio {ENGINE_RELEASE}");
        return ExitCode::SUCCESS;
    }
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }
    #[cfg(feature = "pvz-demo")]
    {
        println!("VelesTDstudio {ENGINE_RELEASE} — legacy demo self-test");
        let mut report = CheckReport::new();
        let result = legacy_cli::run_demo(&mut report)
            .and_then(|()| legacy_cli::run_combat_checks(&mut report));
        let passed = report.finish();
        if result.is_ok() && passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }
    #[cfg(not(feature = "pvz-demo"))]
    {
        print_help();
        if args.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
    }
}

fn run_obb_cli(args: &[String]) -> Option<ExitCode> {
    match args {
        [flag, source] if flag == "--scan-obb" => match scan_obb(source) {
            Ok(entries) => {
                println!("OBB SCAN SUCCESS");
                println!("Entries: {}", entries.len());
                for entry in entries.iter().take(40) {
                    println!(
                        "- {}{} ({} bytes)",
                        entry.name,
                        if entry.is_dir { "/" } else { "" },
                        entry.size
                    );
                }
                if entries.len() > 40 {
                    println!("... {} more entries", entries.len() - 40);
                }
                Some(ExitCode::SUCCESS)
            }
            Err(error) => {
                eprintln!("OBB SCAN FAILED: {error}");
                Some(ExitCode::FAILURE)
            }
        },
        [flag, source] if flag == "--import-obb" => Some(run_obb_import(source, "imported_obb")),
        [flag, source, out_dir] if flag == "--import-obb" => Some(run_obb_import(source, out_dir)),
        [flag, ..] if flag == "--import-obb" || flag == "--scan-obb" => {
            eprintln!("Usage: cargo run -- --scan-obb path/to/main.obb");
            eprintln!("   or: cargo run -- --import-obb path/to/main.obb [output_dir]");
            Some(ExitCode::FAILURE)
        }
        _ => None,
    }
}

fn run_obb_import(source: &str, out_dir: &str) -> ExitCode {
    match import_obb(source, out_dir, &ObbImportOptions::default()) {
        Ok(report) => {
            println!("OBB IMPORT SUCCESS");
            for line in report.summary_lines() {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("OBB IMPORT FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}


fn print_help() {
    println!("VelesTDstudio {ENGINE_RELEASE}\n  --version\n  --project ROOT [--ticks N] [--profile | --profile-json] [--diagnostic]\n  --campaign ROOT [--play LEVEL --ticks N]\n  --scan-obb FILE\n  --import-obb FILE [OUTPUT]");
}

fn run_project_cli(args: &[String]) -> ExitCode {
    let result = (|| -> Result<(), String> {
        let root = args.get(1).ok_or("missing project root")?;
        let (mut ticks, mut profile, mut json, mut diagnostic) = (None, false, false, false);
        let mut flags = args[2..].iter();
        while let Some(flag) = flags.next() {
            match flag.as_str() {
                "--ticks" if ticks.is_none() => {
                    let count = flags.next().ok_or("missing tick count")?.parse::<u32>().map_err(|_| "invalid tick count")?;
                    if count > 1_000_000 { return Err("tick count exceeds 1000000".into()); }
                    ticks = Some(count);
                }
                "--profile" | "--profile-json" if !profile => { profile = true; json = flag == "--profile-json"; }
                "--diagnostic" if !diagnostic => diagnostic = true,
                _ => return Err(format!("unknown or duplicate project option: {flag}")),
            }
        }
        let ticks = ticks.unwrap_or(0);
        let mut runtime = pvz2_engine::project::ProjectRuntime::load(root)
            .map_err(|e| e.to_string())?;
        if ticks > 0 && runtime.manifest.entry_scene.is_none() {
            return Err("project has no entry_scene; use its custom host".into());
        }
        runtime.game.set_profiling(profile);
        let mut faults = 0usize;
        let run_result = (|| -> Result<(), String> {
            for _ in 0..ticks {
                if runtime.game.scene().status().finished() { break; }
                if diagnostic {
                    let report = runtime.step_diagnostic().map_err(|e| e.to_string())?;
                    faults = faults.saturating_add(report.runtime_faults.len()).saturating_add(report.entity_faults.len());
                    for fault in report.runtime_faults { eprintln!("LUA {} / {}: {}", fault.scope, fault.callback, fault.message); }
                    for fault in report.entity_faults { eprintln!("LUA object {} / {}: {}", fault.object.0, fault.hook, fault.message); }
                } else { runtime.step().map_err(|e| e.to_string())?; }
            }
            if faults != 0 { return Err(format!("{faults} quarantined Lua faults")); }
            Ok(())
        })();
        let snapshot = runtime.snapshot();
        if json {
            let output = serde_json::json!({
                "release": ENGINE_RELEASE, "project": runtime.manifest.id,
                "snapshot": snapshot, "profile": runtime.game.profile_report(),
                "error": run_result.as_ref().err(),
            });
            println!("{}", serde_json::to_string(&output).map_err(|e| e.to_string())?);
        } else {
            println!("project={} scene={} tick={} objects={} status={}", runtime.manifest.id,
                snapshot.scene, snapshot.tick, snapshot.objects, snapshot.status.as_str());
            if let Some(report) = runtime.game.profile_report() {
                println!("core_calls={} advanced={} idle={} core_errors={} lua_errors={} lua_faults={}",
                    report.core_calls, report.advanced_calls, report.idle_calls, report.core_errors, report.lua_errors, report.lua_faults);
                for (stage, stats) in &report.stages {
                    println!("{stage:?}: samples={} mean_us={:.3} max_us={:.3}", stats.samples,
                        stats.mean_ns().unwrap_or(0.) / 1000., stats.max_ns as f64 / 1000.);
                }
            }
        }
        run_result?;
        Ok(())
    })();
    match result { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("PROJECT FAILED: {e}"); ExitCode::FAILURE } }
}

/// Headless campaign listing and simulation use the exact same progression API.
fn run_campaign_cli(args: &[String]) -> ExitCode {
    use pvz2_engine::{campaign::{Campaign, Availability}, project::ProjectRuntime};
    use std::path::Path;
    let result = (|| -> Result<(), String> {
        let root = Path::new(args.get(1).ok_or("missing campaign root")?);
        let campaign = Campaign::load(root).map_err(|e|e.to_string())?;
        let mut progress = campaign.load_progress(root).map_err(|e|e.to_string())?;
        if args.len() == 2 {
            println!("{}",campaign.title);
            for world in &campaign.worlds {
                println!("{}: {}",world.id,world.name);
                for level in &world.levels { println!("  {}  {:?}  {}",level.id,campaign.availability(&level.id,&progress),level.name); }
            }
            return Ok(());
        }
        if args.len()!=6 || args[2]!="--play" || args[4]!="--ticks" { return Err("usage: --campaign ROOT [--play LEVEL --ticks N]".into()); }
        let id=&args[3];let ticks=args[5].parse::<u32>().map_err(|_|"invalid tick count")?;
        if ticks>1_000_000{return Err("tick count exceeds 1000000".into());}
        if campaign.availability(id,&progress)==Availability::Locked{return Err("unknown or locked level".into());}
        let (_,level)=campaign.level(id).ok_or("unknown level")?;
        let mut runtime=ProjectRuntime::load_with_scene(root,Some(&level.scene),false).map_err(|e|e.to_string())?;
        for _ in 0..ticks {if runtime.game.scene().status().finished(){break;}runtime.step().map_err(|e|e.to_string())?;}
        let status=runtime.game.scene().status();
        if campaign.finish(&mut progress,id,status).map_err(|e|e.to_string())?{campaign.save_progress(root,&progress).map_err(|e|e.to_string())?;}
        println!("{}: {} (tick {})",id,status.as_str(),runtime.game.tick_index());
        Ok(())
    })();
    match result { Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("CAMPAIGN FAILED: {e}");ExitCode::FAILURE} }
}
