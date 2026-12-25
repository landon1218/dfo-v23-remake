// The shockwave of Chopping Hammer, with its halves before and behind.
const FX = "passiveobject/character/priest/animation/choppinghammersub";

fn start(me) {
    me.effect(global::FX + "1", 1);
    me.effect(global::FX + "2", -1);
}
