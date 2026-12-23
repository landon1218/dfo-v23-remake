// Karma Flames: the blow is in the creature's own motion.
fn start(me) { me.effect(3, 1); }

fn tick(me) { if this.now(me, 400) { me.make(60008, 0, 0, 0 - me.z); } }
