// Blood Lugaru (5005). Attacks 1 and 2 are a high and a long leap, 3 and 4 are each a leap at which it bites whom it touches. `[int data]`: how
// often it bites at the lowest and at the highest level; whether it bleeds in its fury (2), every so many ms (3) up to so
// many drops (4) with such a chance (5); and by how many percent the fury strengthens it (6). That the fury comes with half of
// its health is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.rage(me);
    let n = me.attack_number;
    if n < 1 { this.let_go(me); return; }
    let last = if this.part == 0 { me.frames - 1 } else { 0 };
    switch n {
        1 => this.leap_and_strike(me, last - 5, 100, 0.9),
        2 => this.leap_and_strike(me, last - 5, 200, 0.5),
        3 => this.leap_and_bite(me, last - 1, 100, 0.8),
        4 => this.leap_and_bite(me, last - 1, 200, 0.5),
    }
}

fn buff_hit(me, foe) { if me.attack_number >= 3 { this.seize(me, foe, round(me.by_level(0, 1)), 340); } }
fn buff_end(me) { this.let_go(me); }

fn rage(me) {
    if me.hp > me.hp_max / 2 { return; }
    if this.furious != true {
        this.furious = true;
        let more = `${me.number(6)}%`;
        me.boost("fury", 0, #{ strength: more, vitality: more, attack_speed: more, move_speed: more });
        me.outline([200, 0, 0, 160]);
    }
    if me.number(2) == 0 || !me.every(me.number(3)) || !me.chance(me.number(5)) { return; }
    for n in 0..1 + me.pick(me.number(4)) {
        me.scene(`common/hiteffect/animation/splashbloodsmall${1 + me.pick(3)}`, me.random(-25, 25), me.random(-4, 4), 0);
    }
}
