//! Smarter AI: computer players use their spells and sappers better. `model` (the decisions), `lobby`
//! (whether every player has the same build) and `logfiles` are pure and tested everywhere; the game-facing layer is 32-bit
//! Windows only, like the game.

pub mod lobby;
pub mod logfiles;
pub mod model;

#[cfg(target_arch = "x86")]
mod debuglog;
#[cfg(target_arch = "x86")]
mod plugin;

#[cfg(test)]
mod manifest_tests {
    #[test]
    fn the_manifests_match_the_crate() {
        let raw = include_bytes!("../plugin.json");
        w2r_formats::manifest::validate(raw).expect("plugin.json is valid");
        let version = format!("\"version\": \"{}\"", env!("CARGO_PKG_VERSION"));
        assert!(std::str::from_utf8(raw).unwrap().contains(&version));
        assert!(include_str!("../extension/extension.json").contains(&version));
    }
}
