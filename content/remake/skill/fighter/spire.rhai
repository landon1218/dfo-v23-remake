// Spiral: spin round and grab all enemies close by, then leap and drive them head first into the ground. The longer the
// key is held, the higher she leaps. Nobody caught but someone struck: a lariat instead. Columns: 0 the caught, 1 the
// shockwave, 2 the head. Fixed: 0 time to grab, 1 out of reach after, 2-9 key time, leap speed, speed ahead and aside.
fn start(me) {
    switch me.stage {
        0 => {
            this.reach_out(me, 12, me.fixed(0));
            me.effect("jumpsuplex/grab1", 1);
            me.effect("jumpsuplex/grab2", 2);
            this.caught = [];
            this.struck = [];
            this.key = ();
        }
        1 => {
            me.stop();
            me.play("etc", 13);
            me.sound("FT_SPIRE");
            me.sound("HOLD");
            this.slam(me, 8, 0, me.info(2));
            this.rises = false;
            this.spins = false;
            this.landed = false;
        }
        _ => {
            me.play("etc", 14);
            me.strike(9);
            me.effect("jumpsuplex/lariat1", 1);
            me.effect("jumpsuplex/lariat2", 2);
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    this.struck.push(foe);
    if me.hold(foe, 60, 0, this.up_to_arms(foe)) {
        this.caught.push(foe);
        this.foe = foe;
        me.invincible(60000);
    }
}

fn tick(me) {
    this.slide_on(me);
    if me.stage == 0 {
        if this.key == () && !me.holds("skill") { this.key = me.age; }
        let n = me.frame;
        let i = 0;
        for foe in this.caught {
            let x = if n < 3 { 60 } else if n == 3 { 0 } else if n == 4 { -60 } else { 20 };
            let y = if n == 3 { -1 } else if n == 4 { 1 } else { 0 };
            me.hold(foe, x, y, this.up_to_arms(foe));
            me.pose(foe, "damage", 0, n == 3 || n == 4);
        }
        return;
    }
    if me.stage != 1 { return; }
    if me.frame == 2 && !this.rises {
        this.rises = true;
        let part = (min(this.key, me.fixed(3)) - me.fixed(2)) / (me.fixed(3) - me.fixed(2));
        let up = lerp(me.fixed(4), me.fixed(5), part, 1);
        me.move_at(lerp(me.fixed(6), me.fixed(7), part, 1), lerp(me.fixed(8), me.fixed(9), part, 1) * me.way_y, up);
        me.sound("SPIRE_UP");
    }
    if this.rises && !this.spins && me.rising < 0 {
        this.spins = true;
        me.set_frame(3);
        me.effect("jumpsuplex/rollunder", -1);
        me.effect("jumpsuplex/rollover", 1);
        me.sound("SPIRE_SPIN_LOOP");
    }
    if me.frame == 6 && me.z > 99 { me.pause(); } else { me.resume(); }
    let n = me.frame;
    for foe in this.caught {
        let lower = this.shorter(me, foe);
        if n < 2 { me.hold(foe, 60, 0, this.up_to_arms(foe)); me.pose(foe, "damage", 0); }
        else if n == 2 { me.hold(foe, 55, 0, this.up_to_arms(foe)); me.pose(foe, "damage", 0); }
        else if n == 3 { me.hold(foe, 55 - lower, 0, 25 + lower); me.pose(foe, "damage", 45); }
        else if n < 7 { me.hold(foe, if n == 5 { 15 } else { -4 }, 0, -6); me.pose(foe, "down", 30); }
    }
}

fn land(me) {
    if me.stage != 1 || !this.spins || this.landed { return; }
    this.landed = true;
    me.stop();
    me.set_frame(7);
    me.shake(10, 200);
    me.sound("SPIRE_CRASH");
    let power = this.grab_power(me, me.info(0), false, false);
    for foe in this.caught {
        this.slam(me, 7, 0, power);
        me.hit(foe);
        me.lay(foe);
    }
    me.disarm();
    me.make(21008, 0, 0, 0, #{ power: this.grab_power(me, me.info(1), true, false), size: this.grab_size(me, 100) });
}

fn over(me) {
    switch me.stage {
        0 => {
            this.caught.retain(|foe| foe.alive);
            if this.key == () { this.key = me.fixed(3); }
            if this.caught.len > 0 { me.enter(1); } else if this.struck.len > 0 { me.enter(2); } else { me.done(); }
        }
        1 => if this.landed { me.done(); },
        _ => me.done(),
    }
}

fn leave(me) { this.let_be(me, me.fixed(1)); }
