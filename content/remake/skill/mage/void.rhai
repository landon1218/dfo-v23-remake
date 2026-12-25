// The Void: a slow dark orb that strikes whoever is in it again and again. Columns: 0-1 percent plain and full, 2-3 how
// long it stays, 4-5 its size in 0.1%. Fixed: 0 rest after, 1 time between strikes, 2 time to gather fully, 3 how long
// it may be kept then. Source: state 0xa of the Mage's skill code, skill 0x1a.
fn start(me) {
    if !this.cast(me, 1, 2, me.fixed(2), me.fixed(3), me.fixed(0)) {
        me.sound("R_WZ_VOID_READY");
        return;
    }
    me.sound("R_WZ_VOID");
    me.sound("VOID");
    this.eb_mark(me, 2);
    this.cool_spell(me, "void");
    me.make(23012, 38, 0, 62, #{
        percent: this.mastered(me, "void", 2, this.by_charge(me, 0, 1)), flight: this.by_charge(me, 2, 3),
        size: this.by_charge(me, 4, 5) / 10, gap: me.fixed(1),
    });
    this.voice(me, "R_WZ_VOID", 500);
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
