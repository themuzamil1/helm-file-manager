//! Helm: Settings > Layout > Sidebar sections. One row per sidebar section of the
//! active profile: move it, show or hide it, and rename or delete the user's own.
use crate::app::App;
use crate::input::action::Action;
use crate::ui::sidebar::sidebar_label;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Hsla, MouseButton, SharedString};
use gpui_component::{h_flex, v_flex};

impl App {
    pub(crate) fn render_sidebar_sections_page(
        &mut self,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        primary: Hsla,
        primary_fg: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sections = self.state.profiles.active().sidebar_sections.clone();
        let count = sections.len();
        let mut list = v_flex().w_full().gap_1();
        for (index, section) in sections.iter().enumerate() {
            let name = section
                .custom
                .as_ref()
                .map_or_else(|| sidebar_label(&section.kind), |c| c.name.clone());
            let mut buttons = h_flex().gap_1().flex_shrink_0();
            if index > 0 {
                buttons = buttons.child(button(
                    format!("sec-up-{index}"),
                    "↑",
                    rust_i18n::t!("sp_section_up").to_string(),
                    fg,
                    border,
                    Action::MoveSidebarSectionUp(index),
                    cx,
                ));
            }
            if index + 1 < count {
                buttons = buttons.child(button(
                    format!("sec-down-{index}"),
                    "↓",
                    rust_i18n::t!("sp_section_down").to_string(),
                    fg,
                    border,
                    Action::MoveSidebarSectionDown(index),
                    cx,
                ));
            }
            let (toggle, hidden) = if section.hidden {
                (rust_i18n::t!("sp_section_show").to_string(), false)
            } else {
                (rust_i18n::t!("sp_section_hide").to_string(), true)
            };
            buttons = buttons.child(button(
                format!("sec-vis-{index}"),
                &toggle,
                toggle.clone(),
                fg,
                border,
                Action::SetSidebarSectionHidden { index, hidden },
                cx,
            ));
            if section.is_custom() {
                buttons = buttons
                    .child(button(
                        format!("sec-rename-{index}"),
                        &rust_i18n::t!("sidebar_rename_section"),
                        String::new(),
                        fg,
                        border,
                        Action::OpenRenameSidebarSection(index),
                        cx,
                    ))
                    .child(button(
                        format!("sec-delete-{index}"),
                        &rust_i18n::t!("sidebar_delete_section"),
                        String::new(),
                        fg,
                        border,
                        Action::DeleteSidebarSection(index),
                        cx,
                    ));
            }
            let mut title = v_flex().min_w(px(0.)).flex_1().child(
                div()
                    .text_sm()
                    .text_color(if section.hidden { muted } else { fg })
                    .when(section.hidden, |d| d.line_through())
                    .child(name),
            );
            if section.is_custom() {
                title = title.child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(rust_i18n::t!("sp_section_custom_hint").to_string()),
                );
            }
            list = list.child(
                h_flex()
                    .w_full()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .items_center()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(border)
                    .child(title)
                    .child(buttons),
            );
        }
        let footer = h_flex()
            .w_full()
            .gap_2()
            .pt_3()
            .child(
                div()
                    .id("sec-new")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(primary)
                    .text_color(primary_fg)
                    .text_sm()
                    .cursor_pointer()
                    .child(format!("+ {}", rust_i18n::t!("sidebar_new_section")))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.process_actions(vec![Action::NewSidebarSection { after: None }]);
                            cx.notify();
                        }),
                    ),
            )
            .child(button(
                "sec-reset".to_string(),
                &rust_i18n::t!("sidebar_restore_order"),
                String::new(),
                fg,
                border,
                Action::ResetSidebarSections,
                cx,
            ));
        v_flex()
            .w_full()
            .gap_2()
            .child(list)
            .child(footer)
            .into_any_element()
    }
}

fn button(
    id: String,
    text: &str,
    _label: String,
    fg: Hsla,
    border: Hsla,
    action: Action,
    cx: &mut Context<App>,
) -> AnyElement {
    div()
        .id(SharedString::from(id))
        .px_2()
        .py(px(2.))
        .min_w(px(28.))
        .flex()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(border)
        .text_xs()
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(border))
        .child(text.to_string())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.process_actions(vec![action.clone()]);
                cx.notify();
            }),
        )
        .into_any_element()
}
