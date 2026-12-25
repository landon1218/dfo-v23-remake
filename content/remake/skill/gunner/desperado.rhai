// Scud Genocide: throws up whoever is near, shoots all around while he goes where the keys say, leaps and shoots down in
// circles, and lands with a shock.
// Columns: 0 percent on the ground, 1 faster there (0.1%), 2 shots, 3 shots at most, 4 percent in the air, 5 faster, 6
// shots, 7 at most, 8 power of the shock. Fixed: 2 ms between shots, 3 presses a second that are the most, 4 how much faster
// that is (%), 6 how high he throws them, 7 ms without harm at the end.
// Motions 53 to 58, attack 8. The boxes of his shots are those of `bullet/desperado.ani` and `desperadoaerial.ani`.
const USE = ["again"];

fn start(me) {
    this.fired = 0;
    this.next = 0.0;
    if me.stage == 0 {
        me.play("etc", 53);
        me.stop();
        this.pushed = 0;
        this.since = 0.0;
        me.sound("GN_SJ_START");
        me.sound("SG_GUN_SPIN");
        me.effect("desperado/ready1crash", 1);
        for foe in me.foes_round(180) { me.throw_off(foe, 80, me.fixed(6) * 2.3); }
    } else if me.stage == 1 {
        me.play("etc", 54);
        me.sound("SG_GNSPIN_01");
        me.effect("desperado/ready2crash1", 1);
        me.effect("desperado/ready2crash2", 1);
        this.dress(me, "desperado/gun", 1, 0, 0);
        let faster = 1 + me.info(1) / 1000.0;
        me.steer(143 * faster, 114 * faster);
    } else if me.stage == 2 {
        this.undress(me);
        me.play("etc", 56);
        me.sound("GN_SJ_SPIN");
        me.sound("SG_GNJUMP");
        me.sound("SG_GNSPIN_03_LOOP");
        me.leap(380);
        let faster = 1 + me.info(5) / 1000.0;
        me.steer(143 * faster, 114 * faster);
    } else if me.stage == 3 {
        me.play("etc", 58);
        me.gravity(1500);
    } else {
        me.play("etc", 57);
        me.sound("SG_GNLANDING");
        me.sound("SG_CRASH");
        me.effect("desperado/ready3crash", 1);
        me.effect("desperado/burst", 1);
        me.strike(8);
        me.power(me.info(8));
        for foe in me.foes_round(160) { me.hit_once(foe); }
        me.shake(10, 350);
        me.invincible(me.fixed(7) + 1100);
    }
}

fn tick(me) {
    if me.stage < 4 { me.invincible(100); }
    this.since += 1000.0 / 60;
    if me.pressed("skill") || me.pressed("attack") { this.pushed += 1; }
    if me.stage != 1 && me.stage != 2 { return; }
    let air = me.stage == 2;
    // He stays up until he has shot enough.
    if air && me.rising < 0 && this.fired < me.info(6) { me.gravity(0); me.move_at(0, 0, 0); }
    if me.age < this.next { return; }
    let hard = min(1.0, this.pushed * 1000.0 / max(500.0, this.since) / me.fixed(3));
    this.fired += 1;
    this.next += me.fixed(2) / (1 + (me.fixed(4) / 100.0 - 1) * hard) / me.attack_speed;
    me.turn_round();
    me.effect(if air { "shooteffect/desperadoaerial" } else { "shooteffect/desperado" }, 1, if air { 0 } else { 60 }, if air { 0 } else { -70 });
    me.shot_sound();
    let struck = if air { this.spray(me, me.info(4), 200, 200, 60, 0, 160) } else { this.spray(me, me.info(0), 0, 250, 40, 0, 220) };
    for foe in struck {
        this.sudden_death(me, me, foe, 7);
        // It keeps those it threw up there.
        if !air && foe.flung { me.throw_off(foe, 10, 120); }
    }
    let most = if air { me.info(6) + (me.info(7) - me.info(6)) * hard } else { me.info(2) + (me.info(3) - me.info(2)) * hard };
    if this.fired >= most { me.enter(me.stage + 1); }
}

fn land(me) { if me.stage == 3 { me.enter(4); } }

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage < 3 { me.set_frame(0); }
    else if me.stage == 4 { me.done(); }
    else if !me.in_air { me.enter(4); }
}

fn leave(me) { this.undress(me); }
