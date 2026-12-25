// Broomstick Control: what the Witch does in the air on a broom. A jump out of a run lifts off at an angle; ahead tapped
// twice in the air is a dash; the jump key held makes her sink slowly; and she can strike several times in one jump, by
// turns downwards and upwards.
// Fixed: 0 most blows in one jump, 1 speed of sinking, 2 how long one sinking lasts, 3 how often, 4-5 speed of the level
// dash along and across, 6-7 its shortest and longest time, 8-10 speeds and angle of the lift-off, 11-12 its shortest and
// longest time, 13-15 speed after a dash with back, nothing and ahead held, 16 how high the downward blow throws, 17-18
// how much the upward blow lifts her, after a dash and otherwise. That a dash can be had once in a jump is ours.
const LIFT = 1;
const DASH = 2;
const SINK = 3;
const BLOW = 4;

fn ready(me) { false }

fn begin(me, move) {
    me.remember("broom move", move);
    me.perform("equipbroom");
}

// Up so many pixels.
fn up(me, high) { me.leap(sqrt(2 * 1500.0 * high) * ((me.weight - 10000) * 0.0121 + 2100) / 4000); }

fn start(me) {
    if me.stage == 0 { return me.enter(me.recall("broom move").to_int()); }
    me.remember("broom blow", 0);
    switch me.stage {
        global::LIFT => {
            me.play("etc", 31);
            let angle = me.fixed(10) * 0.0174533;
            this.speed = [me.fixed(8) * cos(angle), me.fixed(8) * sin(angle)];
            me.gravity(0);
            me.effect("equipbroom/airdashup1", 1);
            me.effect("equipbroom/airdashup2", -1);
            me.pour("equipbroomup", 0, 0, 0);
            me.sound("WZ_BROOM_CONTROL_JUMP");
            me.sound("BROOM_CONTROL_JUMP");
            me.last(me.fixed(12));
        }
        global::DASH => {
            me.play("etc", 30);
            this.speed = [me.fixed(4), 0];
            me.gravity(0);
            me.pour("equipbroomside", 0, 0, 0);
            for n in 1..=3 { me.effect("equipbroom/airdashside" + n, if n == 3 { -1 } else { 1 }); }
            me.sound("BROOM_CONTROL_DASH");
            me.last(me.fixed(7));
        }
        global::SINK => {
            for way in ["up", "side"] { me.stem("equipbroom" + way); }
            me.play("etc", 32);
            me.last(me.fixed(2));
        }
        _ => {
            let n = me.recall("broom blows");
            let up = n % 2 == 1;
            me.remember("broom blow", if up { 5 } else { 4 });
            if up {
                me.play("etc", 21);
                me.strike(23);
                me.effect("equipbroom/attack2", 1);
                me.effect("equipbroom/attack2jump", -1);
                this.up(me, me.fixed(if me.recall("broom dashed") > 0 { 17 } else { 18 }));
            } else {
                me.play("jump attack");
                me.strike_as("jump attack", 0);
                me.raise(me.fixed(16));
                me.effect("equipbroom/attack1", 1);
                me.burst("character/mage/effect/particle/equipbroomjumpattack.ptl", 0, 0, 0);
            }
            if me.level_of("friendlyblackcat") > 0 { me.percent(me.info_of("friendlyblackcat", 10)); }
            me.weapon_sound(0);
        }
    }
}

fn tick(me) {
    switch me.stage {
        global::LIFT => {
            me.move_at(this.speed[0], me.way_y * me.fixed(9), this.speed[1]);
            if me.age > me.fixed(11) && !me.holds("jump") { me.done(); }
        }
        global::DASH => {
            me.move_at(this.speed[0], me.way_y * me.fixed(5), 0);
            if me.age > me.fixed(6) && !me.holds("forward") { me.done(); }
        }
        global::SINK => {
            me.move_at(me.way_x * me.ahead * 143 * me.move_speed, me.way_y * 80, me.fixed(1));
            if !me.holds("jump") || me.pressed("attack") || me.z <= 0 { me.done(); }
        }
        // One blow leads into the next.
        _ => if me.frame >= 2 && me.pressed("attack") && me.recall("broom blows") + 1 < me.fixed(0) { this.next = true; }
    }
}

fn land(me) { me.done(); }

fn over(me) {
    if me.stage >= global::BLOW && this.next == true && me.in_air {
        me.remember("broom blows", me.recall("broom blows") + 1);
        this.next = false;
        return me.enter(if me.stage == global::BLOW { global::BLOW + 1 } else { global::BLOW });
    }
    me.done();
}

fn leave(me) {
    for way in ["up", "side"] { me.stem("equipbroom" + way); }
    me.remember("broom blow", 0);
    if me.stage == global::LIFT || me.stage == global::DASH {
        me.remember("broom dashed", 1);
        me.move_at(me.fixed(14 + if me.holds("forward") { 1 } else if me.holds("back") { -1 } else { 0 }), 0, 0);
    }
}

fn buff_tick(me) {
    if me.weapon != 4 { return; }
    let jumping = me.doing("jump") || me.doing("jump attack");
    if !jumping && !me.using("equipbroom") {
        this.flying = false;
        // Getting ready to jump takes a moment in which she stands. Running is 1.75 times as fast as walking.
        if me.speed > 200 { this.ran = me.age; }
        this.way = me.way_x;
        return;
    }
    if this.flying != true {
        this.flying = true;
        this.sunk = 0;
        this.dashed = false;
        this.tapped = -1000;
        me.remember("broom dashed", 0);
        me.remember("broom blows", 0);
        if this.ran != () && me.age - this.ran < 300 && !me.leaping_back() { return this.begin(me, global::LIFT); }
    }
    let ahead = me.way_x != 0 && me.way_x == me.ahead;
    let tapped = ahead && this.way != me.way_x;
    this.way = me.way_x;
    if !jumping { return; }
    if tapped {
        if me.age - this.tapped < 300 && !this.dashed {
            this.dashed = true;
            return this.begin(me, global::DASH);
        }
        this.tapped = me.age;
    }
    if me.doing("jump attack") {
        // The first blow in a jump is a downward one.
        me.raise(me.fixed(16));
        if me.frame >= 3 && me.pressed("attack") {
            me.remember("broom blows", 1);
            this.begin(me, global::BLOW);
        }
        return;
    }
    if me.rising < -60 && me.holds("jump") && this.sunk < me.fixed(3) {
        this.sunk += 1;
        this.begin(me, global::SINK);
    }
}
