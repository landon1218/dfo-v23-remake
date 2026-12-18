// The pieces of Brick Buster's brick.
fn start(me) {
    if this.stun != () { me.status("stun", this.stun); }
    me.burst("passiveobject/character/fighter/particle/blockbusterpiece.ptl", 0, 0, 60);
}
