// The shockwave of Phoenix Hammer: the ground breaks and stones fly.
const FX = "passiveobject/character/priest/animation/quakearea";

fn start(me) {
    me.effect(global::FX + "earth", 1);
    me.effect(global::FX + "stone", 2);
}
