//! Every frame of one picture file as raw records on stdout, for re/sheet.py.
use std::io::Write;
fn main() -> dfo_formats::Result<()> {
    let name = std::env::args().nth(1).unwrap_or_default();
    let client = std::env::var("DFO_CLIENT").unwrap_or_else(|_| "client/game".into());
    let packs = dfo_formats::Packs::sprites(client)?;
    let count = packs.img(&name)?.frames.len();
    let mut out = std::io::stdout().lock();
    for i in 0..count {
        let Ok(s) = packs.sprite(&name, i) else { continue };
        for n in [i as i32, s.x, s.y, s.width as i32, s.height as i32] {
            let _ = out.write_all(&n.to_le_bytes());
        }
        let _ = out.write_all(&s.rgba);
    }
    Ok(())
}
