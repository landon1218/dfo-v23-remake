fn start(me) {
    me.move_at(500, 0, 0);
    me.last(600);
}

fn hit(me, foe) { me.make(20047, (foe.x - me.x) * me.ahead, foe.y - me.y + 1, 0, #{ foe: foe, hits: this.hits, ms: this.ms, power: this.burn }); }
fn over(me) { me.done(); }
