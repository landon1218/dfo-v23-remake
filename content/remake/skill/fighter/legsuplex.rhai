// Air Steiner: from the air, the legs grab an enemy, flip it over and drive it into the ground. Those who cannot be
// lifted are kicked instead. Columns: 0 damage, 1 shockwave. Fixed: 0 time to grab, 1 out of reach after.
const USE = ["air", "not standing"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 20);
        me.strike(3);
        me.effect("legsuplexleg", 1);
        me.last(me.fixed(0));
        return;
    }
    let foe = this.target;
    let kicks = me.stage == 2;
    me.face(foe);
    me.play("etc", if kicks { 22 } else { 21 });
    me.shift_to(foe.x - 20 * me.ahead, foe.y + 1);
    me.set_height(max(10.0, foe.z + foe.height - 20));
    me.stop();
    me.gravity(0);
    if kicks {
        me.strike(18);
        me.power(this.grab_power(me, me.info(0), false, false));
    } else {
        me.disarm();
        me.outline([80, 160, 255]);
        me.effect("legsuplexroll", 1, 0, 0, (foe.height + 10) * 0.0125);
        me.sound("FT_GO_AIRSTEINER");
        me.sound("NECK_BREAK");
    }
    me.effect("legsuplexgrab", 1);
    me.sound("R_AIRSTEINER_ATK");
    me.shake(1, 10);
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    this.target = foe;
    if this.seize(me, foe) { me.enter(1); } else if foe.alive { me.enter(2); }
}

fn frame(me, n) {
    if me.stage == 0 { return; }
    let foe = this.foe;
    if me.stage == 1 {
        switch n {
            1 => this.carry(me, foe.height + 10, 0, "damage", 90),
            2 => this.carry(me, 0, foe.height + 50, "damage", 180),
            3 => this.carry(me, -20 - foe.height, 30, "damage", -90),
            _ => {}
        }
    }
    if n == 1 {
        me.move_at(0, 0, 200);
        me.gravity(2500);
        me.sound("SWING_LONG");
    }
    if me.stage == 2 && n == 1 {
        me.effect("legsuplexkick", 1);
        me.sound("SUPLEX_CRASH");
        me.sound("FT_FIN_AIRSTEINER");
        this.crash(me, 34);
    }
}

fn land(me) {
    if me.stage == 0 { return me.done(); }
    if me.stage != 1 || this.landed == true { return; }
    this.landed = true;
    let foe = this.foe;
    me.stop();
    me.hold(foe, -28 - foe.height / 2, 0, 0);
    me.pose(foe, "down", 0);
    me.strike(4);
    me.power(this.grab_power(me, me.info(0), false, false));
    me.hit(foe);
    me.disarm();
    me.lay(foe);
    me.no_outline();
    me.scene("legsuplexcrash", 0, 0, 0);
    me.sound("SUPLEX_CRASH");
    me.sound("FT_FIN_AIRSTEINER");
    this.crash(me, -28);
    me.set_frame(3);
    me.last(me.age + 300);
}

fn crash(me, x) {
    me.make(21016, x, 0, 0, #{
        power: this.grab_power(me, me.info(1), true, false), spare: this.target, size: this.grab_size(me, 100), kick: me.stage == 2,
    });
    me.shake(10, 200);
}

fn over(me) {
    if me.stage == 1 && this.landed != true { return; }
    me.done();
}

fn leave(me) { this.let_be(me, me.fixed(1)); }
