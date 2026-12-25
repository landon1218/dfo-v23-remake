// Dragon Fang: a stab ahead, whose reeling lasts longer (the [stuck] of its attack file). When it lands she can go
// straight on to Weapon Uppercut, Palm Blast or Full Swing. It makes a Water Chaser.
// Columns: 0 percent, 1 attack speed (0.1%).
fn start(me) {
    me.play("etc", 1);
    me.stop();
    me.remember("fang", 0);
    me.haste(1 + me.info(1) / 1000);
    me.strike(0);
    me.percent(me.info(0));
    me.effect("thrustover", 1, 100, -45);
    me.effect("thrustunder", -1, 100, -45);
    me.sound("R_WZ_PRICK");
    me.sound("PRICK");
}

fn hit(me, foe) {
    me.remember("fang", 1);
    if this.paid != true { this.gain_chaser(me, 2, foe); }
    this.paid = true;
}
