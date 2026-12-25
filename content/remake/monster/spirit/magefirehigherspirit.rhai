// The Summoner's higher spirit of fire, Flame Hulk (60023). Attack 0 is a swing, 1 a smash that sends out a wave (30564); either can bring
// an explosion with it (30563). The skill's columns: 4-5 how long each rests, 6-7 percent of each, 8-9 and 10-11 the explosion's chance in
// 0.1% and power for each, 12 the wave's power, 13 what the explosion adds, 14-20 its burning.
const NAME = "summonspiritfirehigher";

fn buff_tick(me) {
    if this.called_by(me, global::NAME, [-1, -1], 4) {
        me.percent(this.taught_by(me, global::NAME, 6 + me.attack_number, 100));
        this.bang = false;
    }
    let n = me.attack_number;
    if n < 0 || !this.at(me, if n == 0 { 3 } else { 6 }) { return; }
    me.effect(n, 1);
    if n == 1 { me.fling("monster/spirit/particle/firewave.ptl", 30564, 40, 1, 0, #{ power: this.taught_by(me, global::NAME, 12, 200) }); }
}

fn buff_hit(me, foe) {
    let n = me.attack_number;
    if n < 0 || this.bang == true || !me.chance(this.taught_by(me, global::NAME, 8 + n * 2, 50) / 10) { return; }
    this.bang = true;
    let of = [];
    for i in 14..17 { of.push(this.taught_by(me, global::NAME, i, 0)); }
    of[0] = of[0] / 10;
    me.make(30563, (foe.x - me.x) * me.ahead, foe.y - me.y, foe.height / 2, #{ power: this.taught_by(me, global::NAME, 9 + n * 2, 300), burns: of });
}
