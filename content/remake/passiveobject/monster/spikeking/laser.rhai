// Echeverria's beam (30555), of the element that serves him most, or of all at random: a guess. Its tiles are 120 px long.
fn start(me) {
    me.gravity(0);
    if this.percent != () { me.percent(this.percent); }
    let kind = me.pick(4) * 2;
    me.wear(kind, 1);
    for i in 0..6 { me.wear(kind + 1, 1, i * 120, 0); }
}
