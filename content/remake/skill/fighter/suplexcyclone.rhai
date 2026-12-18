// Cyclone Suplex: grab an enemy and suplex it again and again, then kick it away. Those who cannot be lifted only get
// the kick. Columns: 0 and 1 each throw, its shockwave; 2 and 3 the kick, its shockwave; 4 and 5 the same against those
// who cannot be lifted; 6, 7 and 8 shockwave sizes in 0.1%; 9 faster in 0.1%. Fixed: 0 time to grab, 1 out of reach
// after, 2 throws, 3 and 4 how long and how fast she leaps back, 5 and 6 how fast she can be moved meanwhile.
fn start(me) {
    switch me.stage {
        0 => this.reach_out(me, 74, me.fixed(0)),
        1 => {
            me.play("etc", 75);
            me.sound("HOLD");
            me.effect("suplexcyclone/01_down_d", 1);
            me.effect("suplexcyclone/01_up_dust", 2);
            this.throws = 0;
        }
        2 => {
            if this.throws > 0 { me.turn_round(); }
            this.throws += 1;
            me.play("etc", 76);
            me.sound("R_ASTORM_DROP");
            if this.throws == 1 { me.sound("FT_SCYCLONE"); }
            let faster = 1 + me.info(9) / 1000;
            me.steer(me.fixed(5) * faster, me.fixed(6) * faster);
            me.scene("suplexcyclone/02_down_d", 0, -20, 0);
            me.scene("suplexcyclone/02_down_d", 0, 20, 0);
            me.effect("suplexcyclone/02_bool_glow", 3);
        }
        _ => {
            me.stop();
            me.play("etc", 77);
            me.sound("FT_SCYCLONE_FIN");
            let foe = this.target;
            me.face(foe);
            me.shift_to(foe.x - 20 * me.ahead, foe.y + 1);
            me.set_height(max(10.0, foe.z + foe.height - 20));
            if this.foe != () {
                me.hold(foe, 25, 0, -me.z);
                me.pose(foe, "damage", 0);
            }
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 { return; }
    this.target = foe;
    if this.seize(me, foe) { me.enter(1); } else if foe.alive { me.invincible(60000); me.enter(3); }
}

fn tick(me) { this.slide_on(me); }

fn frame(me, n) {
    let foe = this.foe;
    switch me.stage {
        1 => this.carry(me, 60, this.up_to_arms(foe), "damage", 0),
        2 => {
            let lean = if this.behind { -45 } else { 45 };
            let lower = this.shorter(me, foe);
            if n == 0 { this.carry(me, 60, this.up_to_arms(foe), "damage", 0); }
            else if n == 1 { this.carry(me, 55 - lower, 45 + lower, "damage", lean); }
            else { this.carry(me, -25, 0, "down", 0); }
            if n == 2 {
                me.shake(2, 10);
                this.slam(me, 45, 0, this.grab_power(me, me.info(0), false, this.behind));
                me.hit(foe);
                me.disarm();
                me.make(21039, -25, 0, 0, #{
                    power: this.grab_power(me, me.info(1), true, this.behind), spare: foe,
                    size: this.grab_size(me, me.info(6) / 10),
                });
            }
        }
        3 => if n == 2 { this.kick(me); },
        _ => {}
    }
}

fn kick(me) {
    let foe = this.target;
    let held = this.foe != ();
    this.slam(me, 46, 0, this.grab_power(me, me.info(if held { 2 } else { 4 }), false, false));
    me.hit(foe);
    me.disarm();
    me.make(21040, foe.x - me.x, foe.y - me.y, -me.z, #{
        power: this.grab_power(me, me.info(if held { 3 } else { 5 }), true, false), spare: foe,
        size: this.grab_size(me, me.info(if held { 7 } else { 8 }) / 10),
    });
    if held { me.throw_off(foe, 300, 50); }
    let time = me.fixed(3) / 1000.0;
    me.move_at(-me.fixed(4), 0, 2500 * time / 2);
    me.gravity(2500);
}

fn land(me) { if me.stage == 3 && me.frame > 2 { me.done(); } }

fn over(me) {
    switch me.stage {
        1 => me.enter(2),
        2 => me.enter(if this.throws < me.fixed(2) { 2 } else { 3 }),
        3 => if me.z <= 0 { me.done(); },
        _ => me.done(),
    }
}

fn leave(me) { me.invincible(if this.target == () { 0 } else { me.fixed(1) }); this.let_be(me, me.fixed(1)); }
