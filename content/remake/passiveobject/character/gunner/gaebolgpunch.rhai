// Gaebolg Punch giant fist (22228): drives across the room dealing multi-hit physical devastation.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    me.move_at(550, 0, 0);
    me.last(1100);
    this.left = this.hits;
}

fn tick(me) {
    if this.left > 1 && me.every(110) {
        this.left -= 1;
        me.again();
    }
}

fn over(me) { me.done(); }
