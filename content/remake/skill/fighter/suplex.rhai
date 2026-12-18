// Suplex: lift an enemy and throw it over her back. From behind, Back Breaker makes it worse, and Suplex Thunder calls
// a lightning down upon it. Columns: 0 damage, 1 shockwave, 2 percent. Fixed: 0 time to grab, 1 out of reach after.
fn start(me) {
    switch me.stage {
        0 => this.reach_out(me, 4, me.fixed(0)),
        1 => {
            this.from_behind = this.behind && me.level_of("backsuplex") > 0;
            me.play("etc", if this.from_behind { 6 } else { 5 });
            me.sound(if me.level_of("suplexsubpowerup") > 0 { "FT_SUPLEX_CRASH" } else { "FT_SUPLEX" });
            me.sound(if this.from_behind { "G_BACK_SUPLEX_START" } else { "G_SUPLEX_START" });
            me.sound("HOLD");
        }
        _ => this.shove(me),
    }
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    if this.seize(me, foe) { me.enter(1); }
    else if this.can_shove(me, foe) { this.target = foe; me.enter(2); }
}

fn tick(me) {
    this.slide_on(me);
    if me.stage == 2 { this.shoved(me, me.info(2), me.info(0), me.info(1), 0); }
}

fn frame(me, n) {
    if me.stage != 1 { return; }
    let n = if this.from_behind { n - 2 } else { n };
    let up = this.up_to_arms(this.foe);
    let lower = this.shorter(me, this.foe);
    let lean = if this.from_behind { -45 } else { 45 };
    if n < 2 { this.put(me, 60, up + if n == 1 && this.from_behind { 8 } else { 0 }, "damage", 0); }
    else if n == 2 { this.put(me, 55, up, "damage", 0); }
    else if n == 3 { this.put(me, 55 - lower, 25 + lower, "damage", lean); }
    else if n == 4 {
        this.put(me, -45, 0, "down", 0);
        this.crash(me);
    }
}

fn put(me, x, z, how, lean) {
    if this.from_behind { this.carry_away(me, x, z, how, lean); } else { this.carry(me, x, z, how, lean); }
}

fn crash(me) {
    let foe = this.foe;
    this.slam(me, 4, this.grab_power(me, me.info(2), false, this.from_behind), this.grab_power(me, me.info(0), false, this.from_behind));
    if this.from_behind { me.critical(me.info_of("backsuplex", 2)); }
    me.hit(foe);
    me.disarm();
    me.make(21001, -47, 0, 0, #{
        power: this.grab_power(me, me.info(1), true, this.from_behind), spare: foe, size: this.grab_size(me, 100),
    });
    if me.level_of("thundersuplex") > 0 {
        // Nen that surrounds her goes into it.
        let more = 100 + me.info_of("spiralnen", 4) * me.made(21007).len;
        me.make(21011, foe.x - me.x, 1, 0, #{
            power: me.info_of("thundersuplex", 0) * more / 100,
            shock: [me.info_of("thundersuplex", 1) / 10, me.info_of("thundersuplex", 2), me.info_of("thundersuplex", 3), me.info_of("thundersuplex", 4)],
        });
    }
    me.shake(10, 200);
    me.sound("SUPLEX_CRASH");
    me.lay(foe);
}

fn over(me) { me.done(); }
fn leave(me) { this.let_be(me, me.fixed(1)); }
