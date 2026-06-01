//! OrbitalEcho gedeelde data-formaten.
//!
//! v0.0.1-Jarvis: skeleton — definitieve schema's worden in v0.1 vastgelegd
//! op basis van Nemesis 1 disassembly in `OrbitalEcho_Disasm`.

#![forbid(unsafe_code)]

#[derive(Debug, Default, Clone)]
pub struct Level {
    pub name: String,
    pub stage: u8,
}

#[derive(Debug, Default, Clone)]
pub struct Sprite {
    pub width: u8,
    pub height: u8,
}

#[derive(Debug, Default, Clone)]
pub struct AudioTrack {
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_defaults_are_zeroed() {
        let l = Level::default();
        assert!(l.name.is_empty());
        assert_eq!(l.stage, 0);
    }
}
