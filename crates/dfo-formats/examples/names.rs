//! Names in the sprite or sound packs that contain a text: `names sprites|sounds TEXT`
fn main() -> dfo_formats::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let client = std::env::var("DFO_CLIENT").unwrap_or_else(|_| "client/game".into());
    let packs = if args[0] == "sounds" { dfo_formats::Packs::sounds(client)? } else { dfo_formats::Packs::sprites(client)? };
    let mut names: Vec<&str> = packs.names().filter(|n| args[1..].iter().all(|a| n.contains(a.as_str()))).collect();
    names.sort_unstable();
    names.iter().for_each(|n| println!("{n}"));
    Ok(())
}
