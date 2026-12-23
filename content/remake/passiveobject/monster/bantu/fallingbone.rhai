// A bone that falls (30418) and stays in the ground for a moment (30535, as its file says).
fn start(me) { me.set_height(this.height ?? 420); me.gravity(0); me.move_at(0, 0, -750); }
fn tick(me) { if this.is_down(me) { me.done(); } }
