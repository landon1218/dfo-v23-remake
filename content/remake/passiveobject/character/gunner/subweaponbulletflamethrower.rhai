// What an M-3 Flamethrower burns (22201). It has no picture: the flames are the Gunner's own. Again and again it
// strikes those still in them.
fn start(me) {
    me.last(this.life);
    this.beside_barrel(me, this.near, true);
}

fn tick(me) {
    if !me.every(this.gap) { return; }
    me.again();
    this.beside_barrel(me, this.near, true);
}

fn over(me) { me.done(); }
