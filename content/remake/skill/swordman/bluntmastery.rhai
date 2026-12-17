// Bludgeon Mastery. With Weapon Wielder's Zenith, attacks out of a jump end in a shock that throws one up again.
const USE = ["instead of jump attack"];

fn passive(me) {
    this.weapon_mastery(me, 2, 9);
    if this.master_of(me, 2, "bluntmastery", 2) { me.linger(0); } else if me.lingering { me.stop_lingering(); }
}

fn start(me) {
    me.play("jump attack");
    me.strike_as("jump attack", 0);
    me.weapon_sound(0);
}

fn land(me) {
    if this.bounced == true { return me.done(); }
    this.bounced = true;
    me.make(20016, 30, 0, 1, #{ power: me.info(8) });
    me.move_at(-me.fixed(3), 0, 0);
    me.leap(me.info(7));
}

fn over(me) { if !me.in_air { me.done(); } }
