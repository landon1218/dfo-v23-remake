// Rhasa, Carrier of the Plague: ghosts rise from her circle and cling to enemies.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_RASA"); }
    for old in me.made(20040) { old.done(); }
    me.make(20040, 0, 0, 0, #{
        ms: me.info(0), every: me.fixed(1), reach: me.fixed(6) / 2, ghost_ms: me.info(1), clings: me.info(19),
        shares: [100, me.fixed(2), me.fixed(3), me.fixed(5)], slow: me.info(2), defense: me.info(3), recovery: me.info(4),
        ails: me.info(5), poison: [me.info(6) / 10, me.info(7), me.info(8), me.info(9)],
        blind: [me.info(10) / 10, me.info(11), me.info(12), me.info(13), me.info(14)],
        bleeding: [me.info(15) / 10, me.info(16), me.info(17), me.info(18)],
    });
}

fn over(me) { this.after_spell(me); }
