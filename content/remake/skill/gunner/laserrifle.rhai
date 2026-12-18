// Laser Rifle: fires a piercing light beam (22017) across the screen; holding charges it when Charge Laser Rifle is learned.
// Columns: 0 flat power, 1 percent. Fixed: 0 pre delay (300), 1 range (900).
// Gunner etc motions 17 (SubWeaponFrontOnce1), 18 (SubWeaponFrontOnce2).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.stop();
        this.crusher_hit(me);
        this.can_charge = me.level_of("laserriflecharge") > 0;
        this.max_charge = if this.can_charge { me.info_of("laserriflecharge", 0) } else { 0 };
        this.charged = 0.0;
        me.last(max(120, me.fixed(0)));
        return;
    }
    me.disarm();
    me.play("etc", 18);
    let r = if this.can_charge && this.max_charge > 0 { min(1.0, this.charged / this.max_charge) } else { 0.0 };
    let charge_mult = 1.0 + (if this.can_charge { me.info_of("laserriflecharge", 1) / 100.0 * r } else { 0.0 });
    let rate = this.heavy_rate(me) * charge_mult;
    me.make(22017, 75, 0, 62, #{ power: me.info(0) * rate, percent: me.info(1) * rate });
    me.slide(-140, 400);
}

fn tick(me) {
    if me.stage != 0 { return; }
    if this.can_charge && me.holds("skill") {
        this.charged += 1000.0 / 60;
        if this.charged >= this.max_charge { me.enter(1); }
    }
}

fn over(me) {
    if me.stage == 0 {
        if this.can_charge && me.holds("skill") && this.charged < this.max_charge {
            me.pause();
            return;
        }
        me.enter(1);
    } else {
        me.done();
    }
}
