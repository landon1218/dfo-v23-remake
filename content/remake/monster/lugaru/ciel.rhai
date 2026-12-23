// Ciel (5007). Attacks 1 and 2 are a high and a long leap, 3 and 4 are each a leap at which it bites whom it touches. `[int data]`: how
// often it bites at the lowest and at the highest level.
// The rest of his numbers: below 95 percent of his health he takes on an element for ten seconds, with super armor, in a
// colour of its own. Which element, and how long he then does without one, is a guess.
fn buff_tick(me) {
    this.guard(me);
    this.begins(me);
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

fn guard(me) {
    this.guarded = (this.guarded ?? 0.0) - 1000.0 / 60;
    if this.guarded > 0 || me.hp > me.hp_max * me.number(2) / 100 || !me.alive { return; }
    if this.element != () {
        // Without one for as long again.
        me.drop("monster/lugaru/animation_ciel/attribute_lineardodge_" + this.element);
        me.no_outline();
        this.element = ();
        this.guarded = me.number(3) * 1.0;
        return;
    }
    let n = me.pick(4);
    this.element = ["fire", "water", "dark", "light"][n];
    this.guarded = me.number(3) * 1.0;
    me.armor_for("super", this.guarded);
    me.wear("monster/lugaru/animation_ciel/attribute_lineardodge_" + this.element, 1);
    me.outline([me.number(4 + n * 3), me.number(5 + n * 3), me.number(6 + n * 3)]);
    let kind = this.element + "_resistance";
    let gains = #{};
    gains[kind] = 100;
    me.boost("element", this.guarded, gains);
}
