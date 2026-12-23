// A stone of Rock Hurl. `[int data]` has its speed; how far they part and fly is our guess.
fn start(me) {
    me.effect(0, -1);
    me.move_at(700, this.way * 150, 0);
    me.last(500);
}
