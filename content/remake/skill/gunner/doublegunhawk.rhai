// Death Hawk: both guns fly off spinning (22254), stay a while and come back. Whoever catches them can throw them again at
// once, up to three times and each time harder.
// Columns: 0-2 percent of the three throws. Fixed: 0 ms they fly, 1 ms until they are back, 2 and 3 how near he must be to
// catch them, 4 degrees up or down, 5-7 degrees between the two, 8-10 how fast, 11-13 ms between hits, 14-16 how long they
// stay, 17 and 18 how the catch pushes him back, 19 stun %.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        if this.nth == () { this.nth = 0; }
        let n = this.nth;
        me.play("etc", 51);
        me.stop();
        me.effect("doublegunhawk/throw", 1);
        this.voice(me, "GN_DGUNHAWK_" + ["FIRST", "SEC", "THIRD"][n], "FG_DGUNHAWK_" + ["FIRST", "SEC", "THIRD"][n]);
        me.sound(if n < 2 { "GUNHAWK_12" } else { "GUNHAWK_3" });
        for side in [-1, 1] {
            me.make(22254, 40, 0, 65, #{
                percent: me.info(n),
                nth: n,
                side: side,
                fast: me.fixed(8 + n),
                bend: me.way_y * me.fixed(4) + side * me.fixed(5 + n) / 2.0,
                fly_ms: me.fixed(0), hover_ms: me.fixed(14 + n), back_ms: me.fixed(1), gap: me.fixed(11 + n),
                stun: me.fixed(19) / 100.0,
            });
        }
        return;
    }
    if me.stage == 1 {
        // Until they are back.
        me.play("waiting");
        me.last(me.fixed(14 + this.nth) + me.fixed(1) + 400);
        this.wants = false;
        return;
    }
    me.play("etc", 52);
    me.effect("doublegunhawk/catch", 1);
    me.sound("GUNHAWK_GUN");
    me.slide(-me.fixed(17), me.fixed(18));
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.pressed("skill") || me.pressed("attack") { this.wants = true; }
    let guns = me.made(22254);
    if guns.is_empty() { return me.done(); }
    for gun in guns {
        if gun.recall("back") <= 0 { continue; }
        if abs(gun.x - me.x) > 40 || abs(gun.y - me.y) > me.fixed(3) { continue; }
        for g in guns { g.fade(0); }
        if this.wants && this.nth < 2 {
            this.nth += 1;
            me.enter(0);
        } else {
            me.enter(2);
        }
        return;
    }
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
