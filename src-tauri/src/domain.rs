use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub ftp_watts: u16,
    pub max_power_watts: u16,
    pub max_heart_rate_bpm: u16,
    pub rider_weight_kg: f32,
    pub bike_weight_kg: f32,
    #[serde(default)]
    pub virtual_elevation_m: f64,
    #[serde(default = "default_rolling_resistance")]
    pub rolling_resistance: f64,
    #[serde(default)]
    pub trainer_power_after_drivetrain: bool,
    pub weight_unit: WeightUnit,
    pub distance_unit: DistanceUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeightUnit {
    Kg,
    Lb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DistanceUnit {
    Km,
    Mi,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Rider".into(),
            ftp_watts: 200,
            max_power_watts: 800,
            max_heart_rate_bpm: 190,
            rider_weight_kg: 75.0,
            bike_weight_kg: 9.0,
            virtual_elevation_m: 0.0,
            rolling_resistance: default_rolling_resistance(),
            trainer_power_after_drivetrain: false,
            weight_unit: WeightUnit::Kg,
            distance_unit: DistanceUnit::Km,
        }
    }
}

fn default_rolling_resistance() -> f64 {
    0.004
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workout {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    /// One-word provenance shown on the card: `local`, `zwo` (file import)
    /// or `intervals` (mirrored from the Intervals.icu library).
    pub source: String,
    pub version: u32,
    pub steps: Vec<WorkoutStep>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Set only on mirrored workouts; payloads saved before it existed load
    /// as `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<WorkoutOrigin>,
}

/// Where a mirrored workout came from and what the sync needs to keep it
/// current. `source` stays the discriminator; this carries only what is new.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkoutOrigin {
    /// Intervals.icu workout id.
    pub external_id: i64,
    pub folder_id: Option<i64>,
    /// Folder or plan name at the last sync, for the library badge.
    pub folder: Option<String>,
    /// Intervals.icu `updated` stamp; a sync re-fetches only when it changes.
    pub updated: String,
    /// Intervals.icu's estimated training load, kept for ride-to-target-load.
    pub planned_load: Option<u16>,
}

impl WorkoutOrigin {
    /// The `workouts.external_id` column value: provider-qualified so a
    /// second provider can share the column later.
    pub fn external_key(&self) -> String {
        format!("intervals:{}", self.external_id)
    }
}

/// One planned workout from the Intervals.icu calendar, cached locally so
/// the home screen works offline. A dated instance, not a library item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedWorkout {
    /// Intervals.icu event id.
    pub event_id: i64,
    /// Stable per event (UUID v5 of the event id), so the id the UI holds
    /// survives a re-sync and ride history keeps pointing at the same plan.
    pub workout_id: Uuid,
    /// The athlete's local date the workout is planned for.
    pub date: NaiveDate,
    pub name: String,
    pub description: String,
    pub activity_type: String,
    /// Intervals.icu's estimated training load, kept for ride-to-target-load.
    pub planned_load: Option<u16>,
    pub duration_seconds: Option<u32>,
    /// The structure, when Intervals.icu supplied a ZWO we could read.
    pub workout: Option<Workout>,
    /// Why the structure is missing although Intervals.icu sent one.
    pub parse_error: Option<String>,
    pub updated: Option<String>,
    pub fetched_at: DateTime<Utc>,
}

impl Workout {
    pub fn new(name: impl Into<String>, steps: Vec<WorkoutStep>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            description: String::new(),
            source: "local".into(),
            version: 1,
            steps,
            created_at: now,
            updated_at: now,
            origin: None,
        }
    }

    /// Mirrored from another service: read-only locally.
    pub fn is_mirrored(&self) -> bool {
        self.origin.is_some()
    }

    pub fn duration_seconds(&self) -> u32 {
        self.steps.iter().map(WorkoutStep::duration_seconds).sum()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Workout name is required".into());
        }
        if self.steps.is_empty() {
            return Err("Add at least one workout step".into());
        }
        if self.duration_seconds() > 6 * 60 * 60 {
            return Err("Workout cannot exceed six hours".into());
        }
        for step in &self.steps {
            step.validate()?;
        }
        Ok(())
    }

    pub fn compile(&self, ftp: u16) -> Vec<Interval> {
        let mut intervals = Vec::new();
        for step in &self.steps {
            step.compile(ftp, &mut intervals);
        }
        intervals
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum WorkoutStep {
    Steady {
        // `alias` keeps workouts saved by pre-camelCase builds loadable.
        #[serde(alias = "duration_seconds")]
        duration_seconds: u32,
        target: PowerTarget,
    },
    Ramp {
        #[serde(alias = "duration_seconds")]
        duration_seconds: u32,
        start: PowerTarget,
        end: PowerTarget,
    },
    FreeRide {
        #[serde(alias = "duration_seconds")]
        duration_seconds: u32,
    },
    Repeat {
        repetitions: u8,
        steps: Vec<WorkoutStep>,
    },
}

impl WorkoutStep {
    pub fn duration_seconds(&self) -> u32 {
        match self {
            Self::Steady {
                duration_seconds, ..
            }
            | Self::Ramp {
                duration_seconds, ..
            }
            | Self::FreeRide { duration_seconds } => *duration_seconds,
            Self::Repeat { repetitions, steps } => {
                u32::from(*repetitions)
                    * steps.iter().map(WorkoutStep::duration_seconds).sum::<u32>()
            }
        }
    }

    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Steady {
                duration_seconds,
                target,
            } => {
                validate_duration(*duration_seconds)?;
                target.validate()
            }
            Self::Ramp {
                duration_seconds,
                start,
                end,
            } => {
                validate_duration(*duration_seconds)?;
                start.validate()?;
                end.validate()
            }
            Self::FreeRide { duration_seconds } => validate_duration(*duration_seconds),
            Self::Repeat { repetitions, steps } => {
                if *repetitions < 2 || *repetitions > 20 {
                    return Err("Repeats must be between 2 and 20".into());
                }
                if steps.is_empty() {
                    return Err("A repeat group cannot be empty".into());
                }
                for step in steps {
                    step.validate()?;
                }
                Ok(())
            }
        }
    }

    fn compile(&self, ftp: u16, output: &mut Vec<Interval>) {
        match self {
            Self::Steady {
                duration_seconds,
                target,
            } => output.push(Interval {
                duration_seconds: *duration_seconds,
                start_watts: Some(target.watts(ftp)),
                end_watts: Some(target.watts(ftp)),
                free_ride: false,
            }),
            Self::Ramp {
                duration_seconds,
                start,
                end,
            } => output.push(Interval {
                duration_seconds: *duration_seconds,
                start_watts: Some(start.watts(ftp)),
                end_watts: Some(end.watts(ftp)),
                free_ride: false,
            }),
            Self::FreeRide { duration_seconds } => output.push(Interval {
                duration_seconds: *duration_seconds,
                start_watts: None,
                end_watts: None,
                free_ride: true,
            }),
            Self::Repeat { repetitions, steps } => {
                for _ in 0..*repetitions {
                    for step in steps {
                        step.compile(ftp, output);
                    }
                }
            }
        }
    }
}

fn validate_duration(duration: u32) -> Result<(), String> {
    if duration == 0 {
        Err("Step duration must be greater than zero".into())
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "unit", content = "value", rename_all = "camelCase")]
pub enum PowerTarget {
    Watts(u16),
    PercentFtp(u16),
}

impl PowerTarget {
    pub fn watts(self, ftp: u16) -> u16 {
        match self {
            Self::Watts(watts) => watts,
            Self::PercentFtp(percent) => {
                ((u32::from(ftp) * u32::from(percent)) / 100).min(u32::from(u16::MAX)) as u16
            }
        }
    }

    fn validate(self) -> Result<(), String> {
        match self {
            Self::Watts(0) => Err("Power must be greater than zero".into()),
            Self::PercentFtp(0 | 301..) => Err("FTP target must be between 1% and 300%".into()),
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interval {
    pub duration_seconds: u32,
    pub start_watts: Option<u16>,
    pub end_watts: Option<u16>,
    pub free_ride: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Telemetry {
    pub timestamp_ms: i64,
    pub power_watts: u16,
    pub cadence_rpm: Option<f32>,
    pub speed_kph: Option<f32>,
    pub heart_rate_bpm: Option<u8>,
    pub target_power_watts: Option<u16>,
    #[serde(default)]
    pub power_measurement: PowerMeasurement,
    #[serde(default)]
    pub distance_segment: u32,
    #[serde(default)]
    pub virtual_speed_kph: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PowerMeasurement {
    #[default]
    Unknown,
    Missing,
    Meter,
    Trainer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSummary {
    pub id: Uuid,
    pub workout_id: Option<Uuid>,
    pub workout_name: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub elapsed_seconds: u32,
    pub average_power_watts: u16,
    pub max_power_watts: u16,
    pub average_cadence_rpm: Option<f32>,
    pub estimated_distance_meters: f64,
    pub distance_source: Option<DistanceSource>,
    pub distance_weight_kg: f32,
    #[serde(default)]
    pub distance_model: DistanceModel,
    pub completed: bool,
    #[serde(default)]
    pub recording_warning: Option<String>,
}

impl SessionSummary {
    /// How long the ride took on the wall clock, start to end with pauses
    /// included; `None` while it is still open. `elapsed_seconds` is the time
    /// actually ridden, so this is never less than that: the two come from
    /// separate clocks, and a second's disagreement must not make a ride look
    /// shorter than it was ridden.
    pub fn wall_clock_seconds(&self) -> Option<u32> {
        let ended_at = self.ended_at?;
        let seconds = (ended_at - self.started_at).num_seconds().max(0);
        Some(
            u32::try_from(seconds)
                .unwrap_or(u32::MAX)
                .max(self.elapsed_seconds),
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "version",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DistanceModel {
    #[default]
    Legacy,
    FlatRoadV1 {
        elevation_m: f64,
        rolling_resistance: f64,
        trainer_power_after_drivetrain: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DistanceSource {
    Trainer,
    Power,
    Mixed,
}

/// The moment the rider pressed Lap, on both clocks: riding time (which stops
/// while paused) and wall time (which lines up with the samples). Each mark
/// ends one lap and starts the next. Mirrors `LapMark` in `src/types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LapMark {
    pub elapsed_seconds: u32,
    pub timestamp_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetail {
    pub summary: SessionSummary,
    pub samples: Vec<Telemetry>,
    /// Manual laps, oldest first; empty when the rider marked none.
    #[serde(default)]
    pub laps: Vec<LapMark>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_repeats_and_percent_targets() {
        let workout = Workout::new(
            "Test",
            vec![WorkoutStep::Repeat {
                repetitions: 2,
                steps: vec![WorkoutStep::Steady {
                    duration_seconds: 30,
                    target: PowerTarget::PercentFtp(120),
                }],
            }],
        );
        let intervals = workout.compile(200);
        assert_eq!(intervals.len(), 2);
        assert_eq!(intervals[0].start_watts, Some(240));
        assert_eq!(workout.duration_seconds(), 60);
    }

    #[test]
    fn wall_clock_spans_start_to_end_and_never_undercuts_riding_time() {
        let started_at = DateTime::parse_from_rfc3339("2026-10-14T07:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut summary = SessionSummary {
            id: Uuid::nil(),
            workout_id: None,
            workout_name: "Ride".into(),
            started_at,
            ended_at: None,
            elapsed_seconds: 600,
            average_power_watts: 0,
            max_power_watts: 0,
            average_cadence_rpm: None,
            estimated_distance_meters: 0.0,
            distance_source: None,
            distance_weight_kg: 84.0,
            distance_model: DistanceModel::Legacy,
            completed: true,
            recording_warning: None,
        };
        assert_eq!(summary.wall_clock_seconds(), None);
        summary.ended_at = Some(started_at + chrono::Duration::seconds(900));
        assert_eq!(summary.wall_clock_seconds(), Some(900));
        summary.ended_at = Some(started_at + chrono::Duration::seconds(599));
        assert_eq!(summary.wall_clock_seconds(), Some(600));
    }

    #[test]
    fn round_trips_editor_repeats_and_compiles_them_in_order() {
        // The shape the workout editor saves: a repeat holding mixed steps and a nested repeat.
        let steps = serde_json::json!([
            { "kind": "steady", "durationSeconds": 600, "target": { "unit": "percentFtp", "value": 55 } },
            { "kind": "repeat", "repetitions": 3, "steps": [
                { "kind": "steady", "durationSeconds": 120, "target": { "unit": "percentFtp", "value": 110 } },
                { "kind": "ramp", "durationSeconds": 60,
                  "start": { "unit": "watts", "value": 150 }, "end": { "unit": "watts", "value": 100 } },
                { "kind": "repeat", "repetitions": 2, "steps": [
                    { "kind": "freeRide", "durationSeconds": 15 }
                ] }
            ] }
        ]);
        let parsed: Vec<WorkoutStep> = serde_json::from_value(steps.clone()).unwrap();
        assert_eq!(serde_json::to_value(&parsed).unwrap(), steps);

        let workout = Workout::new("Editor", parsed);
        workout.validate().unwrap();
        assert_eq!(workout.duration_seconds(), 600 + 3 * (120 + 60 + 2 * 15));
        let shape: Vec<(u32, Option<u16>)> = workout
            .compile(200)
            .iter()
            .map(|interval| (interval.duration_seconds, interval.start_watts))
            .collect();
        let iteration = [(120, Some(220)), (60, Some(150)), (15, None), (15, None)];
        let mut expected = vec![(600, Some(110))];
        for _ in 0..3 {
            expected.extend(iteration);
        }
        assert_eq!(shape, expected);
    }

    #[test]
    fn rejects_repeats_the_editor_also_refuses() {
        let repeat = |repetitions, steps| {
            Workout::new("Repeat", vec![WorkoutStep::Repeat { repetitions, steps }]).validate()
        };
        let step = || {
            vec![WorkoutStep::FreeRide {
                duration_seconds: 30,
            }]
        };
        assert!(repeat(2, step()).is_ok());
        assert!(repeat(20, step()).is_ok());
        assert!(repeat(1, step()).is_err());
        assert!(repeat(21, step()).is_err());
        assert_eq!(
            repeat(2, vec![]).unwrap_err(),
            "A repeat group cannot be empty"
        );
    }

    #[test]
    fn rejects_empty_workout() {
        assert!(Workout::new("", vec![]).validate().is_err());
    }

    #[test]
    fn workout_steps_use_camel_case_fields() {
        let step = WorkoutStep::Steady {
            duration_seconds: 300,
            target: PowerTarget::PercentFtp(75),
        };
        let json = serde_json::to_value(&step).unwrap();
        assert_eq!(json["kind"], "steady");
        assert_eq!(json["durationSeconds"], 300);
        assert!(json.get("duration_seconds").is_none());
        assert!(serde_json::from_value::<WorkoutStep>(json).is_ok());
    }

    #[test]
    fn workout_steps_accept_legacy_snake_case_fields() {
        let legacy = serde_json::json!({
            "kind": "repeat",
            "repetitions": 2,
            "steps": [
                { "kind": "steady", "duration_seconds": 120, "target": { "unit": "percentFtp", "value": 80 } },
                { "kind": "ramp", "duration_seconds": 60,
                  "start": { "unit": "watts", "value": 100 }, "end": { "unit": "watts", "value": 200 } },
                { "kind": "freeRide", "duration_seconds": 30 }
            ]
        });
        let step: WorkoutStep = serde_json::from_value(legacy).unwrap();
        assert_eq!(step.duration_seconds(), 2 * (120 + 60 + 30));
    }
}
