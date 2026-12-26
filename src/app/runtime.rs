use crate::{app::App, ui};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{
    mpsc::{self, Sender},
    Arc, Mutex,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows_sys::Win32::Graphics::GdiPlus::{GdiplusShutdown, GdiplusStartup, GdiplusStartupInput};

pub enum Command {
    Story(Option<(u64, Vec<u8>)>),
    Bank(Option<i64>),
    Open,
    Close,
    Key(u16),
    Stop,
}

pub enum Output {
    Frame(Vec<u8>),
    Exit,
}

pub type Slot = Arc<Mutex<Option<Output>>>;

pub struct Runtime {
    pub editing: Arc<AtomicBool>,
    pub searching: Arc<AtomicBool>,
    pub bridge: crate::platform::vise::story::Bridge,
    pub tx: Sender<Command>,
    pub slot: Slot,
    thread: Option<JoinHandle<()>>,
}

impl Runtime {
    pub fn start() -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        let slot: Slot = Arc::default();
        let out = slot.clone();
        let bridge = crate::platform::vise::story::Bridge::default();
        let worker_bridge = bridge.clone();
        let editing = Arc::new(AtomicBool::new(false));
        let edit_flag = editing.clone();
        let searching = Arc::new(AtomicBool::new(false));
        let search_flag = searching.clone();
        let thread = thread::Builder::new()
            .name("VNStocks".into())
            .spawn(move || {
                let mut token = 0;
                let input = GdiplusStartupInput {
                    GdiplusVersion: 1,
                    ..Default::default()
                };
                if unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) } != 0 {
                    return;
                }
                let mut a = App::default();
                if let Some(dir) = crate::data_dir().filter(|d| std::fs::create_dir_all(d).is_ok())
                {
                    a.bind(dir, worker_bridge);
                } else {
                    a.locked = true;
                }
                diag!("storage.init locked={}", a.locked as u8);
                let mut active = false;
                let mut previous = Vec::new();
                let mut last_paint = 0;
                let mut frames = crate::diagnostics::Frames::default();
                loop {
                    let cmd = if active {
                        match rx.recv_timeout(Duration::from_millis(100)) {
                            Ok(c) => Some(c),
                            Err(mpsc::RecvTimeoutError::Timeout) => None,
                            Err(_) => break,
                        }
                    } else {
                        match rx.recv() {
                            Ok(c) => Some(c),
                            Err(_) => break,
                        }
                    };
                    let start = std::time::Instant::now();
                    let input = cmd.is_some();
                    match cmd {
                        Some(Command::Stop) => break,
                        Some(Command::Story(data)) => {
                            a.apply_story(data);
                            previous.clear();
                        }
                        Some(Command::Bank(balance)) => {
                            a.bank = balance;
                        }
                        Some(Command::Open) => {
                            a.visible(true);
                            active = true;
                        }
                        Some(Command::Close) => {
                            a.visible(false);
                        }
                        Some(Command::Key(k)) if active => {
                            let numeric = k == 8 || (48..=57).contains(&k);
                            // VK_R (0x52 = 82) is the Back/Exit control (R / B / Circle) and
                            // must never be swallowed as a search-only letter.
                            let alpha = (65..=90).contains(&k) && k != crate::keys::VK_R;
                            if numeric && a.editor.is_none() && a.search_editor.is_none() {
                                continue;
                            }
                            if alpha && a.search_editor.is_none() {
                                continue;
                            }
                            let t = crate::now();
                            a.key(k);
                            diag!(
                                "control vk={k} tab={} detail={} row={} ms={}",
                                a.tab,
                                a.detail as u8,
                                if a.tab >= 2 { a.profile_row } else { a.index },
                                crate::now() - t
                            );
                        }
                        _ => {}
                    }
                    edit_flag.store(a.editor.is_some(), Ordering::Relaxed);
                    search_flag.store(a.search_editor.is_some(), Ordering::Relaxed);
                    if !a.feed.active {
                        if active {
                            previous.clear();
                            frames.flush();
                            *out.lock().unwrap() = Some(Output::Exit);
                        }
                        active = false;
                        continue;
                    }
                    let time = crate::now();
                    if !input
                        && !a.feed.dirty
                        && time.saturating_sub(last_paint) < 1000
                        && !(last_paint < a.until && time >= a.until)
                    {
                        continue;
                    }
                    last_paint = time;
                    a.feed.dirty = false;
                    let mut frame = ui::draw(&mut a);
                    for px in frame.chunks_exact_mut(4) {
                        px.swap(0, 2);
                    }
                    if previous != frame {
                        previous.clone_from(&frame);
                        *out.lock().unwrap() = Some(Output::Frame(frame));
                    }
                    frames.add(start, 0.0);
                }
                unsafe { GdiplusShutdown(token) };
            })
            .ok()?;
        Some(Self {
            tx,
            bridge,
            editing,
            searching,
            slot,
            thread: Some(thread),
        })
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}
