// Elemental Focus: whoever her magic of an element strikes withstands that element less, the more the oftener, up to
// `fixed(0)` times and no lower than column 1. Columns: 0 how much less each time, 1 the lowest, 2 how long.
fn buff_hit(me, foe) {
    let e = foe.hit_by_element;
    if e < 1 || !foe.struck_by_magic { return; }
    let key = "elemental focus " + e;
    let times = if foe.boosted(key) { min(me.fixed(0), foe.recall(key) + 1) } else { 1 };
    foe.remember(key, times);
    // What it withstands without this.
    foe.unboost(key);
    let own = foe.resistance(e);
    let less = min(me.info(0) * times, max(0.0, own - me.info(1)));
    if less <= 0 { return; }
    foe.boost(key, me.info(2), switch e {
        1 => #{ fire_resistance: -less }, 2 => #{ water_resistance: -less },
        3 => #{ dark_resistance: -less }, _ => #{ light_resistance: -less },
    });
}
