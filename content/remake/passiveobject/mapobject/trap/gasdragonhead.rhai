// Blue dragon's heads (1039, 1043, 1047) breathe gas. `[int data]` 9 to 13: its level, where it comes out, and what it is.
// How often is a guess.
fn start(me) { this.turn(me); }
fn tick(me) {
    if me.worn == 0 && me.every(this.soon(me, 5000)) {
        me.make(me.number(13), me.number(10), me.number(11), me.number(12), #{ level: me.number(9) });
    }
}
fn over(me) { }
