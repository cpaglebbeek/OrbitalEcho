//! OrbitalEcho native game-runtime.
//!
//! v0.0.1-Jarvis: skeleton — geen window, geen audio. Alleen engine-init stub.

fn main() {
    let state = orbital_echo_core::init();
    println!("OrbitalEcho runtime v0.0.1-Jarvis — engine frame={}", state.frame);
}
