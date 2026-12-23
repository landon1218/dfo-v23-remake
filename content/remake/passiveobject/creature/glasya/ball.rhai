// A ball of Saint Laser. It is there for `[int data]` ms; how fast it flies is our guess.
fn start(me) {
    me.strike_as("own", 0);
    me.status("stun", this.dose);
    me.move_at(this.way[0] * 400, this.way[1] * 200, 0);
    me.last(700);
}
