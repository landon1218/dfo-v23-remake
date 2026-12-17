fn start(me) { for layer in this.layers { me.effect(layer[0], layer[1]); } }

fn frame(me, n) {
    if n == 8 { me.sound("FIRE_PILLAR_UP"); }
    // Strikes so often while the blood stands.
    if n == this.from { this.every = (me.ms_until(this.to) - me.ms_until(this.from)) / this.hits; }
}

fn tick(me) { if this.every != () && me.every(this.every) { me.again(); } }
