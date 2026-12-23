// Lilith's black fire (30400). `[int data]`: its level. It has no box of its own, so how near it burns someone is a guess,
// as is how often.
fn start(me) { me.strike("passiveobject/monster/wraith/attackinfo/blackfire.atk"); }
fn tick(me) {
    if !me.every(400) { return; }
    me.again();
    for foe in me.foes(55, 55, 25) { if foe.z < 100 { me.hit(foe); } }
}
