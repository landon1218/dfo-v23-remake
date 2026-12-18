// Explosive Hook: a hook that catches an enemy, then gunpowder blows up in its face. Abnormal states make the blast
// worse. Columns: 0 hook percent, 1 blast percent, 2 blast size, 3 percent more for each abnormal state.
// Fixed: 0 out of reach after.
fn start(me) {
    me.play("etc", 16);
    me.strike(13);
    me.percent(me.info(0));
    me.sound("R_FT_ATK");
    me.weapon_sound(1);
    me.sound("FT_GRIP");
}

fn hit(me, foe) {
    if this.foe == () && this.seize(me, foe) {
        me.hold(foe, 80, 0, 0);
        me.sound("SKYRADE_SWING");
    }
}

fn frame(me, n) {
    let foe = this.foe;
    if n == 8 {
        if foe == () { return me.done(); }
        me.set_frame(9);
        me.slide(1000, 10000);
        me.effect("grabexplosion1", 1);
        me.effect("grabexplosion2", 2);
        me.effect("grabexplosion3", 2);
        me.weapon_sound(1);
        return;
    }
    if foe == () || n < 9 { return; }
    if n == 9 { this.carry(me, 37, this.up_to_arms(foe), "damage", 0); }
    else { this.carry(me, 58, max(20.0, 113 - foe.height), "damage", 0); }
    if n == 12 { me.sound("BURN_ATK"); }
    if n == 13 {
        let worse = me.info(1) * (100 + me.info(3) * foe.ailments) / 100;
        me.make(21014, 59, -1, 94, #{ percent: worse, size: me.info(2) });
        me.sound("FT_BAST");
        me.throw_off(foe, 400, 400);
        me.sound("TOMBTONE_STUCK");
    }
}

fn leave(me) { this.let_be(me, me.fixed(0)); }
