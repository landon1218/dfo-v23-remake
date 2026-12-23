// A goblin's bolt of fire (30047). Where it comes down the ground burns (30048).
fn tick(me) {
    if me.every(100) { me.burst("passiveobject/common/particle/firemissileparticlelight.ptl", 0, 0, 0); }
    if this.is_down(me) { this.turn_into(me, 30048); me.done(); }
}
fn over(me) { me.play("stand"); }
