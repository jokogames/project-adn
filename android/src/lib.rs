//! The Android app's native library: the lab the desktop program runs, started by the activity.

#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    adn::run();
}
