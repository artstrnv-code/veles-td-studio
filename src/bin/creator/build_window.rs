//! Nonblocking desktop frontend for the headless project exporter.
use std::{path::PathBuf,sync::mpsc::{self,Receiver},thread};
use eframe::egui;
#[derive(Default)]
pub struct BuildWindow { visible:bool, root:PathBuf, output:String, name:String, engine:String, log:Vec<String>, worker:Option<Receiver<Message>>, status:String }
enum Message { Log(String), Finished(Result<(),String>) }
impl BuildWindow {
    pub fn open(&mut self,root:PathBuf){self.visible=true;if self.worker.is_some(){return;}
        if self.root!=root || self.output.is_empty(){self.root=root;let engine=PathBuf::from(env!("CARGO_MANIFEST_DIR"));self.engine=engine.display().to_string();self.output=engine.join("builds").join(self.root.file_name().unwrap_or_default()).display().to_string();self.name="Game.exe".into();self.log.clear();self.status.clear();}}
    pub fn ui(&mut self,ctx:&egui::Context){
        let mut done=false;
        if let Some(rx)=&self.worker {loop {match rx.try_recv(){
            Ok(Message::Log(s))=>self.log.push(s),
            Ok(Message::Finished(r))=>{self.status=match r {Ok(())=>"Build completed".into(),Err(e)=>format!("Build failed: {e}")};done=true;break;},
            Err(mpsc::TryRecvError::Empty)=>break,
            Err(mpsc::TryRecvError::Disconnected)=>{self.status="Build worker stopped unexpectedly".into();done=true;break;}
        }}}
        if done{self.worker=None;}
        if !self.visible{return;}
        let mut visible=self.visible;let mut start=false;
        egui::Window::new("Build Project").open(&mut visible).default_width(680.).show(ctx,|ui|{
            ui.label(format!("Project: {}",self.root.display()));ui.label("Windows x64 · Release · Portable (EXE + VPAK)");
            ui.add_enabled_ui(self.worker.is_none(),|ui|{
                ui.label("Engine source directory");ui.text_edit_singleline(&mut self.engine);
                ui.label("Output directory (must not exist)");ui.text_edit_singleline(&mut self.output);
                ui.label("Executable filename");ui.text_edit_singleline(&mut self.name);
                ui.label("Lua bytecode · Packed resources · Standalone runtime without editor windows");
                start=ui.button("Build Project").clicked();
            });
            if self.worker.is_some(){ui.spinner();}ui.label(&self.status);
            egui::ScrollArea::vertical().max_height(260.).stick_to_bottom(true).show(ui,|ui|{for line in &self.log{ui.monospace(line);}});
        });self.visible=visible;
        if start {
            self.log.clear();self.status="Building saved project…".into();let (tx,rx)=mpsc::channel();self.worker=Some(rx);
            let root=self.root.clone();let output=PathBuf::from(&self.output);let engine=PathBuf::from(&self.engine);let name=self.name.clone();
            thread::spawn(move||{let r=pvz2_engine::build_project::build_project(&engine,&root,&output,&name,|s|{let _=tx.send(Message::Log(s));}).map_err(|e|e.to_string());let _=tx.send(Message::Finished(r));});
        }
    }
}
