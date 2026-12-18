// Unstoppable Grab: for a while her grabs hurt more and cannot be stopped (see the grabs). Columns: 0 how long,
// 1 grabs stronger in percent.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.linger(me.info(0));
    me.sound("FT_GRIP");
}

fn buff_start(me) { me.outline([255, 60, 60]); }
fn buff_end(me) { me.no_outline(); }
fn over(me) { this.after_spell(me); }
