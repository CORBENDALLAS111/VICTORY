#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use eframe::egui::{self, *};
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, process::{Child, Command}};
const GAMES: [&str; 3] = ["Grand Theft Auto VI", "Grand Theft Auto V Enhanced", "Red Dead Redemption 2"];
const MARKS: [&str; 3] = ["VI", "V", "RDR2"];
const PINK: Color32 = Color32::from_rgb(248,156,183);
const NAVY: Color32 = Color32::from_rgb(18,27,38);
const MUTED: Color32 = Color32::from_rgb(164,174,190);
const WHITE: Color32 = Color32::from_rgb(247,248,250);
const LINKS: [&str; 3] = ["https://www.rockstargames.com/newswire", "https://www.rockstargames.com/VI", "https://www.rockstargames.com/"];
const NEWS: [(&str, &str); 3] = [("ROCKSTAR NEWSWIRE", "Latest Rockstar news"), ("EXPLORE LEONIDA", "Discover Vice City"), ("COMMUNITY", "Official community resources")];
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Config { paths: [Option<PathBuf>; 3], launcher: Option<PathBuf>, selected: usize, artwork: Option<PathBuf> }
fn config_path() -> Option<PathBuf> { directories::ProjectDirs::from("com","Victory","Victory").map(|d| d.config_dir().join("settings.json")) }
fn read_config() -> Config { config_path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn save_config(c: &Config) -> Result<(), String> {
    let p=config_path().ok_or("No configuration directory")?;
    std::fs::create_dir_all(p.parent().ok_or("Invalid config path")?).map_err(|e|e.to_string())?;
    std::fs::write(p,serde_json::to_vec_pretty(c).map_err(|e|e.to_string())?).map_err(|e|e.to_string())
}
fn valid_exe(p: &Path) -> bool { p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) }
fn start(p: &Path) -> Result<Child, String> {
    if !valid_exe(p) { return Err("Select an existing, trusted Windows executable first.".into()); }
    let mut cmd=Command::new(p); if let Some(dir)=p.parent(){cmd.current_dir(dir);} cmd.spawn().map_err(|e|e.to_string())
}
fn texture(ctx:&Context,path:&Path,name:&str)->Option<TextureHandle>{
    let mut reader=image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits=image::Limits::default(); limits.max_image_width=Some(8192);limits.max_image_height=Some(8192);limits.max_alloc=Some(128*1024*1024);
    reader.limits(limits);
    let im=reader.decode().ok()?.thumbnail(1920,1200).to_rgba8();
    Some(ctx.load_texture(name,ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],im.as_raw()),TextureOptions::LINEAR))
}
#[derive(Clone,Copy,PartialEq)] enum Page { Games, News, Community, Settings, Downloads }
struct Victory { cfg:Config,page:Page,hero:Option<TextureHandle>,marks:[Option<TextureHandle>;3],brand:Option<TextureHandle>,vi_mark:Option<TextureHandle>,thumbs:[Option<TextureHandle>;3],child:Option<Child>,message:String,options:bool }
impl Victory{
    fn new(cc:&eframe::CreationContext<'_>)->Self{
        let mut cfg=read_config();cfg.selected=cfg.selected.min(2);
        let mut style=(*cc.egui_ctx.style()).clone();style.visuals=Visuals::dark();style.spacing.item_spacing=vec2(10.,8.);cc.egui_ctx.set_style(style);
        let hero=texture(&cc.egui_ctx,cfg.artwork.as_deref().unwrap_or(Path::new("assets/local/hero.jpg")),"hero");
        let thumbs=std::array::from_fn(|i|texture(&cc.egui_ctx,Path::new(&format!("assets/local/news-{i}.jpg")),&format!("news-{i}")));
        let marks=std::array::from_fn(|i|texture(&cc.egui_ctx,Path::new(["assets/local/game-vi.png","assets/local/game-v.png","assets/local/game-rdr2.png"][i]),&format!("mark-{i}")));let brand=texture(&cc.egui_ctx,Path::new("assets/local/wordmark.png"),"brand");let vi_mark=texture(&cc.egui_ctx,Path::new("assets/local/vi-mark.png"),"vi-mark");Self{cfg,page:Page::Games,hero,marks,brand,vi_mark,thumbs,child:None,message:String::new(),options:false}
    }
    fn save(&mut self){if let Err(e)=save_config(&self.cfg){self.message=e;}}
    fn browse_game(&mut self){if let Some(p)=rfd::FileDialog::new().add_filter("Windows executable",&["exe"]).pick_file(){self.cfg.paths[self.cfg.selected]=Some(p);self.save();}}
    fn play(&mut self){if self.child.is_some(){self.message="A game process is already running.".into();return;} if let Some(p)=self.cfg.paths[self.cfg.selected].clone(){match start(&p){Ok(c)=>{self.child=Some(c);self.message="Launch requested. Ownership is checked by the official client.".into();},Err(e)=>self.message=e}}else{self.browse_game();}}
    fn link(&mut self,url:&str){if let Err(e)=open::that(url){self.message=e.to_string();}}
    fn ready(&self)->bool{self.cfg.paths[self.cfg.selected].as_deref().is_some_and(valid_exe)}
}
fn label(ui:&mut Ui,p:Pos2,s:&str,size:f32,c:Color32){ui.painter().text(p,Align2::LEFT_CENTER,s,FontId::proportional(size),c);}
fn hit(ui:&mut Ui,r:Rect,id:&str,text:&str,size:f32,fg:Color32,bg:Color32)->Response{
    let response=ui.interact(r,Id::new(id),Sense::click());
    if bg!=Color32::TRANSPARENT{ui.painter().rect_filled(r,7.,if response.hovered(){bg.gamma_multiply(0.86)}else{bg});}
    else if response.hovered(){ui.painter().rect_filled(r,5.,Color32::from_white_alpha(18));}
    ui.painter().text(r.center(),Align2::CENTER_CENTER,text,FontId::proportional(size),fg);
    if response.hovered(){ui.ctx().set_cursor_icon(CursorIcon::PointingHand);} response
}
fn rect(x:f32,y:f32,w:f32,h:f32)->Rect{Rect::from_min_size(pos2(x,y),vec2(w.max(0.),h.max(0.)))}
fn cover(p:&Painter,t:&TextureHandle,r:Rect){
    let aspect=t.size_vec2().x/t.size_vec2().y;let target=r.width()/r.height();
    let(u,v)=if aspect>target{(target/aspect,1.)}else{(1.,aspect/target)};
    p.image(t.id(),r,Rect::from_center_size(pos2(0.5,0.5),vec2(u,v)),Color32::WHITE);
}
fn contain(p:&Painter,t:&TextureHandle,r:Rect){let sz=t.size_vec2();let scale=(r.width()/sz.x).min(r.height()/sz.y);p.image(t.id(),Rect::from_center_size(r.center(),sz*scale),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),Color32::WHITE);}
impl eframe::App for Victory{
fn update(&mut self,ctx:&Context,_frame:&mut eframe::Frame){
    if let Some(c)=self.child.as_mut(){match c.try_wait(){Ok(Some(_))=>{self.child=None;},Ok(None)=>ctx.request_repaint_after(std::time::Duration::from_secs(2)),Err(e)=>{self.message=e.to_string();self.child=None;}}}
    CentralPanel::default().frame(egui::Frame::NONE.fill(NAVY)).show(ctx,|ui|{
        let a=ui.max_rect();let(w,h)=(a.width(),a.height());let side=(w*0.164).clamp(195.,252.);let main=w-side;let pad=40.;
        ui.painter().rect_filled(a,0.,NAVY);
        if self.page==Page::Games&&self.cfg.selected==0{
            if let Some(t)=&self.hero{cover(ui.painter(),t,rect(side,0.,main,h*0.82));}
            let mut mesh=egui::epaint::Mesh::default();
            for(y,c)in[(0.,Color32::from_rgba_unmultiplied(13,25,40,35)),(h*0.49,Color32::TRANSPARENT),(h*0.81,Color32::from_rgba_unmultiplied(20,33,49,255)),(h,Color32::from_rgb(20,33,49))]{mesh.colored_vertex(pos2(side,y),c);mesh.colored_vertex(pos2(w,y),c);}
            for j in 0..3{let i=j*2;mesh.add_triangle(i,i+1,i+2);mesh.add_triangle(i+1,i+3,i+2);}ui.painter().add(Shape::mesh(mesh));
        }
        ui.painter().rect_filled(rect(0.,0.,side,h),0.,Color32::from_rgb(17,24,34));
        if let Some(t)=&self.brand { contain(ui.painter(),t,rect(35.,34.,130.,28.)); } else { label(ui,pos2(35.,48.),"VICTORY",25.,WHITE); }label(ui,pos2(28.,h*0.16),"L I B R A R Y",10.,MUTED);
        for i in 0..3{
            let y=h*0.183+i as f32*61.;let r=rect(0.,y,side,58.);let active=self.cfg.selected==i&&self.page==Page::Games;
            let response=ui.interact(r,Id::new(("game",i)),Sense::click());
            if active||response.hovered(){ui.painter().rect_filled(r,0.,Color32::from_rgb(27,36,49));}
            if active{ui.painter().rect_filled(rect(0.,y,4.,58.),2.,PINK);}
            if let Some(t)=&self.marks[i]{contain(ui.painter(),t,rect(32.,y+12.,38.,32.));}else{label(ui,pos2(32.,y+29.),MARKS[i],if i==2{14.}else{23.},WHITE);}
            let name=match i{1=>"Grand Theft Auto V\nEnhanced",2=>"Red Dead\nRedemption 2",_=>GAMES[i]};
            label(ui,pos2(76.,y+29.),name,13.,if active{WHITE}else{MUTED});
            if response.clicked(){self.cfg.selected=i;self.page=Page::Games;self.options=false;self.save();}
        }
        for(i,(p,n))in[(Page::Downloads,"Downloads"),(Page::Settings,"Settings")].into_iter().enumerate(){if hit(ui,rect(18.,h-188.+i as f32*46.,side-36.,40.),if p==Page::Settings{"sidebar-settings"}else{"sidebar-downloads"},n,14.,WHITE,Color32::TRANSPARENT).clicked(){self.page=p;}}
        ui.painter().line_segment([pos2(24.,h-91.),pos2(side-24.,h-91.)],Stroke::new(1.,Color32::from_white_alpha(25)));
        label(ui,pos2(28.,h-56.),"LOCAL PROFILE",13.,WHITE);label(ui,pos2(28.,h-34.),"Not signed in",11.,MUTED);
        let tabs=[(Page::Games,"GAMES"),(Page::News,"NEWSWIRE"),(Page::Community,"COMMUNITY"),(Page::Settings,"SETTINGS")];let mut x=side+pad;
        for(page,name)in tabs{let r=rect(x,17.,112.,40.);if hit(ui,r,name, name,13.,if self.page==page{WHITE}else{MUTED},Color32::TRANSPARENT).clicked(){self.page=page;}if self.page==page{ui.painter().rect_filled(rect(x+21.,54.,70.,2.),1.,PINK);}x+=117.;}
        let drag=rect(x,0.,(w-135.-x).max(0.),62.);if ui.interact(drag,Id::new("drag"),Sense::drag()).drag_started(){ctx.send_viewport_cmd(ViewportCommand::StartDrag);}
        if hit(ui,rect(w-132.,0.,44.,38.),"min","—",17.,WHITE,Color32::TRANSPARENT).clicked(){ctx.send_viewport_cmd(ViewportCommand::Minimized(true));}
        if hit(ui,rect(w-88.,0.,44.,38.),"max","□",17.,WHITE,Color32::TRANSPARENT).clicked(){let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));}
        if hit(ui,rect(w-44.,0.,44.,38.),"close","×",21.,WHITE,Color32::TRANSPARENT).clicked(){ctx.send_viewport_cmd(ViewportCommand::Close);}
        let left=side+pad;
        match self.page{
            Page::Games=>{
                let y=h*0.61;let logo_w=main*0.15;if let Some(t)=self.vi_mark.as_ref().filter(|_|self.cfg.selected==0){contain(ui.painter(),t,rect(left,y,logo_w,132.));}else{label(ui,pos2(left,y+62.),MARKS[self.cfg.selected],if self.cfg.selected==2{52.}else{112.},WHITE);}
                let tx=left+logo_w+20.;let ready=self.ready();
                label(ui,pos2(tx,y+5.),&GAMES[self.cfg.selected].to_uppercase(),13.,WHITE);label(ui,pos2(tx,y+44.),if ready{"Ready to play"}else{"Add to library"},38.,WHITE);
                if hit(ui,rect(tx,y+81.,150.,49.),"play",if ready{"▶  PLAY"}else{"LOCATE GAME"},16.,NAVY,PINK).clicked(){self.play();}
                if hit(ui,rect(tx+164.,y+81.,56.,50.),"options","···",25.,WHITE,Color32::from_rgb(50,66,85)).clicked(){self.options=!self.options;}
                label(ui,pos2(tx+235.,y+106.),if ready{"Local executable found"}else{"Not configured"},12.,MUTED);
                let ny=h*0.84;let cell=(main-2.*pad-32.)/3.;
                for i in 0..3{let xx=left+i as f32*(cell+16.);let tw=(cell*0.42).min(155.);let r=rect(xx,ny,tw,89.);if let Some(t)=&self.thumbs[i]{cover(ui.painter(),t,r);}else{ui.painter().rect_filled(r,4.,Color32::from_rgb(45,64,80));}let nx=xx+tw+13.;label(ui,pos2(nx,ny+12.),NEWS[i].0,10.,MUTED);let titles=["Latest Rockstar\nnews","Discover\nVice City","Official community\nresources"];label(ui,pos2(nx,ny+45.),titles[i],13.,WHITE);if ui.interact(rect(xx,ny,cell,100.),Id::new(("news",i)),Sense::click()).clicked(){self.link(LINKS[i]);}}
                if self.options{let r=rect(tx+164.,y+134.,170.,40.);if hit(ui,r,"browse","Change executable",13.,WHITE,NAVY).clicked(){self.browse_game();self.options=false;}}
            },
            Page::Settings=>{label(ui,pos2(left,120.),"Settings",36.,WHITE);
                if hit(ui,rect(left,160.,270.,45.),"set-path","Choose selected game executable",14.,WHITE,Color32::from_rgb(43,54,70)).clicked(){self.browse_game();}
                if hit(ui,rect(left,218.,270.,45.),"set-launcher","Choose official Rockstar Launcher",14.,WHITE,Color32::from_rgb(43,54,70)).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Executable",&["exe"]).pick_file(){self.cfg.launcher=Some(p);self.save();}}
                if hit(ui,rect(left,276.,270.,45.),"set-art","Choose local background image",14.,WHITE,Color32::from_rgb(43,54,70)).clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("Artwork",&["png","jpg","jpeg"]).pick_file(){if let Some(t)=texture(ctx,&p,"custom hero"){self.hero=Some(t);self.cfg.artwork=Some(p);self.save();}else{self.message="Unable to decode artwork.".into();}}}
            },
            Page::Downloads=>{label(ui,pos2(left,120.),"Downloads",36.,WHITE);label(ui,pos2(left,175.),"Installations and updates are handled by the official launcher.",16.,MUTED);if hit(ui,rect(left,210.,260.,45.),"official","Open Rockstar Games Launcher",14.,NAVY,PINK).clicked(){if let Some(p)=self.cfg.launcher.clone(){if let Err(e)=start(&p){self.message=e;}}else{self.page=Page::Settings;}}},
            Page::News|Page::Community=>{label(ui,pos2(left,120.),if self.page==Page::News{"Newswire"}else{"Community"},36.,WHITE);for i in 0..3{if hit(ui,rect(left,170.+i as f32*58.,300.,46.),NEWS[i].0,NEWS[i].0,14.,WHITE,Color32::from_rgb(43,54,70)).clicked(){self.link(LINKS[i]);}}}
        }
        if !self.message.is_empty(){label(ui,pos2(left,h-17.),&self.message,11.,WHITE);}
    });
}}
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions{viewport:ViewportBuilder::default().with_inner_size([1440.,900.]).with_min_inner_size([1200.,720.]).with_decorations(false).with_title("VICTORY"),renderer:eframe::Renderer::Wgpu,..Default::default()};
    eframe::run_native("VICTORY",options,Box::new(|cc|Ok(Box::new(Victory::new(cc)))))
}
#[cfg(test)]mod tests{use super::*;#[test]fn missing_file_rejected(){assert!(!valid_exe(Path::new("missing.exe")));}#[test]fn config_roundtrip(){let c=Config{selected:2,..Default::default()};let d:Config=serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();assert_eq!(d.selected,2);}}
