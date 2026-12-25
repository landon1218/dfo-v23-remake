// Mega Drill: a drill (23052) falls down ahead of her, and she gets on and drives it. Hitting the key faster makes it
// faster and draws enemies in. A failure blows up where it lands.
// Columns: 0 what it can take, 1 how long it runs, 2 power of a failure's explosion, 3-4 of the drill for a success and a
// great one, 5 of its landing (23053), 6 of its explosion at the end (23051).
// Fixed: 6-7 time between strokes, slowest and fastest, 8 how many hits of the key a second are fastest, 9-12 speed
// ahead at first and at most, how fast it gains and loses it, 13 speed across, 14 from how many hits on it draws, 15-18
// how hard for a success, least and most, 19-22 for a great one, 23-24 how wide. Fixed 11 as a gain a second is a guess.
const USE = ["again"];
const FX = "megadrill/";

fn start(me) {
    if me.stage == 0 {
        me.play("throw", 2);
        me.sound("WZ_MEGA_DRILL");
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    if me.stage == 1 {
        me.play("throw", 3);
        this.roll = this.witch_roll(me, "friendlyjackfrost");
        this.outcome(me, this.roll);
        me.make(23052, 0, 0, me.tuned("md object z offset"), #{
            roll: this.roll, crash: me.info(5), blast: me.info(2),
            fly: [me.tuned("md object x velocity"), me.tuned("md object z velocity")],
        });
        me.last(if this.roll == 0 { 700 } else { 1450 });
        return;
    }
    me.shift(80, 0);
    me.play("etc", if this.roll == 2 { 42 } else { 41 });
    me.sound("MEGA_DRILL_LOOP");
    me.armor("super");
    this.left = me.info(0);
    this.speed = 0.0;
    me.last(me.info(1) + if me.level_of("friendlyjackfrost") > 0 { me.info_of("friendlyjackfrost", 9) } else { 0 });
    let kind = if this.roll == 2 { "great" } else { "success" };
    let drill = if this.roll == 2 { ["drillgreat1", "drillgreat2", "drillgreat3"] } else { ["drillsuccess"] };
    this.back = ["backwheel3", "backwheel1", "backwheel2", "body"];
    this.front = drill + ["bodycover", "wheel3", "wheel1", "wheel2", "piston" + kind, "glow" + kind];
    if this.roll == 2 { this.front += ["lightgreat1", "lightgreat2"]; }
    for n in 0..this.back.len { me.wear(global::FX + this.back[n], n - 5); }
    for n in 0..this.front.len { me.wear(global::FX + this.front[n], n + 1); }
    this.next = 0;
}

fn stroke(me) {
    me.strike(28);
    me.power(me.info(2 + this.roll));
    me.again();
}

fn tick(me) {
    if me.stage != 2 { return; }
    let taps = min(this.mash(me), me.fixed(8));
    let most = this.by_mash(me.fixed(9), me.fixed(10), taps, me.fixed(8));
    this.speed = if me.holds("forward") { min(most, this.speed + me.fixed(11) / 60.0 + 2) } else { max(0.0, this.speed + me.fixed(12) / 60.0) };
    me.move_at(this.speed, me.way_y * me.fixed(13), 0);
    if me.age >= this.next {
        this.next = me.age + this.by_mash(me.fixed(6), me.fixed(7), taps, me.fixed(8));
        this.stroke(me);
        me.effect(global::FX + "smoke1", -1);
    }
    let draws = taps >= me.fixed(14);
    if draws != this.draws {
        this.draws = draws;
        for side in ["back", "front"] {
            let file = global::FX + "attract" + this.roll + side;
            if draws { me.wear(file, if side == "back" { -6 } else { 20 }); } else { me.drop(file); }
        }
    }
    if !draws { return; }
    let at = if this.roll == 2 { 19 } else { 15 };
    let wide = me.fixed(22 + this.roll) / 2;
    let x = this.by_mash(me.fixed(at), me.fixed(at + 2), taps, me.fixed(8)) / 60;
    let y = this.by_mash(me.fixed(at + 1), me.fixed(at + 3), taps, me.fixed(8)) / 60;
    // The point of the drill draws them.
    for foe in me.foes(-90 + wide, 90 + wide, wide) {
        let far = me.x + 90 * me.ahead - foe.x;
        let deep = me.y - foe.y;
        foe.shift(max(-x, min(x, far)) * foe.ahead, max(-y, min(y, deep)));
    }
}

fn hit(me, foe) { me.sound("R_MEGA_DRILL_HIT"); }

// The drill takes the blows.
fn hurt(me, foe, amount) {
    if me.stage != 2 { return; }
    me.heal(amount);
    this.left -= amount;
    if this.left <= 0 { me.last(me.age + 60); this.left = 1000000000; }
}

fn over(me) {
    if me.stage == 0 { return me.enter(1); }
    if me.stage == 1 && this.roll > 0 { return me.enter(2); }
    if me.stage == 2 {
        me.make(23051, 0, 0, 0, #{ power: me.info(6) });
        me.burst("character/mage/effect/particle/megadrilldestroy.ptl", 0, 0, 0);
        me.shake(10, 350);
        me.invincible(500);
    }
    me.done();
}

fn leave(me) {
    if me.stage != 2 { return; }
    for name in this.back + this.front { me.drop(global::FX + name); }
    for side in ["back", "front"] { me.drop(global::FX + "attract" + this.roll + side); }
}
