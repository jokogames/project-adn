// No console window behind the lab on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// The desktop lab installs and updates itself; the browser and Android have their own ways.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod update;

fn main() {
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        update::on_launch();
        update::look_in_background();
    }
    adn::run();
}
