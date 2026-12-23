// The Dragon Cannon (270) fires twice in each attack: attack 0 in an arc and 1, whose reach is longer, straight ahead.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 { return; }
    for shot in [0, 9] {
        if this.at(me, shot) { me.effect("monster/vehicle/catapultani/firereadygas", 1); }
        if this.at(me, shot + 3) {
            let way = if n == 0 { "angle" } else { "direct" };
            me.fling("monster/vehicle/particle/cannonball" + way + ".ptl", me.number(0), 75, 1, 45);
        }
    }
}
