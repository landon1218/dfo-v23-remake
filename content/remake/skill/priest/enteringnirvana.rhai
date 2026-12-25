// Holy Amulet: throws an amulet that explodes twice, slowing enemies.
// Columns: 0 percent, 1 slow chance (0.1%), 2 slow level, 3 slow ms, 4 move slow %, 5 attack slow %, 6 HP heal, 7 MP heal.
// Fixed: 0 rest after, 1 undead/demon/spirit %, 2 heal time, 3 multi-hits (2).
// Code: 00712390 state 0xa skill 0x26 (makes 24009 at en x offset, 0, en z offset). The undead, demons and spirits
// that it kills give back health and mana.
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_BUDD");
        me.sound("LIGH_GET_01");
        return;
    }
    me.sound("BUDD_CHARM");
    me.make(24009, me.tuned("en x offset"), 0, me.tuned("en z offset"), #{
        percent: me.info(0), unholy: me.fixed(1), heals: [me.info(6), me.info(7)],
        hits: me.fixed(3),
        slow: [me.info(1) / 10, me.info(2), me.info(3), me.info(4), me.info(5)],
    });
}

fn over(me) { this.after_spell(me); }
