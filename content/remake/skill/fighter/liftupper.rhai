// Muse's Uppercut: a rising punch that throws the enemy up. Columns: 0 faster in percent, 1 percent, 2 how high.
fn start(me) {
    me.play("etc", 2);
    me.haste(1 + me.info(0) / 100);
    me.strike(1);
    me.percent(me.info(1));
    me.raise(me.info(2));
    me.effect("upper", 1);
    me.sound("FT_UPPER_READY");
    me.weapon_sound(1);
}

fn tick(me) {
    if me.after(200 / me.rate) {
        me.slide(800, 4000);
        me.sound("FT_UPPER_SWING");
        me.sound("SWING_UPPER");
    }
}
