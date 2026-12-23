use std::time::Instant;

/// Physics-based spring parameters modeled after Motion.dev and Parz UI.
#[derive(Debug, Clone, Copy)]
pub struct SpringConfig {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    pub rest_delta: f32,
    pub rest_speed: f32,
}

impl SpringConfig {
    /// Crisp, punchy spring for navigation indicator blocks, buttons, and focus transitions.
    pub const SNAPPY: Self = Self {
        stiffness: 420.0,
        damping: 28.0,
        mass: 1.0,
        rest_delta: 0.0015,
        rest_speed: 0.008,
    };

    /// Smooth, sustained spring for page transitions and panel reveals.
    pub const CALM: Self = Self {
        stiffness: 230.0,
        damping: 24.0,
        mass: 1.0,
        rest_delta: 0.0015,
        rest_speed: 0.008,
    };

    /// Energetic spring with tactile overshoot for image arrivals, confirmations, and badges.
    pub const BOUNCY: Self = Self {
        stiffness: 340.0,
        damping: 17.5,
        mass: 1.0,
        rest_delta: 0.0015,
        rest_speed: 0.008,
    };

    /// Weighted spring for drawers, pickers, and dossier cards.
    pub const HEAVY: Self = Self {
        stiffness: 190.0,
        damping: 22.0,
        mass: 1.35,
        rest_delta: 0.0015,
        rest_speed: 0.008,
    };
}

/// A 1D damped harmonic oscillator that preserves momentum on mid-flight retargeting.
#[derive(Debug, Clone)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub config: SpringConfig,
}

impl Spring {
    pub fn new(initial: f32, config: SpringConfig) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            config,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn snap_to(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    /// Launches the spring from `from` toward `target` with an explicit initial impulse velocity.
    pub fn launch(&mut self, from: f32, target: f32, initial_velocity: f32) {
        self.value = from;
        self.target = target;
        self.velocity = initial_velocity;
    }

    /// Injects an instant force impulse without resetting position.
    pub fn impulse(&mut self, velocity_delta: f32) {
        self.velocity += velocity_delta;
    }

    pub fn is_settled(&self) -> bool {
        (self.target - self.value).abs() <= self.config.rest_delta
            && self.velocity.abs() <= self.config.rest_speed
    }

    /// Sub-stepped semi-implicit Euler integration so frame-rate spikes never destabilize curves.
    pub fn step(&mut self, dt: f32) {
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return;
        }

        let clamped_dt = dt.clamp(0.0, 0.033);
        let substeps = 4;
        let sub_dt = clamped_dt / substeps as f32;

        for _ in 0..substeps {
            let displacement = self.value - self.target;
            let spring_force = -self.config.stiffness * displacement;
            let damping_force = -self.config.damping * self.velocity;
            let acceleration = (spring_force + damping_force) / self.config.mass;

            self.velocity += acceleration * sub_dt;
            self.value += self.velocity * sub_dt;
        }

        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }
}

/// Evaluates a 1D cubic-bezier curve (matching CSS / Motion.dev `[p1x, p1y, p2x, p2y]`).
pub fn cubic_bezier(p1x: f32, p1y: f32, p2x: f32, p2y: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let mut t = x;
    for _ in 0..6 {
        let inv = 1.0 - t;
        let bx = 3.0 * inv * inv * t * p1x + 3.0 * inv * t * t * p2x + t * t * t;
        let dx = 3.0 * inv * inv * p1x + 6.0 * inv * t * (p2x - p1x) + 3.0 * t * t * (1.0 - p2x);
        if dx.abs() < 1e-5 {
            break;
        }
        t = (t - (bx - x) / dx).clamp(0.0, 1.0);
    }
    let inv = 1.0 - t;
    3.0 * inv * inv * t * p1y + 3.0 * inv * t * t * p2y + t * t * t
}

/// Motion.dev's signature smooth deceleration curve `[0.0, 0.71, 0.2, 1.01]`.
pub fn ease_motion_out(t: f32) -> f32 {
    cubic_bezier(0.0, 0.71, 0.2, 1.01, t).clamp(0.0, 1.05)
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Tracks a forceful, contained page transition with staggered element entrance timer.
#[derive(Debug, Clone)]
pub struct PageTransition {
    pub progress: Spring,
    pub direction: f32,
    pub elapsed: f32,
}

impl PageTransition {
    pub fn new() -> Self {
        Self {
            progress: Spring::new(1.0, SpringConfig::BOUNCY),
            direction: 1.0,
            elapsed: 10.0,
        }
    }

    pub fn trigger(&mut self, forward: bool) {
        self.direction = if forward { 1.0 } else { -1.0 };
        self.progress.launch(0.0, 1.0, 2.2);
        self.elapsed = 0.0;
    }

    pub fn step(&mut self, dt: f32) {
        self.progress.step(dt);
        self.elapsed = (self.elapsed + dt).min(10.0);
    }

    pub fn is_active(&self) -> bool {
        !self.progress.is_settled() || self.elapsed < 1.0
    }

    /// Returns a subtle horizontal inset in pixels (38px -> 0px) with slight bounce settle.
    pub fn inset_px(&self) -> f32 {
        let remaining = (1.0 - self.progress.value).max(-0.08);
        (remaining * 38.0).max(0.0)
    }

    /// Returns staggered 0..1 progress for item `index` (each delayed by `stagger_sec`).
    pub fn stagger(&self, index: usize, stagger_sec: f32, duration_sec: f32) -> f32 {
        let start = index as f32 * stagger_sec;
        let t = ((self.elapsed - start) / duration_sec.max(0.05)).clamp(0.0, 1.0);
        ease_motion_out(t).clamp(0.0, 1.0)
    }

    /// Returns horizontal offset in pixels for a staggered entrance row.
    pub fn stagger_offset(&self, index: usize) -> f32 {
        let p = self.stagger(index, 0.055, 0.34);
        (1.0 - p) * 28.0
    }
}

impl Default for PageTransition {
    fn default() -> Self {
        Self::new()
    }
}

/// Drives physical image entrance motion (curtain wipe + spring slide) whenever media changes.
#[derive(Debug, Clone)]
pub struct ImageArrivalMotion {
    pub slide: Spring,
    pub curtain: Spring,
    pub direction: f32,
}

impl ImageArrivalMotion {
    pub fn new() -> Self {
        Self {
            slide: Spring::new(1.0, SpringConfig::BOUNCY),
            curtain: Spring::new(1.0, SpringConfig::CALM),
            direction: 1.0,
        }
    }

    /// Triggers a smooth shutter-curtain wipe and spring slide when an image is added or switched.
    pub fn trigger(&mut self, forward: bool) {
        self.direction = if forward { 1.0 } else { -1.0 };
        self.slide.launch(0.0, 1.0, 2.2);
        self.curtain.launch(0.0, 1.0, 0.4);
    }

    pub fn step(&mut self, dt: f32) {
        self.slide.step(dt);
        self.curtain.step(dt);
    }

    /// Returns 0.0 (image covered by shutter curtain) -> 1.0 (image fully revealed).
    pub fn reveal_progress(&self) -> f32 {
        self.curtain.value.clamp(0.0, 1.0)
    }

    /// Horizontal offset inside the viewer frame.
    pub fn offset_px(&self) -> f32 {
        (1.0 - self.slide.value) * 56.0 * self.direction
    }
}

impl Default for ImageArrivalMotion {
    fn default() -> Self {
        Self::new()
    }
}

/// Tracks spring-animated pop-in for result dossiers and collapsible pickers.
#[derive(Debug, Clone)]
pub struct RevealMotion {
    pub progress: Spring,
}

impl RevealMotion {
    pub fn new(initial_open: bool, config: SpringConfig) -> Self {
        let v = if initial_open { 1.0 } else { 0.0 };
        Self {
            progress: Spring::new(v, config),
        }
    }

    pub fn trigger_in(&mut self) {
        self.progress.launch(0.0, 1.0, 2.5);
    }

    pub fn set_open(&mut self, open: bool) {
        self.progress.set_target(if open { 1.0 } else { 0.0 });
    }

    pub fn step(&mut self, dt: f32) {
        self.progress.step(dt);
    }

    pub fn offset_px(&self, max_px: f32) -> f32 {
        ((1.0 - self.progress.value).max(0.0)) * max_px
    }
}

/// Tracks continuous ambient phase for living Vectorheart highlights, scrims, and radar sweeps.
#[derive(Debug, Clone)]
pub struct MotionClock {
    pub last_tick: Instant,
    pub phase: f32,
}

impl MotionClock {
    pub fn new() -> Self {
        Self {
            last_tick: Instant::now(),
            phase: 0.0,
        }
    }

    pub fn tick(&mut self, now: Instant) -> f32 {
        let dt = now
            .saturating_duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, 0.033);
        self.last_tick = now;
        self.phase = (self.phase + dt) % 3600.0;
        dt
    }

    /// Smooth 0..1..0 pulse wave at ~1.1 Hz.
    pub fn pulse(&self) -> f32 {
        ((self.phase * std::f32::consts::TAU * 0.95).sin() + 1.0) * 0.5
    }

    /// Faster energetic pulse (~2.4 Hz) for live scanning locks & camera alerts.
    pub fn fast_pulse(&self) -> f32 {
        ((self.phase * std::f32::consts::TAU * 2.1).sin() + 1.0) * 0.5
    }

    /// Smooth 0..1 sweep for indeterminate progress bars.
    pub fn sweep(&self) -> f32 {
        ease_in_out_cubic((self.phase * 0.85) % 1.0)
    }

    /// Slow diagonal highlight scrim sweep (0..1 looping every ~4.5s).
    pub fn scrim_sweep(&self) -> f32 {
        (self.phase * 0.22) % 1.0
    }
}

impl Default for MotionClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles_at_target() {
        let mut spring = Spring::new(0.0, SpringConfig::SNAPPY);
        spring.set_target(1.0);
        for _ in 0..120 {
            spring.step(1.0 / 60.0);
        }
        assert!(spring.is_settled());
        assert!((spring.value - 1.0).abs() < 0.01);
    }

    #[test]
    fn bouncy_spring_overshoots_then_settles() {
        let mut spring = Spring::new(0.0, SpringConfig::BOUNCY);
        spring.launch(0.0, 1.0, 3.0);
        let mut max_val = 0.0f32;
        for _ in 0..180 {
            spring.step(1.0 / 60.0);
            max_val = max_val.max(spring.value);
        }
        assert!(max_val > 1.02, "expected overshoot, got {max_val}");
        assert!(spring.is_settled());
    }

    #[test]
    fn cubic_bezier_endpoints_are_exact() {
        assert!((cubic_bezier(0.0, 0.71, 0.2, 1.01, 0.0) - 0.0).abs() < 1e-4);
        assert!((cubic_bezier(0.0, 0.71, 0.2, 1.01, 1.0) - 1.0).abs() < 1e-4);
    }
}
