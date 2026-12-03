// Lightweight animation helpers that work within egui's immediate-mode model.
// No background threads – all state lives in the calling widget's retained data.

use egui::Context;

// ── Easing functions ──────────────────────────────────────────────────────────

/// Smooth-step (cubic S-curve): input 0–1, output 0–1.
pub fn ease_in_out(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Expo ease-out – fast start, gentle arrival.
pub fn ease_out_expo(t: f32) -> f32 {
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2f32.powf(-10.0 * t)
    }
}

// ── AnimatedFloat ─────────────────────────────────────────────────────────────

/// A single f32 value that smoothly interpolates toward a target.
/// Store one of these in a persistent `egui::Memory` load/store or in app state.
#[derive(Clone, Debug)]
pub struct AnimatedFloat {
    pub current: f32,
    pub target: f32,
    /// Fraction of remaining distance closed per second (0.0–1.0).
    speed: f32,
}

impl AnimatedFloat {
    pub fn new(value: f32, speed: f32) -> Self {
        Self { current: value, target: value, speed }
    }

    /// Call once per frame; returns `true` if still animating.
    pub fn tick(&mut self, dt: f32) -> bool {
        let delta = self.target - self.current;
        if delta.abs() < 0.001 {
            self.current = self.target;
            return false;
        }
        self.current += delta * (self.speed * dt).min(1.0);
        true
    }

    pub fn set_target(&mut self, t: f32) {
        self.target = t;
    }

    pub fn jump(&mut self, v: f32) {
        self.current = v;
        self.target = v;
    }
}

// ── Fade ──────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct FadeAnimation {
    pub alpha: AnimatedFloat,
    pub visible: bool,
}

impl FadeAnimation {
    pub fn new() -> Self {
        Self {
            alpha: AnimatedFloat::new(0.0, 8.0),
            visible: false,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.alpha.set_target(1.0);
    }

    pub fn hide(&mut self) {
        self.alpha.set_target(0.0);
    }

    /// Tick the animation and return whether the element should be rendered.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.alpha.tick(dt);
        if self.alpha.current < 0.001 {
            self.visible = false;
        }
        self.visible || self.alpha.current > 0.001
    }

    pub fn opacity(&self) -> f32 {
        self.alpha.current
    }
}

// ── Slide-in panel ────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct SlideAnimation {
    pub offset: AnimatedFloat,
}

impl SlideAnimation {
    /// `start_offset`: pixels off-screen (e.g. -20.0 for slide down from above).
    pub fn new(start_offset: f32) -> Self {
        let mut offset = AnimatedFloat::new(start_offset, 12.0);
        offset.set_target(0.0);
        Self { offset }
    }

    pub fn tick(&mut self, dt: f32) -> bool {
        self.offset.tick(dt)
    }

    pub fn reset(&mut self, start_offset: f32) {
        self.offset.jump(start_offset);
        self.offset.set_target(0.0);
    }
}

// ── Hover highlight ───────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct HoverAnimation {
    pub t: AnimatedFloat,
}

impl HoverAnimation {
    pub fn new() -> Self {
        Self { t: AnimatedFloat::new(0.0, 10.0) }
    }

    pub fn update(&mut self, hovered: bool, dt: f32) -> bool {
        self.t.set_target(if hovered { 1.0 } else { 0.0 });
        self.t.tick(dt)
    }

    pub fn value(&self) -> f32 {
        self.t.current
    }
}
