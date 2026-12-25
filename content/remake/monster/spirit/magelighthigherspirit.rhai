// The Summoner's higher spirit of light, Glarine (60022). Attack 0 is four slanting bolts (30560) at whom it is after, 1 five straight ahead
// (30562). The skill's columns: 4-5 how long each rests, 6-7 percent of each, 8-11 and 12-15 the shock of each: chance in 0.1%, level, ms, damage.
const NAME = "summonspiritlighthigher";

fn shock(me, n) {
    let of = [];
    for i in 0..4 { of.push(this.taught_by(me, global::NAME, 8 + n * 4 + i, 0)); }
    of[0] = of[0] / 10;
    #{ percent: this.taught_by(me, global::NAME, 6 + n, 100), shocks: of }
}

fn buff_tick(me) {
    this.called_by(me, global::NAME, [-1, -1], 4);
    let n = me.attack_number;
    if n < 0 || !this.at(me, 3) { return; }
    if n == 0 {
        let way = this.toward(me, 300.0);
        for i in 0..4 {
            let given = this.shock(me, 0);
            given.motion = i - 1;
            given.after = i * 60;
            me.make(30560, way[0], way[1], 0, given);
        }
        return;
    }
    for i in 0..5 {
        let given = this.shock(me, 1);
        given.after = i * 70;
        me.make(30562, 50 + i * 100, 1, 0, given);
    }
}
