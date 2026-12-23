fn start(me) { me.gravity(0); me.move_at(0, 0, -700); }
fn tick(me) { if this.is_down(me) { me.done(); } }
