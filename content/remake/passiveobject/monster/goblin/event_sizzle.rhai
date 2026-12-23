// A goblin's bolt of fire (30263). Where it comes down the ground burns (30264).
fn tick(me) {
    if me.every(100) { me.burst("passiveobject/common/particle/firemissileparticlelight.ptl", 0, 0, 0); }
    if this.is_down(me) { this.turn_into(me, 30264); me.done(); }
}
fn over(me) { me.play("stand"); }
