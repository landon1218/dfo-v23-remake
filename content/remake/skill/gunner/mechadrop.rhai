// Mech Drop: summons a bomber aircraft (22223) raining exploding Land Runners (22227) and combat robots (60013..60015).
// Columns: 0 x span, 1 y span, 2 total count, 3 rare count, 4 robot lv, 5 normal blast %, 7 red blast %.
// Fixed: 8 drop gap (250), 10 rest after (800).
fn start(me) {
    if !this.spell(me, me.fixed(10)) { return; }
    me.make(22223, 80, 0, 220, #{
        span_x: me.info(0),
        span_y: me.info(1),
        count: min(12, me.info(2).to_int()),
        lv: me.info(4),
        blast_pct: me.info(5),
        red_pct: me.info(7),
    });
}

fn over(me) { this.after_spell(me); }
