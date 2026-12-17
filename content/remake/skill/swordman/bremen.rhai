// Hazy-Eyed Bremen: a ghost that weakens enemies near it.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_GHOST_BREMEN"); }
    me.remember("last ghost", 2);
    for old in me.made(20013) { old.done(); }
    me.make(20013, 0, 0, 0, #{ ms: me.info(1), reach: me.fixed(1) / 2, sound: "GHOST_BREMEN", tolerance: me.info(0), defense: me.info(2) });
}

fn over(me) { this.after_spell(me); }
