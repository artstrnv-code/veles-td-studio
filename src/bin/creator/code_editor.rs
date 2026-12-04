//! Lightweight syntax coloring and a searchable reference for the shipped Lua API.
use eframe::egui::{self, Color32, FontId, TextFormat, text::LayoutJob};
use pvz2_engine::creator::{entity_edit, lua_reference};
use std::path::Path;

pub fn validate(path:&Path,source:&str)->Result<(),String>{
    if path.extension().and_then(|e|e.to_str())==Some("lua") {
        entity_edit::validate_lua(source,&path.display().to_string()).map_err(|e|e.to_string())?;
        entity_edit::component_defaults(source).map(|_|()).map_err(|e|e.to_string())
    }else{
        toml::from_str::<toml::Table>(source).map(|_|()).map_err(|e|e.to_string())
    }
}

/// Small lexical highlighter, not a parser. The actual validators are Lua/TOML.
/// Each token is emitted verbatim, including whitespace and UTF-8 characters.
pub fn highlight(source:&str,lua:bool,dark:bool)->LayoutJob{
    let mut job=LayoutJob::default();
    let plain=if dark{Color32::from_gray(220)}else{Color32::from_gray(35)};
    let keyword=if dark{Color32::from_rgb(130,180,240)}else{Color32::from_rgb(20,65,150)};
    let comment=if dark{Color32::from_rgb(125,165,120)}else{Color32::from_rgb(45,105,50)};
    let string=if dark{Color32::from_rgb(226,178,121)}else{Color32::from_rgb(146,72,15)};
    let number=if dark{Color32::from_rgb(175,210,165)}else{Color32::from_rgb(85,40,145)};
    let mut offset=0;
    while offset<source.len(){
        let rest=&source[offset..];let ch=rest.chars().next().unwrap();let mut end=ch.len_utf8();let color;
        if (lua&&rest.starts_with("--"))||(!lua&&ch=='#') {end=rest.find('\n').unwrap_or(rest.len());color=comment;}
        else if ch=='"'||ch=='\''{
            let mut escaped=false;
            for (i,c) in rest.char_indices().skip(1){if c=='\n'{break;}end=i+c.len_utf8();if c==ch&&!escaped{break;}if c=='\\'&&!escaped&& (lua||ch=='"'){escaped=true;}else{escaped=false;}}
            color=string;
        }else if ch.is_ascii_digit(){for(i,c)in rest.char_indices().skip(1){if !c.is_ascii_alphanumeric()&&c!='.'&&c!='_'{break;}end=i+c.len_utf8();}color=number;}
        else if ch.is_alphabetic()||ch=='_'{
            for(i,c)in rest.char_indices().skip(1){if !c.is_alphanumeric()&&c!='_'{break;}end=i+c.len_utf8();}
            let word=&rest[..end];color=if matches!(word,"true"|"false"|"nil")|| (lua&&matches!(word,"and"|"break"|"do"|"else"|"elseif"|"end"|"for"|"function"|"goto"|"if"|"in"|"local"|"not"|"or"|"repeat"|"return"|"then"|"until"|"while"|"engine"))||(!lua&&rest[end..].trim_start().starts_with('=')){keyword}else{plain};
        }else{color=if !lua&&matches!(ch,'['|']'){keyword}else{plain};}
        job.append(&rest[..end],0.0,TextFormat{font_id:FontId::monospace(13.0),color,..Default::default()});offset+=end;
    }
    job
}

pub fn reference_ui(ui:&mut egui::Ui,query:&mut String){
    ui.label("Search Lua API signatures");ui.text_edit_singleline(query);
    ui.small("Writes are queued; object_state, scene_state and state_get read committed snapshots. Optional arguments may be nil. See project documentation for complete behavior.");
    ui.monospace("return function(id, params) ... end");
    ui.small("Hooks: on_spawn, on_update, on_death, on_despawn, on_animation, on_interaction. ctx includes id/tick/dt for lifecycle hooks; animation events include name/frame/payload.");
    let needle=query.to_lowercase();
    for (name,signature) in lua_reference::FUNCTIONS{if signature.to_lowercase().contains(&needle){ui.horizontal_wrapped(|ui|{ui.monospace(*signature);if ui.small_button("Copy").clicked(){ui.ctx().copy_text((*signature).to_owned());}ui.label(help(name));});}}
}
fn help(name:&str)->&'static str{match name{
    "set_collider"=>"AABB half width/height in world units; sensor selects trigger behavior.",
    "set_animation_state"=>"Select a logical state from the PAM catalog.",
    "play_animation"=>"Play a named animation clip.",
    "fire_projectile"=>"Launch a projectile from an object.",
    "deal_damage_from"=>"Damage a target with an explicit source.",
    "scene_credit"=>"Credit a declared scene resource.",
    "state_get"=>"Read saved script data; ID 0 = scene.",
    "state_set"=>"Write saved script data; nil removes the value.",
    "despawn"=>"Remove an object from the world.",
    "placement_place"=>"Reserve cells for an existing object.",
    "on"=>"Register a global event callback.",
    _=>"",
}}
