// A bubble that carries a status (48010). How fast it goes and how long is a guess.
fn start(me) { me.gravity(0); me.move_at(150, 0, 0); me.last(2500); }
fn hit(me, foe) { me.done(); }
fn over(me) { me.done(); }
fn leave(me) { me.scene("passiveobject/common/animation/stonebubbleend", 0, 0, 0); }
