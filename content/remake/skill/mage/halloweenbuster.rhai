// Halloween Buster: a giant pumpkin falls from the sky and bursts on the ground. Columns: 0-1 percent of the fall plain
// and full, 2-3 of the burst, 4-5 its size in 0.1%, 6-7 that of the burst. Fixed: 0 rest after, 1 how far ahead it
// lands, 2 time to gather fully. Source: state 0xa of the Mage's skill code, skill 0x1b.
fn start(me) {
    if !this.cast(me, 1, 0, me.fixed(2), 0, me.fixed(0)) {
        me.sound("R_WZ_SHOOTING_STAR_READY");
        return;
    }
    me.sound("R_WZ_SHOOTING_STAR");
    this.eb_mark(me, 0);
    this.cool_spell(me, "halloweenbuster");
    me.make(23013, me.fixed(1) - 500, 0, 400, #{
        percent: this.mastered(me, "halloweenbuster", 0, this.by_charge(me, 0, 1)),
        blow: this.mastered(me, "halloweenbuster", 0, this.by_charge(me, 2, 3)),
        size: this.by_charge(me, 4, 5) / 10, blow_size: this.by_charge(me, 6, 7) / 10,
    });
    this.voice(me, "R_WZ_SHOOTING_STAR", 700);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
