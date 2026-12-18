// Energy Shield: a ball of Nen held out in front that strikes again and again and may shock. Spiral Nen makes it
// stronger for every ball of it about. Columns: 0 percent, 1-2 shock chance in 0.1% and level, 3 hits, 4 size,
// 5-6 shock time and damage. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.effect("energyfield/charge_ball", 1);
        me.effect("energyfield/charge_body", 2);
        me.sound("ENERGYING");
        return me.sound("FT_ENERGYING");
    }
    me.shake(1, 700);
    me.slide(-200, 10000);
    let percent = me.info(0);
    let balls = me.made(21007).len;
    if balls > 0 { percent = percent * (100 + me.info_of("spiralnen", 5) * balls) / 100; }
    me.make(21006, 107, 1, 62, #{
        percent: percent, size: me.info(4), hits: me.info(3),
        shock: [me.info(1) / 10, me.info(2), me.info(5), me.info(6)],
    });
    me.effect("energyfield/gigong_body", 1);
    me.sound("FT_ENERGY_SHOT");
}

fn over(me) { this.after_spell(me); }
