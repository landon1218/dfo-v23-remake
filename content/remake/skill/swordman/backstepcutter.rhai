// Backstep Cutter: a cut while leaping back. Masters of the club bounce off the ground with a shock.
const USE = ["air", "not standing"];

fn ready(me) { me.leaping_back() }

fn start(me) {
    me.play("jump attack");
    me.strike_as("jump attack", 0);
    me.weapon_sound(0);
    me.gravity(1600);
}

fn land(me) {
    if this.master_of(me, 2, "bluntmastery", 0) && this.bounced != true {
        this.bounced = true;
        me.make(20016, 30, 0, 1, #{ power: me.info_of("bluntmastery", 3) });
        me.move_at(-me.fixed(0), 0, 0);
        me.leap(me.info_of("bluntmastery", 2));
        return;
    }
    me.stop();
    me.last(me.age + 100);
}

fn over(me) { if !me.in_air { me.done(); } }
