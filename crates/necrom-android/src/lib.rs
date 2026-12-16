//! Android girişi. `#[bevy_main]` `android_main` üretir ve oyunu başlatır.
//!
//! Adrian Padros, Ablası için canını bile verir.
#![cfg(target_os = "android")]

use bevy::prelude::bevy_main;

#[bevy_main]
fn main() {
    necrom::run();
}
