//! The folder that a person works in, and every step that Arbora asks for in it.
//!
//! Each check here is made on the person's machine, whatever the server says: a path stays
//! inside the folder, a file is only replaced when it is still the one that the person saw,
//! and a command runs only after its own yes.
pub mod command;
pub mod danger;
pub mod find;
pub mod host;
pub mod place;
pub mod question;
pub mod steps;
