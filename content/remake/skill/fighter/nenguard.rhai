// Nen Guard: a dome of Nen that takes the blows from outside meant for the party within, until it breaks; then all
// within cannot be touched for a moment. Columns: 0 how long, 1 how wide, 2 how much it bears. Fixed: 0 rest after,
// 1 untouchable after it breaks.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    for guard in me.made(21010) { guard.done(); }
    me.make(21010, 0, 0, 0, #{
        wide: me.info(1), strength: me.info(2), time: me.info(0) + 400, untouchable: me.fixed(1),
    });
    me.sound("FT_NEN_GUARD");
    me.sound("P_NENGUARD_START");
}

fn over(me) { this.after_spell(me); }
