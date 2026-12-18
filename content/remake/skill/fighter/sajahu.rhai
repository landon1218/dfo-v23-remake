// Lion's Roar: a roar of Nen that hurts and may stun everyone around. Columns: 0 size in percent, 1-2 stun chance in
// 0.1% and level, 3 percent, 4 stun time. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("FT_KENSIN"); }
    me.effect("roarstun1", 1, 0, -65);
    me.effect("roarstun2", 1, 0, -65);
    me.make(21005, 0, 0, 0, #{
        percent: me.info(3), size: me.info(0), stun: [me.info(1) / 10, me.info(2), me.info(4)],
    });
    me.sound("FT_SAJAHU_CAST");
    me.sound("SAJAHU_SPREAD");
}

fn over(me) { this.after_spell(me); }
