// Immobility Booster: extends bullet hit stun for its duration (applied in gunner/common.rhai).
// Columns: 0 hit delay bonus %, 1 duration ms.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return; }
    me.linger(me.info(1));
}

fn over(me) { this.after_spell(me); }
