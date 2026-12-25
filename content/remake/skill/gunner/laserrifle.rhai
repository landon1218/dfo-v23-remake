// Laser Rifle: a beam (22017) through everyone ahead. With Charge Laser Rifle, holding the key makes it stronger and
// longer.
// Columns: 0 power, 1 percent. Fixed: 0 time to take it out, 1 range. Of laserriflecharge: columns 0 longest charge, 1
// percent more; fixed 0 range more when full.
fn start(me) {
    let gun = "laserrifleeffect";
    let part = gun_pictures();
    if me.stage == 0 {
        this.draw_gun(me, gun, 17, "frontonce1", max(120, me.fixed(0)));
        this.charged = 0.0;
        this.whole = if me.level_of("laserriflecharge") > 0 { me.info_of("laserriflecharge", 0) } else { 0 };
        return;
    }
    if me.stage == 1 {
        me.play("etc", 20);
        this.heavy_gun(me, gun, "frontrapid2", true);
        let off = this.off_his(me, "laser");
        this.dress(me, part + this.own(me, "", "at") + "chargingeffect", 1, 0, 0);
        this.dress(me, part + "charge_part", 1, off[0], off[1]);
        this.voice(me, "R_GN_LASER_CHARGE", "FG_LSHOT_SHOT");
        me.sound("LASERGUN_CHARGE_LOOP");
        return;
    }
    this.undress(me);
    me.disarm();
    me.play("etc", 18);
    this.heavy_gun(me, gun, "frontonce2", false);
    this.voice(me, "R_GN_LASER_SHOT", "R_FG_LSHOT");
    me.sound("R_LASERGUNA");
    let share = if this.whole > 0 { min(1.0, this.charged / this.whole) } else { 0.0 };
    let full = share >= 1;
    if full {
        me.effect(part + this.own(me, "", "at") + "firechargeeffect", 1);
        this.flare(me, part + "firechargespark", 1, "laser");
        this.flare(me, part + "firering", 1, "laser");
    } else {
        this.flare(me, part + "fireonceeffect", 1, "laser");
        this.flare(me, part + "fireoncespark", 1, "laser");
    }
    let rate = this.heavy_rate(me) * (1 + if share > 0 { me.info_of("laserriflecharge", 1) / 100.0 * share } else { 0.0 });
    let at = this.barrel(me, "laser");
    me.make(22017, at[0] + 150, 0, at[1], #{
        power: me.info(0) * rate,
        percent: me.info(1) * rate,
        charged: full,
        near: at[0] - 20,
        range: me.fixed(1) + if full { me.fixed_of("laserriflecharge", 0) } else { 0 },
    });
    me.slide(-140, 400);
}

fn gun_pictures() { "subweapon/laserrifleeffect/" }

fn tick(me) {
    if me.stage != 1 { return; }
    let before = this.charged;
    this.charged += 1000.0 / 60;
    if before < this.whole && this.charged >= this.whole {
        let part = gun_pictures();
        let off = this.off_his(me, "laser");
        this.undress(me);
        this.heavy_gun(me, "laserrifleeffect", "frontrapid2", true);
        me.effect(part + this.own(me, "", "at") + "fullcharge_change", 1);
        this.flare(me, part + "laserriflefullcharge1", 1, "laser");
        this.flare(me, part + "laserriflefullcharge2", 1, "laser");
        this.dress(me, part + this.own(me, "", "at") + "fullcharge_charge", 1, 0, 0);
    }
    if !me.holds("skill") { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(if this.whole > 0 && me.holds("skill") { 1 } else { 2 }); }
    else if me.stage == 2 { me.done(); }
}

fn leave(me) { this.undress(me); }
