use crate::i18n::tr;
use eframe::egui;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Cursor, Read},
    path::Path,
    sync::{mpsc, OnceLock},
};

const MATRIX: &str = include_str!("../../../devices/OTA_ACQUISITION_MATRIX.json");
const HASHES: &str = include_str!("../evidence/ota_archive_hashes.json");
const DOSSIERS: &str = "https://github.com/soldieg/HAYLOU-APP/blob/main/devices/";
const PACKAGE_LIMIT: u64 = 64 * 1024 * 1024;
const EXPANSION_LIMIT: u64 = 192 * 1024 * 1024;

fn matrix() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(MATRIX).expect("embedded acquisition matrix"))
}

fn archive() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(HASHES).expect("embedded package fingerprints"))
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or("—")
}

fn app_name(row: &Value) -> &str {
    row["preferred_app_for_investigation"]
        .as_str()
        .and_then(|key| matrix()["apps"].get(key))
        .and_then(|app| app["name"].as_str())
        .unwrap_or_else(|| tr("App a confirmar", "App to be confirmed"))
}

fn status(code: &str) -> &str {
    match code {
        "acquired_model_corroborated" => tr("Modelo corroborado", "Model corroborated"),
        "acquired_version_association_only" => {
            tr("Associação pela versão", "Version association only")
        }
        "acquired_attribution_conflict" => tr("Identidade divergente", "Attribution conflict"),
        "not_acquired" => tr("Pacote pendente", "Package pending"),
        _ => tr("Sem modelo confirmado", "No confirmed model"),
    }
}

fn zip_members(bytes: &[u8]) -> Result<Vec<Value>, &'static str> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "zip_invalid")?;
    if zip.len() > 512 {
        return Err("limit");
    }
    let mut remaining = EXPANSION_LIMIT;
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).map_err(|_| "zip_invalid")?;
        if file.enclosed_name().is_none() || file.is_symlink() {
            return Err("zip_invalid");
        }
        if file.is_dir() {
            continue;
        }
        let size = file.size();
        remaining = remaining.checked_sub(size).ok_or("limit")?;
        let read = io::copy(&mut (&mut file).take(size + 1), &mut io::sink())
            .map_err(|_| "zip_invalid")?;
        if read != size {
            return Err("zip_invalid");
        }
        entries.push(json!({"name":file.name(),"bytes":size}));
    }
    if entries.is_empty() {
        return Err("zip_invalid");
    }
    Ok(entries)
}

fn inspect_bytes(bytes: &[u8]) -> Result<Value, &'static str> {
    if bytes.is_empty() {
        return Err("empty");
    }
    let sha = format!("{:x}", Sha256::digest(bytes));
    let known = archive()["files"].as_array().unwrap().iter().find(|item| {
        item["sha256"].as_str() == Some(&sha) && item["bytes"].as_u64() == Some(bytes.len() as u64)
    });
    let (format, integrity, members) =
        if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
            ("ZIP", "zip_crc_checked", zip_members(bytes)?)
        } else if bytes.starts_with(b"Rar!\x1a\x07\x01\x00") {
            ("RAR5", "header_only", vec![])
        } else if bytes.starts_with(b"Rar!\x1a\x07\x00") {
            ("RAR4", "header_only", vec![])
        } else if known.is_some_and(|item| item["format"] == "BIN") {
            ("BIN", "known_binary", vec![])
        } else {
            ("unknown", "unclassified", vec![])
        };
    let dossier = known
        .and_then(|item| item["dossier"].as_str())
        .and_then(|name| {
            matrix()["dossiers"]
                .as_array()?
                .iter()
                .find(|row| row["dossier"].as_str() == Some(name))
        });
    Ok(
        json!({"format":format,"bytes":bytes.len(),"sha256":sha,"integrity":integrity,
        "files":members,"archive_match":known,"dossier":dossier,"physical_flash_dump":false}),
    )
}

pub fn inspect(path: &Path) -> Result<Value, &'static str> {
    let file = File::open(path).map_err(|_| "read_failed")?;
    let metadata = file.metadata().map_err(|_| "read_failed")?;
    if !metadata.is_file() || metadata.len() > PACKAGE_LIMIT {
        return Err("limit");
    }
    let mut bytes = Vec::new();
    file.take(PACKAGE_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "read_failed")?;
    if bytes.len() as u64 > PACKAGE_LIMIT {
        return Err("limit");
    }
    inspect_bytes(&bytes)
}

fn error(code: &str) -> &str {
    match code {
        "zip_invalid" => tr("ZIP inválido, ilegível ou com falha de integridade.", "Invalid ZIP, unreadable member or integrity failure."),
        "limit" => tr("Limite do inspetor excedido (64 MiB de entrada, 192 MiB expandidos, 512 entradas ZIP).",
                      "Inspector limit exceeded (64 MiB input, 192 MiB expanded, 512 ZIP entries)."),
        "empty" => tr("O arquivo está vazio.", "The file is empty."),
        _ => tr("O arquivo local não pôde ser lido.", "Could not read the local file."),
    }
}

#[derive(Default)]
pub struct Panel {
    query: String,
    path: String,
    result: Option<Result<Value, &'static str>>,
    pending: Option<mpsc::Receiver<Result<Value, &'static str>>>,
}

impl Panel {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let rows = matrix()["dossiers"].as_array().unwrap();
        let count = |code| rows.iter().filter(|row| row["ota_status"] == code).count();
        ui.heading(tr(
            "Acervo e rotas de firmware",
            "Firmware archive and routes",
        ));
        ui.label(format!(
            "{} {}/{} · {} {} · {} {}",
            tr("Com pacote associado", "With associated package"),
            count("acquired_model_corroborated") + count("acquired_version_association_only"),
            rows.len(),
            tr("Somente pela versão", "Version only"),
            count("acquired_version_association_only"),
            tr("Identidade divergente", "Attribution conflict"),
            count("acquired_attribution_conflict"),
        ));
        ui.label(tr(
            "Leitura integral da flash validada: 0 dispositivos.",
            "Verified full flash readback: 0 devices.",
        ));
        ui.separator();
        ui.strong(tr("Inspecionar arquivo local", "Inspect local file"));
        ui.small(tr("Arraste um arquivo ou cole o caminho. A inspeção calcula o SHA-256 e confere o acervo.", "Drop a file or paste its path. Inspection calculates SHA-256 and checks the archive."));
        let dropped = ui
            .ctx()
            .input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        let start = dropped.is_some();
        if let Some(path) = dropped {
            self.path = path.display().to_string();
        }
        let mut submit = false;
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(465.0));
            submit = ui
                .add_enabled(
                    self.pending.is_none() && !self.path.trim().is_empty(),
                    egui::Button::new(tr("Inspecionar", "Inspect")),
                )
                .clicked();
        });
        if (start || submit) && self.pending.is_none() {
            let path = std::path::PathBuf::from(self.path.trim().trim_matches('"'));
            let ctx = ui.ctx().clone();
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            self.result = None;
            std::thread::spawn(move || {
                let _ = tx.send(inspect(&path));
                ctx.request_repaint();
            });
        }
        if let Some(rx) = &self.pending {
            let ready = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("read_failed")),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = ready {
                self.pending = None;
                self.result = Some(result);
            } else {
                ui.spinner();
            }
        }
        if let Some(result) = &self.result {
            match result {
                Ok(report) => show_inspection(ui, report),
                Err(code) => {
                    ui.colored_label(egui::Color32::YELLOW, error(code));
                }
            }
        }
        ui.separator();
        ui.label(tr("Pesquisar modelo ou aplicativo", "Search model or app"));
        ui.text_edit_singleline(&mut self.query);
        let needle = self.query.trim().to_lowercase();
        for row in rows {
            let app = app_name(row);
            let model = text(row, "model_labels");
            let name = text(row, "name");
            if !format!("{model} {name} {app}")
                .to_lowercase()
                .contains(&needle)
            {
                continue;
            }
            ui.push_id(text(row, "dossier"), |ui| {
                ui.collapsing(format!("{name} · {model} · {app}"), |ui| {
                    ui.strong(status(text(row, "ota_status")));
                    ui.label(text(row, "version_evidence"));
                    ui.label(text(row, "notes"));
                    ui.hyperlink_to(
                        tr("Dossiê e fontes", "Dossier and sources"),
                        format!("{DOSSIERS}{}", text(row, "dossier")),
                    );
                    for package in archive()["files"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|package| package["dossier"] == row["dossier"])
                    {
                        ui.small(format!(
                            "{} · {} · {} bytes",
                            text(package, "filename"),
                            text(package, "format"),
                            package["bytes"]
                        ));
                    }
                });
            });
        }
    }
}

fn show_inspection(ui: &mut egui::Ui, report: &Value) {
    ui.label(format!(
        "{} · {} bytes",
        text(report, "format"),
        report["bytes"]
    ));
    ui.monospace(text(report, "sha256"));
    let item = &report["archive_match"];
    if item.is_null() {
        ui.label(tr(
            "Arquivo sem correspondência de hash no acervo.",
            "No matching archive hash.",
        ));
    } else {
        ui.label(format!(
            "{} · {} · {}",
            text(item, "filename"),
            text(item, "version"),
            status(text(&report["dossier"], "ota_status"))
        ));
    }
    match text(report, "integrity") {
        "zip_crc_checked" => {
            ui.collapsing(
                tr(
                    "Arquivos no ZIP · CRC conferido",
                    "Files in ZIP · CRC checked",
                ),
                |ui| {
                    for member in report["files"].as_array().unwrap() {
                        ui.label(format!(
                            "{} · {} bytes",
                            text(member, "name"),
                            member["bytes"]
                        ));
                    }
                },
            );
        }
        "header_only" => {
            ui.small(tr(
                "Cabeçalho RAR reconhecido. Conteúdo interno não inspecionado.",
                "RAR header recognized. Archive members were not inspected.",
            ));
        }
        _ => (),
    }
    ui.small(tr(
        "Esta inspeção local não verifica a assinatura do fabricante.",
        "Local inspection does not verify a manufacturer signature.",
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_keeps_version_only_and_attribution_conflict_distinct() {
        let rows = matrix()["dossiers"].as_array().unwrap();
        let count = |code| rows.iter().filter(|r| r["ota_status"] == code).count();
        assert_eq!(rows.len(), 41);
        assert_eq!(count("acquired_model_corroborated"), 7);
        assert_eq!(count("acquired_version_association_only"), 1);
        assert_eq!(count("acquired_attribution_conflict"), 1);
        assert!(rows
            .iter()
            .all(|r| r["physical_flash_dump_validated"] == false));
    }

    #[test]
    fn dossier_with_no_known_app_has_a_display_label() {
        let rows = matrix()["dossiers"].as_array().unwrap();
        let fallback = tr("App a confirmar", "App to be confirmed");
        assert_eq!(
            rows.iter().filter(|row| app_name(row) == fallback).count(),
            2
        );
    }

    #[test]
    fn magic_overrides_filename_and_non_matching_bytes_are_unclassified() {
        let rar = inspect_bytes(b"Rar!\x1a\x07\x01\x00bytes").unwrap();
        assert_eq!(rar["format"], "RAR5");
        assert!(rar["archive_match"].is_null());
        assert_eq!(inspect_bytes(b"unrelated").unwrap()["format"], "unknown");
        assert_eq!(inspect_bytes(b"PK\x03\x04invalid"), Err("zip_invalid"));
    }
}
