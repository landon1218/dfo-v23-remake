// Florae Circle: lights that circle where she stood, each gone once it has struck someone. Columns: 0-1 percent plain
// and full, 2-3 how long they stay, 4-5 their size in 0.1%. Fixed: 0 rest after, 1 how many, 2 time to gather fully.
// Source: state 0xa of the Mage's skill code, skill 0x11.
fn start(me) {
    if !this.cast(me, 2, 3, me.fixed(2), 0, me.fixed(0)) {
        me.sound("R_WZ_FLUORE_READY");
        return;
    }
    me.sound("R_WZ_FLUORE");
    this.eb_mark(me, 3);
    me.effect("launchfluorescentshoot", 1, 44, 60);
    let percent = this.mastered(me, "launchfluorescent", 3, this.by_charge(me, 0, 1));
    let count = me.fixed(1).to_int();
    for i in 0..count {
        me.make(23010, 0, 0, 60, #{
            percent: percent, flight: this.by_charge(me, 2, 3), size: this.by_charge(me, 4, 5) / 10,
            phase: i * 360.0 / count,
        });
    }
    this.voice(me, "R_WZ_FLUORE", 400);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
