// Broomstick Spin: she whirls on her broom and comes down at an angle, striking all the time, the faster the more often she
// hits the key; on the ground follows a shock wave (23040). Sometimes she gets dizzy.
// Columns: 0 percent, 1 power of the wave. Fixed: 0 how long at most, 1-2 time between strokes, slowest and fastest, 3 how many
// hits of the key a second are fastest, 4-5 getting confused: chance in 0.1%, ms, 6 speed of the fall, 7-9 its angle with back,
// nothing and ahead held, 10 out of a dash in the air. On the ground she first jumps up, as high as a guess says.
const USE = ["air", "skill", "again"];

fn ready(me) { !me.doing("skill") || me.using("equipbroom") }

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.effect("broomspin/ready", 1);
        me.sound("WZ_BROOM_SPIN");
        this.dash = me.came_from("skill") && me.speed > 300;
        me.stop();
        if me.in_air { me.gravity(0); } else { me.leap(380); }
        return;
    }
    if me.stage == 1 {
        me.play("etc", 35);
        me.wear("broomspin/attack", 1);
        me.strike(26);
        me.percent(me.info(0));
        if me.level_of("friendlyfluorescent") > 0 {
            let of = [4, 5, 6, 7];
            for n in 0..4 { of[n] = me.info_of("friendlyfluorescent", of[n]); }
            of[0] = of[0] / 10;
            me.status("lightning", of);
        }
        this.next = this.pause(me);
        me.last(me.fixed(0));
        return;
    }
    me.drop("broomspin/attack");
    if me.stage == 2 {
        // Not yet down when it is over.
        me.play("etc", 36);
        me.disarm();
        me.effect("broomspin/delay", 1);
        return;
    }
    me.stop();
    me.disarm();
    me.make(23040, 0, 0, 0, #{ power: me.info(1) });
    me.shake(7, 250);
    me.play("etc", 37);
    if me.chance(me.fixed(4) / 10) {
        me.sound("WZ_BROOM_SPIN_DIZZY");
        me.sound("BROOM_SPIN_DIZZY");
        me.afflict(me, "confuse", [100, me.char_level, me.fixed(5)]);
    } else { me.sound("WZ_BROOM_SPIN_LANDING"); }
}

fn pause(me) { this.by_mash(me.fixed(1), me.fixed(2), this.mash(me), me.fixed(3)) }

fn tick(me) {
    if me.stage != 1 { return; }
    let which = if this.dash { 10 } else if me.holds("back") { 7 } else if me.holds("forward") { 9 } else { 8 };
    let angle = me.fixed(which) * 0.0174533;
    me.move_at(me.fixed(6) / tan(angle), me.way_y * 60, -me.fixed(6));
    if me.finished { me.play("etc", 35); }
    let pause = this.pause(me);
    if me.age >= this.next {
        this.next = me.age + pause;
        me.again();
    }
}

fn land(me) { if me.stage == 1 || me.stage == 2 { me.enter(3); } }

fn over(me) {
    if me.stage == 0 { return me.enter(1); }
    if me.stage == 1 { return me.enter(2); }
    if me.stage == 2 { return me.pause(); }
    me.done();
}

fn leave(me) { me.drop("broomspin/attack"); }
