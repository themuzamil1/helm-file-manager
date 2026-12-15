//! Helm: the bottom-bar "show only" filter. Lists the kinds (Images, Videos…)
//! and extensions (.md, .txt…) found in the folder, with counts; ticking any of
//! them shows only those files. Folders always stay visible.
use crate::app::App;
use crate::ui::glass::ControlColors;
use crate::ui::icons::{theme_icon, AtlasIcon};
use atlas_model::file_entry::{file_category, FileEntry, FileKind};
use atlas_model::pane::TabId;
use gpui::prelude::*;
use gpui::{div, px, AnyElement, App as GpuiApp, Entity, Hsla, MouseButton, SharedString, Window};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{h_flex, v_flex, ActiveTheme as _, Sizable as _};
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

fn row(
    id: String,
    label: String,
    count: Option<usize>,
    checked: bool,
    on_click: impl Fn(&mut Window, &mut GpuiApp) + 'static,
    colors: (Hsla, Hsla, Hsla, Hsla),
) -> AnyElement {
    let (fg, muted, hover, accent) = colors;
    h_flex()
        .id(SharedString::from(id))
        .w_full()
        .h(px(24.))
        .px_2()
        .gap_2()
        .items_center()
        .rounded_md()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(
            div()
                .w(px(14.))
                .text_xs()
                .text_color(accent)
                .child(if checked { "✓" } else { "" }),
        )
        .child(
            div()
                .flex_1()
                .text_xs()
                .text_color(if checked { fg } else { muted })
                .child(label),
        )
        .children(count.map(|n| div().text_xs().text_color(muted).child(n.to_string())))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .into_any_element()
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
        .tooltip(rust_i18n::t!("kind_filter_title").to_string())
        .dropdown_menu_with_anchor(gpui::Anchor::BottomRight, move |menu, _window, _cx| {
            let view = menu_view.clone();
            menu.item(PopupMenuItem::element(move |_: &mut Window, cx| {
                let colors = (
                    cx.theme().foreground,
                    cx.theme().muted_foreground,
                    controls.hover,
                    accent,
                );
                let app = view.read(cx);
                let selected = app
                    .state
                    .tab_states
                    .get(&pane)
                    .map(|ts| ts.kind_filter.clone())
                    .unwrap_or_default();
                let (kinds, exts) = options(app, pane);
                let mut list = v_flex().w(px(220.)).gap_0p5().p_1();
                let heading = |text: String| {
                    div()
                        .px_2()
                        .pt_1()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(colors.1)
                        .child(text)
                };
                if kinds.is_empty() {
                    list = list.child(heading(rust_i18n::t!("kind_filter_empty").to_string()));
                }
                if !kinds.is_empty() {
                    list = list.child(heading(rust_i18n::t!("kind_filter_kinds").to_string()));
                }
                for (key, label, count) in kinds {
                    let checked = selected.contains(&key);
                    let (v, k) = (view.clone(), key.clone());
                    list = list.child(row(
                        format!("kf-{}-{key}", pane.0),
                        label,
                        Some(count),
                        checked,
                        move |_, cx| toggle(&v, pane, Some(k.clone()), cx),
                        colors,
                    ));
                }
                if !exts.is_empty() {
                    list = list.child(heading(rust_i18n::t!("kind_filter_extensions").to_string()));
                }
                for (ext, count) in exts {
                    let key = format!("ext:{ext}");
                    let checked = selected.contains(&key);
                    let v = view.clone();
                    list = list.child(row(
                        format!("kf-{}-{key}", pane.0),
                        format!(".{ext}"),
                        Some(count),
                        checked,
                        move |_, cx| toggle(&v, pane, Some(key.clone()), cx),
                        colors,
                    ));
                }
                if !selected.is_empty() {
                    let v = view.clone();
                    list = list.child(row(
                        format!("kf-{}-clear", pane.0),
                        rust_i18n::t!("kind_filter_clear").to_string(),
                        None,
                        false,
                        move |_, cx| toggle(&v, pane, None, cx),
                        colors,
                    ));
                }
                list
            }))
        })
        .into_any_element()
}
