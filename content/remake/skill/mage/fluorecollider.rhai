// Florae Collider: she runs in the wheel of a machine (23054) that sends electricity into the enemies about it: into one of
// them if it is a failure, else into the more the faster she hits the key. At the end it blows up (23055). The jump key
// ends it sooner.
// Columns: 0 how long, 1 what the machine can take (not in use), 2-4 power of a failure, a success and a great one, 5 of
// each of the three explosions, 6-9 electrocution of a great one: chance in 0.1%, level, ms, damage.
// Fixed: 6 time between two strokes, 8-11 how far around a struck one others are drawn to it and how fast, 12-13 how wide
// and high it reaches, 14 how many hits of the key a second are most, 15 how many it strikes at least, 16-17 at most for
// a success and a great one, 18 how long she is safe after.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 43);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    if me.stage == 1 {
        let roll = this.witch_roll(me, "friendlyfluorescent");
        this.outcome(me, roll);
        let more = me.level_of("friendlyfluorescent") > 0;
        let draw = [me.fixed(8), me.fixed(10), me.fixed(11)];
        if more { for n in 0..3 { draw[n] += me.info_of("friendlyfluorescent", 12 + n); } }
        me.play("etc", 44);
        me.make(23054, me.tuned("fc x offset"), 0, 0, #{
            roll: roll, worth: me.info(2 + roll), blast: me.info(5), gap: me.fixed(6), wide: me.fixed(12) / 2, high: me.fixed(13),
            draw: draw, least: me.fixed(15), most: if roll == 0 { me.fixed(15) } else { me.fixed(15 + roll) }, taps: me.fixed(14),
            lightning: if roll == 2 { [me.info(6) / 10, me.info(7), me.info(8), me.info(9)] } else { () },
        });
        me.armor("super");
        me.last(900);
        return;
    }
    // Into the wheel.
    me.shift(40, 0);
    me.play("etc", 45);
    me.armor("super");
    me.last(me.info(0));
}

fn tick(me) {
    if me.stage != 2 { return; }
    let taps = this.mash(me);
    me.remember("collider", taps);
    me.haste(this.by_mash(0.8, 2.0, taps, me.fixed(14)));
    if me.finished { me.play("etc", 45); }
    if me.pressed("jump") { me.done(); }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }

fn leave(me) {
    if me.stage != 2 { return; }
    me.shift(-40, 0);
    me.invincible(me.fixed(18));
    me.remember("collider", 0);
}
