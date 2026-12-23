// A bullet of Dorniar EX's guns (30018), which point halfway down.
fn start(me) { me.gravity(0); me.move_at(this.away, 0, -this.away); }
fn tick(me) { if me.z <= 0 { me.burst("common/hiteffect/particle/smallhitparticle.ptl", 0, 0, 0); me.done(); } }
fn over(me) { me.done(); }
