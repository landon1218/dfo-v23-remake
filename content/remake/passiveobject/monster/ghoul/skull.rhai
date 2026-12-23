// A Skull Tosser's skull (30089) breaks where it lands and at whom it hits.
fn tick(me) { if this.is_down(me) { me.done(); } }
fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }
fn leave(me) { this.turn_into(me, 30092); }
