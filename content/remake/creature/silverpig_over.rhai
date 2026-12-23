// Jump Attack: `[int data]` has the chance to stun, what strikes where it lands, and its speeds.
fn start(me) {
    if me.stage > 0 { return; }
    me.disarm();
    me.last(5000);
    me.move_at(this.numbers[5], this.numbers[6], this.numbers[7]);
    me.gravity(1500);
}

fn tick(me) {
    if me.stage == 0 && me.rising < 0 && this.falling != true { this.falling = true; me.play("etc", 0); me.gravity(1500); }
}

fn land(me) {
    if me.stage > 0 { return; }
    me.stop();
    me.enter(1);
    me.play("etc", 1);
    me.shake(5, 200);
    me.make(this.numbers[4], 0, 0, 0, #{ dose: this.dose(this.numbers[3], 0) });
}

fn over(me) { me.done(); }
