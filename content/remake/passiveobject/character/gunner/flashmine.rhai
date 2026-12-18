// Flash Mine proximity trigger (22242): waits on the floor and triggers 22243 when an enemy approaches.
fn start(me) {
    me.last(this.life);
    this.triggered = false;
}

fn tick(me) {
    if this.triggered { return; }
    if me.age > 250 && me.foes_round(75).len > 0 {
        this.triggered = true;
        me.make(22243, 0, 0, 0, #{ percent: this.percent, radius: this.radius, stun: this.stun, size: this.size });
        me.done();
    }
}

fn over(me) {
    if !this.triggered {
        this.triggered = true;
        me.make(22243, 0, 0, 0, #{ percent: this.percent, radius: this.radius, stun: this.stun, size: this.size });
    }
    me.done();
}
