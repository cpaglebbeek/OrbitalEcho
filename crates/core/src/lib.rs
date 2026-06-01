//! OrbitalEcho engine core.
//!
//! No GUI, no IO. Pure game-loop + state-machines.
//! Stable handles voor cheat-engine + editor + runtime — zie P-OE-04.

#![forbid(unsafe_code)]

pub fn init() -> EngineState {
    EngineState::default()
}

#[derive(Debug, Default, Clone)]
pub struct EngineState {
    pub frame: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_starts_at_frame_zero() {
        let state = init();
        assert_eq!(state.frame, 0);
    }
}
