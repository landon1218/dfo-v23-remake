// Heart (50072). Attacks 1 and 2 are a high and a long leap, 3 and 4 are each a leap at which it bites whom it touches. `[int data]`: how
// often it bites at the lowest and at the highest level; for how long nothing makes it reel in its stubborn mode (2), which
// its words are about; and how likely (3) it answers being knocked down with a bite, for which it appears behind whoever is
// that near (4). That it turns stubborn at half of its health, and again after 20 s, is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.be_stubborn(me);
    if this.appears_behind(me) { return; }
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

fn appears_behind(me) {
    let lay = this.lay == true;
    this.lay = me.lies;
    if lay && !me.lies { this.vexed = me.chance(me.number(3)); }
    if this.vexed != true || me.lies || !me.doing("standing") { return false; }
    this.vexed = false;
    let foe = me.target;
    if foe == () || !foe.holdable || !me.attack(3) { return false; }
    let near = me.number(4);
    if abs(foe.x - me.x) <= near && abs(foe.y - me.y) <= near { me.shift_to(foe.x - foe.ahead * 45, foe.y); }
    me.face(foe);
    true
}

fn be_stubborn(me) {
    this.stubborn = (this.stubborn ?? 0.0) - 1000.0 / 60;
    if this.mode == true && this.stubborn <= 0 { this.mode = false; me.speak(3); this.stubborn = 20000.0; }
    if this.mode == true || this.stubborn > 0 || me.hp > me.hp_max / 2 { return; }
    this.mode = true;
    this.stubborn = me.number(2) * 1.0;
    me.armor_for("super", me.number(2));
    me.speak(2);
}
