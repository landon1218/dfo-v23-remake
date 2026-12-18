// Quick Parry: raises evasion briefly after Ducking punches, Exquisite Combo, Sacred Counter, or Chopping Hammer.
// Columns: 0 duration ms, 1-7 evasion bonuses (0.1%) per skill.
fn used(me, skill) {
    let col = switch skill {
        "duckingstraight" => 1,
        "duckingbodyblow" => 2,
        "duckingupper" => 3,
        "gorgeouscombination" => 4,
        "holycounter" => 5,
        "choppinghammer" => 7,
        _ => -1,
    };
    if col > 0 {
        me.boost("quickparry", me.info(0), #{ evasion: me.info(col) });
    }
}
