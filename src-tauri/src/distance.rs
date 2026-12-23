use crate::domain::{
    DistanceModel, DistanceSource, PowerMeasurement, Profile, SessionSummary, Telemetry,
};

const AIR_DENSITY_KG_M3: f64 = 1.225;
const DRAG_AREA_M2: f64 = 0.32;
const ROLLING_RESISTANCE: f64 = 0.004;
const DRIVETRAIN_EFFICIENCY: f64 = 0.97;
const GRAVITY_M_S2: f64 = 9.80665;
const MAX_SAMPLE_GAP_MS: i64 = 3_000;

#[derive(Debug, Clone, Copy)]
pub struct DistanceSettings {
    pub weight_kg: f32,
    pub model: DistanceModel,
}

#[cfg(test)]
impl DistanceSettings {
    pub fn legacy(weight_kg: f32) -> Self {
        Self {
            weight_kg,
            model: DistanceModel::Legacy,
        }
    }
}

impl From<&Profile> for DistanceSettings {
    fn from(profile: &Profile) -> Self {
        Self {
            weight_kg: profile.rider_weight_kg + profile.bike_weight_kg,
            model: DistanceModel::FlatRoadV1 {
                elevation_m: profile.virtual_elevation_m,
                rolling_resistance: profile.rolling_resistance,
                trainer_power_after_drivetrain: profile.trainer_power_after_drivetrain,
            },
        }
    }
}

impl From<&SessionSummary> for DistanceSettings {
    fn from(summary: &SessionSummary) -> Self {
        Self {
            weight_kg: summary.distance_weight_kg,
            model: summary.distance_model,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DistancePoint {
    pub speed_mps: Option<f64>,
    pub distance_meters: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DistanceEstimate {
    pub points: Vec<DistancePoint>,
    pub total_meters: f64,
    pub source: Option<DistanceSource>,
}

/// Folds samples into a running distance total. The live ride and the saved
/// session both go through this, so the number on screen while riding and the
/// number stored with the session come from one implementation.
#[derive(Debug, Clone)]
pub struct DistanceAccumulator {
    model: DistanceModel,
    rolling_force: f64,
    aerodynamic_factor: f64,
    previous: Option<(i64, f64, u32)>,
    meters: f64,
    used_trainer: bool,
    used_power: bool,
}

impl DistanceAccumulator {
    pub fn new(settings: DistanceSettings) -> Self {
        let mass_kg = f64::from(settings.weight_kg).clamp(33.0, 290.0);
        let (density, crr) = match settings.model {
            DistanceModel::Legacy => (AIR_DENSITY_KG_M3, ROLLING_RESISTANCE),
            DistanceModel::FlatRoadV1 {
                elevation_m,
                rolling_resistance,
                ..
            } => (
                AIR_DENSITY_KG_M3 * (1.0 - 0.0065 * elevation_m / 288.15).powf(4.25588),
                rolling_resistance,
            ),
        };
        Self {
            model: settings.model,
            rolling_force: crr * mass_kg * GRAVITY_M_S2,
            aerodynamic_factor: 0.5 * density * DRAG_AREA_M2,
            previous: None,
            meters: 0.0,
            used_trainer: false,
            used_power: false,
        }
    }

    /// Credit distance only between consecutive, valid samples on the same
    /// active segment. Missing power and pauses both break the integration.
    pub fn push(&mut self, sample: &Telemetry) -> Option<f64> {
        let uses_legacy_model = self.model == DistanceModel::Legacy;
        if !uses_legacy_model && sample.power_measurement == PowerMeasurement::Missing {
            self.previous = None;
            return None;
        }
        let trainer_speed = sample
            .speed_kph
            .filter(|speed| speed.is_finite() && *speed >= 0.0);
        let speed_mps = if let Some(speed) = trainer_speed.filter(|_| uses_legacy_model) {
            self.used_trainer = true;
            f64::from(speed) / 3.6
        } else {
            self.used_power = true;
            let after_drivetrain = matches!(
                self.model,
                DistanceModel::FlatRoadV1 {
                    trainer_power_after_drivetrain: true,
                    ..
                }
            ) && sample.power_measurement == PowerMeasurement::Trainer;
            let efficiency = if after_drivetrain {
                1.0
            } else {
                DRIVETRAIN_EFFICIENCY
            };
            speed_from_power(
                f64::from(sample.power_watts) * efficiency,
                self.rolling_force,
                self.aerodynamic_factor,
            )
        };
        if let Some((previous_timestamp, previous_speed, segment)) = self.previous
            && segment == sample.distance_segment
        {
            let delta_ms = sample.timestamp_ms - previous_timestamp;
            if (1..=MAX_SAMPLE_GAP_MS).contains(&delta_ms) {
                self.meters += (previous_speed + speed_mps) * 0.5 * (delta_ms as f64 / 1000.0);
            }
        }
        self.previous = Some((sample.timestamp_ms, speed_mps, sample.distance_segment));
        Some(speed_mps)
    }

    pub fn speed_kph_at(&self, now_ms: i64, distance_segment: u32) -> Option<f64> {
        self.previous
            .filter(|(timestamp, _, segment)| {
                *segment == distance_segment && now_ms - timestamp <= MAX_SAMPLE_GAP_MS
            })
            .map(|(_, speed, _)| speed * 3.6)
    }

    pub fn meters(&self) -> f64 {
        self.meters
    }

    pub fn source(&self) -> Option<DistanceSource> {
        match (self.used_trainer, self.used_power) {
            (true, true) => Some(DistanceSource::Mixed),
            (true, false) => Some(DistanceSource::Trainer),
            (false, true) => Some(DistanceSource::Power),
            (false, false) => None,
        }
    }
}

pub fn estimate_distance(samples: &[Telemetry], settings: DistanceSettings) -> DistanceEstimate {
    let mut accumulator = DistanceAccumulator::new(settings);
    let points = samples
        .iter()
        .map(|sample| DistancePoint {
            speed_mps: accumulator.push(sample),
            distance_meters: accumulator.meters(),
        })
        .collect();
    DistanceEstimate {
        points,
        total_meters: accumulator.meters(),
        source: accumulator.source(),
    }
}

fn speed_from_power(wheel_power: f64, rolling_force: f64, aerodynamic_factor: f64) -> f64 {
    if wheel_power == 0.0 {
        return 0.0;
    }
    let mut low: f64 = 0.0;
    let mut high: f64 = 40.0;
    for _ in 0..48 {
        let speed = (low + high) * 0.5;
        let required_power = aerodynamic_factor * speed.powi(3) + rolling_force * speed;
        if required_power < wheel_power {
            low = speed;
        } else {
            high = speed;
        }
    }
    (low + high) * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(timestamp_ms: i64, power_watts: u16, speed_kph: Option<f32>) -> Telemetry {
        Telemetry {
            timestamp_ms,
            power_watts,
            cadence_rpm: None,
            speed_kph,
            heart_rate_bpm: None,
            target_power_watts: None,
            ..Telemetry::default()
        }
    }

    #[test]
    fn integrates_trainer_speed_with_the_trapezoidal_rule() {
        let estimate = estimate_distance(
            &[
                sample(0, 200, Some(36.0)),
                sample(1_000, 200, Some(36.0)),
                sample(2_000, 200, Some(36.0)),
            ],
            DistanceSettings::legacy(84.0),
        );
        assert!((estimate.total_meters - 20.0).abs() < 0.001);
        assert_eq!(estimate.source, Some(DistanceSource::Trainer));
    }

    #[test]
    fn power_fallback_produces_a_reasonable_flat_road_speed() {
        let estimate = estimate_distance(
            &[sample(0, 200, None), sample(1_000, 200, None)],
            DistanceSettings::legacy(84.0),
        );
        let speed_kph = estimate.points[0].speed_mps.unwrap() * 3.6;
        assert!((28.0..=34.0).contains(&speed_kph), "{speed_kph}");
        assert!(estimate.total_meters > 7.0);
        assert_eq!(estimate.source, Some(DistanceSource::Power));
    }

    #[test]
    fn pause_sized_gaps_do_not_add_distance() {
        let estimate = estimate_distance(
            &[
                sample(0, 200, Some(36.0)),
                sample(1_000, 200, Some(36.0)),
                sample(61_000, 200, Some(36.0)),
                sample(62_000, 200, Some(36.0)),
            ],
            DistanceSettings::legacy(84.0),
        );
        assert!((estimate.total_meters - 20.0).abs() < 0.001);
    }

    #[test]
    fn reports_mixed_when_trainer_speed_appears_mid_ride() {
        let estimate = estimate_distance(
            &[sample(0, 200, None), sample(1_000, 200, Some(30.0))],
            DistanceSettings::legacy(84.0),
        );
        assert_eq!(estimate.source, Some(DistanceSource::Mixed));
    }

    #[test]
    fn denver_virtual_speed_uses_elevation_and_the_actual_power_source() {
        let mut profile = Profile {
            rider_weight_kg: (190.0 * 0.453_592_37) as f32,
            bike_weight_kg: (20.0 * 0.453_592_37) as f32,
            virtual_elevation_m: 5_280.0 * 0.3048,
            trainer_power_after_drivetrain: true,
            ..Profile::default()
        };
        let mut first = sample(0, 210, Some(19.3));
        first.power_measurement = PowerMeasurement::Trainer;
        let mut second = first.clone();
        second.timestamp_ms = 1_000;
        second.speed_kph = Some(48.3);
        let mut third = second.clone();
        third.timestamp_ms = 2_000;
        third.power_measurement = PowerMeasurement::Meter;
        let estimate = estimate_distance(&[first.clone(), second, third], (&profile).into());

        assert_eq!(estimate.source, Some(DistanceSource::Power));
        let trainer = estimate.points[0].speed_mps.unwrap();
        let meter = estimate.points[2].speed_mps.unwrap();
        assert!((trainer - 10.095_052).abs() < 0.000_01);
        assert_eq!(estimate.points[1].speed_mps, Some(trainer));
        assert!((meter - 9.979_133).abs() < 0.000_01);
        assert!((estimate.total_meters - (trainer + (trainer + meter) / 2.0)).abs() < 0.000_01);

        profile.virtual_elevation_m = 0.0;
        profile.trainer_power_after_drivetrain = false;
        let at_sea_level = estimate_distance(&[first], (&profile).into());
        assert!((at_sea_level.points[0].speed_mps.unwrap() - 9.502_775).abs() < 0.000_01);
    }

    #[test]
    fn virtual_distance_breaks_at_short_pauses_missing_power_and_long_gaps() {
        let mut missing = sample(3_000, 0, Some(30.0));
        missing.power_measurement = PowerMeasurement::Missing;
        let mut samples = [
            sample(0, 210, None),
            sample(1_000, 210, None),
            sample(1_500, 210, Some(30.0)),
            sample(2_500, 210, None),
            missing,
            sample(3_500, 210, None),
            sample(3_900, 0, Some(30.0)),
            sample(7_000, 210, None),
        ];
        for entry in &mut samples[2..] {
            entry.distance_segment = 1;
        }
        let settings = (&Profile::default()).into();
        let estimate = estimate_distance(&samples, settings);
        let speed = estimate.points[0].speed_mps.unwrap();

        assert_eq!(estimate.points[4].speed_mps, None);
        assert_eq!(estimate.points[6].speed_mps, Some(0.0));
        assert!((estimate.total_meters - 2.2 * speed).abs() < 0.000_01);
        let mut live = DistanceAccumulator::new(settings);
        for sample in &samples {
            live.push(sample);
        }
        assert_eq!(live.meters(), estimate.total_meters);
        assert_eq!(live.speed_kph_at(10_001, 1), None);
    }
}
