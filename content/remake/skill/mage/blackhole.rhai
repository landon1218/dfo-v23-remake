// Black Hole: pulls everyone round it in, strikes them again and again, and bursts at last. Columns, each plain and
// full: 0-1 pull across, 2-3 pull in depth, 4-5 how long, 6-7 percent of each strike, 8-9 of the burst. Fixed: 0 rest
// after and how long it grows, 1 time to gather fully, 2 time between strikes, 3 how wide, 4 how high it pulls.
// Where it opens is in data/skill/mage.sd. Source: state 0xa of the Mage's skill code, skill 0x3a.
fn start(me) {
    if !this.cast(me, 1, 2, me.fixed(1), 0, me.fixed(0)) {
        me.sound("WZ_NIGHTH_01");
        return;
    }
    this.eb_mark(me, 2);
    this.cool_spell(me, "blackhole");
    me.make(23025, me.tuned("bh x offset"), 0, me.tuned("bh z offset"), #{
        percent: this.mastered(me, "blackhole", 2, this.by_charge(me, 6, 7)),
        blow: this.mastered(me, "blackhole", 2, this.by_charge(me, 8, 9)),
        pull_x: this.by_charge(me, 0, 1), pull_y: this.by_charge(me, 2, 3), stays: this.by_charge(me, 4, 5),
    });
    this.voice(me, "WZ_NIGHTH_02", 1200);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
