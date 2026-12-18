// Fire Pillar: while she casts, the direction keys move a mark; a pillar of fire then breaks out there. Columns: 0
// percent, 1 its size in percent, 2 how high it lifts. Fixed: 0 rest after, 1 how far ahead the mark begins, 2-3 how
// fast it moves across and in depth. Source: state 0xa of the Mage's skill code, skill 0x39.
fn start(me) {
    if !this.cast(me, 1, 0, 0, 0, me.fixed(0)) {
        this.mark(me, me.fixed(1), me.fixed(2) * me.cast_speed, me.fixed(3) * me.cast_speed, ());
        return;
    }
    this.eb_mark(me, 0);
    this.look(me);
    this.unmark(me);
    me.sound("WZ_FLAMES");
    me.make(23023, this.mark_ahead, this.mark_deep, 0, #{
        percent: this.mastered(me, "flamestrike", 0, me.info(0)), size: me.info(1), raise: me.info(2),
    });
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }

fn leave(me) { this.unmark(me); }
