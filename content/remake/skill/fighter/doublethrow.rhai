// Double Throw: for a while every thing she throws flies twice. Column: 0 how long.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.boost("double throw", me.info(0), #{});
}

fn over(me) { this.after_spell(me); }
