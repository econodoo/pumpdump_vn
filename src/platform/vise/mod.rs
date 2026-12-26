//! VISE native plugin for VN Stocks. Only the script callback accesses game resources.
//! Table prefixes follow vise.h and GameUI API v1 (ABI 1.x).
#[cfg(windows)]
mod abi;
mod bank;
#[cfg(windows)]
mod controller;
#[cfg(windows)]
mod handset;
pub mod icon;
#[cfg(windows)]
mod phone;
pub mod story;
#[cfg(all(test, windows))]
mod tests;

#[cfg(windows)]
use crate::{
    app::runtime::{Command, Output, Runtime},
    now,
};
#[cfg(windows)]
use abi::{text, Host, Info, Ptr, Ui};
#[cfg(windows)]
use handset::Handset;
#[cfg(windows)]
use std::{
    ffi::{c_void, CStr},
    mem::size_of,
    sync::Mutex,
};
#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

#[cfg(windows)]
pub(super) const APP_LABEL: &CStr = c"VN Stocks \xF0\x9F\x87\xBB\xF0\x9F\x87\xB3";
#[cfg(windows)]
pub(super) const APP_ID: &CStr = c"vnstocks";
#[cfg(windows)]
pub(super) const ICON_NAME: &CStr = c"vnstocks_icon";
#[cfg(windows)]
const NAMES: [&CStr; 3] = [
    c"vnstocks_frame_a",
    c"vnstocks_frame_b",
    c"vnstocks_frame_c",
];
#[cfg(windows)]
const BLOB: &CStr = c"vnstocks.ledger.v1";

#[cfg(windows)]
const KEYS: [u16; 9] = [
    VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_RETURN, VK_R, VK_TAB, VK_PRIOR, VK_SPACE,
];

#[cfg(windows)]
#[derive(Default)]
struct Input {
    held: [bool; 9],
    ignore_until: [u64; 9],
    focused: bool,
    back_since: Option<u64>,
}

#[cfg(windows)]
impl Input {
    fn sample(&mut self, time: u64, focused: bool, pressed: [bool; 9]) -> Option<u16> {
        if !self.focused || !focused {
            self.back_since = None;
            self.focused = focused;
            self.held = pressed;
            self.ignore_until = [time + 100; 9];
            return None;
        }
        if pressed[6] {
            self.ignore_until[7] = time + 75;
        }
        let previous = std::mem::replace(&mut self.held, pressed);
        let back = pressed[5] && !previous[5] && time >= self.ignore_until[5];
        let mut action = None;
        for i in 0..KEYS.len() {
            if pressed[i] && !previous[i] && time >= self.ignore_until[i] {
                self.ignore_until[i] = time + 75;
                action = Some(KEYS[i]);
            }
        }
        if !pressed[5] {
            self.back_since = None;
            return action;
        }
        if back {
            self.back_since = Some(time);
            return Some(VK_R);
        }
        None
    }

    fn force_close(&self, time: u64) -> bool {
        self.back_since
            .is_some_and(|start| time.saturating_sub(start) >= 1000)
    }
}

#[cfg(windows)]
struct Plugin {
    host: usize,
    handle: u64,
    runtime: Runtime,
    handset: Handset,
    tile: u32,
    logo: u64,
    input: Input,
    controller: controller::Controller,
    number_keys: [bool; 11],
    alpha_keys: [bool; 27],
    running: bool,
    closing: bool,
    release_pending: bool,
    frames: [u64; 3],
    current: usize,
    retry: u64,
    opened: u64,
    generation: Option<u64>,
    next_read: u64,
    next_bank: u64,
    bank_status: Option<Result<bool, Result<i64, u32>>>,
}

#[cfg(windows)]
struct StoryHost<'a> {
    ui: &'a Ui,
    host: *const c_void,
}

#[cfg(windows)]
impl crate::platform::vise::story::Backend for StoryHost<'_> {
    fn set(&self, g: u64, data: &[u8]) -> bool {
        self.ui.save_set.is_some_and(|set| unsafe {
            set(
                self.ui.ctx,
                BLOB.as_ptr(),
                g,
                data.as_ptr(),
                data.len() as u32,
            ) == 0
        })
    }
    fn balance(&self) -> Option<i64> {
        self.bank()?.balance()
    }
    fn room(&self) -> Option<i64> {
        self.bank()?.room()
    }
    fn transfer(&self, before: i64, delta: i64) -> Option<i64> {
        self.bank()?.transfer(before, delta)
    }
}

#[cfg(windows)]
static PLUGIN: Mutex<Option<Plugin>> = Mutex::new(None);

#[cfg(windows)]
unsafe extern "C" fn tick(_: Ptr, _: f64) {
    let _ = std::panic::catch_unwind(|| {
        if let Ok(mut plugin) = PLUGIN.try_lock() {
            if let Some(p) = plugin.as_mut() {
                if let Some(ui) = Ui::get() {
                    p.tick(&ui)
                } else if p.running {
                    diag!("phone.close ui_unavailable");
                    p.close(None);
                }
            }
        }
    });
}

#[cfg(windows)]
#[no_mangle]
unsafe extern "C" fn vise_plugin_init(host: *const Host, info: *mut Info) -> i32 {
    std::panic::catch_unwind(|| {
        if host.is_null() || info.is_null() || host.cast::<u32>().read() < 72 {
            return 2;
        }
        let h = &*host;
        if h.major != 1 || h.minor < 1 || h.register.is_none() || h.unregister.is_none() {
            return 2;
        }
        info.write(Info {
            size: size_of::<Info>() as u32,
            major: 1,
            minor: 1,
            name: text("VN Stocks \u{1F1FB}\u{1F1F3}"),
            version: text(env!("CARGO_PKG_VERSION")),
            author: text("VN Stocks"),
        });
        let Ok(mut state) = PLUGIN.lock() else {
            return 8;
        };
        if state.is_some() {
            return 4;
        }
        let Some(runtime) = Runtime::start() else {
            return 8;
        };
        let mut handle = 0;
        let status = h.register.unwrap()(h.ctx, tick, std::ptr::null_mut(), &mut handle);
        if status != 0 {
            return status;
        }
        crate::diagnostics::start();
        *state = Some(Plugin {
            host: host as usize,
            handle,
            runtime,
            handset: Default::default(),
            tile: 0,
            logo: 0,
            input: Input::default(),
            controller: controller::Controller::default(),
            number_keys: [false; 11],
            alpha_keys: [false; 27],
            running: false,
            closing: false,
            release_pending: false,
            frames: [0; 3],
            current: 0,
            retry: 0,
            opened: 0,
            generation: None,
            next_read: 0,
            next_bank: 0,
            bank_status: None,
        });
        0
    })
    .unwrap_or(8)
}

#[cfg(windows)]
#[no_mangle]
unsafe extern "C" fn vise_plugin_shutdown(host: *const Host) {
    let _ = std::panic::catch_unwind(|| {
        let state = PLUGIN.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(plugin) = state {
            if host as usize == plugin.host {
                if let Some(unregister) = (*host).unregister {
                    unregister((*host).ctx, plugin.handle);
                }
            }
            drop(plugin);
        }
        crate::diagnostics::stop();
    });
}
