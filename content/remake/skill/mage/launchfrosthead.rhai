// Frosty's Head: a head of ice that leaps along the ground and turns towards the nearest enemy each time it lands.
// Thrown up or down by the keys. Columns: 0-1 percent plain and full, 2-3 how long it lasts, 4 how far it may turn at a
// landing (degrees, both ways together), 5-6 its size in 0.1%, 7-10 slow: level, ms, move and attack speed in 0.1%,
// 11-13 freeze: chance in 0.1%, level, ms. Slow and freeze only when fully gathered (client 00661a60).
// Fixed: 0 rest after, 1-3 first speed upwards: up, level, down, 4 that of each leap after, 5 time to gather fully,
// 6 how long it may be kept then.
fn start(me) {
    if !this.cast(me, 3, 1, me.fixed(5), me.fixed(6), me.fixed(0)) {
        me.effect("launchfrosthead", 1);
        me.sound("R_WZ_FROSTHEAD_READY");
        return;
    }
    me.sound("R_WZ_FROSTHEAD");
    this.eb_mark(me, 1);
    let full = this.charge >= 1000;
    me.make(23009, 42, 0, 100, #{
        percent: this.mastered(me, "launchfrosthead", 1, this.by_charge(me, 0, 1)), flight: this.by_charge(me, 2, 3),
        size: this.by_charge(me, 5, 6) / 10, rise: me.fixed(2 + this.aim(me)), leap: me.fixed(4),
        turn: me.info(4) / 2, full: full,
    });
    this.voice(me, "R_WZ_FROSTHEAD", 450);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
