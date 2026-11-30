use std::borrow::Cow;
use std::time::Instant;

use iced::mouse::Interaction;
use iced::widget::{Space, Widget, column, container, mouse_area, row};
use iced::window::{self, Direction, Id};
use iced::{Alignment, Element, Length, Padding, Task};

use cadence_component::{button, icons, styles, text};
use cadence_font::Font;
use cadence_theme::ThemeConfig;

/// Default height of the standalone custom window titlebar in logical pixels.
pub const STANDALONE_TITLEBAR_HEIGHT: f32 = 30.0;

/// Thickness of the invisible edge resize grab strips in logical pixels.
pub const RESIZE_EDGE_PX: f32 = 5.0;

/// Size of the invisible corner resize grab targets in logical pixels.
pub const RESIZE_CORNER_PX: f32 = 8.0;

/// Messages emitted by the minimize, maximize/restore, and close buttons.
#[derive(Clone, Debug)]
pub struct WindowControlMessages<M> {
    pub on_minimize: M,
    pub on_toggle_maximize: M,
    pub on_close: M,
}

/// Messages emitted by [`Titlebar::view`].
#[derive(Clone, Debug)]
pub struct TitlebarMessages<M> {
    pub on_drag_press: M,
    pub on_system_menu: Option<M>,
    pub controls: WindowControlMessages<M>,
}

/// Outcome of handling a left-press on a custom titlebar drag region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlebarPressOutcome {
    DragStarted,
    ToggleMaximized,
}

/// Tracks double-clicks on a custom titlebar drag region to toggle maximize vs drag.
#[derive(Debug, Default, Clone, Copy)]
pub struct TitlebarPressTracker {
    last_press: Option<Instant>,
    double_click_ms: u128,
}

impl TitlebarPressTracker {
    pub const DEFAULT_DOUBLE_CLICK_MS: u128 = 350;

    pub const fn new() -> Self {
        Self {
            last_press: None,
            double_click_ms: Self::DEFAULT_DOUBLE_CLICK_MS,
        }
    }

    /// Registers a press and returns whether it should trigger a double-click
    /// maximize toggle or a window drag.
    pub fn record_press(&mut self) -> TitlebarPressOutcome {
        let now = Instant::now();
        let is_double_click = self
            .last_press
            .is_some_and(|prev| now.duration_since(prev).as_millis() < self.double_click_ms);
        if is_double_click {
            self.last_press = None;
            TitlebarPressOutcome::ToggleMaximized
        } else {
            self.last_press = Some(now);
            TitlebarPressOutcome::DragStarted
        }
    }

    /// Convenience helper that runs [`window::toggle_maximize`] (mapping the
    /// resulting `is_maximized` state through `on_maximized_changed`) on double-click,
    /// or [`window::drag`] on single press.
    pub fn handle_press<M: Send + 'static>(
        &mut self,
        id: Id,
        on_maximized_changed: fn(bool) -> M,
    ) -> Task<M> {
        match self.record_press() {
            TitlebarPressOutcome::ToggleMaximized => Task::batch([
                window::toggle_maximize(id),
                window::is_maximized(id).map(on_maximized_changed),
            ]),
            TitlebarPressOutcome::DragStarted => window::drag(id),
        }
    }
}

pub struct Titlebar;

impl Titlebar {
    /// Renders the custom themed window titlebar with drag, optional system menu,
    /// and window control buttons.
    pub fn view<'a, M: Clone + 'static>(
        theme_cfg: &'a ThemeConfig,
        font: impl Into<Font>,
        title: impl Into<Cow<'a, str>>,
        is_maximized: bool,
        is_focused: bool,
        messages: TitlebarMessages<M>,
    ) -> Element<'a, M> {
        let font = font.into();
        let mut drag_region = mouse_area(
            container(
                text(font, title)
                    .size(font.px(11.0))
                    .line_height(1.0)
                    .color(theme_cfg.text_muted),
            )
            .padding([0, 12])
            .width(Length::Fill)
            .height(Length::Fixed(STANDALONE_TITLEBAR_HEIGHT))
            .align_y(Alignment::Center),
        )
        .on_press(messages.on_drag_press);

        if let Some(sys_menu) = messages.on_system_menu {
            drag_region = drag_region.on_right_press(sys_menu);
        }

        let controls = window_controls_row(theme_cfg, is_maximized, is_focused, messages.controls);

        let bar = row![drag_region, controls]
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fixed(STANDALONE_TITLEBAR_HEIGHT));

        container(bar)
            .style(styles::titlebar_container(theme_cfg))
            .width(Length::Fill)
            .height(Length::Fixed(STANDALONE_TITLEBAR_HEIGHT))
            .boxed()
    }
}

/// Renders the Minimize, Maximize/Restore, and Close window control buttons.
pub fn window_controls_row<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    is_maximized: bool,
    is_focused: bool,
    messages: WindowControlMessages<M>,
) -> Element<'a, M> {
    let min_btn = window_control_btn(
        icons::WINDOW_MINIMIZE_SVG,
        #[cfg(windows)]
        "\u{E921}",
        theme_cfg,
        false,
        is_focused,
        None,
        messages.on_minimize,
    );

    let max_override = cfg_select! {
        windows => crate::decorations::snap_layouts::maximize_button_status(),
        _ => None,
    };

    let max_btn = window_control_btn(
        if is_maximized {
            icons::WINDOW_RESTORE_SVG
        } else {
            icons::WINDOW_MAXIMIZE_SVG
        },
        #[cfg(windows)]
        if is_maximized { "\u{E923}" } else { "\u{E922}" },
        theme_cfg,
        false,
        is_focused,
        max_override,
        messages.on_toggle_maximize,
    );

    let close_btn = window_control_btn(
        icons::WINDOW_CLOSE_SVG,
        #[cfg(windows)]
        "\u{E8BB}",
        theme_cfg,
        true,
        is_focused,
        None,
        messages.on_close,
    );

    row![min_btn, max_btn, close_btn]
        .align_y(Alignment::Center)
        .height(Length::Fill)
        .boxed()
}

fn window_control_btn<'a, M: Clone + 'static>(
    svg_str: &'static str,
    #[cfg(windows)] win_glyph: &'static str,
    theme_cfg: &'a ThemeConfig,
    is_close: bool,
    is_focused: bool,
    override_status: Option<iced::widget::button::Status>,
    on_press: M,
) -> Element<'a, M> {
    const ICON_SIZE: f32 = 14.0;
    const BTN_WIDTH: f32 = if cfg!(windows) { 46.0 } else { 42.0 };

    let icon_color = if is_focused {
        theme_cfg.text
    } else {
        theme_cfg.text_muted
    };

    let content: Element<'a, M> = cfg_select! {
        windows => cadence_font::windows_icon_font()
            .map(|font| {
                iced::widget::text(win_glyph)
                    .font(font)
                    .size(10)
                    .line_height(1.0)
                    .boxed()
            })
            .unwrap_or_else(|| icons::icon(svg_str, ICON_SIZE, icon_color).boxed()),
        _ => icons::icon(svg_str, ICON_SIZE, icon_color).boxed(),
    };

    button(
        container(content)
            .width(Length::Fixed(BTN_WIDTH))
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .height(Length::Fill)
    .padding(0)
    .style(styles::window_control_button(
        theme_cfg,
        is_close,
        is_focused,
        override_status,
    ))
    .on_press(on_press)
    .boxed()
}

/// Renders invisible 8-direction resize handles along the window edges and corners.
/// The interior uses `Space` so all normal UI pointer events pass through.
pub fn resize_handles_overlay<'a, M: Clone + 'static>(
    on_drag_resize: impl Fn(Direction) -> M + Copy,
) -> Element<'a, M> {
    let top_row = row![
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            Interaction::ResizingDiagonallyDown,
            on_drag_resize(Direction::NorthWest),
        ),
        resize_handle(
            Length::Fill,
            Length::Fixed(RESIZE_EDGE_PX),
            Interaction::ResizingVertically,
            on_drag_resize(Direction::North),
        ),
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            Interaction::ResizingDiagonallyUp,
            on_drag_resize(Direction::NorthEast),
        ),
    ]
    .width(Length::Fill);

    let middle_row = row![
        resize_handle(
            Length::Fixed(RESIZE_EDGE_PX),
            Length::Fill,
            Interaction::ResizingHorizontally,
            on_drag_resize(Direction::West),
        ),
        Space::new().width(Length::Fill).height(Length::Fill),
        resize_handle(
            Length::Fixed(RESIZE_EDGE_PX),
            Length::Fill,
            Interaction::ResizingHorizontally,
            on_drag_resize(Direction::East),
        ),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let bottom_row = row![
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            Interaction::ResizingDiagonallyUp,
            on_drag_resize(Direction::SouthWest),
        ),
        resize_handle(
            Length::Fill,
            Length::Fixed(RESIZE_EDGE_PX),
            Interaction::ResizingVertically,
            on_drag_resize(Direction::South),
        ),
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            Interaction::ResizingDiagonallyDown,
            on_drag_resize(Direction::SouthEast),
        ),
    ]
    .width(Length::Fill)
    .align_y(Alignment::End);

    column![top_row, middle_row, bottom_row]
        .width(Length::Fill)
        .height(Length::Fill)
        .boxed()
}

fn resize_handle<'a, M: Clone + 'static>(
    width: Length,
    height: Length,
    interaction: Interaction,
    on_press: M,
) -> Element<'a, M> {
    mouse_area(Space::new().width(width).height(height))
        .on_press(on_press)
        .interaction(interaction)
        .boxed()
}

cfg_select! {
    windows => {
        /// `winit`'s `undecorated_shadow` shifts the unmaximized client rect down
        /// by 1 px in `WM_NCCALCSIZE`, clipping the bottom 1 px of the window. Wrapping the
        /// root view in this helper reserves 1 px at the bottom when unmaximized on Windows.
        pub fn unmaximized_window_frame<'a, M: 'a>(
            custom_titlebar: bool,
            is_maximized: bool,
            content: Element<'a, M>,
        ) -> Element<'a, M> {
            if custom_titlebar && !is_maximized {
                container(content)
                    .padding(Padding {
                        top: 0.0,
                        right: 0.0,
                        bottom: 1.0,
                        left: 0.0,
                    })
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .boxed()
            } else {
                content
            }
        }
    }
    _ => {
        #[inline(always)]
        /// No-op on non-Windows platforms.
        pub fn unmaximized_window_frame<'a, M: 'a>(
            _custom_titlebar: bool,
            _is_maximized: bool,
            content: Element<'a, M>,
        ) -> Element<'a, M> {
            content
        }
    }
}
