// Keraha's needles of ice (30059): one picture, while four things without one (30060 to 30063) strike as each needle
// falls. `[int data]` gives them their health.
fn start(me) {
    me.toughen(me.number(0));
    for n in 0..4 { me.make(30060 + n, 0, 0, 0); }
}
