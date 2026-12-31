#![feature(trait_alias)]
#![feature(checked_type_aliases)]
#![feature(mpmc_channel, portable_simd, test)]
#![feature(adt_const_params)]
#![allow(dead_code)]
#![feature(generic_const_exprs)]
#![feature(array_try_from_fn)]
#![feature(unboxed_closures)]
extern crate core;

use crate::engine::control_plane::logging::{init_full_logger, init_stdout_logger};
use log::Level;
use std::sync::Once;

pub mod dsp;
pub mod engine;
pub mod general;

static INIT: Once = Once::new();

pub fn initiate_pipeline(log_level: Level) {
    INIT.call_once(|| if let Err(_) = init_full_logger(log_level) {});
}

// use engine::control_plane::logging::initialize_logger;
//
//
// mod engine;
// mod ddp;
// mod dsp;
// mod general;
// mod tests;
// //mod frontend;
//
// use color_eyre::Result;
// use ratatui::{
//     style::Stylize
//
//     ,
//     widgets::Widget
//     ,
// };
// use strum::IntoEnumIterator;
//
fn main() -> Result<(), ()> {
    Ok(())
}
