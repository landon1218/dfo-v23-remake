// Gatling Gun shell (22200). `gatlingfront.ptl` makes it fly and `[piercing power]` says whether it goes on.
fn start(me) { if this.beside_barrel(me, this.near, false) != () { me.done(); } }
fn hit(me, foe) { me.scene("character/gunner/effect/animation/hiteffect/updefault", 0, 0, 0); }
