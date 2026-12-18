// Lollipop (Sweet Candy Bar): boosts Witch skill success & great success rates for up to `info(1)` uses.
// Columns: 0 duration ms, 1 uses, 2 success bonus (0.1%). Fixed: 0 rest after.
fn start(me) {
    if !this.cast(me, 3, 4, 0, 0, me.fixed(0)) { return; }
    me.remember("lollipop_left", me.info(1));
    me.linger(me.info(0));
}

fn buff_end(me) { me.remember("lollipop_left", 0); }
fn over(me) { this.after_cast(me); }
