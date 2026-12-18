// Elbow Shock: lift an enemy off the ground and strike it with an elbow so hard that a shockwave goes out.
// Columns: 0 percent, 1 shockwave, 2 its size. Fixed: 0 and 1 how far it flies, 2 rest after, 3 out of reach after.
fn start(me) {
    switch me.stage {
        0 => {
            this.reach_out(me, 67, 400);
            me.strike(34);
            me.sound("FT_BREAKING_ELBOW");
            me.effect("holdup/hit1", 1);
        }
        1 => {
            me.play("etc", 68);
            me.effect("holdup/hit2", 1);
        }
        _ => {
            me.play("etc", 69);
            me.sound("FT_BREAKING_ELBOW_FIN");
            me.effect("holdup/hit3", 1);
            me.last(me.ms_until(4) + me.fixed(2));
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 || this.foe != () || !foe.lies { return; }
    if this.seize(me, foe) { me.enter(1); }
}

fn frame(me, n) {
    let foe = this.foe;
    if foe == () { return; }
    if me.stage == 1 && n >= 1 { this.carry(me, 60, 25, "damage", 0); }
    if me.stage == 2 {
        this.carry(me, 61, 25, "damage", 0);
        if n == 2 {
            this.slam(me, 35, this.grab_power(me, me.info(0), false, false), 0);
            me.hit(foe);
            me.disarm();
            me.make(21033, 92, 1, 60, #{
                power: this.grab_power(me, me.info(1), true, false), spare: foe, size: this.grab_size(me, me.info(2)),
            });
            me.throw_off(foe, me.fixed(0), me.fixed(1));
        }
    }
}

fn over(me) { if me.stage == 1 { me.enter(2); } else { me.done(); } }
fn leave(me) { this.let_be(me, me.fixed(3)); }
