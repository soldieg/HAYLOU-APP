use ls16_power_lab_h012::{Error, Exposure, Profile};

pub fn run_profiles() -> Result<Vec<(Profile, Exposure)>, Error> {
    Profile::ALL
        .into_iter()
        .map(|profile| ls16_power_lab_h012::simulate(profile).map(|exposure| (profile, exposure)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_profiles_preserve_h012_workload_and_lease_outcomes() {
        let actual: Vec<_> = run_profiles()
            .unwrap()
            .into_iter()
            .map(|(profile, e)| {
                assert_eq!(
                    (
                        e.elapsed_s,
                        e.button_events,
                        e.wrist_events,
                        e.alert_events,
                        e.sensor_workload_markers
                    ),
                    (120, 2, 2, 2, 2)
                );
                (
                    profile,
                    e.display_logical_s,
                    e.brightness_percent_seconds,
                    e.connected_logical_s,
                    e.temporary_access_s,
                    e.queries,
                    e.basic_queries,
                    e.extended_queries,
                )
            })
            .collect();
        assert_eq!(
            actual,
            [
                (Profile::Normal, 20, 1200, 0, 0, 0, 0, 0),
                (Profile::Economy, 10, 200, 0, 0, 0, 0, 0),
                (Profile::Headless, 0, 0, 0, 0, 0, 0, 0),
                (Profile::Monitoring, 10, 200, 120, 0, 6, 6, 0),
                (Profile::FullAccess, 10, 200, 120, 30, 8, 3, 5),
                (Profile::Development, 10, 200, 120, 60, 9, 3, 6),
            ]
        );
    }
}
