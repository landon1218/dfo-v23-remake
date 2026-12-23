// The soul of a victim of Spirazzi's (30396). Whoever touches it is slower for a while (`[int data]`: by how much, how
// long). That it is gone after ten seconds is a guess.
fn start(me) { me.last(10000); }
fn tick(me) {
    let near = me.foes(20, 20, 12);
    if near.is_empty() { return; }
    near[0].boost("slower", me.number(1), #{ move_speed: `${me.number(0)}%` });
    me.done();
}
fn over(me) { me.done(); }
