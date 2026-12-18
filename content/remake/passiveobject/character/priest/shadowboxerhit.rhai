// Shadow Clone echo hit (24007): strikes the nearest foe once with the clone's physical damage.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    for foe in me.foes(60, 60, 40) {
        me.hit_once(foe);
        break;
    }
    me.done();
}
