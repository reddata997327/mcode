//! Thin adapter binding `mcode_runtime::machines::pages` to the desktop [`crate::Route`].

pub use mcode_runtime::machines::pages::{
    Bridge, BridgeEffect, BridgeEvent, HOLD, Histories, History, HistoryEffect, HistoryEvent, Key, LATEST, OpenEvent, Stall,
};

pub type Opening = mcode_runtime::machines::pages::Opening<crate::Route>;
