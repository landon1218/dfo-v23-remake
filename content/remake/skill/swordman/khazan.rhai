// Kazan: a ghost that makes friends near it stronger.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_GHOST_KAZHAN"); }
    me.remember("last ghost", 0);
    for old in me.made(20011) { old.done(); }
    me.make(20011, 0, 0, 0, #{ ms: me.info(1), reach: me.fixed(1) / 2, sound: "GHOST_KAJAN", strength: me.info(0), wit: me.info(2) });
}

fn over(me) { this.after_spell(me); }
