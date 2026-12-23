// A feather of Feather Wave. `way` is 0 for those towards the viewer, 1 for straight and 2 for those away. `[int
// data]` has the speed. How far they fan out and fly is our guess.
fn start(me) {
    me.play("etc", this.way * 2);
    me.strike_as("own", 0);
    me.effect(this.way * 2 + 1, 1);
    me.move_at(600, (1 - this.way) * 200, 0);
    me.last(500);
}
