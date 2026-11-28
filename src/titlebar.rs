use std::borrow::Cow;

use iced::mouse::Interaction;
use iced::widget::{Space, Widget, column, container, mouse_area, row};
use iced::window::Direction;
use iced::{Alignment, Element, Length};

use crate::{button, font::Font, icons, styles, text, theme::ThemeConfig};

#[cfg(windows)]
pub mod windows;

/// Default height of the standalone custom window titlebar in logical pixels.
pub const DEFAULT_TITLEBAR_HEIGHT: f32 = 30.0;

/// Thickness of the invisible edge resize grab strips in logical pixels.
pub const RESIZE_EDGE_PX: f32 = 5.0;

/// Size of the invisible corner resize grab targets in logical pixels.
pub const RESIZE_CORNER_PX: f32 = 8.0;

/// Messages emitted by the minimize, maximize/restore, and close buttons.
#[derive(Clone, Debug)]
pub struct WindowControlActions<M> {
    pub on_minimize: M,
    pub on_toggle_maximize: M,
    pub on_close: M,
}

/// Messages emitted by [`titlebar`] and [`titlebar_with_height`].
#[derive(Clone, Debug)]
pub struct TitlebarActions<M> {
    pub on_drag: M,
    pub on_system_menu: Option<M>,
    pub controls: WindowControlActions<M>,
}

/// Renders the custom themed window titlebar with drag, optional system menu,
/// and window control buttons at [`DEFAULT_TITLEBAR_HEIGHT`].
pub fn titlebar<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    is_maximized: bool,
    is_focused: bool,
    actions: TitlebarActions<M>,
) -> Element<'a, M> {
    titlebar_with_height(
        theme_cfg,
        font,
        title,
        DEFAULT_TITLEBAR_HEIGHT,
        is_maximized,
        is_focused,
        actions,
    )
}

/// Renders the custom themed window titlebar with a custom height in logical pixels.
pub fn titlebar_with_height<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    height: f32,
    is_maximized: bool,
    is_focused: bool,
    actions: TitlebarActions<M>,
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
        .height(Length::Fixed(height))
        .align_y(Alignment::Center),
    )
    .on_press(actions.on_drag);

    if let Some(sys_menu) = actions.on_system_menu {
        drag_region = drag_region.on_right_press(sys_menu);
    }

    let controls = window_controls_row(theme_cfg, is_maximized, is_focused, actions.controls);

    let bar = row![drag_region, controls]
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fixed(height));

    container(bar)
        .style(styles::titlebar_container(theme_cfg))
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .boxed()
}

/// Renders the Minimize, Maximize/Restore, and Close window control buttons.
pub fn window_controls_row<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    is_maximized: bool,
    is_focused: bool,
    actions: WindowControlActions<M>,
) -> Element<'a, M> {
    let min_btn = window_control_btn(
        icons::WINDOW_MINIMIZE_SVG,
        #[cfg(windows)]
        "\u{E921}",
        theme_cfg,
        false,
        is_focused,
        None,
        actions.on_minimize,
    );

    #[cfg(target_os = "windows")]
    let max_override = windows::snap_layouts::maximize_button_status();
    #[cfg(not(target_os = "windows"))]
    let max_override = None;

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
        actions.on_toggle_maximize,
    );

    let close_btn = window_control_btn(
        icons::WINDOW_CLOSE_SVG,
        #[cfg(windows)]
        "\u{E8BB}",
        theme_cfg,
        true,
        is_focused,
        None,
        actions.on_close,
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

    #[cfg(windows)]
    let content: Element<'a, M> = crate::font::windows_caption_font()
        .map(|font| {
            iced::widget::text(win_glyph)
                .font(font)
                .size(10)
                .line_height(1.0)
                .boxed()
        })
        .unwrap_or_else(|| icons::icon(svg_str, ICON_SIZE, icon_color).boxed());

    #[cfg(not(windows))]
    let content: Element<'a, M> = icons::icon(svg_str, ICON_SIZE, icon_color).boxed();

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
    on_drag_resize: impl Fn(Direction) -> M,
) -> Element<'a, M> {
    let top_row = row![
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            on_drag_resize(Direction::NorthWest),
            Interaction::ResizingDiagonallyDown,
        ),
        resize_handle(
            Length::Fill,
            Length::Fixed(RESIZE_EDGE_PX),
            on_drag_resize(Direction::North),
            Interaction::ResizingVertically,
        ),
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            on_drag_resize(Direction::NorthEast),
            Interaction::ResizingDiagonallyUp,
        ),
    ]
    .width(Length::Fill);

    let middle_row = row![
        resize_handle(
            Length::Fixed(RESIZE_EDGE_PX),
            Length::Fill,
            on_drag_resize(Direction::West),
            Interaction::ResizingHorizontally,
        ),
        Space::new().width(Length::Fill).height(Length::Fill),
        resize_handle(
            Length::Fixed(RESIZE_EDGE_PX),
            Length::Fill,
            on_drag_resize(Direction::East),
            Interaction::ResizingHorizontally,
        ),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let bottom_row = row![
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            on_drag_resize(Direction::SouthWest),
            Interaction::ResizingDiagonallyUp,
        ),
        resize_handle(
            Length::Fill,
            Length::Fixed(RESIZE_EDGE_PX),
            on_drag_resize(Direction::South),
            Interaction::ResizingVertically,
        ),
        resize_handle(
            Length::Fixed(RESIZE_CORNER_PX),
            Length::Fixed(RESIZE_CORNER_PX),
            on_drag_resize(Direction::SouthEast),
            Interaction::ResizingDiagonallyDown,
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
    on_press: M,
    interaction: Interaction,
) -> Element<'a, M> {
    mouse_area(Space::new().width(width).height(height))
        .on_press(on_press)
        .interaction(interaction)
        .boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    enum Msg {
        Drag,
        SysMenu,
        Minimize,
        Maximize,
        Close,
        Resize(Direction),
    }

    #[test]
    fn test_titlebar_and_resize_handles_render() {
        let theme_cfg = ThemeConfig::default();
        let controls = WindowControlActions {
            on_minimize: Msg::Minimize,
            on_toggle_maximize: Msg::Maximize,
            on_close: Msg::Close,
        };
        let _row = window_controls_row(&theme_cfg, false, true, controls.clone());
        let _bar = titlebar(
            &theme_cfg,
            Font::DEFAULT,
            "Cadence Demo",
            false,
            true,
            TitlebarActions {
                on_drag: Msg::Drag,
                on_system_menu: Some(Msg::SysMenu),
                controls,
            },
        );
        let _handles = resize_handles_overlay(Msg::Resize);
    }
}
