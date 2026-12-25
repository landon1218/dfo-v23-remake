// Louise's needles of ice (30364): one picture, while four things without one (30365 to 30368) strike as each needle
// falls. `[int data]` gives them their health.
fn start(me) {
    me.toughen(me.number(0));
    for n in 0..4 { me.make(30365 + n, 0, 0, 0); }
}
