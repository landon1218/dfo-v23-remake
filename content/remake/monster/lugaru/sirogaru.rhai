// Sirogaru (5003). As the other werewolves (`[int data]` 0 and 1: how often he bites at the lowest and at the highest
// level). Attack 4 meets those who jump at him, and 5 is a spell; his file leaves both to code. That the spell is
// lightning on everyone within 400 (the last of his numbers) is a guess, and so is when he uses either.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 1 {
        this.let_go(me);
        let foe = me.target;
        if foe == () { return; }
        let near = abs(foe.x - me.x) < 80 && abs(foe.y - me.y) < 25;
        if near && foe.in_air && me.every(200) && me.chance(20) { me.attack(4); }
        else if this.feels_like(me, 1000, 5) { me.attack(5); }
        return;
    }
    let last = if this.part == 0 { me.frames - 1 } else { 0 };
    switch n {
        1 => this.leap_and_strike(me, last - 5, 100, 0.9),
        2 => this.leap_and_strike(me, last - 5, 200, 0.5),
        3 => this.leap_and_bite(me, last - 1, 100, 0.8),
        4 => this.leap_and_strike(me, 1, 60, 0.6),
        5 => this.storm(me),
    }
}

fn storm(me) {
    if this.at(me, 0) { me.effect("monster/lugaru/animation_whitelugaru/casting_effect", 100); }
    if !this.at(me, 3) { return; }
    for foe in me.foes_round(me.number(3)) { me.make(46001, (foe.x - me.x) * me.ahead, foe.y - me.y, 0); }
}

fn buff_hit(me, foe) { if me.attack_number == 3 { this.seize(me, foe, round(me.by_level(0, 1)), 340); } }
fn buff_end(me) { this.let_go(me); }
