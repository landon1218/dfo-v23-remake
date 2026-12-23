// The Lord of Light (3000). Attack 1 sends out a beam (46003). `[int data]`: with such a chance the lord raises a ring of
// bolts (30072) instead; that these come with the same motion, are eight and how far off they are is a guess.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 1 { return; }
    if this.at(me, 0) { this.ring = me.chance(me.number(0)); if !this.ring { me.effect(1, 1); me.effect(2, 1); } }
    if !this.at(me, 6) { return; }
    if !this.ring { me.make(46003, 60, 1, 70); return; }
    for n in 0..8 {
        let turn = n * 0.785398;
        me.make(30072, cos(turn) * 110, sin(turn) * 45, 0);
    }
}
