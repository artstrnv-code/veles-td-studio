//! GUI adapter for the project-neutral VPROJ API.
use eframe::egui;
use pvz2_engine::project_package as p;
use std::{path::{Path,PathBuf},sync::mpsc::{self,Receiver},thread};
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Mode { Import, Export, Verify }
impl Mode { fn title(self)->&'static str {match self {Self::Import=>"Import Project",Self::Export=>"Export Project",Self::Verify=>"Verify Package"}} }
enum Message { Progress(p::Progress), Done(Result<p::Manifest,String>) }
pub struct PackageWindow {pub visible:bool,mode:Mode,root:PathBuf,package:String,destination:String,version:String,min_engine:String,worker:Option<Receiver<Message>>,progress:Option<p::Progress>,status:String,import_path:Option<PathBuf>}
impl Default for PackageWindow {fn default()->Self{Self{visible:false,mode:Mode::Import,root:PathBuf::new(),package:String::new(),destination:String::new(),version:p::PACKAGE_ENGINE_BASELINE.into(),min_engine:p::PACKAGE_ENGINE_BASELINE.into(),worker:None,progress:None,status:String::new(),import_path:None}}}
impl PackageWindow {
    pub fn open(&mut self,mode:Mode,root:Option<&Path>){if self.worker.is_some(){return;}*self=Self{visible:true,mode,root:root.unwrap_or(Path::new("")).to_path_buf(),..Default::default()};
        if mode==Mode::Export {let filename=self.root.file_name().unwrap_or_default().to_string_lossy();self.package=self.root.with_file_name(format!("{filename}.vproj")).display().to_string();}}
    pub fn import_file(&mut self,path:&Path){self.open(Mode::Import,None);self.package=path.display().to_string();self.suggest_destination();}
    fn suggest_destination(&mut self){let path=Path::new(&self.package);if let Some(stem)=path.file_stem(){self.destination=path.with_file_name(stem).display().to_string();}}
    pub fn ui(&mut self,ctx:&egui::Context)->Option<PathBuf>{
        let mut done=false;
        if let Some(rx)=&self.worker {loop{match rx.try_recv(){
            Ok(Message::Progress(p))=>self.progress=Some(p),
            Ok(Message::Done(r))=>{match r{Ok(m)=>{self.status=format!("{} — {} files, version {}",m.project.name,m.files.len(),m.project.version);if self.mode==Mode::Import{self.import_path=Some(PathBuf::from(&self.destination));}},Err(e)=>self.status=format!("Failed: {e}")};done=true;break;},
            Err(mpsc::TryRecvError::Empty)=>break,
            Err(mpsc::TryRecvError::Disconnected)=>{self.status="Package worker stopped unexpectedly".into();done=true;break;}
        }}}
        if done{self.worker=None;}
        if let Some(path)=self.import_path.take(){self.visible=false;return Some(path);}
        if !self.visible{return None;}
        let mut visible=self.visible;let mut start=false;
        egui::Window::new(self.mode.title()).open(&mut visible).default_width(650.).show(ctx,|ui|{
            ui.add_enabled_ui(self.worker.is_none(),|ui|{
                if self.mode==Mode::Export{ui.label(format!("Project: {}",self.root.display()));}
                ui.label(if self.mode==Mode::Export{"Output package (must not exist)"}else{"VPROJ package"});
                ui.horizontal(|ui|{ui.add(egui::TextEdit::singleline(&mut self.package).desired_width(460.));if ui.button("Browse…").clicked(){
                    let dialog=rfd::FileDialog::new().add_filter("Veles Project",&["vproj"]);
                    let selected=if self.mode==Mode::Export{dialog.save_file()}else{dialog.pick_file()};
                    if let Some(path)=selected{self.package=path.display().to_string();if self.mode==Mode::Import{self.suggest_destination();}}
                }});
                if self.mode==Mode::Import {ui.label("New destination folder (must not exist)");ui.horizontal(|ui|{ui.add(egui::TextEdit::singleline(&mut self.destination).desired_width(460.));if ui.button("Suggest").clicked(){self.suggest_destination();}});}
                if self.mode==Mode::Export{ui.label("Project version");ui.text_edit_singleline(&mut self.version);ui.label("Minimum engine compatibility");ui.text_edit_singleline(&mut self.min_engine);}
                start=ui.add_enabled(!self.package.trim().is_empty()&&(self.mode!=Mode::Import||!self.destination.trim().is_empty()),egui::Button::new(self.mode.title())).clicked();
            });
            if let Some(p)=&self.progress{ui.add(egui::ProgressBar::new(p.completed as f32/p.total.max(1) as f32).text(format!("{} / {}",p.completed,p.total)));ui.label(&p.path);}
            if self.worker.is_some(){ui.spinner();}ui.label(&self.status);
        });
        // Do not close while a worker is writing a package or extracting a project.
        self.visible=visible||self.worker.is_some();
        if start{self.status="Working…".into();self.progress=None;let (tx,rx)=mpsc::channel();self.worker=Some(rx);
            let mode=self.mode;let root=self.root.clone();let path=PathBuf::from(&self.package);let dest=PathBuf::from(&self.destination);let version=self.version.clone();let min=self.min_engine.clone();
            thread::spawn(move||{let progress=|x|{let _=tx.send(Message::Progress(x));};let r=match mode{Mode::Import=>p::unpack_project(&path,&dest,progress),Mode::Export=>p::pack_project(&root,&path,&version,&min,progress),Mode::Verify=>p::verify_package(&path,progress)}.map_err(|e|e.to_string());let _=tx.send(Message::Done(r));});}
        if self.worker.is_some(){ctx.request_repaint_after(std::time::Duration::from_millis(100));}None
    }
}
