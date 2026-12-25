// Crucifix Wind: he whirls the giant weapon round, striking those near, then hurls it spinning forward; it flies on,
// stops at the end and spins there, striking again and again. With Lurking Dragon the swing can be held to charge:
// stronger near and far, flying further and spinning longer. Columns: 0 the swing's percent, 1 the weapon's.
// Fixed: 0 how long it flies, 1 how long it stays, 2 ms between its blows. Lurking Dragon's fixed entries used:
// 10 longest charge, 11 and 12 more damage near and far in percent, 13 longer flight in percent, 14 longer stay.
// Code: 00712390 and 0070d7d0 state 0x26 (0 ready, 1 charge, 2 swing, 3 throw); the flight is Particle/ThrowWeapon.ptl.
fn ready(me) { this.armed(me) }

fn start(me) {
    switch me.stage {
        0 => {
            me.play("etc", 30);
            me.stop();
            this.charge = ();
            me.sound("PR_CIRCLE");
        }
        1 => {
            me.play("etc", 30);
            me.set_frame(me.frames - 1);
            me.pause();
            this.charge_from = me.age;
            this.full = false;
            me.sound("JAM_GET_01");
        }
        2 => {
            me.resume();
            me.play("etc", 31);
            this.swing(me);
            me.effect("throwweapon", 1);
            me.sound("WIND_SPIN");
        }
        _ => {
            me.play("etc", 32);
            if this.charge != () && this.charge < 100 { this.swing(me); }
            this.thrown = false;
        }
    }
}

fn swing(me) {
    let charge = this.charge ?? 0;
    me.strike(28);
    me.percent(me.info(0) * this.by_charge(100, 100 + me.fixed_of("chargeweapon", 11), charge) / 100);
}

fn tick(me) {
    if me.stage != 1 { return; }
    let held = me.age - this.charge_from;
    let most = me.fixed_of("chargeweapon", 10);
    if held >= most && !this.full {
        this.full = true;
        me.sound("JAM_GET_02");
        me.tint([255, 120, 120, 255], 0, 150);
    }
    if me.holds("skill") && held - most <= me.fixed_of("chargeweapon", 15) { return; }
    this.charge = min(100, held * 100 / max(1, most));
    // Fully charged it swings first; otherwise it throws at once.
    me.enter(if this.charge >= 100 { 2 } else { 3 });
}

fn frame(me, n) {
    if me.stage != 3 || this.thrown || n <= 2 { return; }
    this.thrown = true;
    let charge = this.charge ?? 0;
    let far = me.info(1) * this.by_charge(100, 100 + me.fixed_of("chargeweapon", 12), charge) / 100;
    let flies = this.by_charge(100, 100 + me.fixed_of("chargeweapon", 13), charge) * me.fixed(0) / 100;
    let stays = me.fixed(1) + this.by_charge(0, me.fixed_of("chargeweapon", 14), charge);
    me.make(24014, 59, 0, 51, #{ percent: far, flies: flies, life: flies + stays, every: me.fixed(2) });
    me.sound("WIND_THROW");
}

fn over(me) {
    switch me.stage {
        0 => me.enter(if me.level_of("chargeweapon") > 0 && me.holds("skill") { 1 } else { 2 }),
        2 => me.enter(3),
        3 => me.done(),
    }
}
