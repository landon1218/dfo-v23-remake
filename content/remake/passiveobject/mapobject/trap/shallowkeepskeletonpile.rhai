// A pile of skeletons (818) with a skull on top, which rolls away (30095) when it falls apart.
const USE = "own pictures";
fn start(me) { me.wear(0, 1); }
fn hurt(me, foe, amount) { this.left = foe.x > me.x; }
fn leave(me) { me.make(30095, 0, 0, 40, #{ left: this.left ?? false }); }
fn over(me) { }
