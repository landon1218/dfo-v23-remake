// Cold Boy (1030). Attack 3 is a run that ends with a fall (`[etc motion]` 1 and 2), 5 a storm of ice (30510). `[int
// data]`: how fast the run is at its beginning and end and how long it lasts (1 to 3), how long he gets ready (4); every so
// many ms (5) he looks whether fewer than so many (16) of the toys that he has called are left and calls more (6 to 14, 17
// to 21); how wide and deep the storm is, how fast the ice falls and how much of it is large (22 to 25). That the speed of
// the ice is in tens, and how much of the small ice there is, is a guess.
fn buff_tick(me) {
    let begun = this.begins(me);
    switch me.attack_number {
        1 => if this.at(me, 3) { this.call_toys(me); },
        3 => {
            if this.part == 1 && this.time < 20 || this.part == 1 && me.every(300) {
                me.burst("monster/coldboy/particle/dashkemuri.ptl", 0, 0, 0);
            }
            let run = #{ wait: me.number(4) + 320, run: 1, from: me.number(1), to: me.number(2), ms: me.number(3) };
            if this.charge(me, run) { me.play("etc", 2); me.strike_as("attack", 3); me.shake(5, 400); }
        }
        5 => {
            if begun { this.falls = []; }
            if this.at(me, 3) { this.falls = this.storm(me); this.time = 0.0; }
            while !this.falls.is_empty() && this.falls[0][0] <= this.time {
                let one = this.falls.shift();
                me.make(30510, one[1], one[2], 420, #{ size: one[3], speed: me.number(24) * 10 });
            }
        }
        -1 => this.calls(me),
    }
}

fn storm(me) {
    let way = this.toward(me, 500.0);
    let list = [];
    for i in 0..me.number(25) * 5 {
        list.push([i * 1900.0 / (me.number(25) * 5), way[0] + me.random(-0.5, 0.5) * me.number(22),
            way[1] + me.random(-0.5, 0.5) * me.number(23), [0, 2, 1, 2, 1][i % 5]]);
    }
    list
}

fn calls(me) {
    if (this.waves ?? 0) >= me.number(14) || me.target == () || !me.every(me.number(5)) { return; }
    if me.made(0).filter(|m| m.alive && m.index != 30508).len < me.number(16) { me.attack(1); }
}

fn call_toys(me) {
    this.waves = (this.waves ?? 0) + 1;
    let near = |n| me.random(-n, n);
    for n in 0..me.number(13) { me.summon(me.number(6 + n % 3), me.char_level, near.call(350), near.call(120), 0); }
    let kind = this.waves - me.number(21);
    if kind < 0 { return; }
    for one in [kind, kind + 2] {
        if one > 3 { continue; }
        for n in 0..me.number(17 + one) { me.summon(me.number(9 + one), me.char_level, near.call(350), near.call(120), 0); }
    }
}
