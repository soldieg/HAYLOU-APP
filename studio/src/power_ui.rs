use eframe::egui::{self, Ui};
use ls16_power_lab_h012::{Error, Exposure, Profile};
use ls16_studio::h012::run_profiles;

#[derive(Default)]
pub struct Panel {
    results: Option<Result<Vec<(Profile, Exposure)>, Error>>,
}

impl Panel {
    pub fn run(&mut self) {
        self.results = Some(run_profiles());
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        ui.heading("Power Lab");
        ui.label(crate::i18n::tr("Simulação H012 de 120 s por perfil. Sem medições elétricas ou estimativas de autonomia.","120 s H012 simulation per profile. No electrical measurements or battery-life estimates."));
        if ui.button(crate::i18n::tr("Simular seis perfis","Simulate six profiles")).clicked() {
            self.run();
        }

        let rows = match &self.results {
            None => return,
            Some(Ok(rows)) => rows,
            Some(Err(err)) => {
                ui.label((if crate::i18n::english(){format!("Simulation failed: {err:?}")}else{format!("Falha na simulação: {err:?}")}));
                return;
            }
        };
        ui.add_space(8.0);
        egui::Grid::new("h012_profiles")
            .striped(true)
            .show(ui, |ui| {
                for title in [
                    crate::i18n::tr("Perfil","Profile"),
                    crate::i18n::tr("Tela (s)","Display (s)"),
                    crate::i18n::tr("Brilho (%·s)","Brightness (%·s)"),
                    crate::i18n::tr("Conexão (s)","Connection (s)"),
                    crate::i18n::tr("Acesso (s)","Access (s)"),
                    "GETs",
                ] {
                    ui.strong(title);
                }
                ui.end_row();
                for (profile, exposure) in rows {
                    ui.label(match profile {
                        Profile::Normal => "Normal",
                        Profile::Economy => crate::i18n::tr("Economia","Economy"),
                        Profile::Headless => "Headless",
                        Profile::Monitoring => crate::i18n::tr("Monitoramento","Monitoring"),
                        Profile::FullAccess => crate::i18n::tr("Acesso temporário","Temporary access"),
                        Profile::Development => "Desenvolvimento",
                    });
                    for value in [
                        exposure.display_logical_s,
                        exposure.brightness_percent_seconds,
                        exposure.connected_logical_s,
                        exposure.temporary_access_s,
                        u64::from(exposure.queries),
                    ] {
                        ui.monospace(value.to_string());
                    }
                    ui.end_row();
                }
            });
        ui.add_space(8.0);
        ui.label(crate::i18n::tr("Tela e brilho representam exposição lógica. Headless suprime a tela do modelo.","Display and brightness represent logical exposure. Headless suppresses the model display."));
        ui.label(crate::i18n::tr("Acesso temporário encerra por cancelamento aos 30 s ou por expiração aos 60 s no cenário de desenvolvimento.","Temporary access ends by cancellation at 30 s or expiry at 60 s in the development scenario."));
        ui.label(crate::i18n::tr("O cenário usa um periférico virtual separado do relógio exibido no Studio.","The scenario uses a virtual peripheral separate from the watch shown in Studio."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{App, Tab};
    use std::path::Path;

    #[test]
    fn policy_run_preserves_disconnected_snapshot() {
        let mut app = App::new(Path::new("."), false);
        app.c.display(true).unwrap();
        let snapshot = app.c.studio.snapshot_bytes().unwrap();
        let log = app.c.log.clone();
        app.tab = Tab::Power;
        app.power.run();

        let ctx = egui::Context::default();
        assert!(!ctx
            .run(egui::RawInput::default(), |ctx| app.draw(ctx))
            .shapes
            .is_empty());
        assert_eq!(
            app.power.results.as_ref().unwrap().as_ref().unwrap().len(),
            6
        );
        assert_eq!(app.c.studio.snapshot_bytes().unwrap(), snapshot);
        assert_eq!(app.c.log, log);
        assert!(!app.c.connected() && !app.physical_mode && !app.physical.busy());
    }

    #[test]
    fn policy_run_preserves_active_twin_lease_and_clock() {
        let mut app = App::new(Path::new("."), false);
        app.c.connect().unwrap();
        app.c.access(60, true).unwrap();
        let settings = app.c.studio.settings().unwrap();
        let log = app.c.log.clone();
        let clock = app.c.studio.device().now();
        let lease = app.c.access_remaining();
        let profile = app.c.studio.device().profile();

        app.power.run();
        app.power.run();

        assert_eq!(app.c.studio.device().now(), clock);
        assert_eq!(app.c.access_remaining(), lease);
        assert_eq!(app.c.studio.device().profile(), profile);
        assert_eq!(app.c.studio.settings().unwrap(), settings);
        assert_eq!(app.c.log, log);
        assert!(app.c.connected() && !app.physical_mode && !app.physical.busy());
    }
}
