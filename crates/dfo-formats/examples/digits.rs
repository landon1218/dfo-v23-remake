//! Find pictures sheets whose frames START..START+10 could be digits: `digits START COUNT_MIN [PREFIX]`
fn main() -> dfo_formats::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let client = std::env::var("DFO_CLIENT").unwrap_or_else(|_| "client/game".into());
    let (start, least) = (args[0].parse::<usize>().unwrap(), args[1].parse::<usize>().unwrap());
    let packs = dfo_formats::Packs::sprites(client)?;
    let mut names: Vec<&str> = packs.names().filter(|n| args.get(2).is_none_or(|p| n.contains(p.as_str()))).collect();
    names.sort_unstable();
    for name in names {
        let Ok(img) = packs.img(name) else { continue };
        if img.frames.len() < least {
            continue;
        }
        let sizes: Vec<_> = (start..start + 10).filter_map(|i| img.picture(i)).map(|p| (p.width, p.height)).collect();
        let tall = sizes.iter().map(|s| s.1).max().unwrap_or(0);
        let _ = tall;
        if args.len() > 3 || sizes.iter().all(|s| s.1 + 6 >= tall && s.0 < 40 && s.1 < 40) {
            println!("{name} {} {sizes:?}", img.frames.len());
        }
    }
    Ok(())
}
