// Big Sis Louise (902). Attack 0 is her staff, 1 needles of ice (30364), 2 a ball of fire (30360), 3 a pillar of ice (30554), 4 makes
// everyone about her cleverer, 5 gives them their mana back faster. As she leaves or falls, shooting stars (30362) come down.
// `[int data]`: 1-3 attack 4: how far, ms, how much, 4-6 the same of attack 5, 7-8 stars when she leaves and when she falls, 10-11 her size,
// 12-16 from which level of the skill on she knows attacks 1 to 5.
const NAME = "summonluis";

fn buff_start(me) {
    me.size(me.by_level(10, 11));
    me.sound("LUIS_INVOKE");
}

fn buff_tick(me) {
    if !me.alive { return this.farewell(me, me.number(8)); }
    if me.life_left > 0 && me.life_left < 60 { return this.farewell(me, me.number(7)); }
    this.called_by(me, global::NAME, [-1, 12, 13, 14, 15, 16], 4);
    let n = me.attack_number;
    if n < 1 || !this.at(me, 6) { return; }
    let way = this.toward(me, 400.0);
    switch n {
        1 => me.make(30364, way[0], way[1], 0),
        2 => me.make(30360, 40, 0, 45, #{ toward: way }),
        3 => me.make(30554, way[0], way[1], 0, #{ power: this.taught_by(me, global::NAME, 10, 876) }),
        4 => for one in me.friends_round(me.number(1)) { one.boost("louise's wit", me.number(2), #{ intelligence: me.number(3) }); },
        5 => for one in me.friends_round(me.number(4)) { one.boost("louise's calm", me.number(5), #{ mp_regen_speed: me.number(6) }); },
    }
}

fn farewell(me, stars) {
    if this.gone == true { return; }
    this.gone = true;
    for i in 0..stars { me.make(30362, (i - (stars - 1) / 2.0) * 120 + 60, 0, 350, #{ after: i * 200 }); }
}
