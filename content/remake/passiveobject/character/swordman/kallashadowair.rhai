fn start(me) {
    me.move_at(500, 0, -300);
    me.last(900);
}

fn hit(me, foe) { me.make(20047, (foe.x - me.x) * me.ahead, foe.y - me.y + 1, 0, #{ foe: foe, hits: this.hits, ms: this.ms, power: this.burn }); }
fn land(me) { me.done(); }
fn over(me) { me.done(); }
