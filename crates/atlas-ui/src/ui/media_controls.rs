//! Helm: Play button and playback bar for video and audio previews.
use crate::app::App;
use crate::ui::icons::{icon, AtlasIcon};
use gpui::prelude::*;
use gpui::ColorExt as _;
use gpui::{div, px, AnyElement, Context, Hsla, MouseButton, MouseDownEvent, SharedString};
use gpui_component::h_flex;
use gpui_component::ElementExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

impl App {
    /// Start playing `path`, replacing any other playback.
    pub(crate) fn start_media(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.stop_media(cx);
        self.media = Some(crate::media_player::MediaPlayer::start(
            &path,
            self.state.settings.media_muted,
            f64::from(self.state.settings.media_volume),
        ));
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            let keep = this
                .update(cx, |app, cx| app.media_tick(cx))
                .unwrap_or(false);
            if !keep {
                break;
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn stop_media(&mut self, cx: &mut Context<Self>) {
        self.media = None;
        if let Some(frame) = self.media_frame.take() {
            cx.drop_image(frame, None);
        }
    }

    /// The playback for `path`, if it is the one running.
    pub(crate) fn media_for(&self, path: &Path) -> Option<&crate::media_player::MediaPlayer> {
        self.media.as_ref().filter(|m| m.path == path)
    }

    /// Runs ~60 times a second while something plays. Moves the newest frame
    /// into the preview and stops when the file is no longer shown.
    fn media_tick(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(player) = self.media.as_ref() else {
            return false;
        };
        let tab = self.state.focused_tile;
        let shown = self.preview_visible_for_focused()
            && self.shown_preview_path(tab).as_deref() == Some(player.path.as_path());
        if !shown {
            self.stop_media(cx);
            self.notify_inspector(cx);
            return false;
        }
        if let Some(frame) = player.take_frame() {
            let image = image::RgbaImage::from_raw(frame.width, frame.height, frame.bgra)
                .map(|img| Arc::new(gpui::RenderImage::new(vec![image::Frame::new(img)])));
            if let Some(image) = image {
                if let Some(old) = self.media_frame.replace(image) {
                    cx.drop_image(old, None);
                }
            }
        }
        self.notify_inspector(cx);
        true
    }

    fn notify_inspector(&self, cx: &mut Context<Self>) {
        if let Some(host) = &self.inspector_host {
            host.update(cx, |_, cx| cx.notify());
        }
    }

    /// The latest video frame of `path`, as (texture, size).
    pub(crate) fn media_frame_for(
        &self,
        path: &Path,
    ) -> Option<(Arc<gpui::RenderImage>, (usize, usize))> {
        self.media_for(path)?;
        let frame = self.media_frame.clone()?;
        let size = frame.size(0);
        Some((frame, (size.width.0 as usize, size.height.0 as usize)))
    }

    /// Big round Play button over a video thumbnail.
    pub(crate) fn media_play_overlay(
        &self,
        path: PathBuf,
        fg: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("media-play-big")
                    .size(px(64.))
                    .rounded(px(999.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(gpui::black().opacity(0.55))
                    .border_1()
                    .border_color(fg.opacity(0.35))
                    .cursor_pointer()
                    .hover(|s| s.bg(gpui::black().opacity(0.75)))
                    .child(icon(AtlasIcon::Play, 26.0, gpui::white()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.media_press.set(None);
                            this.start_media(path.clone(), cx);
                        }),
                    ),
            )
            .into_any_element()
    }

    /// Play/pause, time and a progress bar you can click to jump.
    pub(crate) fn media_bar(
        &self,
        path: PathBuf,
        fg: Hsla,
        muted: Hsla,
        surface: Hsla,
        accent: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = self.media_for(&path).map(|m| m.status());
        let playing = status
            .as_ref()
            .is_some_and(|s| !s.paused && !s.ended && s.error.is_none());
        let (position, duration) = status
            .as_ref()
            .map_or((0.0, 0.0), |s| (s.position, s.duration));
        let fraction = if duration > 0.0 {
            (position / duration).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let is_muted = self.state.settings.media_muted;
        let volume = self.state.settings.media_volume;
        let error = status.and_then(|s| s.error);
        let volume_bounds = self.media_volume_bounds.clone();
        let volume_click = self.media_volume_bounds.clone();
        let bar_bounds = self.media_bar_bounds.clone();
        let click_bounds = self.media_bar_bounds.clone();
        let toggle_path = path.clone();
        h_flex()
            .id(SharedString::from("media-bar"))
            .w_full()
            .gap_2()
            .px_2()
            .py_1()
            .items_center()
            .rounded(px(10.))
            .bg(surface.opacity(0.88))
            .child(
                div()
                    .id("media-toggle")
                    .size(px(26.))
                    .flex_shrink_0()
                    .rounded(px(999.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(fg.opacity(0.12)))
                    .child(icon(
                        if playing {
                            AtlasIcon::Pause
                        } else {
                            AtlasIcon::Play
                        },
                        14.0,
                        fg,
                    ))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.media_press.set(None);
                            match this.media_for(&toggle_path) {
                                Some(player) => player.toggle(),
                                None => this.start_media(toggle_path.clone(), cx),
                            }
                            cx.notify();
                        }),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(muted)
                    .child(match error {
                        Some(error) => error,
                        None => format!(
                            "{} / {}",
                            crate::media_player::clock(position),
                            crate::media_player::clock(duration)
                        ),
                    }),
            )
            .child(
                div()
                    .id("media-progress")
                    .flex_1()
                    .h(px(14.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_prepaint_child(move |bounds, _, _| bar_bounds.set(Some(bounds)))
                    .child(
                        div()
                            .w_full()
                            .h(px(4.))
                            .rounded(px(2.))
                            .bg(fg.opacity(0.18))
                            .child(
                                div()
                                    .h_full()
                                    .rounded(px(2.))
                                    .bg(accent)
                                    .w(gpui::relative(fraction)),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.media_press.set(None);
                            let Some(bounds) = click_bounds.get() else {
                                return;
                            };
                            if let Some(player) = this.media.as_ref() {
                                let duration = player.status().duration;
                                let width = f32::from(bounds.size.width).max(1.0);
                                let x = f32::from(ev.position.x - bounds.origin.x);
                                player.seek((x / width).clamp(0.0, 1.0) as f64 * duration);
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .id("media-mute")
                    .size(px(24.))
                    .flex_shrink_0()
                    .rounded(px(999.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(fg.opacity(0.12)))
                    .child(icon(
                        if is_muted || volume <= 0.001 {
                            AtlasIcon::SpeakerX
                        } else {
                            AtlasIcon::SpeakerHigh
                        },
                        14.0,
                        fg,
                    ))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.media_press.set(None);
                            let muted = !this.state.settings.media_muted;
                            this.state.settings.media_muted = muted;
                            atlas_core::util::config::save_settings(&this.state.settings);
                            if let Some(player) = this.media.as_ref() {
                                player.set_muted(muted);
                            }
                            cx.notify();
                        }),
                    ),
            )
            .child(
                div()
                    .id("media-volume")
                    .w(px(56.))
                    .flex_shrink_0()
                    .h(px(14.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_prepaint_child(move |bounds, _, _| volume_bounds.set(Some(bounds)))
                    .child(
                        div()
                            .w_full()
                            .h(px(4.))
                            .rounded(px(2.))
                            .bg(fg.opacity(0.18))
                            .child(
                                div()
                                    .h_full()
                                    .rounded(px(2.))
                                    .bg(if is_muted {
                                        muted_color(fg)
                                    } else {
                                        fg.opacity(0.75)
                                    })
                                    .w(gpui::relative(volume.clamp(0.0, 1.0))),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.media_press.set(None);
                            let Some(bounds) = volume_click.get() else {
                                return;
                            };
                            let width = f32::from(bounds.size.width).max(1.0);
                            let x = f32::from(ev.position.x - bounds.origin.x);
                            let volume = (x / width).clamp(0.0, 1.0);
                            this.state.settings.media_volume = volume;
                            this.state.settings.media_muted = false;
                            atlas_core::util::config::save_settings(&this.state.settings);
                            if let Some(player) = this.media.as_ref() {
                                player.set_muted(false);
                                player.set_volume(f64::from(volume));
                            }
                            cx.notify();
                        }),
                    ),
            )
            .into_any_element()
    }

    /// Helm: a click anywhere on a video plays or pauses it.
    pub(crate) fn toggle_media_at(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match self.media_for(&path) {
            Some(player) => player.toggle(),
            None => self.start_media(path, cx),
        }
        cx.notify();
    }
}

fn muted_color(fg: Hsla) -> Hsla {
    fg.opacity(0.3)
}
