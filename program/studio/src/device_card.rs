use crate::{discovery::Found, i18n::tr, live::{Reading, State}};
use eframe::egui;
use serde_json::Value;
use std::{collections::BTreeMap,sync::OnceLock};

const SOURCE: &str = "https://github.com/soldieg/HAYLOU-APP/blob/main/devices/";

#[derive(Default)]
pub struct Card;

impl Card {
    pub fn select(&mut self, _: &Found) {}

    pub fn draw(&self, ui: &mut egui::Ui, watch: &Found, state: State, fields: &BTreeMap<&'static str, Reading>) {
        static CATALOG: OnceLock<Value> = OnceLock::new();
        let catalog = CATALOG.get_or_init(|| serde_json::from_str(include_str!("../evidence/DEVICE_REFERENCE_INDEX_V061.json")).expect("public device catalog"));
        let code = watch.model.rsplit_once(" (").and_then(|(_, code)| code.strip_suffix(')'));
        let reference = code.and_then(|code| catalog["devices"].as_array()?.iter().find(|row| row["code"].as_str() == Some(code)));
        let narrow = ui.available_width() < 400.0;
        ui.group(|ui|{
            if narrow {
                ui.vertical_centered(|ui| draw_watch(ui, reference.and_then(|r|r["shape"].as_str())));
            }
            ui.heading(&watch.model);
            ui.label(super::state_label(state));
            for (label, keys) in [
                (tr("Modelo lido","Model read"), ["model", "standard_model"]),
                (tr("Firmware lido","Firmware read"), ["firmware", "standard_firmware"]),
            ] {
                if let Some(value) = keys.iter().find_map(|k| fields.get(k)) {
                    ui.label(format!("{label} · {}", super::display(value)));
                }
            }
            if let Some(value) = fields.get("battery") {
                ui.label(format!("{} · {}",tr("Bateria","Battery"),super::display(value)));
            }
            if let Some(row) = reference {
                if let Some(resolution) = row["resolution"].as_str() {
                    ui.small(format!("{} · {resolution}",tr("Tela","Display")));
                }
                if let Some(dossier) = row["dossier"].as_str() {
                    ui.hyperlink_to(tr("Ficha pública","Public dossier"),format!("{SOURCE}{dossier}"));
                }
            }
        });
    }
}

fn draw_watch(ui: &mut egui::Ui, shape: Option<&str>) {
    use egui::{vec2, Color32, Rect, Stroke, StrokeKind};
    let (area,painter) = ui.allocate_painter(vec2(130.0,155.0),egui::Sense::hover());
    let center=area.rect.center();
    let case=Rect::from_center_size(center,vec2(92.0,96.0));
    painter.rect_filled(Rect::from_center_size(center,vec2(47.0,147.0)),12,Color32::from_rgb(46,60,51));
    let rounding=if shape==Some("SQUARE"){21}else{46};
    painter.rect(case,rounding,Color32::from_rgb(22,30,26),Stroke::new(2.0_f32,Color32::from_rgb(145,161,149)),StrokeKind::Inside);
    painter.rect_stroke(case.shrink(7.0),(rounding-5).max(4),Stroke::new(1.0_f32,Color32::from_rgb(105,128,83)),StrokeKind::Inside);
    painter.circle_filled(center,4.0,Color32::from_rgb(216,247,142));
    painter.rect_filled(Rect::from_center_size(center+vec2(47.0,-18.0),vec2(5.0,13.0)),2,Color32::from_rgb(145,161,149));
}
