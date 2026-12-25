use eframe::egui;
struct Pearl{url:String,tabs:Vec<String>,sel:usize}
impl Default for Pearl{fn default()->Self{Self{url:"https://duckduckgo.com".into(),tabs:vec!["New Tab".into()],sel:0}}}
impl eframe::App for Pearl{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  egui::SidePanel::left("sidebar").default_width(248.0).show(ctx,|ui|{
   ui.heading("🦪 Pearl");
   ui.horizontal(|ui|{ui.button("‹");ui.button("›");ui.button("↻");if ui.button("+").clicked(){self.tabs.push("New Tab".into());}});
   ui.text_edit_singleline(&mut self.url); // URL in sidebar, no top bar
   for (i,t) in self.tabs.clone().iter().enumerate(){if ui.selectable_label(i==self.sel,t).clicked(){self.sel=i;}}
  });
  egui::CentralPanel::default().show(ctx,|ui|{ui.label("Gecko view goes here");ui.label(&self.url);});
 }
}
fn main()->eframe::Result{eframe::run_native("Pearl",Default::default(),Box::new(|_|Ok(Box::<Pearl>::default())))}

// Spaces + command bar (Cmd+T) next in sidebar
