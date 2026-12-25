// Deflection Wall object (24004): moves forward steadily and blocks incoming enemy attacks with its barrier.
fn start(me) {
    me.barrier(120, this.hp);
    me.move_at(this.speed, 0, 0);
    me.last(this.life);
}

fn tick(me) {
    if me.barrier_left <= 0 {
        me.sound("DW_OUT");
        me.burst("passiveobject/character/priest/particle/deflectwall.ptl", 0, 0, 0);
        me.done();
    }
}
