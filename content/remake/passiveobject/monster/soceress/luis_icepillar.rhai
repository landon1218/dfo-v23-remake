// Louise's pillar of ice (30554): it grows (motions 0 to 3), stands for a moment and falls apart (5 to 8).
const ETC = [0, 1, 2, 3];
fn start(me) {
    for n in global::ETC { me.effect(n, 1); }
    if this.power != () { me.power(this.power); }
    me.sound("ARCTICF_ICE_IN");
    me.last(1300);
}
fn over(me) {
    me.sound("ARCTICF_ICE_OUT");
    for n in 1..5 { me.scene("passiveobject/monster/soceress/animation/icefielddisappear" + n, 0, 0, 0); }
    me.done();
}
