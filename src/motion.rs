//! Живые микродвижения интерфейса: общие часы анимации и чистые функции
//! волн, пульса и мигания. Чистые функции принимают время параметром,
//! поэтому их можно проверять юнит-тестами без окна.

use std::sync::OnceLock;
use std::time::Instant;

/// Частота кадров для плавных микродвижений (30 к/с — мягко для CPU).
pub const FRAME_MS: u64 = 33;

fn start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Секунды с момента запуска приложения.
pub fn t() -> f32 {
    start().elapsed().as_secs_f32()
}

/// Синусоида в диапазоне -1..1.
pub fn wave_at(t: f32, freq: f32, phase: f32) -> f32 {
    (t * freq * std::f32::consts::TAU + phase).sin()
}

/// Синусоида в диапазоне 0..1.
pub fn pulse_at(t: f32, freq: f32, phase: f32) -> f32 {
    0.5 + 0.5 * wave_at(t, freq, phase)
}

/// «Дыхание»: медленный подъём и спад 0..1 (косинус, стартует с нуля).
pub fn breathe_at(t: f32, freq: f32, phase: f32) -> f32 {
    0.5 - 0.5 * (t * freq * std::f32::consts::TAU + phase).cos()
}

/// Мигание курсора: 1 — виден, 0 — погас. duty — доля периода, когда виден.
pub fn blink_at(t: f32, freq: f32, duty: f32) -> f32 {
    let p = (t * freq).fract();
    if p < duty.clamp(0.0, 1.0) { 1.0 } else { 0.0 }
}

/// Плавное появление 0..1 за `dur` секунд от старта.
pub fn ease_in_at(t: f32, dur: f32) -> f32 {
    let x = (t / dur.max(0.001)).clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x) * (1.0 - x)
}

/// Бегущая позиция 0..1 по кругу: для блика, искр, лент.
pub fn orbit_at(t: f32, freq: f32, phase: f32) -> f32 {
    (t * freq + phase).fract()
}

pub fn wave(freq: f32, phase: f32) -> f32 { wave_at(t(), freq, phase) }
pub fn pulse(freq: f32, phase: f32) -> f32 { pulse_at(t(), freq, phase) }
pub fn breathe(freq: f32, phase: f32) -> f32 { breathe_at(t(), freq, phase) }
pub fn blink(freq: f32, duty: f32) -> f32 { blink_at(t(), freq, duty) }
pub fn ease_in(dur: f32) -> f32 { ease_in_at(t(), dur) }
pub fn orbit(freq: f32, phase: f32) -> f32 { orbit_at(t(), freq, phase) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_hits_extremes_and_zero_crossings() {
        assert!((wave_at(0.0, 1.0, 0.0)).abs() < 1e-6);
        assert!((wave_at(0.25, 1.0, 0.0) - 1.0).abs() < 1e-6);
        assert!((wave_at(0.5, 1.0, 0.0)).abs() < 1e-6);
        assert!((wave_at(0.75, 1.0, 0.0) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn pulse_stays_in_unit_range() {
        for i in 0..1000 {
            let x = pulse_at(i as f32 * 0.0137, 0.9, 0.4);
            assert!((0.0..=1.0).contains(&x), "pulse out of range: {x}");
        }
    }

    #[test]
    fn breathe_starts_at_zero_and_reaches_one() {
        assert!(breathe_at(0.0, 1.0, 0.0).abs() < 1e-6);
        assert!((breathe_at(0.5, 1.0, 0.0) - 1.0).abs() < 1e-6);
        assert!(breathe_at(1.0, 1.0, 0.0).abs() < 1e-6);
    }

    #[test]
    fn blink_is_square_with_duty() {
        assert_eq!(blink_at(0.0, 1.0, 0.5), 1.0);
        assert_eq!(blink_at(0.49, 1.0, 0.5), 1.0);
        assert_eq!(blink_at(0.5, 1.0, 0.5), 0.0);
        assert_eq!(blink_at(0.99, 1.0, 0.5), 0.0);
        assert_eq!(blink_at(1.0, 1.0, 0.5), 1.0);
    }

    #[test]
    fn ease_in_is_monotonic_after_start() {
        assert_eq!(ease_in_at(0.0, 0.8), 0.0);
        let mut prev = 0.0;
        for i in 1..=80 {
            let x = ease_in_at(i as f32 * 0.01, 0.8);
            assert!(x >= prev, "ease dropped at {i}");
            assert!((0.0..=1.0).contains(&x));
            prev = x;
        }
        assert_eq!(ease_in_at(10.0, 0.8), 1.0);
    }

    #[test]
    fn orbit_wraps_into_zero_one() {
        assert_eq!(orbit_at(0.0, 0.5, 0.0), 0.0);
        assert!((orbit_at(1.0, 0.5, 0.0) - 0.5).abs() < 1e-6);
        assert!(orbit_at(9.7, 0.5, 0.3) < 1.0);
    }

    #[test]
    fn clock_is_running() {
        let a = t();
        std::thread::sleep(std::time::Duration::from_millis(5));
        assert!(t() >= a);
    }
}
