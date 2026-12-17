// The eye opens once more and the dark breaks like glass.
fn start(me) { me.play("etc", 0); me.disarm(); me.pause(); me.flash([600, 1700, 100, 255, 0, 0, 0]); }

fn tick(me) {
    if me.age < this.ms + this.light { return; }
    me.strike_as("stand", 0);
    me.power(this.power);
    for foe in me.foes_round(600) { me.hit(foe); }
    me.shake(10, 600);
    me.flash([50, 50, 300, 255, 255, 255, 255]);
    me.done();
}

fn over(me) {}
