// Dark Blade: `[int data]` has the frame at which it begins to move and how fast it is.
fn start(me) { me.effect(0, -1); me.effect(1, 1); }

fn frame(me, n) { if n == 6 { me.effect(2, -1); me.move_at(500, this.side * 100, 0); } }
