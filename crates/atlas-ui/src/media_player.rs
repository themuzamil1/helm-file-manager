//! Helm: video and audio playback for the preview panel.
//!
//! Windows' Media Engine plays the file on a worker thread: it outputs the sound
//! and keeps the clock, and in frame-server mode it hands each new video frame
//! over as a WIC bitmap, which becomes a BGRA frame for the UI. The UI only reads
//! the shared status and the newest frame; it never waits on the engine.
//!
//! Media Foundation is loaded at run time (as in `atlas-win-space`), so Helm still
//! starts on Windows "N" editions that lack it; playback then reports an error.
#![allow(unsafe_code)]
// reason: Media Foundation and WIC are COM APIs.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::core::{implement, Interface, BSTR, HRESULT, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE, RECT};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmap, IWICImagingFactory,
    WICBitmapCacheOnLoad,
};
use windows::Win32::Media::MediaFoundation::{
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFMediaEngine, IMFMediaEngineClassFactory,
    IMFMediaEngineNotify, IMFMediaEngineNotify_Impl, MFSTARTUP_FULL, MF_MEDIA_ENGINE_CALLBACK,
    MF_MEDIA_ENGINE_EVENT_ENDED, MF_MEDIA_ENGINE_EVENT_ERROR, MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA,
    MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

/// Longest edge of the frames sent to the UI; the preview panel is never larger.
const MAX_EDGE: u32 = 1280;
/// How often the worker asks the engine for a new frame (~120 Hz).
const TICK: Duration = Duration::from_millis(8);

/// One decoded video frame, BGRA, top-down.
pub(crate) struct Frame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

#[derive(Clone, Default)]
pub(crate) struct Status {
    pub position: f64,
    pub duration: f64,
    pub paused: bool,
    pub ended: bool,
    pub has_video: bool,
    pub muted: bool,
    pub volume: f64,
    pub error: Option<String>,
}

enum Command {
    Play,
    Pause,
    Seek(f64),
    Mute(bool),
    Volume(f64),
}

/// A running playback. Dropping it stops the engine and ends the worker.
pub(crate) struct MediaPlayer {
    pub path: PathBuf,
    commands: Sender<Command>,
    frames: Receiver<Frame>,
    status: Arc<Mutex<Status>>,
    stop: Arc<AtomicBool>,
}

impl MediaPlayer {
    pub(crate) fn start(path: &Path, muted: bool, volume: f64) -> Self {
        let (commands, command_rx) = mpsc::channel();
        // Queued before the engine exists; the worker applies them first.
        let _ = commands.send(Command::Mute(muted));
        let _ = commands.send(Command::Volume(volume));
        let (frame_tx, frames) = mpsc::sync_channel(2);
        let status = Arc::new(Mutex::new(Status::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let worker_path = path.to_path_buf();
        let worker_status = status.clone();
        let worker_stop = stop.clone();
        let _ = std::thread::Builder::new()
            .name("helm-media".into())
            .spawn(move || {
                if let Err(error) = run(
                    &worker_path,
                    &command_rx,
                    &frame_tx,
                    &worker_status,
                    &worker_stop,
                ) {
                    if let Ok(mut status) = worker_status.lock() {
                        status.error = Some(error.message().to_string());
                    }
                    tracing::warn!(%error, "media playback failed");
                }
            });
        Self {
            path: path.to_path_buf(),
            commands,
            frames,
            status,
            stop,
        }
    }

    pub(crate) fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// The newest frame since the last call, if any.
    pub(crate) fn take_frame(&self) -> Option<Frame> {
        let mut latest = None;
        while let Ok(frame) = self.frames.try_recv() {
            latest = Some(frame);
        }
        latest
    }

    pub(crate) fn toggle(&self) {
        let status = self.status();
        if status.ended {
            let _ = self.commands.send(Command::Seek(0.0));
            let _ = self.commands.send(Command::Play);
        } else if status.paused {
            let _ = self.commands.send(Command::Play);
        } else {
            let _ = self.commands.send(Command::Pause);
        }
    }

    pub(crate) fn seek(&self, seconds: f64) {
        let _ = self.commands.send(Command::Seek(seconds.max(0.0)));
    }

    pub(crate) fn set_muted(&self, muted: bool) {
        let _ = self.commands.send(Command::Mute(muted));
    }

    pub(crate) fn set_volume(&self, volume: f64) {
        let _ = self.commands.send(Command::Volume(volume.clamp(0.0, 1.0)));
    }
}

impl Drop for MediaPlayer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

// ── Media Foundation, loaded at run time ─────────────────────────────────────

struct Mf {
    module: HMODULE,
    shutdown: unsafe extern "system" fn() -> HRESULT,
    create_attributes: unsafe extern "system" fn(*mut *mut core::ffi::c_void, u32) -> HRESULT,
}

impl Mf {
    fn start() -> windows::core::Result<Self> {
        let name: Vec<u16> = "mfplat.dll".encode_utf16().chain(Some(0)).collect();
        unsafe {
            let module = LoadLibraryExW(PCWSTR(name.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
            let symbol = |name: &[u8]| {
                GetProcAddress(module, windows::core::PCSTR(name.as_ptr()))
                    .ok_or_else(windows::core::Error::from_win32)
            };
            let startup: unsafe extern "system" fn(u32, u32) -> HRESULT =
                std::mem::transmute(symbol(b"MFStartup\0")?);
            let shutdown = std::mem::transmute(symbol(b"MFShutdown\0")?);
            let create_attributes = std::mem::transmute(symbol(b"MFCreateAttributes\0")?);
            startup(MF_VERSION, MFSTARTUP_FULL).ok()?;
            Ok(Self {
                module,
                shutdown,
                create_attributes,
            })
        }
    }

    fn attributes(&self) -> windows::core::Result<IMFAttributes> {
        let mut raw = std::ptr::null_mut();
        unsafe {
            (self.create_attributes)(&mut raw, 2).ok()?;
            Ok(IMFAttributes::from_raw(raw))
        }
    }
}

impl Drop for Mf {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.shutdown)();
            let _ = FreeLibrary(self.module);
        }
    }
}

struct Com;
impl Com {
    fn init() -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Self)
    }
}
impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// The engine requires a callback; it only records the events the worker needs.
#[implement(IMFMediaEngineNotify)]
struct Notify {
    metadata: Arc<AtomicBool>,
    ended: Arc<AtomicBool>,
    error: Arc<AtomicBool>,
}

impl IMFMediaEngineNotify_Impl for Notify_Impl {
    fn EventNotify(&self, event: u32, _param1: usize, _param2: u32) -> windows::core::Result<()> {
        match event as i32 {
            e if e == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 => {
                self.metadata.store(true, Ordering::Relaxed);
            }
            e if e == MF_MEDIA_ENGINE_EVENT_ENDED.0 => self.ended.store(true, Ordering::Relaxed),
            e if e == MF_MEDIA_ENGINE_EVENT_ERROR.0 => self.error.store(true, Ordering::Relaxed),
            _ => {}
        }
        Ok(())
    }
}

fn run(
    path: &Path,
    commands: &Receiver<Command>,
    frames: &SyncSender<Frame>,
    status: &Arc<Mutex<Status>>,
    stop: &Arc<AtomicBool>,
) -> windows::core::Result<()> {
    let _com = Com::init()?;
    let mf = Mf::start()?;
    let metadata = Arc::new(AtomicBool::new(false));
    let ended = Arc::new(AtomicBool::new(false));
    let failed = Arc::new(AtomicBool::new(false));
    let notify: IMFMediaEngineNotify = Notify {
        metadata: metadata.clone(),
        ended: ended.clone(),
        error: failed.clone(),
    }
    .into();
    let engine: IMFMediaEngine = unsafe {
        let attributes = mf.attributes()?;
        attributes.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
        attributes.SetUINT32(
            &MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT,
            DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32,
        )?;
        let factory: IMFMediaEngineClassFactory =
            CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
        factory.CreateInstance(0, &attributes)?
    };
    let wic: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)? };
    unsafe {
        engine.SetSource(&BSTR::from(path.to_string_lossy().as_ref()))?;
        engine.Play()?;
    }

    let mut target: Option<(IWICBitmap, u32, u32)> = None;
    let mut last_pts = i64::MIN;
    let result = loop {
        if stop.load(Ordering::Relaxed) {
            break Ok(());
        }
        loop {
            match commands.try_recv() {
                Ok(Command::Play) => unsafe {
                    ended.store(false, Ordering::Relaxed);
                    let _ = engine.Play();
                },
                Ok(Command::Pause) => unsafe {
                    let _ = engine.Pause();
                },
                Ok(Command::Seek(seconds)) => unsafe {
                    ended.store(false, Ordering::Relaxed);
                    let _ = engine.SetCurrentTime(seconds);
                },
                Ok(Command::Mute(muted)) => unsafe {
                    let _ = engine.SetMuted(muted);
                },
                Ok(Command::Volume(volume)) => unsafe {
                    let _ = engine.SetVolume(volume);
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return finish(&engine),
            }
        }
        if failed.load(Ordering::Relaxed) {
            break Err(windows::core::Error::new(
                HRESULT(0x80004005_u32 as i32),
                "Windows could not play this file.",
            ));
        }
        let has_video = metadata.load(Ordering::Relaxed) && unsafe { engine.HasVideo().as_bool() };
        if has_video {
            if target.is_none() {
                let (mut w, mut h) = (0u32, 0u32);
                unsafe { engine.GetNativeVideoSize(Some(&mut w), Some(&mut h))? };
                if w > 0 && h > 0 {
                    let scale = (MAX_EDGE as f64 / w.max(h) as f64).min(1.0);
                    let (tw, th) = (
                        ((w as f64 * scale).round() as u32).max(2),
                        ((h as f64 * scale).round() as u32).max(2),
                    );
                    let bitmap = unsafe {
                        wic.CreateBitmap(
                            tw,
                            th,
                            &GUID_WICPixelFormat32bppPBGRA,
                            WICBitmapCacheOnLoad,
                        )?
                    };
                    target = Some((bitmap, tw, th));
                }
            }
            if let Some((bitmap, tw, th)) = target.as_ref() {
                if let Ok(pts) = unsafe { engine.OnVideoStreamTick() } {
                    if pts != last_pts {
                        last_pts = pts;
                        let rect = RECT {
                            left: 0,
                            top: 0,
                            right: *tw as i32,
                            bottom: *th as i32,
                        };
                        let copied =
                            unsafe { engine.TransferVideoFrame(bitmap, None, &rect, None) };
                        if copied.is_ok() {
                            let stride = tw * 4;
                            let mut bgra = vec![0u8; (stride * th) as usize];
                            if unsafe { bitmap.CopyPixels(std::ptr::null(), stride, &mut bgra) }
                                .is_ok()
                            {
                                // Frames are opaque; the newest wins when the UI lags.
                                let _ = frames.try_send(Frame {
                                    width: *tw,
                                    height: *th,
                                    bgra,
                                });
                            }
                        }
                    }
                }
            }
        }
        if let Ok(mut s) = status.lock() {
            unsafe {
                s.position = engine.GetCurrentTime();
                let duration = engine.GetDuration();
                s.duration = if duration.is_finite() { duration } else { 0.0 };
                s.paused = engine.IsPaused().as_bool();
                s.muted = engine.GetMuted().as_bool();
                s.volume = engine.GetVolume();
            }
            s.ended = ended.load(Ordering::Relaxed);
            s.has_video = has_video;
        }
        std::thread::sleep(TICK);
    };
    let _ = finish(&engine);
    drop(mf);
    result
}

fn finish(engine: &IMFMediaEngine) -> windows::core::Result<()> {
    unsafe {
        let _ = engine.Pause();
        engine.Shutdown()
    }
}

/// `0:42` or `1:02:03`.
pub(crate) fn clock(seconds: f64) -> String {
    let total = if seconds.is_finite() {
        seconds.max(0.0) as u64
    } else {
        0
    };
    let (h, m, s) = (total / 3600, (total / 60) % 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}
