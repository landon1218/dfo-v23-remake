// Ice Saya: a ghost that hurts and freezes enemies near it.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_GHOST_SAYA"); }
    me.remember("last ghost", 1);
    for old in me.made(20012) { old.done(); }
    me.make(20012, 0, 0, 0, #{
        ms: me.info(1), reach: me.fixed(1) / 2, high: me.fixed(2), every: me.fixed(3), sound: "GHOST_SAYA", damage: me.info(0),
        freeze: [me.info(2) / 10, me.info(3), me.info(4)],
    });
}

fn over(me) { this.after_spell(me); }
