// Battle Groove: the longer the chain of hits, the stronger and nimbler, in six steps. Fixed: the hits each step needs.
// Columns: strength and evasion in 0.1% for each step.
fn buff_tick(me) {
    let step = 0;
    for n in 0..6 { if me.combo >= me.fixed(n) { step = n + 1; } }
    if step == this.step { return; }
    this.step = step;
    if step == 0 { return me.unboost("battle groove"); }
    me.boost("battle groove", 0, #{ strength: me.info(step * 2 - 2), evasion: me.info(step * 2 - 1) });
}
