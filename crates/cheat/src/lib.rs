//! OrbitalEcho cheat-engine.
//!
//! Stable handles naar engine-state voor live manipulation.
//! v0.0.1-Jarvis: skeleton — alleen Konami-code-stub als knipoog naar genre-erfgoed.

#![forbid(unsafe_code)]

use orbital_echo_core::EngineState;

/// De klassieke Konami-code (↑↑↓↓←→←→BA), als generieke reference-cheat.
/// Werd geintroduceerd door Kazuhisa Hashimoto in Gradius (MSX/NES) 1986
/// als debug-shortcut die per ongeluk in retail-builds bleef staan.
pub const KONAMI_CODE: &[&str] = &[
    "Up", "Up", "Down", "Down", "Left", "Right", "Left", "Right", "B", "A",
];

pub fn detect_konami_code(input_buffer: &[&str]) -> bool {
    input_buffer.ends_with(KONAMI_CODE)
}

pub fn apply_konami_code(_state: &mut EngineState) {
    // v0.0.1 stub: hier komen in v0.3+ stable-handle-mutations
    // (full power-ups, etc.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konami_code_has_ten_inputs() {
        assert_eq!(KONAMI_CODE.len(), 10);
    }

    #[test]
    fn detect_recognises_exact_sequence() {
        assert!(detect_konami_code(KONAMI_CODE));
    }

    #[test]
    fn detect_recognises_trailing_sequence() {
        let mut buf: Vec<&str> = vec!["Start", "Up"];
        buf.extend_from_slice(KONAMI_CODE);
        assert!(detect_konami_code(&buf));
    }
}
