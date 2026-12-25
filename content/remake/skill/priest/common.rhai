// What several of the Priest's skills need.

// Lurking Dragon: hold the key to charge a swing. At `frame` the motion stops while the key is held, for at most
// [static data] `most` ms, and a little longer before it lets go by itself (entry 15). Returns the charge in percent
// once it is let go, -1 while still charging or when there is nothing to charge.
// Code: 00711b80 (the charge), 0070a210 (what the charge changes).
fn charging(me, frame, most) {
    if me.level_of("chargeweapon") == 0 || this.charge != () { return -1; }
    if this.charge_from == () {
        if me.frame >= frame {
            me.set_frame(frame);
            me.pause();
            this.charge_from = me.age;
            me.sound("JAM_GET_01");
        }
        return -1;
    }
    let held = me.age - this.charge_from;
    let most = me.fixed_of("chargeweapon", most);
    if held >= most && this.full_shown != true {
        this.full_shown = true;
        me.sound("JAM_GET_02");
        me.tint([255, 120, 120, 255], 0, 150);
    }
    if me.holds("skill") && held - most <= me.fixed_of("chargeweapon", 15) { return -1; }
    this.charge = min(100, held * 100 / most);
    me.set_frame(frame);
    me.resume();
    this.charge
}

// A straight line from `low` at no charge to `high` at full charge.
fn by_charge(low, high, charge) { low + (high - low) * charge / 100 }

// The White Tigers of this Priest that are not leaving, the eldest first.
fn pack(m) {
    let all = m.made(24020);
    all.sort(|a, b| if a.id < b.id { -1 } else { 1 });
    all.filter(|one| one.recall("leaves") <= 0)
}

// Will Driver: whether the Monk's weapon stands in the ground, and whether he has it in hand.
fn planted(me) { !me.made(24002).is_empty() }
fn armed(me) { me.made(24002).is_empty() }
