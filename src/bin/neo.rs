// Keep the SDK-packaged command on the same implementation as standalone releases.
#[path = "../../tools/neo-cli/src/lib.rs"]
mod neo_cli;

fn main() {
    let manifest = include_str!("../../tools/neo-cli/Cargo.toml");
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("neo-cli crate version");
    neo_cli::main(version);
}
