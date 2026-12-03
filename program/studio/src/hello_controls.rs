use crate::{
    label,
    live::{self, Action, AlarmEdit, DumpCheck},
    result_label, state_label, App, Tab,
};
use eframe::egui::{Context, ViewportCommand};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;

impl App {
    pub fn poll_hello(&mut self, ctx: &Context) {
        let Some(server) = &self.hello else { return };
        self.scanner.poll();
        let requests = server.pending();
        for (command, expires, reply) in requests {
            let result = if std::time::Instant::now() < expires {
                self.hello_action(&command, ctx)
            } else {
                Err("studio_unavailable")
            };
            let _ = reply.send(result);
        }
        if let Some(server) = &self.hello {
            server.update(self.hello_status());
        }
        if self.scanner.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(125));
        }
    }

    fn hello_action(&mut self, cmd: &Value, ctx: &Context) -> Result<(), &'static str> {
        let action = cmd["action"].as_str().ok_or("invalid_request")?;
        if action == "cancel" && self.busy() {
            self.cancel.store(true, Ordering::Relaxed);
            return Ok(());
        }
        if self.busy() || self.scanner.busy() || self.submission.is_some() {
            return Err("studio_busy");
        }
        if action == "scan" {
            self.scanner.begin_scan();
            return Ok(());
        }
        if action == "archive" {
            self.library_open = true;
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            return Ok(());
        }
        if action == "select" {
            let id = cmd["device"].as_str().ok_or("unknown_device")?;
            let target = self
                .scanner
                .rows()
                .iter()
                .find(|row| row.address == id)
                .cloned()
                .ok_or("unknown_device")?;
            if cmd["owned"] != true {
                return Err("ownership_required");
            }
            self.select(target);
            self.owned = true;
            self.start();
            return Ok(());
        }
        if !self.owned || self.device.is_none() {
            return Err("ownership_required");
        }
        match action {
            "read" => self.start(),
            "memory" => self.start_action(Action::FirmwareCheck),
            "heart" if self.can_edit() => self.start_action(Action::ReadHeart),
            "find" if self.can_edit() && cmd["confirmed"] == true => self.start_action(Action::FindWatch),
            "clock" if self.can_edit() && cmd["confirmed"] == true => {
                let year = cmd["year"].as_u64().and_then(|value| u16::try_from(value).ok()).ok_or("invalid_setting")?;
                let offset = cmd["offset"].as_i64().and_then(|value| i16::try_from(value).ok()).ok_or("invalid_setting")?;
                let byte = |key: &str| cmd[key].as_u64().and_then(|value| u8::try_from(value).ok()).ok_or("invalid_setting");
                let date_time = [byte("month")?, byte("day")?, byte("hour")?, byte("minute")?, byte("second")?];
                let payload = ls16_protocol_extended::clock_payload(year, date_time, offset).ok_or("invalid_setting")?;
                self.start_action(Action::Clock(payload));
            }
            "setting" if self.can_edit() => {
                let key = cmd["key"].as_str().ok_or("invalid_setting")?;
                let setting = live::SETTINGS
                    .into_iter()
                    .find(|s| s.key() == key)
                    .ok_or("invalid_setting")?;
                let value = cmd["value"]
                    .as_u64()
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or("invalid_setting")?;
                if !self.hello_choices(setting).contains(&value) || cmd["confirmed"] != true {
                    return Err("invalid_setting");
                }
                self.start_action(Action::Change(setting, value));
            }
            "alarm" if self.can_edit() => {
                let id = cmd["id"]
                    .as_u64()
                    .and_then(|v| u8::try_from(v).ok())
                    .ok_or("invalid_setting")?;
                let alarm = self
                    .alarms
                    .as_ref()
                    .and_then(|alarms| alarms.iter().find(|a| a.id == id))
                    .ok_or("alarm_list_incomplete")?;
                let edit = if let Some(on) = cmd["enabled"].as_bool() {
                    AlarmEdit::Enabled(on)
                } else {
                    let hour = cmd["hour"]
                        .as_u64()
                        .filter(|n| *n < 24)
                        .ok_or("invalid_setting")?;
                    let minute = cmd["minute"]
                        .as_u64()
                        .filter(|n| *n < 60)
                        .ok_or("invalid_setting")?;
                    if alarm.times.len() != 1 {
                        return Err("invalid_setting");
                    }
                    AlarmEdit::Time(hour as u8, minute as u8)
                };
                if cmd["confirmed"] != true {
                    return Err("invalid_setting");
                }
                self.start_action(Action::Alarm(id, edit));
            }
            "folder" => super::open_zip(self.saved.as_deref().ok_or("report_unavailable")?),
            "contribute" if self.full_read_ready && self.saved.is_some() => {
                self.library_open = false;
                self.tab = Tab::Advanced;
                self.share = true;
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            "publish_issue" if self.full_read_ready && self.saved.is_some() && self.submitted.is_none()
                && self.submission_error != Some("github_submission_uncertain") && cmd["confirmed"] == true => {
                let device = self.device.clone().ok_or("report_unavailable")?;
                let (tx, rx) = std::sync::mpsc::channel();
                self.submission = Some(rx);
                self.submission_error = None;
                self.share = false;
                live::submit_issue(device, self.fields.clone(), self.log.clone(), tx);
            }
            _ => return Err("action_unavailable"),
        }
        Ok(())
    }

    fn hello_choices(&self, setting: live::Setting) -> Vec<u32> {
        if setting == live::Setting::Watchface {
            match self.fields.get("watchface_ids") {
                Some(live::Reading::Ids(ids)) => ids.iter().copied().filter(|id| *id > 0).collect(),
                _ => Vec::new(),
            }
        } else {
            setting.choices().to_vec()
        }
    }

    fn hello_status(&self) -> Value {
        let devices: Vec<_> = self
            .scanner
            .rows()
            .iter()
            .map(
                |watch| json!({"id":watch.address,"model":watch.model,"recent":watch.seen_in_scan}),
            )
            .collect();
        let fields: Vec<_> = self
            .fields
            .iter()
            .map(
                |(&key, value)| json!({"key":key,"label":label(key),"value":super::display(value)}),
            )
            .collect();
        let settings: Vec<_> = live::SETTINGS.into_iter().map(|setting| {
            let key = setting.key();
            let choices: Vec<_> = self.hello_choices(setting).into_iter()
                .map(|value| json!({"value":value,"label":Self::choice_label(setting,value)})).collect();
            json!({"key":key,"label":label(key),"current":self.fields.get(key).and_then(|v|setting.value(v)),"choices":choices})
        }).collect();
        let alarms: Option<Vec<_>> = self.alarms.as_ref().map(|alarms| {
            alarms
                .iter()
                .map(|alarm| json!({"id":alarm.id,"times":alarm.times,"enabled":alarm.enabled}))
                .collect()
        });
        let (reads, valid, changes, unresolved) = live::summary(&self.log);
        let logs: Vec<_> = self.log.iter().rev().take(20).map(|row|
            json!({"ms":row.ms,"operation":label(row.operation),"result":result_label(row.result)})).collect();
        json!({
            "mode":"studio","connection":state_label(self.state),"message":self.notice.map(result_label),
            "device":self.device.as_ref().map(|device|device.model.as_str()), "devices":devices,
            "busy":self.busy()||self.scanner.busy()||self.submission.is_some(), "can_edit":self.can_edit(),
            "fields":fields,"settings":settings,"alarms":alarms,
            "memory":DumpCheck::from_fields(&self.fields).code(),"report":self.saved.is_some(),
            "contribute":self.full_read_ready&&self.saved.is_some(), "logs":logs,
            "archive_evidence":self.device.as_ref().map(|device|live::archive_evidence(device,&self.fields)),
            "issue_report":self.device.as_ref().filter(|_|self.full_read_ready&&self.saved.is_some())
                .map(|device|live::issue_report(device,&self.fields,&self.log)),
            "issue_url":self.submitted,"issue_error":self.submission_error.map(result_label),
            "issue_uncertain":self.submission_error==Some("github_submission_uncertain"),
            "summary":{"reads":reads,"valid":valid,"changes":changes,"unresolved":unresolved},
        })
    }
}
