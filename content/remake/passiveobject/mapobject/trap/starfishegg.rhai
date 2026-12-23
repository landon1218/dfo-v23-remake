// A starfish's egg (1024) breathes faster when somebody is near, and leaves a puddle when it bursts.
fn tick(me) {
    let near = !me.foes(120, 120, 60).is_empty();
    if near == this.near { return; }
    this.near = near;
    if near { me.play("etc", 0); } else { me.play("stand"); }
}
fn over(me) { }
fn leave(me) { me.make(1031, 0, 0, 0); }
