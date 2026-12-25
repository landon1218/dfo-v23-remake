// Spirit Fists: the uppercut of his ordinary blows, his attack from a run and Second Uppercut reach down to the ground.
// The longer boxes are in the original's `animation/extendedpunch`.
fn buff_tick(me) {
    let kind = if me.attack_number == 2 { "attack3" }
        else if me.doing("dash attack") { "dashattack" }
        else if me.using("secondupper") { "secondupper" }
        else { return; };
    me.boxes("character/priest/animation/extendedpunch/" + kind);
}
