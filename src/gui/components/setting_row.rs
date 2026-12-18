use gpui_kit::*;

pub struct SettingRow {
    title: SharedString,
    description: SharedString,
    control: AnyElement,
}

impl SettingRow {
    pub fn new(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            control: control.into_any_element(),
        }
    }
}

impl IntoElement for SettingRow {
    type Element = Div;

    fn into_element(self) -> Self::Element {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .py_3()
            .child(
                div()
                    .flex_1()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight(400.0))
                            .text_color(rgb(crate::gui::theme::TEXT_PRIMARY))
                            .child(self.title),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(crate::gui::theme::TEXT_SECONDARY))
                            .child(self.description),
                    ),
            )
            .child(self.control)
    }
}
