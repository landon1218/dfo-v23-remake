// The shadow of the ship of Mech Drop (22223), from which the Land Runners fall. `[etc motion]`: 0 it passes, 1 it is gone.
fn start(me) {
    if me.stage == 0 {
        me.sound("DROPSHIP_PASSING");
        this.row = 0;
        me.move_at(this.wide / (this.rows * this.gap / 1000.0), 0, 0);
    } else if me.stage == 1 {
        me.play("etc", 0);
        me.last(this.rows * this.gap + 50);
    } else {
        me.play("etc", 1);
    }
}

fn tick(me) {
    if me.stage != 1 || this.row >= this.rows || !me.every(this.gap) { return; }
    for n in 0..this.abreast.to_int() {
        if this.count <= 0 { break; }
        // Which of those that are left are the rare ones is left to chance.
        let robot = if me.chance(this.rare * 100.0 / this.count) { this.rare -= 1; this.rare_one(me) } else { 0 };
        this.count -= 1;
        let high = 420;
        let y = this.deep * ((n + 0.5) / this.abreast - 0.5) + me.random(-12, 12);
        // It ends where the ship is now, or a little beside.
        me.make(22227, me.random(-20, 20) - high * this.vx / -this.vz + 80, y, high, #{
            falls: [this.vx, this.vz],
            percent: this.part, size: this.blast_size,
            robot: robot, lv: this.lv,
        });
    }
    me.sound("R_DROP");
    this.row += 1;
}

fn rare_one(me) {
    let at = me.random(0, this.weights[0] + this.weights[1] + this.weights[2] + this.weights[3]);
    for n in 0..4 {
        at -= this.weights[n];
        if at < 0 { return 60014 + n; }
    }
    60014
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }
