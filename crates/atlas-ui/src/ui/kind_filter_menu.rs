//! Helm: the bottom-bar "show only" filter. Lists the kinds (Images, Videos…)
//! and extensions (.md, .txt…) found in the folder, with counts; ticking any of
//! them shows only those files. Folders always stay visible.
use crate::app::App;
use crate::ui::glass::ControlColors;
use crate::ui::icons::{theme_icon, AtlasIcon};
use atlas_model::file_entry::{file_category, FileEntry, FileKind};
use atlas_model::pane::TabId;
use gpui::prelude::*;
use gpui::ColorExt as _;
use gpui::{div, px, AnyElement, App as GpuiApp, Entity, Hsla, SharedString, Window};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{h_flex, ActiveTheme as _, Sizable as _};
use std::collections::HashMap;

/// At most this many extensions are listed (the most common ones).
const MAX_EXTENSIONS: usize = 14;

/// Kinds and extensions of the files the pane shows now, with counts.
fn options(app: &App, pane: TabId) -> (Vec<(String, String, usize)>, Vec<(String, usize)>) {
    let Some(ts) = app.state.tab_states.get(&pane) else {
        return (Vec::new(), Vec::new());
    };
    let columns = app
        .tab_data_for(pane)
        .is_some_and(|tab| tab.view_mode == atlas_model::settings::ViewMode::Miller);
    let entries: &[FileEntry] = if columns {
        ts.miller
            .columns
            .get(ts.miller.focused)
            .map_or(&ts.entries[..], |col| &col.entries[..])
    } else {
        &ts.entries[..]
    };
    let mut kinds: HashMap<&'static str, usize> = HashMap::new();
    let mut exts: HashMap<String, usize> = HashMap::new();
    for entry in entries.iter().filter(|e| e.kind() != FileKind::Dir) {
        let ext = entry.extension().map(|e| e.to_ascii_lowercase());
        *kinds
            .entry(file_category(&entry.kind(), ext.as_deref()))
            .or_default() += 1;
        if let Some(ext) = ext {
            *exts.entry(ext.to_string()).or_default() += 1;
        }
    }
    let mut kinds: Vec<_> = kinds
        .into_iter()
        .map(|(key, n)| (format!("cat:{key}"), rust_i18n::t!(key).into_owned(), n))
        .collect();
    kinds.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
    let mut exts: Vec<_> = exts.into_iter().collect();
    exts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    exts.truncate(MAX_EXTENSIONS);
    (kinds, exts)
}

fn toggle(view: &Entity<App>, pane: TabId, key: Option<String>, cx: &mut GpuiApp) {
    view.update(cx, |this, cx| {
        if let Some(ts) = this.state.tab_states.get_mut(&pane) {
            match key {
                Some(key) => {
                    if !ts.kind_filter.remove(&key) {
                        ts.kind_filter.insert(key);
                    }
                }
                None => ts.kind_filter.clear(),
            }
        }
        this.notify_pane(pane, cx);
        cx.notify();
    });
}

pub(crate) fn kind_filter_button(
    view: Entity<App>,
    pane: TabId,
    active: bool,
    controls: ControlColors,
    accent: Hsla,
    windows_theme: bool,
) -> AnyElement {
    let menu_view = view.clone();
    Button::new(SharedString::from(format!("kind-filter-{}", pane.0)))
        .ghost()
        .xsmall()
        .child(theme_icon(
            AtlasIcon::Funnel,
            14.0,
            if active { accent } else { controls.foreground },
            windows_theme,
        ))
        .dropdown_menu_with_anchor(gpui::Anchor::BottomRight, move |menu, _window, cx| {
            let view = menu_view.clone();
            let (muted, accent, any_selected, (kinds, exts)) = {
                let app = view.read(cx);
                (
                    cx.theme().muted_foreground,
                    accent,
                    app.state
                        .tab_states
                        .get(&pane)
                        .is_some_and(|ts| !ts.kind_filter.is_empty()),
                    options(app, pane),
                )
            };
            // Rows toggle without closing the menu, so several can be ticked;
            // the check mark reads the live filter on every frame.
            let option = |key: String, label: String, count: usize| {
                let v = view.clone();
                let toggle_view = view.clone();
                PopupMenuItem::element(move |_: &mut Window, cx| {
                    let checked = v
                        .read(cx)
                        .state
                        .tab_states
                        .get(&pane)
                        .is_some_and(|ts| ts.kind_filter.contains(&key));
                    let key = key.clone();
                    let toggle_view = toggle_view.clone();
                    h_flex()
                        .id(SharedString::from(format!("kf-{}-{key}", pane.0)))
                        .w(px(190.))
                        .gap_2()
                        .child(div().w(px(12.)).text_color(accent).child(if checked {
                            "✓"
                        } else {
                            ""
                        }))
                        .child(div().flex_1().child(label.clone()))
                        .child(div().text_color(muted).child(count.to_string()))
                        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                            cx.stop_propagation();
                            toggle(&toggle_view, pane, Some(key.clone()), cx);
                        })
                })
            };
            let mut menu = menu;
            // Always the first row; it reads the live filter, so it lights up
            // as soon as anything is ticked while the menu is open.
            {
                let v = view.clone();
                let clear_view = view.clone();
                menu = menu
                    .item(PopupMenuItem::element(move |_: &mut Window, cx| {
                        let active = v
                            .read(cx)
                            .state
                            .tab_states
                            .get(&pane)
                            .is_some_and(|ts| !ts.kind_filter.is_empty());
                        let clear_view = clear_view.clone();
                        h_flex()
                            .id(SharedString::from(format!("kf-{}-show-all", pane.0)))
                            .w(px(190.))
                            .gap_2()
                            .px_1()
                            .py(px(2.))
                            .rounded(px(6.))
                            .when(active, |row| {
                                row.bg(accent.opacity(0.16))
                                    .text_color(accent)
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                            })
                            .when(!active, |row| row.text_color(muted))
                            .child(div().w(px(12.)).child(if active { "✕" } else { "✓" }))
                            .child(if active {
                                rust_i18n::t!("kind_filter_clear").to_string()
                            } else {
                                rust_i18n::t!("kind_filter_all_shown").to_string()
                            })
                            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                                cx.stop_propagation();
                                toggle(&clear_view, pane, None, cx);
                            })
                    }))
                    .separator();
            }
            let _ = any_selected;
            if kinds.is_empty() {
                menu = menu.label(rust_i18n::t!("kind_filter_empty").to_string());
            } else {
                menu = menu.label(rust_i18n::t!("kind_filter_kinds").to_string());
            }
            for (key, label, count) in kinds {
                menu = menu.item(option(key, label, count));
            }
            if !exts.is_empty() {
                menu = menu
                    .separator()
                    .label(rust_i18n::t!("kind_filter_extensions").to_string());
            }
            for (ext, count) in exts {
                menu = menu.item(option(format!("ext:{ext}"), format!(".{ext}"), count));
            }
            menu
        })
        .into_any_element()
}
