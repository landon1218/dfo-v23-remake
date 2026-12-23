// Binoche's shooting star (30066). Where it falls it bursts (30067).
fn start(me) { me.wear(0, 1); me.gravity(0); me.move_at(300, 0, -600); me.last(3000); }
fn tick(me) { if this.is_down(me) { this.turn_into(me, 30067); me.shake(5, 300); me.done(); } }
fn over(me) { me.done(); }
