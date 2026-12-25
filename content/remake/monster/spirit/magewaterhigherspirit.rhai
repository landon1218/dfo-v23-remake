// The Summoner's higher spirit of water, Aquarius (60020). Attack 0 lets a lump of ice fall upon her target (30561), 1 is a wind of ice that
// freezes. The skill's columns: 4-5 how long each rests, 6-7 percent of each, 8-9 the freezing: chance in 0.1%, level.
const NAME = "summonspiritwaterhigher";

fn buff_tick(me) {
    if this.called_by(me, global::NAME, [-1, -1], 4) && me.attack_number == 1 {
        me.percent(this.taught_by(me, global::NAME, 7, 100));
        me.status("freeze", [this.taught_by(me, global::NAME, 8, 30) / 10, this.taught_by(me, global::NAME, 9, 30)]);
        me.effect(0, 1);
    }
    if me.attack_number != 0 || !this.at(me, 3) { return; }
    let way = this.toward(me, 450.0);
    // As high as the wild one's falls from.
    me.make(30561, way[0], way[1], 200, #{ percent: this.taught_by(me, global::NAME, 6, 100) });
}
