// The oil out of them (50750 to 50754). `[int data]`: from so many to so many puddles, what the fire does as it bursts
// out of each, and the levels of the small and the great fires that go on burning. When it catches fire is a guess.
fn start(me) {
    this.at = [];
    for n in 0..round(me.random(me.number(0), me.number(1))).to_int() {
        let spot = [me.random(-60, 60), me.random(-25, 25)];
        this.at.push(spot);
        me.scene("passiveobject/throwitem/animation/redoil", spot[0], spot[1], 0);
    }
    me.last(500);
}

fn over(me) {
    for (spot, n) in this.at {
        let great = n % 2 == 1;
        me.make(40002, spot[0], spot[1], 0, #{ power: me.number(2), percent: 100 + me.throw_attack });
        me.make(if great { 40006 } else { 40003 }, spot[0], spot[1], 0, #{ level: me.number(if great { 4 } else { 3 }) });
    }
    me.done();
}
