use super::ProjectionType;
// Coord and DVec2 unused if we remove project()

/// Easing functions for smooth transitions
#[derive(Clone, Copy, Debug)]
pub enum Easing {
    Linear,
    EaseInOutCubic,
}

impl Easing {
    pub fn apply(&self, t: f64) -> f64 {
        match self {
            Easing::Linear => t,
            Easing::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// Transition animator between projections
pub struct ProjectionTransition {
    pub from: ProjectionType, // pub to access in manager?
    pub to: ProjectionType,
    duration_ms: f64,
    elapsed_ms: f64,
    easing: Easing,
    is_complete: bool,
}

impl ProjectionTransition {
    pub fn new(from: ProjectionType, to: ProjectionType, duration_ms: f64) -> Self {
        Self {
            from,
            to,
            duration_ms,
            elapsed_ms: 0.0,
            easing: Easing::EaseInOutCubic,
            is_complete: false,
        }
    }

    pub fn with_easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    /// Update the transition with delta time in milliseconds
    pub fn update(&mut self, delta_ms: f64) {
        if self.is_complete {
            return;
        }

        self.elapsed_ms += delta_ms;

        if self.elapsed_ms >= self.duration_ms {
            self.elapsed_ms = self.duration_ms;
            self.is_complete = true;
        }
    }

    /// Get the current interpolation factor (0.0 to 1.0)
    pub fn progress(&self) -> f64 {
        let t = (self.elapsed_ms / self.duration_ms).clamp(0.0, 1.0);
        self.easing.apply(t)
    }

    pub fn is_complete(&self) -> bool {
        self.is_complete
    }

    /// Get current projection type (the target if complete)
    pub fn current_projection(&self) -> ProjectionType {
        if self.is_complete {
            self.to
        } else {
            self.from
        }
    }
}

/// Manages projection state and transitions with support for continuous interruptions
pub struct ProjectionManager {
    // Current stable state (or the base of a transition)
    current: ProjectionType,

    // If transitioning: mix(mix(from_a, from_b, blend_ab), target, blend_now)
    transition: Option<ProjectionTransitionState>,
}

struct ProjectionTransitionState {
    from_a: ProjectionType,
    from_b: ProjectionType,
    blend_ab: f32, // Static blend of the starting state
    target: ProjectionType,

    duration_ms: f64,
    elapsed_ms: f64,
    easing: Easing,
    is_complete: bool,
}

impl ProjectionManager {
    pub fn new(projection: ProjectionType) -> Self {
        Self {
            current: projection,
            transition: None,
        }
    }

    /// Start a transition to a new projection
    pub fn transition_to(&mut self, to: ProjectionType, duration_ms: f64) {
        crate::console_log!(
            "[ProjectionManager] transition_to: {:?} (current: {:?})",
            to,
            self.current
        );

        // 1. If we are already transitioning to this exact projection, update duration or ignore?
        // Let's ignore if it's the same target.
        if let Some(ref trans) = self.transition {
            if trans.target == to {
                return;
            }
        }

        // 2. If we are already at the target and not moving, ignore
        if to == self.current && self.transition.is_none() {
            return;
        }

        // 3. Chain the transition!
        let (new_from_a, new_from_b, new_blend_ab) = if let Some(ref old) = self.transition {
            // New "start" is the results of the old transition at its current progress
            // To keep it simple (only 1 level of nesting in shader), we resolve the old "from"
            // We'll use the mid-point of (A,B) and (Target)
            // Wait, we can't do mix(mix(A,B),C). We can do mix(StartPoint, C).
            // Where StartPoint itself is mix(A,B,blend_ab).
            // If we interrupt AGAIN, we have to "flatten" mix(mix(A,B),C) into mix(X,Y).
            // Easiest "flattening": NewA = mix(old_a, old_b, old_blend_ab), NewB = old_target.
            // Then NewBlend = old_progress.

            // Let's implement this:
            // The starting point of the NEW transition is exactly where we are now.
            // We'll represent the current state as mix(A, B, t)

            // To avoid infinite nesting, we "collapse" the starting state:
            // If interrupted while nested, we "snap" the oldest blend to 0 or 1.
            let resolved_from = if old.blend_ab > 0.5 {
                old.from_b
            } else {
                old.from_a
            };
            (resolved_from, old.target, old.progress())
        } else {
            // Fresh transition from stable state
            (self.current, self.current, 0.0)
        };

        self.transition = Some(ProjectionTransitionState {
            from_a: new_from_a,
            from_b: new_from_b,
            blend_ab: new_blend_ab,
            target: to,
            duration_ms,
            elapsed_ms: 0.0,
            easing: Easing::EaseInOutCubic,
            is_complete: false,
        });
    }

    /// Update transition with delta time
    pub fn update(&mut self, delta_ms: f64) {
        if let Some(ref mut transition) = self.transition {
            transition.elapsed_ms += delta_ms;

            if transition.elapsed_ms >= transition.duration_ms {
                transition.elapsed_ms = transition.duration_ms;
                transition.is_complete = true;
            }

            if transition.is_complete {
                self.current = transition.target;
                self.transition = None;
            }
        }
    }

    pub fn current(&self) -> ProjectionType {
        // Return the "most prominent" projection in the stack
        if let Some(ref trans) = self.transition {
            if trans.progress() > 0.5 {
                trans.target
            } else {
                trans.get_from_composite()
            }
        } else {
            self.current
        }
    }

    pub fn target(&self) -> ProjectionType {
        if let Some(ref trans) = self.transition {
            trans.target
        } else {
            self.current
        }
    }

    /// Returns how "flat" (2D) the current projection state is.
    /// 0.0 = Purely 3D (Orthographic)
    /// 1.0 = Purely 2D (Mercator, Equal Earth, Stereographic)
    pub fn get_flatness(&self) -> f32 {
        fn is_flat(t: ProjectionType) -> f32 {
            match t {
                ProjectionType::Orthographic => 0.0,
                _ => 1.0,
            }
        }

        let current_flat = is_flat(self.current);

        if let Some(ref trans) = self.transition {
            let start_flat = is_flat(trans.from_a) * (1.0 - trans.blend_ab)
                + is_flat(trans.from_b) * trans.blend_ab;
            let target_flat = is_flat(trans.target);
            let t = trans.progress();
            start_flat * (1.0 - t) + target_flat * t
        } else {
            current_flat
        }
    }

    /// Get current transition state for shader
    /// returns (from_a, from_b, blend_ab, target, blend_now)
    pub fn get_render_state(&self) -> (f32, f32, f32, f32, f32) {
        let current_val = self.val(self.current);

        if let Some(ref trans) = self.transition {
            (
                self.val(trans.from_a),
                self.val(trans.from_b),
                trans.blend_ab,
                self.val(trans.target),
                trans.progress(),
            )
        } else {
            (current_val, current_val, 0.0, current_val, 0.0)
        }
    }

    /// Get current mouse sensitivity adjustment factor (interpolated)
    pub fn get_sensitivity_adjustment(&self) -> f64 {
        let current_val = self.factor(self.current);

        if let Some(ref trans) = self.transition {
            let start_val = self.factor(trans.from_a) * (1.0 - trans.blend_ab as f64)
                + self.factor(trans.from_b) * (trans.blend_ab as f64);
            let target_val = self.factor(trans.target);
            let t = trans.progress() as f64;
            start_val * (1.0 - t) + target_val * t
        } else {
            current_val
        }
    }

    fn val(&self, t: ProjectionType) -> f32 {
        t as u8 as f32
    }

    fn factor(&self, t: ProjectionType) -> f64 {
        match t {
            ProjectionType::Orthographic => 1.0 / std::f64::consts::PI,
            ProjectionType::Mercator => 1.0,
            ProjectionType::Stereographic => 1.0 / std::f64::consts::PI,
            ProjectionType::EqualEarth => 1.0,
            ProjectionType::WinkelTripel => 1.0,
            ProjectionType::Miller => 1.0,
            ProjectionType::Mollweide => 1.0,
            ProjectionType::Sinusoidal => 1.0,
            ProjectionType::Equirectangular => 1.0,
            ProjectionType::GallPeters => 1.0,
            ProjectionType::EckertIV => 1.0,
            ProjectionType::Robinson => 1.0,
            ProjectionType::Bonne => 1.0,
            ProjectionType::Aitoff => 1.0,
            ProjectionType::Hammer => 1.0,
            ProjectionType::KavrayskiyVII => 1.0,
            ProjectionType::WagnerVI => 1.0,
        }
    }
}

impl ProjectionTransitionState {
    pub fn progress(&self) -> f32 {
        let t = (self.elapsed_ms / self.duration_ms).clamp(0.0, 1.0);
        self.easing.apply(t) as f32
    }

    pub fn get_from_composite(&self) -> ProjectionType {
        if self.blend_ab > 0.5 {
            self.from_b
        } else {
            self.from_a
        }
    }
}
