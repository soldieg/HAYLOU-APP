use crate::{
    discovery::Found,
    i18n::tr,
    live::{Reading, State},
};
use eframe::egui;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::{mpsc, OnceLock},
    time::Duration,
};

const SOURCE: &str = "https://github.com/soldieg/HAYLOU-APP/blob/main/devices/";

fn fetch_public(url: &str, max: usize, seconds: u32) -> Result<Vec<u8>, &'static str> {
    use std::process::{Command, Stdio};
    // URLs are fixed public catalog references. No device name, address, token, or other identifier in requests.
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "--disable",
        "--silent",
        "--fail",
        "--max-time",
        &seconds.to_string(),
        "--connect-timeout",
        "5",
        "--max-filesize",
        &max.to_string(),
        "--proto",
        "=https",
        url,
    ])
    .stdin(Stdio::null())
    .stderr(Stdio::null())
    .stdout(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd.output().map_err(|_| "download_failed")?;
    if !out.status.success() || out.stdout.is_empty() || out.stdout.len() > max {
        return Err("download_failed");
    }
    Ok(out.stdout)
}
fn decode_png(bytes: &[u8]) -> Result<(egui::ColorImage, usize), &'static str> {
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || &bytes[12..16] != b"IHDR" {
        return Err("image_invalid");
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    if w == 0 || h == 0 || w > 4096 || h > 4096 || u64::from(w) * u64::from(h) > 8_388_608 {
        return Err("image_invalid");
    }
    let im = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|_| "image_invalid")?
        .to_rgba8();
    if im.dimensions() != (w, h) {
        return Err("image_invalid");
    }
    Ok((
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], im.as_raw()),
        bytes.len(),
    ))
}
fn catalog() -> &'static Value {
    static CATALOG: OnceLock<Value> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(include_str!("../evidence/DEVICE_REFERENCE_INDEX_V061.json"))
            .expect("public device catalog")
    })
}

fn reference(watch: &Found) -> Option<&'static Value> {
    let code = watch
        .model
        .rsplit_once(" (")
        .and_then(|(_, code)| code.strip_suffix(')'))?;
    catalog()["devices"]
        .as_array()?
        .iter()
        .find(|row| row["code"].as_str() == Some(code))
}

#[derive(Default)]
pub struct Card {
    pending: Option<mpsc::Receiver<Result<(egui::ColorImage, usize), &'static str>>>,
    texture: Option<egui::TextureHandle>,
}

impl Card {
    pub fn select(&mut self, watch: &Found) {
        *self = Self::default();
        if cfg!(test) {
            return;
        }
        let Some(url) = reference(watch)
            .and_then(|r| r["image"].as_str())
            .filter(|url| {
                url.strip_prefix("https://ls-app-file.haylou.com/device/")
                    .is_some_and(|path| {
                        !path.is_empty()
                            && !path.contains("..")
                            && path
                                .bytes()
                                .all(|c| c.is_ascii_alphanumeric() || b"_.-/% =".contains(&c))
                    })
            })
        else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(fetch_public(&url.replace(' ', "%20"), 8 * 1024 * 1024, 15).and_then(|b| decode_png(&b)));
        });
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        watch: &Found,
        state: State,
        fields: &BTreeMap<&'static str, Reading>,
    ) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    self.texture = result.ok().map(|(image, _)| {
                        ui.ctx().load_texture(
                            "unchanged_vendor_photo",
                            image,
                            egui::TextureOptions::LINEAR,
                        )
                    });
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint_after(Duration::from_millis(120))
                }
            }
        }
        let reference = reference(watch);
        let narrow = ui.available_width() < 400.0;
        ui.group(|ui| {
            if let Some(photo) = &self.texture {
                let size = photo.size_vec2();
                let factor = (ui.available_width().min(220.0) / size.x).min(205.0 / size.y);
                ui.vertical_centered(|ui| {
                    ui.image((photo.id(), size * factor));
                });
            } else if narrow {
                ui.vertical_centered(|ui| {
                    if self.pending.is_some() {
                        ui.spinner();
                    } else {
                        draw_watch(ui, reference.and_then(|r| r["shape"].as_str()));
                    }
                });
            }
            ui.heading(&watch.model);
            ui.label(super::state_label(state));
            for (label, keys) in [
                (tr("Modelo lido", "Model read"), ["model", "standard_model"]),
                (
                    tr("Firmware lido", "Firmware read"),
                    ["firmware", "standard_firmware"],
                ),
            ] {
                if let Some(value) = keys.iter().find_map(|k| fields.get(k)) {
                    ui.label(format!("{label} · {}", super::display(value)));
                }
            }
            if let Some(value) = fields.get("battery") {
                ui.label(format!(
                    "{} · {}",
                    tr("Bateria", "Battery"),
                    super::display(value)
                ));
            }
            if let Some(row) = reference {
                if let Some(resolution) = row["resolution"].as_str() {
                    ui.small(format!("{} · {resolution}", tr("Tela", "Display")));
                }
                if let Some(dossier) = row["dossier"].as_str() {
                    ui.hyperlink_to(
                        tr("Ficha pública", "Public dossier"),
                        format!("{SOURCE}{dossier}"),
                    );
                }
            }
        });
    }
}

fn draw_watch(ui: &mut egui::Ui, shape: Option<&str>) {
    use egui::{vec2, Color32, Rect, Stroke, StrokeKind};
    let (area, painter) = ui.allocate_painter(vec2(130.0, 155.0), egui::Sense::hover());
    let center = area.rect.center();
    let case = Rect::from_center_size(center, vec2(92.0, 96.0));
    painter.rect_filled(
        Rect::from_center_size(center, vec2(47.0, 147.0)),
        12,
        Color32::from_rgb(36, 39, 46),
    );
    let rounding = if shape == Some("SQUARE") { 21 } else { 46 };
    painter.rect(
        case,
        rounding,
        Color32::from_rgb(9, 10, 11),
        Stroke::new(2.0_f32, Color32::from_rgb(169, 174, 184)),
        StrokeKind::Inside,
    );
    painter.rect_stroke(
        case.shrink(7.0),
        (rounding - 5).max(4),
        Stroke::new(1.0_f32, Color32::from_rgb(82, 120, 170)),
        StrokeKind::Inside,
    );
    painter.circle_filled(center, 4.0, Color32::from_rgb(158, 200, 255));
    painter.rect_filled(
        Rect::from_center_size(center + vec2(47.0, -18.0), vec2(5.0, 13.0)),
        2,
        Color32::from_rgb(169, 174, 184),
    );
}
