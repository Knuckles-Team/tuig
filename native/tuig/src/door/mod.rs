//! The connection to Arbora for work in a folder (TUIG-RUNTIME-R011.15).
//!
//! One connection carries every open conversation. Arbora decides and runs; this side shows
//! what happens and does the steps in the folder of the person.
pub mod client;
pub mod updates;
pub mod wire;
