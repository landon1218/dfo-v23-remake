// The king of the starfish (251). Attacks 0 and 6 are a leap at which it bites whom it touches, 1 a somersault, 5 a wild
// roll over the ground (`[etc motion]` 4 and 5) from wall to wall. `[int data]`: how often it bites (0, 1); below three
// shares of its health (2 to 4) it gathers itself (attack 8) and is then so much faster (6) for so long (5); so likely (7)
// it answers a blow with ink (attack 7), which for so long (10) brings a status of such a level (8) each so many ms (9).
// How long it rolls, and whom the ink reaches, is a guess.
fn buff_tick(me) {
    let begun = this.begins(me);
    this.stain(me);
    switch me.attack_number {
        0 | 6 => this.leap_and_bite(me, 2, 120, 0.5),
        1 => this.somersault(me),
        5 => this.go_wild(me, begun),
        7 => if this.at(me, 8) { this.inked = me.foes_round(350); this.ink = me.number(10) * 1.0; me.flash([50, 300, 500, 60, 0, 0, 0]); },
        8 => if this.at(me, 5) { me.boost("fury", me.number(5), #{ attack_speed: `${me.number(6)}%`, move_speed: `${me.number(6)}%` }); },
        _ => {
            this.let_go(me);
            let step = this.step ?? 0;
            if step < 3 && me.hp < me.hp_max * me.number(2 + step) / 100 && me.attack(8) { this.step = step + 1; }
        }
    }
}

fn go_wild(me, begun) {
    if begun { me.wear(4, 1); return; }
    if this.part == 0 && this.time > 900 {
        this.part = 1;
        this.time = 0.0;
        me.drop(4);
        me.play("etc", 5);
        me.strike_as("attack", 5);
    } else if this.part == 1 {
        me.slide(450, 0);
        if me.blocked { me.turn_round(); me.again(); }
        if this.time > 3500 { this.part = 2; me.stop(); me.done(); }
    }
}

fn stain(me) {
    if (this.ink ?? 0.0) <= 0 { return; }
    let before = this.ink;
    this.ink -= 1000.0 / 60;
    if (this.ink / me.number(9)).floor() == (before / me.number(9)).floor() { return; }
    let what = ["bleeding", "blind", "poison", "confuse"][me.pick(4)];
    for foe in this.inked { if foe.alive { me.suffer(foe, what, me.number(8)); } }
}

fn buff_hit(me, foe) {
    if me.attack_number == 0 || me.attack_number == 6 { this.seize(me, foe, round(me.by_level(0, 1)), 500); }
}
fn buff_hurt(me, foe, amount) { if me.chance(me.number(7)) { me.attack(7); } }
fn buff_end(me) { this.let_go(me); }
