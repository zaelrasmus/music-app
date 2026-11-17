//! The built-in equalizer presets are named twice: by the frontend, which
//! draws them (`src/lib/equalizer.svelte.ts`, `PRESETS`), and by the core,
//! which refuses those names for a saved preset (`eq_presets::BUILT_IN_NAMES`).
//! A name on one list only would let a saved "Rock" sit beside the app's, or
//! refuse a name nothing shows. This keeps the two in step.

use std::fs;
use std::path::Path;

use music_core::eq_presets::BUILT_IN_NAMES;

fn equalizer_store() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/equalizer.svelte.ts");
    fs::read_to_string(path).expect("UTF-8 source")
}

/// The `name: "..."` entries of the `PRESETS` array, in order.
fn frontend_preset_names(source: &str) -> Vec<String> {
    let start = source
        .find("export const PRESETS")
        .expect("the store declares PRESETS");
    let body = &source[start..];
    let body = &body[..body.find("];").expect("PRESETS closes")];
    body.split("name: \"")
        .skip(1)
        .map(|rest| rest[..rest.find('"').expect("the name closes")].to_string())
        .collect()
}

#[test]
fn the_core_refuses_exactly_the_names_the_frontend_draws() {
    let frontend = frontend_preset_names(&equalizer_store());
    assert_eq!(frontend, BUILT_IN_NAMES, "keep PRESETS and BUILT_IN_NAMES in step");
}

#[test]
fn the_name_scanner_reads_the_array_only() {
    let source = r#"
const before = { name: "Not this" };
export const PRESETS: Preset[] = [
  { name: "One", gains: [0] },
  { name: "Two words", gains: [1] },
];
const after = { name: "Nor this" };
"#;
    assert_eq!(frontend_preset_names(source), ["One", "Two words"]);
}
