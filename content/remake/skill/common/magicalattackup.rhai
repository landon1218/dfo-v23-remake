// Ancient Memory: much cleverer for a while.
fn start(me) {
    if !this.spell(me, 300) { return; }
    me.boost("ancient memory", me.info(0), #{ intelligence: me.info(1) });
}

fn over(me) { this.after_spell(me); }
