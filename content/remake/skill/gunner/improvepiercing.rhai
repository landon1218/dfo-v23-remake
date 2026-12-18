// Pierce Booster: boosts bullet piercing power for its duration (applied in gunner/common.rhai).
// Columns: 0 piercing+, 1 duration ms.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return; }
    me.linger(me.info(1));
}

fn over(me) { this.after_spell(me); }
