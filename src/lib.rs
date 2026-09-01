pub mod arg;
pub mod bindings;
pub mod buffer;
pub mod case;
pub mod command;
pub mod display;
pub mod edit;
pub mod editor;
pub mod exec;
pub mod files;
pub mod keys;
pub mod lock;
pub mod motion;
pub mod paragraph;
pub mod prompt;
pub mod replace;
pub mod search;

#[cfg(feature = "gui")]
pub mod gui;

pub use editor::Editor;
