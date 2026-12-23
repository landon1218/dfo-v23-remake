// Its burst (30067). The last of its `[int data]` says that the ground burns afterwards.
fn start(me) { me.burst("passiveobject/common/particle/shootingstarexp.ptl", 0, 0, 0); }
fn over(me) { if me.number(3) == 1 { me.make(30091, 0, 0, 0); } me.done(); }
