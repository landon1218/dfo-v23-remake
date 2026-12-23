// A chain that Spirazzi sends (30511). Where it comes to the ground it bursts (30548) and is pulled back.
fn tick(me) {
    if me.stage > 0 || !this.is_down(me) { return; }
    me.stop();
    me.make(30548, 0, 0, 0);
    me.enter(1);
}
fn start(me) { if me.stage > 0 { me.stop(); me.play("etc", 0); } }
fn over(me) { if me.stage > 0 { me.done(); } else { me.set_frame(4); } }
