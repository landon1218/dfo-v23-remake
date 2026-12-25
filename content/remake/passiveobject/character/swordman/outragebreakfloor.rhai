// The broken ground: bursts, then blood shoots up out of it again and again.
fn start(me) {
    for layer in this.layers { me.effect(layer[0], layer[1]); }
    me.effect("outragebreak/floor_impact_ldodge", 3);
    me.burst("passiveobject/character/swordman/particle/outragebreak_light_part.ptl", 0, 0, 0);
    this.n = 0;
}

fn tick(me) {
    if this.n < this.hits && me.age >= 400 + this.n * 150 {
        this.n += 1;
        me.make(20044, 0, 0, 0, #{ power: this.second / this.hits });
    }
}
