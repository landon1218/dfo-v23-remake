// The leg (1025 from the left, 1072 from the right). Its speed is a guess.
fn start(me) {
    me.sound("TRAP_OCTOPUS_SWING");
    me.face(me.index == 1072);
    me.move_at(900, 0, 0);
    me.last(1400);
}
fn tick(me) { if me.every(150) { me.effect(0, 1); } }
fn over(me) { if me.age >= 1400 { me.done(); } else { me.play("stand"); } }
