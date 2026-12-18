// The pumpkin of Halloween Buster (23013): 500 px a second across and 400 down (its particle file). On the ground it
// makes the burst 23014 (client 0065d3b0).
fn start(me) {
    me.gravity(0);
    me.move_at(500, 0, -400);
    me.wear(0, -1);
    me.wear(1, 1);
    me.sound("SSTAR_DROP");
    me.last(5000);
}

fn tick(me) {
    if me.z > 30 && me.every(50) { me.burst("passiveobject/common/particle/shootingstarfire.ptl", 0, 0, 0); }
    if me.z > 0 { return; }
    me.shake(4, 400);
    me.make(23014, 0, 0, 0, #{ percent: this.blow, size: this.blow_size });
    me.done();
}

fn over(me) { me.done(); }
