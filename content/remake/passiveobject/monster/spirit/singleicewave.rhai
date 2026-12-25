// A wave of ice that a spirit of water leaves when it is given up (30552): its six pictures come one after another.
fn start(me) {
    // As fast as its particle file says.
    me.move_at(300, 0, 0);
    me.wear(0, 1);
    this.shown = 0;
    if this.brings != () { me.status("freeze", this.brings); }
}
fn tick(me) {
    let n = min(5, (me.age / 80).to_int());
    if n == this.shown { return; }
    me.scene("passiveobject/monster/spirit/animation/singleicewave" + (this.shown + 1), 0, 0, 0);
    me.drop(this.shown);
    this.shown = n;
    me.wear(n, 1);
}
fn over(me) { me.done(); }
