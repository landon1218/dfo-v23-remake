// Gravitas machine (23047): activates anti-gravity lift, striking enemies and detonating into 23050.
fn start(me) {
    me.strike(0);
    me.power(this.power);
    if this.roll == 2 { me.element("dark"); }
    if this.size != () { me.size(this.size); }
    me.raise(520);
    me.last(1200);
    this.blown = false;
}

fn over(me) {
    if !this.blown {
        this.blown = true;
        me.make(23050, 0, 0, 10, #{ power: this.blast });
        me.shake(8, 300);
    }
    me.done();
}
