// The Summoner's higher spirit of the dark, Dead Murker (60021). Attack 0 is a small swing, 1 a great one; either can bring an explosion
// with it (30551). The skill's columns: 4-5 how long each rests, 6-7 percent of each, 8-9 and 10-11 the explosion's chance in 0.1% and
// power for each, 13-16 its curse: chance, ms, level in the order of the file.
const NAME = "summonspiritdarkhigher";

fn buff_tick(me) {
    if this.called_by(me, global::NAME, [-1, -1], 4) {
        me.percent(this.taught_by(me, global::NAME, 6 + me.attack_number, 100));
        this.bang = false;
    }
    let n = me.attack_number;
    if n < 0 || !this.at(me, if n == 0 { 3 } else { 6 }) { return; }
    me.effect(n * 2, 1);
    me.effect(n * 2 + 1, 1);
}

fn buff_hit(me, foe) {
    let n = me.attack_number;
    if n < 0 || this.bang == true || !me.chance(this.taught_by(me, global::NAME, 8 + n * 2, 50) / 10) { return; }
    this.bang = true;
    let curses = [this.taught_by(me, global::NAME, 14, 100) / 10, this.taught_by(me, global::NAME, 16, 30), this.taught_by(me, global::NAME, 15, 3000)];
    me.make(30551, (foe.x - me.x) * me.ahead, foe.y - me.y, foe.height / 2, #{ power: this.taught_by(me, global::NAME, 9 + n * 2, 300), brings: curses });
}
