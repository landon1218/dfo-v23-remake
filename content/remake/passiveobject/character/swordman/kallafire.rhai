// Dark fire on an enemy that goes on burning.
fn start(me) {
    this.n = 0;
    me.effect(0, 1);
}

fn tick(me) {
    if !this.foe.alive { return me.done(); }
    me.shift_to(this.foe.x, this.foe.y + 1);
    if me.every(this.ms) {
        me.again();
        me.hit(this.foe);
        this.n += 1;
        if this.n >= this.hits { me.done(); }
    }
}

fn over(me) {
    me.play("waiting");
    me.equip(this);
    me.effect(0, 1);
}
