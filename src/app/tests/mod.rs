use crate::keys::*;
use crate::platform::vise::story::{Bridge, Outcome};
use crate::providers::vn30::{OfflineVn30Provider, VnStock, CURRENCY, PRICE_DATE};
use crate::providers::Market;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use super::*;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT_FIXTURE: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "vnstocks-test-{}-{}-{}",
            std::process::id(),
            now(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bind_new(app: &mut App, dir: &Fixture) -> Bridge {
    let bridge = Bridge::default();
    app.bind(dir.0.clone(), bridge.clone());
    app.apply_story(Some((1, Vec::new())));
    app.wallet = Ledger::default();
    app.bank = Some(1000);
    bridge
}

fn tick(bridge: &Bridge, operation: impl FnOnce()) -> Vec<u8> {
    let finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let mut bytes = Vec::new();
            while !finished.load(Ordering::Acquire) {
                bridge.process(|job| {
                    bytes.clone_from(&job.bytes);
                    Outcome::Ok
                });
                std::thread::sleep(Duration::from_millis(1));
            }
            bytes
        });
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation));
        finished.store(true, Ordering::Release);
        let bytes = worker.join().unwrap();
        if let Err(error) = result {
            std::panic::resume_unwind(error);
        }
        assert!(!bytes.is_empty());
        bytes
    })
}

mod navigation;
mod saves;
