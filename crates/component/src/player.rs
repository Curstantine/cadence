use std::borrow::Cow;
use std::ops::Deref;

use cadence_font::Font;
use cadence_theme::ThemeConfig;
use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{column, container, image, mouse_area, row, slider, stack, Space, Widget};
use iced::{Alignment, Element, Length};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{button, icons, offset_y, styles, text, Marquee};

/// Height of a track row in playlist and queue lists.
pub const TRACK_ROW_HEIGHT: f32 = 26.0;
const TRACK_ROW_SLOT_WIDTH: f32 = 36.0;
const TRACK_ROW_DURATION_WIDTH: f32 = 64.0;

/// Queue and track repeat behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub const ALL: [RepeatMode; 3] = [RepeatMode::Off, RepeatMode::All, RepeatMode::One];

    /// Cycles through `Off -> All -> One -> Off`.
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }

    /// Human-readable label for UI selectors and indicators.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::All => "Repeat all",
            Self::One => "Repeat one",
        }
    }
}

impl std::fmt::Display for RepeatMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Inline, stack-allocated duration label (`"m:ss"` or `"h:mm:ss"`, up to 15 ASCII bytes).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DurationStr {
    buf: [u8; 15],
    len: u8,
}

impl Default for DurationStr {
    fn default() -> Self {
        Self::new()
    }
}

impl DurationStr {
    pub const fn new() -> Self {
        Self {
            buf: [0; 15],
            len: 0,
        }
    }

    /// Formats `duration_ms` as `m:ss` or `h:mm:ss` directly onto the stack with zero heap allocations.
    pub fn from_ms(duration_ms: u64) -> Self {
        let total_seconds = duration_ms / 1000;
        let minutes = total_seconds / 60;
        let seconds = (total_seconds % 60) as u8;
        let hours = minutes / 60;

        let mut out = Self::new();
        if hours > 0 {
            out.push_u64(hours);
            out.push_byte(b':');
            let mins = (minutes % 60) as u8;
            out.push_two_digits(mins);
            out.push_byte(b':');
            out.push_two_digits(seconds);
        } else {
            out.push_u64(minutes);
            out.push_byte(b':');
            out.push_two_digits(seconds);
        }
        out
    }

    pub fn from_str_slice(s: &str) -> Self {
        let bytes = s.as_bytes();
        let mut copy_len = bytes.len().min(15);
        while copy_len > 0 && !s.is_char_boundary(copy_len) {
            copy_len -= 1;
        }
        let mut buf = [0u8; 15];
        buf[..copy_len].copy_from_slice(&bytes[..copy_len]);
        Self {
            buf,
            len: copy_len as u8,
        }
    }

    #[inline]
    pub fn as_str(&self) -> &str {
        // SAFETY: only ASCII digits and ':' (or valid UTF-8 prefix from `from_str_slice`) are written.
        unsafe { std::str::from_utf8_unchecked(&self.buf[..self.len as usize]) }
    }

    #[inline]
    fn push_byte(&mut self, b: u8) {
        let idx = self.len as usize;
        if idx < 15 {
            self.buf[idx] = b;
            self.len += 1;
        }
    }

    #[inline]
    fn push_two_digits(&mut self, val: u8) {
        self.push_byte(b'0' + (val / 10));
        self.push_byte(b'0' + (val % 10));
    }

    #[inline]
    fn push_u64(&mut self, mut val: u64) {
        if val == 0 {
            self.push_byte(b'0');
            return;
        }
        let mut tmp = [0u8; 20];
        let mut i = 20;
        while val > 0 {
            i -= 1;
            tmp[i] = b'0' + (val % 10) as u8;
            val /= 10;
        }
        for &b in &tmp[i..] {
            self.push_byte(b);
        }
    }
}

impl Deref for DurationStr {
    type Target = str;

    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

/// Formats milliseconds as `m:ss` or `h:mm:ss`.
pub fn format_duration(duration_ms: u64) -> String {
    DurationStr::from_ms(duration_ms).as_str().to_string()
}

fn format_index(index: usize) -> Cow<'static, str> {
    const PRECOMPUTED_MAX: usize = 1024;
    static NUM_CACHE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    let cache = NUM_CACHE.get_or_init(|| (1..=PRECOMPUTED_MAX).map(|n| n.to_string()).collect());
    if index < PRECOMPUTED_MAX {
        Cow::Borrowed(cache[index].as_str())
    } else {
        Cow::Owned((index + 1).to_string())
    }
}

/// A single track row shared by playlist detail lists and queue detail lists.
pub struct TrackRow<'a, M> {
    pub theme: &'a ThemeConfig,
    pub font: Font,
    /// Zero-based position; rendered as `index + 1` in the leading slot.
    pub index: usize,
    pub title: Cow<'a, str>,
    pub artist: Cow<'a, str>,
    pub duration: Cow<'a, str>,
    pub highlighted: bool,
    pub dragging: bool,
    pub show_handle: bool,
    pub on_press: Option<M>,
    pub on_right_press: Option<M>,
    pub drag_start: M,
    pub drag_release: M,
    pub hover_enter: M,
    pub hover_exit: M,
    pub on_remove: M,
}

impl<'a, M: Clone + 'static> TrackRow<'a, M> {
    pub fn view(self) -> Element<'a, M> {
        let Self {
            theme: theme_cfg,
            font,
            index,
            title,
            artist,
            duration,
            highlighted,
            dragging,
            show_handle,
            on_press,
            on_right_press,
            drag_start,
            drag_release,
            hover_enter,
            hover_exit,
            on_remove,
        } = self;

        let number_color = if highlighted {
            theme_cfg.primary
        } else {
            theme_cfg.text_muted
        };
        let title_color = match &on_press {
            None => theme_cfg.text_muted,
            Some(_) if highlighted => theme_cfg.primary,
            Some(_) => theme_cfg.text,
        };

        let slot_content: Element<'_, M> = if show_handle {
            container(icons::icon(icons::QUEUE_SVG, 12.0, theme_cfg.text_muted))
                .width(TRACK_ROW_SLOT_WIDTH)
                .height(TRACK_ROW_HEIGHT)
                .center_x(TRACK_ROW_SLOT_WIDTH)
                .center_y(TRACK_ROW_HEIGHT)
                .boxed()
        } else {
            container(
                text(font, format_index(index))
                    .size(font.px(12.0))
                    .color(number_color),
            )
            .width(TRACK_ROW_SLOT_WIDTH)
            .height(TRACK_ROW_HEIGHT)
            .center_x(TRACK_ROW_SLOT_WIDTH)
            .center_y(TRACK_ROW_HEIGHT)
            .boxed()
        };
        let mut slot = mouse_area(slot_content)
            .on_enter(hover_enter.clone())
            .on_exit(hover_exit.clone());
        if show_handle {
            slot = slot
                .on_press(drag_start)
                .on_release(drag_release)
                .interaction(iced::mouse::Interaction::Grab);
        }

        let row_content = row![
            text(font, title)
                .size(font.px(13.0))
                .color(title_color)
                .width(Length::FillPortion(5))
                .wrapping(Wrapping::None)
                .ellipsis(Ellipsis::End),
            text(font, artist)
                .size(font.px(11.0))
                .color(theme_cfg.text_muted)
                .width(Length::FillPortion(4))
                .wrapping(Wrapping::None)
                .ellipsis(Ellipsis::End),
            text(font, duration)
                .size(font.px(12.0))
                .color(theme_cfg.text_muted)
                .width(TRACK_ROW_DURATION_WIDTH),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .height(TRACK_ROW_HEIGHT);

        let row_container = container(row_content)
            .width(Length::Fill)
            .height(TRACK_ROW_HEIGHT);

        let mut area = mouse_area(row_container)
            .on_enter(hover_enter)
            .on_exit(hover_exit);
        if let Some(message) = on_press {
            area = area.on_press(message);
        }
        if let Some(message) = on_right_press {
            area = area.on_right_press(message);
        }
        let body: Element<'_, M> = area.boxed();

        let remove_btn = button(icons::icon(icons::TRASH_SVG, 12.0, theme_cfg.text_muted))
            .style(styles::icon_control_button(theme_cfg))
            .padding([3, 5])
            .on_press(on_remove);

        container(
            row![slot, body, remove_btn]
                .spacing(4)
                .align_y(Alignment::Center)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 20.0,
                    bottom: 0.0,
                    left: 4.0,
                }),
        )
        .style(styles::queue_row_container(
            theme_cfg,
            highlighted,
            dragging,
        ))
        .width(Length::Fill)
        .height(TRACK_ROW_HEIGHT)
        .boxed()
    }
}

/// Lightweight track metadata slice rendered by [`PlayerBar`].
#[derive(Debug, Clone, Copy)]
pub struct PlayerTrackInfo<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
}

/// Playback state snapshot passed to [`PlayerBar::view`].
#[derive(Debug, Clone, Copy)]
pub struct PlayerPlaybackState {
    pub is_playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: f32,
    pub is_shuffle: bool,
    pub repeat_mode: RepeatMode,
}

/// Message callbacks wired into [`PlayerBar::view`].
pub struct PlayerBarActions<M> {
    pub on_previous: M,
    pub on_toggle_play_pause: M,
    pub on_stop: M,
    pub on_next: M,
    pub on_seek: fn(f32) -> M,
    pub on_seek_finished: M,
    pub on_volume_changed: fn(f32) -> M,
    pub on_volume_release: Option<M>,
    pub on_toggle_mute: M,
    pub on_toggle_shuffle: M,
    pub on_toggle_repeat: M,
    pub on_track_right_press: Option<M>,
}

/// Self-contained state and view component for a persistent media player bar.
#[derive(Debug, Default, Clone)]
pub struct PlayerBar {
    pub is_seeking: bool,
    pub seek_pos_ms: u64,
    cached_pos_sec: u64,
    cached_duration_ms: u64,
    cached_time_str: String,
    cached_volume_pct: u32,
    cached_volume_str: String,
}

impl PlayerBar {
    pub fn new() -> Self {
        let mut bar = Self::default();
        bar.update_position(0, 0);
        bar.update_volume(1.0);
        bar
    }

    pub fn update_position(&mut self, position_ms: u64, duration_ms: u64) {
        let active_pos = if self.is_seeking {
            self.seek_pos_ms
        } else {
            position_ms
        };
        let clamped = if duration_ms > 0 {
            active_pos.min(duration_ms)
        } else {
            active_pos
        };
        let sec = clamped / 1000;
        if sec != self.cached_pos_sec
            || duration_ms != self.cached_duration_ms
            || self.cached_time_str.is_empty()
        {
            self.cached_pos_sec = sec;
            self.cached_duration_ms = duration_ms;
            self.cached_time_str = format!(
                "{} / {}",
                DurationStr::from_ms(clamped).as_str(),
                DurationStr::from_ms(duration_ms).as_str()
            );
        }
    }

    pub fn update_volume(&mut self, volume: f32) {
        let pct = (volume * 100.0).round() as u32;
        if pct != self.cached_volume_pct || self.cached_volume_str.is_empty() {
            self.cached_volume_pct = pct;
            self.cached_volume_str = format!("{pct}%");
        }
    }

    pub fn on_seek(&mut self, ms: f32) {
        self.is_seeking = true;
        self.seek_pos_ms = ms as u64;
        self.update_position(self.seek_pos_ms, self.cached_duration_ms);
    }

    pub fn on_seek_finished(&mut self) -> u64 {
        self.is_seeking = false;
        self.update_position(self.seek_pos_ms, self.cached_duration_ms);
        self.seek_pos_ms
    }

    pub fn cached_time_label(&self) -> &str {
        if self.cached_time_str.is_empty() {
            "0:00 / 0:00"
        } else {
            &self.cached_time_str
        }
    }

    pub fn cached_volume_label(&self) -> &str {
        if self.cached_volume_str.is_empty() {
            "100%"
        } else {
            &self.cached_volume_str
        }
    }

    pub fn view_track_info<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        font: impl Into<Font>,
        current_track: Option<PlayerTrackInfo<'a>>,
        idle_subtitle: &'a str,
        current_cover: Option<&'a image::Handle>,
        on_right_press: Option<M>,
    ) -> Element<'a, M> {
        let font = font.into();
        let bar_fg = theme_cfg.player_bar_text_color();
        let bar_muted = iced::Color { a: 0.6, ..bar_fg };

        let cover_art = crate::cover_art(
            theme_cfg,
            current_cover,
            46.0,
            theme_cfg.border_radius.xs,
            icons::DISC_SVG,
            22.0,
            bar_fg,
        );

        let track_details = match current_track {
            Some(track) => column![
                Marquee::new(track.title)
                    .size(font.px(13.0))
                    .color(bar_fg)
                    .font(font.family),
                Marquee::new(track.subtitle)
                    .size(font.px(11.0))
                    .color(bar_muted)
                    .font(font.family),
            ],
            None => column![
                text(font, "No track playing")
                    .size(font.px(13.0))
                    .color(bar_fg),
                text(font, idle_subtitle)
                    .size(font.px(11.0))
                    .color(bar_muted),
            ],
        }
        .spacing(2)
        .width(Length::Fill);

        let content = row![cover_art, Space::new().width(10), track_details]
            .spacing(2)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        match (current_track, on_right_press) {
            (Some(_), Some(msg)) => mouse_area(content).on_right_press(msg).boxed(),
            _ => content.boxed(),
        }
    }

    pub fn view_controls<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        is_playing: bool,
        on_previous: M,
        on_toggle_play_pause: M,
        on_stop: M,
        on_next: M,
    ) -> Element<'a, M> {
        let bar_fg = theme_cfg.player_bar_text_color();

        let prev_btn = button(icons::icon(icons::PREV_SVG, 15.0, bar_fg))
            .padding([6, 8])
            .style(styles::player_bar_button(theme_cfg, false))
            .on_press(on_previous);

        let play_pause_btn = button(icons::icon(
            if is_playing {
                icons::PAUSE_SVG
            } else {
                icons::PLAY_SVG
            },
            17.0,
            theme_cfg.player_bar_bg_color(),
        ))
        .padding([8, 12])
        .style(styles::player_bar_play_button(theme_cfg))
        .on_press(on_toggle_play_pause);

        let stop_btn = button(icons::icon(icons::STOP_SVG, 13.0, bar_fg))
            .padding([6, 8])
            .style(styles::player_bar_button(theme_cfg, false))
            .on_press(on_stop);

        let next_btn = button(icons::icon(icons::NEXT_SVG, 15.0, bar_fg))
            .padding([6, 8])
            .style(styles::player_bar_button(theme_cfg, false))
            .on_press(on_next);

        row![prev_btn, play_pause_btn, stop_btn, next_btn]
            .spacing(6)
            .align_y(Alignment::Center)
            .boxed()
    }

    pub fn view_seek_bar<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        font: impl Into<Font>,
        position_ms: u64,
        duration_ms: u64,
        on_seek: impl Fn(f32) -> M + 'a,
        on_seek_finished: M,
    ) -> Element<'a, M> {
        let font = font.into();
        let bar_fg = theme_cfg.player_bar_text_color();
        let bar_muted = iced::Color { a: 0.6, ..bar_fg };

        let active_pos = if self.is_seeking {
            self.seek_pos_ms
        } else {
            position_ms
        };
        let clamped_active_pos = if duration_ms > 0 {
            active_pos.min(duration_ms)
        } else {
            active_pos
        };
        let time_info = text(font, self.cached_time_label())
            .size(font.px(10.0))
            .color(bar_muted);

        let seek_range_max = if duration_ms > 0 {
            duration_ms as f32
        } else {
            100.0
        };

        let seek_bar = slider(0.0..=seek_range_max, clamped_active_pos as f32, on_seek)
            .on_release(on_seek_finished)
            .style(styles::seek_slider_style(theme_cfg))
            .width(Length::Fill)
            .height(12);

        row![seek_bar, Space::new().width(8), time_info]
            .spacing(4)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .boxed()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn view_volume<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        font: impl Into<Font>,
        volume: f32,
        on_volume_changed: impl Fn(f32) -> M + 'a,
        on_volume_release: Option<M>,
        on_toggle_mute: M,
    ) -> Element<'a, M> {
        let font = font.into();
        let bar_fg = theme_cfg.player_bar_text_color();
        let bar_muted = iced::Color { a: 0.6, ..bar_fg };

        let mut vol_slider = slider(0.0..=1.0, volume, on_volume_changed)
            .step(0.01)
            .style(styles::volume_slider_style(theme_cfg))
            .width(90);

        if let Some(release_msg) = on_volume_release {
            vol_slider = vol_slider.on_release(release_msg);
        }

        let mute_btn = button(icons::icon(
            if volume <= 0.01 {
                icons::VOL_MUTE_SVG
            } else if volume < 0.5 {
                icons::VOL_LOW_SVG
            } else {
                icons::VOL_HIGH_SVG
            },
            15.0,
            bar_fg,
        ))
        .padding([4, 6])
        .style(styles::player_bar_button(theme_cfg, false))
        .on_press(on_toggle_mute);

        row![
            mute_btn,
            vol_slider,
            text(font, self.cached_volume_label())
                .size(font.px(11.0))
                .color(bar_muted)
                .width(32),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .boxed()
    }

    pub fn view_options<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        is_shuffle: bool,
        repeat_mode: RepeatMode,
        on_toggle_shuffle: M,
        on_toggle_repeat: M,
    ) -> Element<'a, M> {
        let bar_fg = theme_cfg.player_bar_text_color();

        let shuffle_btn = button(icons::icon(
            icons::SHUFFLE_SVG,
            15.0,
            if is_shuffle {
                theme_cfg.primary
            } else {
                bar_fg
            },
        ))
        .padding([6, 8])
        .style(styles::player_bar_button(theme_cfg, is_shuffle))
        .on_press(on_toggle_shuffle);

        let repeat_active = repeat_mode != RepeatMode::Off;
        let repeat_svg = match repeat_mode {
            RepeatMode::One => icons::REPEAT_ONE_SVG,
            RepeatMode::Off | RepeatMode::All => icons::REPEAT_SVG,
        };
        let repeat_btn = button(icons::icon(
            repeat_svg,
            15.0,
            if repeat_active {
                theme_cfg.primary
            } else {
                bar_fg
            },
        ))
        .padding([6, 8])
        .style(styles::player_bar_button(theme_cfg, repeat_active))
        .on_press(on_toggle_repeat);

        row![shuffle_btn, repeat_btn]
            .spacing(4)
            .align_y(Alignment::Center)
            .boxed()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn view<'a, M: Clone + 'a>(
        &'a self,
        theme_cfg: &'a ThemeConfig,
        font: impl Into<Font>,
        current_track: Option<PlayerTrackInfo<'a>>,
        idle_subtitle: &'a str,
        current_cover: Option<&'a image::Handle>,
        playback: PlayerPlaybackState,
        actions: PlayerBarActions<M>,
    ) -> Element<'a, M> {
        let font = font.into();
        let bar_fg = theme_cfg.player_bar_text_color();
        let bar_muted = iced::Color { a: 0.6, ..bar_fg };

        let track_section = self.view_track_info(
            theme_cfg,
            font,
            current_track,
            idle_subtitle,
            current_cover,
            actions.on_track_right_press,
        );

        let buttons = self.view_controls(
            theme_cfg,
            playback.is_playing,
            actions.on_previous,
            actions.on_toggle_play_pause,
            actions.on_stop,
            actions.on_next,
        );

        let active_pos = if self.is_seeking {
            self.seek_pos_ms
        } else {
            playback.position_ms
        };
        let clamped_active_pos = if playback.duration_ms > 0 {
            active_pos.min(playback.duration_ms)
        } else {
            active_pos
        };
        let time_info = text(font, self.cached_time_label())
            .size(font.px(10.0))
            .align_x(Alignment::End)
            .color(bar_muted);

        let buttons_width = 176.0;

        let center_controls = container(buttons)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);

        let options = self.view_options(
            theme_cfg,
            playback.is_shuffle,
            playback.repeat_mode,
            actions.on_toggle_shuffle,
            actions.on_toggle_repeat,
        );
        let vol = self.view_volume(
            theme_cfg,
            font,
            playback.volume,
            actions.on_volume_changed,
            actions.on_volume_release,
            actions.on_toggle_mute,
        );
        let right_controls = row![options, Space::new().width(6), vol]
            .spacing(4)
            .align_y(Alignment::Center);

        let sides_row = row![
            container(track_section)
                .width(Length::Fill)
                .align_y(Alignment::Center),
            Space::new().width(buttons_width + 48.0),
            container(right_controls)
                .width(Length::Fill)
                .align_x(Alignment::End)
                .align_y(Alignment::Center),
        ]
        .spacing(0)
        .align_y(Alignment::Center)
        .padding([0, 16])
        .width(Length::Fill)
        .height(Length::Fill);

        let seek_range_max = if playback.duration_ms > 0 {
            playback.duration_ms as f32
        } else {
            100.0
        };

        let seek_bar = slider(
            0.0..=seek_range_max,
            clamped_active_pos as f32,
            actions.on_seek,
        )
        .on_release(actions.on_seek_finished)
        .style(styles::seek_slider_style(theme_cfg))
        .width(Length::Fill)
        .height(12);

        let top_right_timing = row![Space::new().width(Length::Fill), time_info]
            .padding(iced::Padding {
                top: 8.0,
                right: 20.0,
                bottom: 0.0,
                left: 0.0,
            })
            .width(Length::Fill);

        let seek_bar_layer = offset_y(-5.0, seek_bar.boxed());

        let bar_stack = stack![sides_row, center_controls, top_right_timing, seek_bar_layer]
            .width(Length::Fill)
            .height(72);

        container(bar_stack)
            .style(styles::player_bar_container(theme_cfg))
            .width(Length::Fill)
            .height(72)
            .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    #[derive(Clone)]
    enum Msg {
        Prev,
        PlayPause,
        Stop,
        Next,
        Seek(f32),
        SeekDone,
        Volume(f32),
        Mute,
        Shuffle,
        Repeat,
        Noop,
    }

    #[test]
    fn test_duration_formatting() {
        assert_eq!(format_duration(500), "0:00");
        assert_eq!(format_duration(65000), "1:05");
        assert_eq!(format_duration(3665000), "1:01:05");

        let stack = DurationStr::from_ms(3665000);
        assert_eq!(stack.as_str(), "1:01:05");
        assert_eq!(&*stack, "1:01:05");
    }

    #[test]
    fn test_repeat_mode_cycle() {
        assert_eq!(RepeatMode::Off.next(), RepeatMode::All);
        assert_eq!(RepeatMode::All.next(), RepeatMode::One);
        assert_eq!(RepeatMode::One.next(), RepeatMode::Off);
    }

    #[test]
    fn test_player_bar_and_track_row_render() {
        let theme_cfg = ThemeConfig::default();
        let mut bar = PlayerBar::new();
        bar.update_position(65_000, 180_000);
        bar.update_volume(0.75);
        assert_eq!(bar.cached_time_label(), "1:05 / 3:00");
        assert_eq!(bar.cached_volume_label(), "75%");

        let _bar_el = bar.view(
            &theme_cfg,
            Font::DEFAULT,
            Some(PlayerTrackInfo {
                title: "Song Title",
                subtitle: "Artist • Album",
            }),
            "Cadence",
            None,
            PlayerPlaybackState {
                is_playing: true,
                position_ms: 65_000,
                duration_ms: 180_000,
                volume: 0.75,
                is_shuffle: false,
                repeat_mode: RepeatMode::All,
            },
            PlayerBarActions {
                on_previous: Msg::Prev,
                on_toggle_play_pause: Msg::PlayPause,
                on_stop: Msg::Stop,
                on_next: Msg::Next,
                on_seek: Msg::Seek,
                on_seek_finished: Msg::SeekDone,
                on_volume_changed: Msg::Volume,
                on_volume_release: None,
                on_toggle_mute: Msg::Mute,
                on_toggle_shuffle: Msg::Shuffle,
                on_toggle_repeat: Msg::Repeat,
                on_track_right_press: None,
            },
        );

        let row = TrackRow {
            theme: &theme_cfg,
            font: Font::DEFAULT,
            index: 0,
            title: "Track 1".into(),
            artist: "Artist".into(),
            duration: "3:00".into(),
            highlighted: true,
            dragging: false,
            show_handle: false,
            on_press: Some(Msg::Noop),
            on_right_press: None,
            drag_start: Msg::Noop,
            drag_release: Msg::Noop,
            hover_enter: Msg::Noop,
            hover_exit: Msg::Noop,
            on_remove: Msg::Noop,
        };
        let _row_el = row.view();
    }
}
