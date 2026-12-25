// Satellite Beam (22211): a mark on the ground that the keys move, then beams from the sky that turn about each other and go
// after enemies. The beams are things of the same kind, told by `beam`, without a box of their own.
fn start(me) {
    if this.beam != () {
        me.play("etc", 1);
        me.disarm();
        let file = "passiveobject/character/gunner/animation/satelaser";
        me.wear(file, 1);
        me.wear(file + "floor", -1);
        me.wear(file + "spark", 1);
        for n in 0..9 { me.wear(file + "tile", 1, 0, -87 - 41 * n); }
        return this.turn_round(me);
    }
    if me.stage == 0 {
        me.disarm();
        me.last(this.warning);
    } else if me.stage == 1 {
        me.play("etc", 0);
        me.strike(0);
        me.power(this.init_power);
        me.sound("SATELLITE_FIRE");
        me.shake(14, 500);
        me.scene("passiveobject/character/gunner/animation/satelasercrash", 0, 0, 0);
        me.scene("passiveobject/character/gunner/animation/satelasercrashdust", 0, 1, 0);
        me.last(300);
    } else {
        me.play("etc", 1);
        me.strike(0);
        me.power(this.tick_power);
        me.sound("SATELLITE_LOOP");
        for n in 0..this.beams.to_int() { me.make(22211, 0, 0, 0, #{ beam: n * 360.0 / this.beams, of: me, by: me.master }); }
        me.last(this.life);
    }
}

// `satelaser.ptl` and `satelaserburn.ptl`: once around in one and a half seconds, 75 from the middle. In depth it is less,
// as everything seen from above at a slant.
fn turn_round(me) {
    let turn = (this.beam + me.age * 360 / 1500) * PI() / 180;
    me.shift_to(this.of.x + 75 * turn.sin(), this.of.y + 30 * turn.cos());
}

fn tick(me) {
    if this.beam != () {
        if !this.of.alive { return me.done(); }
        this.turn_round(me);
        if me.every(300) { me.scene("passiveobject/character/gunner/animation/satelaserburn", 0, -1, 0); }
        return;
    }
    if me.stage == 0 {
        let m = me.master;
        if m != () { me.shift(m.way_x * me.ahead * this.aim_x / 60.0, m.way_y * this.aim_y / 60.0); }
        return;
    }
    if me.stage != 2 { return; }
    let foes = me.foes_round(500);
    if !foes.is_empty() {
        let step = |far, most| max(-most, min(most, far));
        me.shift(step.call((foes[0].x - me.x) * me.ahead, this.vx / 60.0), step.call(foes[0].y - me.y, this.vy / 60.0));
    }
    if me.every(this.gap) {
        me.again();
        me.shake(4, 150);
    }
}

fn over(me) {
    if this.beam != () { return me.set_frame(0); }
    if me.stage < 2 { return me.enter(me.stage + 1); }
    me.sound("SATELLITE_BEAM_FADEOUT");
    me.done();
}
