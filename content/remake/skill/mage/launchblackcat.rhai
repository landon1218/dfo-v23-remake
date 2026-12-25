// Pluto: the cat is thrown, turns round on the ground and comes back, striking on both ways. Columns: 0-1 percent plain
// and full, 2-3 how much faster in 0.1%, 4-5 how far, 6-7 its size in 0.1%. Fixed: 0 rest after, 1 time to gather
// fully, 2 how long it may be kept then. Source: state 0xa of the Mage's skill code, skill 0x12.
fn start(me) {
    if !this.cast(me, 0, 2, me.fixed(1), me.fixed(2), me.fixed(0)) {
        me.effect("launchblackcatcast1", 1);
        me.effect("launchblackcatcast2", 1);
        me.sound("R_WZ_LAUNCH_PLUTO_READY");
        return;
    }
    me.sound("R_WZ_LAUNCH_PLUTO");
    me.sound("LAUNCH_PLUTO");
    this.eb_mark(me, 2);
    me.make(23011, 44, 0, 60, #{
        percent: this.mastered(me, "launchblackcat", 2, this.by_charge(me, 0, 1)),
        faster: 1 + this.by_charge(me, 2, 3) / 1000, far: this.by_charge(me, 4, 5) - 140,
        size: this.by_charge(me, 6, 7) / 10,
    });
    this.voice(me, "R_WZ_LAUNCH_PLUTO", 0);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
