// What a Fire Pillar burns (22204), the same way.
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
