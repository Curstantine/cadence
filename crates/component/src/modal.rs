use iced::widget::{Widget, container, mouse_area, stack};
use iced::{Background, Color, Element, Length};

use cadence_theme::ThemeConfig;

use crate::styles;

/// Renders `content` inside a themed modal dialog centered over a translucent
/// full-window backdrop. Clicking the backdrop emits `on_dismiss`.
pub fn modal<'a, M: Clone + 'a>(
    theme_cfg: &'a ThemeConfig,
    content: impl Into<Element<'a, M>>,
    width: impl Into<Length>,
    on_dismiss: M,
) -> Element<'a, M> {
    let backdrop = mouse_area(
        container(iced::widget::Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.5))),
                ..Default::default()
            }),
    )
    .on_press(on_dismiss);

    let dialog = container(content.into())
        .width(width)
        .padding(20)
        .style(styles::dialog_container(theme_cfg));

    // Swallow clicks on the dialog box itself so they don't bubble to the backdrop.
    let dialog_blocker = mouse_area(dialog);

    let centered = container(dialog_blocker)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

    stack([backdrop.boxed(), centered.boxed()]).boxed()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::Widget;

    #[test]
    fn test_modal_renders() {
        let theme_cfg = ThemeConfig::default();
        let _el: Element<'_, ()> = modal(
            &theme_cfg,
            iced::widget::text("Confirm?").boxed(),
            360.0,
            (),
        );
    }
}
