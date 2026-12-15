//! Unified fuzzy-palette engine.
//!
//! Every searchable overlay (goto bar, command palette, extension palette) is
//! expressed as a declarative [`PaletteSpec`] — sections of items with icons,
//! descriptions, shortcut badges and per-item buttons — rendered by one shared
//! panel (`render.rs`) with one shared keyboard model: up/down to move, enter to
//! run, escape to dismiss, tab to toggle the description lines, click on a
//! section header to collapse it.
//!
//! The per-overlay builders live in `specs.rs`; neutral state (query, selection,
//! expansion, collapsed sections) lives in `atlas-model`'s `FuzzyOverlayState`.
#![allow(dead_code)] // reason: declarative engine API; variants exist for specs to use

pub(crate) mod palette_dg;
mod render;
mod specs;
pub(crate) use palette_dg::{PaletteListElement, PaletteListRow};
pub(crate) use specs::{GotoSnapshot, ShortcutCommand};

use crate::app::App;
use crate::input::action::Action;
use crate::ui::file_icons::FileIconRef;
use crate::ui::icons::AtlasIcon;
use atlas_model::overlay::FuzzyOverlayState;
use gpui::{AnyElement, Keystroke, SharedString};

/// Resolved to the first visible result once the current spec has been built.
pub(crate) const INITIAL_SELECTION: usize = usize::MAX;

/// A complete palette: what to search, how rows look, and what surrounds them.
pub(crate) struct PaletteSpec {
    pub id: &'static str,
    pub kind: PaletteKind,
    pub sections: Vec<PaletteSection>,
    /// Rendered between the magnifier and the input (e.g. the goto bar's
    /// folder-scope pill while drilled into a folder).
    pub search_prefix: Option<AnyElement>,
    /// Extra controls rendered to the right of the search input (e.g. the goto
    /// bar's "Contenido" pill).
    pub search_buttons: Vec<AnyElement>,
    /// Helm: a row under the search box (the goto bar's filter chips).
    pub toolbar: Option<AnyElement>,
    pub footer: FooterSpec,
    pub empty_text: SharedString,
}

/// Helm: the goto bar's "show only" chip.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) enum GotoKind {
    #[default]
    All,
    Folders,
    Files,
    Images,
    Videos,
    Audio,
    Documents,
}

impl GotoKind {
    pub(crate) const ALL: [Self; 7] = [
        Self::All,
        Self::Folders,
        Self::Files,
        Self::Images,
        Self::Videos,
        Self::Audio,
        Self::Documents,
    ];

    pub(crate) fn label(self) -> String {
        rust_i18n::t!(match self {
            Self::All => "goto_kind_all",
            Self::Folders => "goto_kind_folders",
            Self::Files => "goto_kind_files",
            Self::Images => "goto_kind_images",
            Self::Videos => "goto_kind_videos",
            Self::Audio => "goto_kind_audio",
            Self::Documents => "goto_kind_documents",
        })
        .into_owned()
    }

    pub(crate) fn matches(self, path: &std::path::Path, is_dir: bool) -> bool {
        let category = || {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase());
            atlas_model::file_entry::file_category(
                &atlas_model::file_entry::FileKind::File,
                ext.as_deref(),
            )
        };
        match self {
            Self::All => true,
            Self::Folders => is_dir,
            Self::Files => !is_dir,
            Self::Images => !is_dir && category() == "file_kind_image",
            Self::Videos => !is_dir && category() == "file_kind_video",
            Self::Audio => !is_dir && category() == "file_kind_audio",
            Self::Documents => {
                !is_dir
                    && matches!(
                        category(),
                        "file_kind_document" | "file_kind_spreadsheet" | "file_kind_presentation"
                    )
            }
        }
    }
}

/// Helm: folders that only add noise to search results (system, developer
/// caches, backups). Any path component matching hides the result.
pub(crate) fn is_search_clutter(path: &std::path::Path) -> bool {
    path.components().any(|part| {
        let name = part.as_os_str().to_string_lossy().to_lowercase();
        matches!(
            name.as_str(),
            "windows"
                | "program files"
                | "program files (x86)"
                | "programdata"
                | "appdata"
                | "$recycle.bin"
                | "system volume information"
                | "node_modules"
                | ".git"
                | "target"
                | "__pycache__"
                | ".venv"
                | "venv"
                | "site-packages"
                | ".cache"
                | "cache"
                | "caches"
                | "devcaches"
                | ".gradle"
                | ".cargo"
                | ".rustup"
                | ".npm"
                | ".nuget"
                | ".pub-cache"
                | "flutter"
                | "backup"
                | "backups"
        ) || name.ends_with("-backup")
            || name.ends_with("_backup")
    })
}

/// A titled, optionally collapsible group of items. `title: None` renders a
/// flat header-less list.
pub(crate) struct PaletteSection {
    /// Stable key for `FuzzyOverlayState::collapsed_sections`.
    pub id: &'static str,
    pub icon: Option<AtlasIcon>,
    pub title: Option<SharedString>,
    pub collapsible: bool,
    pub items: Vec<PaletteItem>,
}

impl PaletteSection {
    /// A flat, header-less list (the whole palette is one anonymous section).
    pub(crate) fn flat(items: Vec<PaletteItem>) -> Self {
        Self {
            id: "",
            icon: None,
            title: None,
            collapsible: false,
            items,
        }
    }
}

/// One selectable row.
pub(crate) struct PaletteItem {
    pub icon: Option<AtlasIcon>,
    pub file_icon: Option<FileIconRef>,
    pub title: SharedString,
    /// Second line, muted. Shown for the selected row, or for every row while
    /// the palette is expanded (Tab).
    pub description: Option<SharedString>,
    /// Badges rendered at the right edge of the row.
    pub shortcuts: Vec<ShortcutHint>,
    /// Small icon buttons shown on hover/selection (star, plus, …).
    pub buttons: Vec<ItemButton>,
    pub action: Action,
    /// Tab "drills in": the search text is replaced with this (e.g. a folder
    /// path ending in a separator, so the fuzzy scope becomes that folder).
    pub expand: Option<SharedString>,
    /// Render the description on the same line as the title, separated by a
    /// chevron and always visible ("name › path") instead of as a second line.
    pub inline_description: bool,
    /// Byte ranges of `title` matched by the query, tinted accent in render.
    pub highlight: Option<Vec<std::ops::Range<usize>>>,
    /// Byte ranges of `description` matched by the query (inline path rows).
    pub description_highlight: Option<Vec<std::ops::Range<usize>>>,
}

impl PaletteItem {
    pub(crate) fn new(title: impl Into<SharedString>, action: Action) -> Self {
        Self {
            icon: None,
            file_icon: None,
            title: title.into(),
            description: None,
            shortcuts: Vec::new(),
            buttons: Vec::new(),
            action,
            expand: None,
            inline_description: false,
            highlight: None,
            description_highlight: None,
        }
    }
}

/// How a shortcut badge resolves its text.
pub(crate) enum ShortcutHint {
    /// Look up the live keybinding registered for this gpui action in the
    /// "Atlas" context — stays correct if `lib.rs` bindings change.
    ForAction(Box<dyn gpui::Action>),
    /// A fixed keystroke (`Keystroke::parse`).
    Keys(Keystroke),
    /// Free-form badge text ("MouseMiddle", "↑").
    Label(SharedString),
    /// Command-palette shortcut badge. Click records a replacement; while
    /// recording, Delete/Backspace clears the binding and Esc cancels.
    CommandShortcut {
        command_id: String,
        key: Option<Keystroke>,
        recording: bool,
    },
}

impl ShortcutHint {
    /// Parse a fixed keystroke like `"ctrl-shift-p"`; `None` if unparseable.
    pub(crate) fn keys(s: &str) -> Option<Self> {
        Keystroke::parse(s).ok().map(Self::Keys)
    }
}

/// An icon button on a row, shown on hover/selection (always while `active`).
pub(crate) struct ItemButton {
    pub id: &'static str,
    pub icon: AtlasIcon,
    /// Hover tooltip text.
    pub tooltip: SharedString,
    /// Highlighted state (e.g. a filled star for a pinned command); an active
    /// button stays visible without hover.
    pub active: bool,
    pub action: Action,
    /// Whether clicking it also dismisses the palette.
    pub closes_palette: bool,
}

/// One "keys → label" hint in the bottom bar.
pub(crate) struct FooterHint {
    pub keys: Vec<ShortcutHint>,
    pub label: SharedString,
}

pub(crate) enum FooterSpec {
    /// "↑ ↓ navegar · Enter usar · Esc cerrar · Tab detalles".
    Default,
    Hints(Vec<FooterHint>),
    None,
}

/// Discriminator routing the shared panel to the right `FuzzyOverlayState` and
/// close `Action`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PaletteKind {
    Goto,
    Commands,
    Ext,
}

impl PaletteKind {
    pub(crate) const fn state(self, app: &mut App) -> &mut FuzzyOverlayState {
        match self {
            Self::Goto => &mut app.state.overlay.goto_state,
            Self::Commands => &mut app.state.overlay.palette_state,
            Self::Ext => &mut app.state.overlay.ext_palette_state,
        }
    }

    pub(crate) const fn close_action(self) -> Action {
        match self {
            Self::Goto | Self::Ext => Action::CloseOverlays,
            Self::Commands => Action::ClosePalette,
        }
    }
}
