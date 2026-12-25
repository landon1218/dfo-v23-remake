// FM-92 Stinger, hers FM-92 mk2 Lancer: a rocket (22240, hers 22260) goes up and comes apart into bombs (22241, 22261), by
// itself after a while, or as soon as the key is pressed again.
// Columns: 0 percent, 1 power on top, 2 how far they throw up. Fixed: 0 time to take it out, 1 rest after, 2 shortest and
// 3 longest flight, 4 how many bombs.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        this.draw_gun(me, "stinger", 21, "uponce1", max(120, me.fixed(0)));
        return this.voice(me, "GN_STINGER", "FG_LANCER");
    }
    me.disarm();
    me.play("etc", 22);
    this.heavy_gun(me, "stinger", "uponce2", false);
    this.flare(me, "subweapon/stinger/shoot1", 1, "stinger");
    this.flare(me, "subweapon/stinger/shoot2normal", 1, "stinger");
    this.flare(me, "subweapon/stinger/shoot2dodge", 1, "stinger");
    me.sound("STINGER_SHOT");
    let rate = this.heavy_rate(me);
    let at = this.barrel(me, "stinger");
    me.fling("character/gunner/particle/subweapon/stinger.ptl", this.own(me, 22240, 22260), at[0], 0, at[1], #{
        part: me.info(0) * rate,
        more: me.info(1) * rate,
        lift: me.info(2),
        count: max(1, me.fixed(4)),
        soonest: me.fixed(2),
        latest: me.fixed(3),
        bomb: this.own(me, 22241, 22261),
    });
    me.last(me.fixed(1));
}

fn tick(me) {
    if me.stage != 1 || !me.pressed("skill") { return; }
    for rocket in me.made(this.own(me, 22240, 22260)) { rocket.remember("apart", 1); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
