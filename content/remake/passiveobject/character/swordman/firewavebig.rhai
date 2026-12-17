fn start(me) { me.effect(0, -1); }

fn over(me) {
    me.make(20025, 360, 0, 0, #{ power: this.blast, layers: [[0, -1]] });
    me.done();
}
