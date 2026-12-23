// A stone of a trip wire's (344) or of the Stone Skeleton's (30390).
fn start(me) { me.gravity(1500); }
fn over(me) { me.play("stand"); me.gravity(1500); }
fn land(me) { me.done(); }
