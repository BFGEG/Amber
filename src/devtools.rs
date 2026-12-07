use std::env;
use std::error::Error;
use std::io;
use std::time::{Duration, Instant};

use crate::scene_state::SceneKind;

const FPS_VARIABLE: &str = "AMBER_MAX_FPS";
const DEMO_VARIABLE: &str = "AMBER_TIMING_DEMO";
const PHYSICS_DEMO_VARIABLE: &str = "AMBER_PHYSICS_DEMO";
const COLLIDER_DEBUG_VARIABLE: &str = "AMBER_COLLIDER_DEBUG";
const START_SCENE_VARIABLE: &str = "AMBER_START_SCENE";
const KOLVIR_STATS_VARIABLE: &str = "AMBER_KOLVIR_STATS";

/// Дополнительное ограничение кадров для проверки; BFGE сам ограничивает их до 60.
pub struct FrameLimiter {
    interval: Option<Duration>,
    previous: Instant,
}

impl FrameLimiter {
    pub fn from_env() -> Result<Self, Box<dyn Error>> {
        let interval = match env::var(FPS_VARIABLE) {
            Ok(value) => {
                let fps = value
                    .parse::<u32>()
                    .ok()
                    .filter(|fps| (1..=60).contains(fps));
                let fps = fps.ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "AMBER_MAX_FPS: ожидается целое число от 1 до 60",
                    )
                })?;
                Some(Duration::from_secs_f64(1.0 / f64::from(fps)))
            }
            Err(env::VarError::NotPresent) => None,
            Err(error) => return Err(error.into()),
        };
        Ok(Self {
            interval,
            previous: Instant::now(),
        })
    }

    pub fn wait(&mut self) {
        if let Some(interval) = self.interval {
            std::thread::sleep(interval.saturating_sub(self.previous.elapsed()));
        }
        self.previous = Instant::now();
    }
}

/// Замер кадров Колвира без наложения на изображение. Первый кадр и прогрев
/// не попадают в отчёт, чтобы не смешивать FPS и время загрузки.
#[derive(Default)]
pub struct KolvirFrameStats {
    warmup: f32,
    elapsed: f32,
    samples: Vec<f32>,
}

impl KolvirFrameStats {
    pub fn from_env() -> Result<Option<Self>, Box<dyn Error>> {
        Ok(flag_from_env(KOLVIR_STATS_VARIABLE)?.then(Self::default))
    }

    pub fn record(&mut self, in_kolvir: bool, frame_seconds: f32) {
        if !in_kolvir {
            self.warmup = 0.0;
            self.elapsed = 0.0;
            self.samples.clear();
            return;
        }
        if !frame_seconds.is_finite() || frame_seconds <= 0.0 {
            return;
        }
        if self.warmup < 2.0 {
            self.warmup += frame_seconds;
            return;
        }
        self.samples.push(frame_seconds * 1000.0);
        self.elapsed += frame_seconds;
        if self.elapsed >= 5.0 {
            self.samples.sort_unstable_by(f32::total_cmp);
            let count = self.samples.len();
            let p95 = (count * 95).div_ceil(100) - 1;
            println!(
                "Колвир: {:.1} FPS; p95 {:.1} мс; {} кадров за {:.2} с",
                count as f32 / self.elapsed,
                self.samples[p95],
                count,
                self.elapsed,
            );
            self.elapsed = 0.0;
            self.samples.clear();
        }
    }
}

pub fn timing_demo_enabled() -> Result<bool, Box<dyn Error>> {
    flag_from_env(DEMO_VARIABLE)
}

pub fn physics_demo_enabled() -> Result<bool, Box<dyn Error>> {
    flag_from_env(PHYSICS_DEMO_VARIABLE)
}

pub fn collider_debug_enabled() -> Result<bool, Box<dyn Error>> {
    flag_from_env(COLLIDER_DEBUG_VARIABLE)
}

/// Прямой запуск главы для разработки; отсутствие переменной сохраняет обычный маршрут.
pub fn start_scene(physics_demo: bool) -> Result<SceneKind, Box<dyn Error>> {
    match env::var(START_SCENE_VARIABLE) {
        Ok(_) if physics_demo => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{START_SCENE_VARIABLE}: нельзя совмещать с диагностическим режимом"),
        )
        .into()),
        Ok(value) => parse_start_scene(&value).map_err(Into::into),
        Err(env::VarError::NotPresent) => Ok(if physics_demo {
            SceneKind::Physics
        } else {
            SceneKind::Course
        }),
        Err(error) => Err(error.into()),
    }
}

fn parse_start_scene(value: &str) -> Result<SceneKind, io::Error> {
    match value {
        "course" => Ok(SceneKind::Course),
        "reflections" => Ok(SceneKind::Reflections),
        "kolvir" => Ok(SceneKind::Kolvir),
        "tir" => Ok(SceneKind::Tir),
        "rebma" => Ok(SceneKind::Rebma),
        "demo" => Ok(SceneKind::Demo),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{START_SCENE_VARIABLE}: ожидается course, reflections, kolvir, tir, rebma или demo"
            ),
        )),
    }
}

fn flag_from_env(name: &str) -> Result<bool, Box<dyn Error>> {
    match env::var(name) {
        Ok(value) if value == "1" => Ok(true),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{name}: ожидается 1 либо отсутствие переменной"),
        )
        .into()),
        Err(env::VarError::NotPresent) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_scene_names_are_explicit() {
        assert_eq!(parse_start_scene("course").unwrap(), SceneKind::Course);
        assert_eq!(
            parse_start_scene("reflections").unwrap(),
            SceneKind::Reflections
        );
        assert_eq!(parse_start_scene("kolvir").unwrap(), SceneKind::Kolvir);
        assert_eq!(parse_start_scene("tir").unwrap(), SceneKind::Tir);
        assert_eq!(parse_start_scene("rebma").unwrap(), SceneKind::Rebma);
        assert_eq!(parse_start_scene("demo").unwrap(), SceneKind::Demo);
        assert!(parse_start_scene("unknown").is_err());
    }
}
