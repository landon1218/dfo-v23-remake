// Mantis Attack: two of them rush ahead side by side.
fn start(me) {
    me.effect(0, 1); me.effect(1, -1); me.effect(2, 1);
    for side in [-1, 1] { me.make(60002, side * 5, side * 5, 0 - me.z, #{ side: side, after: 80 }); }
}
