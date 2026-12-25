// The Mega Drill hitting the ground (23053), with dust on both sides.
const ANI = "passiveobject/character/mage/animation/megadrill/crash";

fn start(me) {
    for part in ["floor", "over", "under"] { this.both_halves(me, global::ANI + part); }
    me.effect(global::ANI + "crash", 1);
    me.effect(global::ANI + "dust", 1);
    me.shake(6, 250);
}
