use std::time::{Duration, Instant};

use iced::widget::{Widget, container};
use iced::{Background, Color, Element, Length};

/// Cubic ease-out curve mapping `t` (clamped to `0.0..=1.0`) to `0.0..=1.0`.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Time-based fade-in transition driven by caller ticks (e.g. an `iced::time::every` subscription).
#[derive(Debug, Clone, PartialEq)]
pub struct FadeTransition {
    duration: Duration,
    start: Option<Instant>,
    progress: f32,
}

impl Default for FadeTransition {
    fn default() -> Self {
        Self::new(Duration::from_millis(300))
    }
}

impl FadeTransition {
    pub const fn new(duration: Duration) -> Self {
        Self {
            duration,
            start: None,
            progress: 0.0,
        }
    }

    /// Starts the fade-in transition from `0.0`.
    pub fn start(&mut self) {
        self.start = Some(Instant::now());
        self.progress = 0.0;
    }

    /// Clears any in-progress transition and returns to the settled state.
    pub fn reset(&mut self) {
        self.start = None;
        self.progress = 0.0;
    }

    /// Returns `true` while the fade animation is actively running.
    pub fn is_active(&self) -> bool {
        self.start.is_some() && self.progress < 1.0
    }

    /// Advances the transition and returns `true` if further ticks are needed.
    pub fn tick(&mut self) -> bool {
        let Some(start) = self.start else {
            return false;
        };
        let duration_secs = self.duration.as_secs_f32();
        let progress = if duration_secs <= 0.0 {
            1.0
        } else {
            (start.elapsed().as_secs_f32() / duration_secs).clamp(0.0, 1.0)
        };
        self.progress = progress;
        if progress >= 1.0 {
            self.start = None;
            false
        } else {
            true
        }
    }

    /// Raw linear progress in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// Eased progress in `0.0..=1.0`. Returns `1.0` when no transition is active.
    pub fn eased(&self) -> f32 {
        if self.start.is_some() {
            ease_out_cubic(self.progress)
        } else {
            1.0
        }
    }

    /// Builds a solid-color overlay veil fading from `color` down to transparent
    /// while the transition is active, or `None` once settled.
    pub fn veil<'a, M: 'a>(&self, color: Color) -> Option<Element<'a, M>> {
        let eased = self.eased();
        if eased >= 1.0 {
            return None;
        }
        let veil_color = Color {
            a: color.a * (1.0 - eased),
            ..color
        };
        Some(
            container("")
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(veil_color)),
                    ..Default::default()
                })
                .boxed(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ease_out_cubic() {
        assert_eq!(ease_out_cubic(-1.0), 0.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(2.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);
    }

    #[test]
    fn test_fade_transition_lifecycle() {
        let duration = Duration::from_millis(200);
        let mut fade = FadeTransition::new(duration);
        assert!(!fade.is_active());
        assert!(!fade.tick());
        assert_eq!(fade.eased(), 1.0);
        assert!(fade.veil::<()>(Color::BLACK).is_none());

        fade.start();
        assert!(fade.is_active());
        assert!(fade.veil::<()>(Color::BLACK).is_some());

        fade.start = Some(Instant::now() - duration);
        assert!(!fade.tick());
        assert!(!fade.is_active());
        assert_eq!(fade.progress(), 1.0);
        assert_eq!(fade.eased(), 1.0);
        assert!(fade.veil::<()>(Color::BLACK).is_none());

        fade.start();
        assert!(fade.is_active());
        fade.reset();
        assert!(!fade.is_active());
        assert_eq!(fade.progress(), 0.0);
        assert_eq!(fade.eased(), 1.0);
    }
}
