//! The items most modules of the crate use. A module takes them with `use crate::prelude::*;`.

pub use std::cell::{Cell, RefCell};
pub use std::collections::HashMap;
pub use std::rc::{Rc, Weak};
pub use std::time::Duration;

pub use mcode_api::generated::{SessionID, SessionMessageInfo};
pub use mcode_store::{Changes, Touched};
pub use mcode_ui::bind;
pub use mcode_ui::dialog::{DialogOptions, DialogSize, HeaderProps, header};
pub use mcode_ui::keymap::{Bind, KeymapLayer, TuiCommand};
pub use mcode_ui::select::{self, SelectOption, SelectProps};
pub use mcode_ui::theme::{Live, Paints, Theme};
pub use mcode_ui::toast::{ToastOptions, Variant};
pub use romatui::keymap::{Condition, Disposer};
pub use romatui::prelude::*;
pub use serde_json::{Value, json};

pub use crate::app::Tui;
pub use crate::routes::Route;
