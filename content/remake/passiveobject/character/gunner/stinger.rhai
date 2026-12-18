// FM-92 Stinger main rocket (22240): climbs upward then splits into cluster bomblets (22241).
fn start(me) {
    me.move_at(240, 0, 420);
    me.last(380);
}

fn over(me) {
    for i in 0..this.count {
        me.make(this.sub_id, (i - 1.5) * 45, (i % 2 - 0.5) * 35, 0, #{
            percent: this.percent,
            power: this.power,
            lift: this.lift,
        });
    }
    me.done();
}
