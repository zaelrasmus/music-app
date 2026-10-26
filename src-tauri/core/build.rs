// `sqlx::migrate!` embeds the migration files at compile time, but Cargo only
// rebuilds a crate when its Rust sources change. Without this, editing a
// migration -- even only its line endings -- would leave the old bytes built
// into the app, and their checksums with them.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
