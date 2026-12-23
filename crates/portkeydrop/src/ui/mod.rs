//! The wxWidgets front end.

pub mod connection;
pub mod dialogs;
pub mod events;
pub mod file_pane;
pub mod format;
pub mod ids;
mod keyboard;
pub mod keys;
pub mod main_frame;
pub mod operations;
pub mod prompts;
pub mod quick_connect;
mod speed;
pub mod state;
mod transfer_queue;
pub mod tray;
pub mod view;

pub use main_frame::{MainFrame, Side};
