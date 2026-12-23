// What runs out of a starfish's egg (1031). It dries up when its picture is over.
fn tick(me) { if me.stage == 0 { this.bog(me, 85, 23, ""); } }
fn start(me) { if me.stage == 1 { me.play("etc", 2); } }
fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
