// Scud Genocide (Desperado Awakening): launches nearby enemies, performs a moving barrage, leaps into midair firing
// downward in all directions, and lands with a heavy crash shockwave!
// Columns: 0 ground shot %, 2 ground shots, 4 air shot %, 6 air shots, 8 crash power.
// Gunner etc motions 53-58, etc attack 8 (DesperadoCrash.atk).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 53);
        me.stop();
        me.invincible(3500);
        for foe in me.foes_round(180) { me.throw_off(foe, 80, 320); }
        this.fired = 0;
        this.next = 0.0;
        return;
    }
    if me.stage == 1 {
        me.play("etc", 54);
        me.steer(160, 100);
        this.fired = 0;
        this.next = 0.0;
        return;
    }
    if me.stage == 2 {
        me.play("etc", 56);
        me.leap(380);
        me.gravity(-400);
        this.fired = 0;
        this.next = 0.0;
        return;
    }
    me.play("etc", 57);
    me.gravity(-1500);
    me.strike(8);
    me.power(me.info(8));
    me.shake(10, 350);
    me.invincible(me.fixed(7));
}

fn tick(me) {
    if me.stage == 1 && me.age >= this.next {
        this.fired += 1;
        this.next += 90;
        me.shoot("level", #{ percent: me.info(0), sudden: 7 });
        if this.fired >= min(12, me.info(2)) { me.enter(2); }
    } else if me.stage == 2 && me.age >= this.next {
        this.fired += 1;
        this.next += 85;
        if this.fired % 2 == 0 { me.turn_round(); }
        me.shoot("air", #{ percent: me.info(4), sudden: 7 });
        if this.fired >= min(10, me.info(6)) { me.enter(3); }
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 || me.stage == 2 { me.set_frame(0); }
    else { me.done(); }
}
