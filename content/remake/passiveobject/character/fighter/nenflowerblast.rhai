// The burst of a Nen flower: its line, the glowing ground and the flash.
fn start(me) {
    me.burst("passiveobject/character/fighter/particle/nenflower.ptl", 0, 0, 0);
    me.effect(0, 1);
    me.effect(1, 2);
    me.effect(2, 3);
    me.effect(3, -1);
    me.effect(4, 4);
}
