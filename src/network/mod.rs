//! Market synchronization layer.
//!
//! Version 0.1 operates strictly offline using `OfflineVn30Provider` so zero
//! external API requests occur during gameplay. Future versions with live market
//! data can introduce an async feed worker behind this module boundary.

use crate::app::App;

pub fn sync_offline(app: &mut App) {
    app.feed.reload();
}
