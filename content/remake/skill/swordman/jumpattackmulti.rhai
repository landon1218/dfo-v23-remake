// Aerial Chain Slash: further slashes in the air. Masters of the katana get one more; masters of the club
// bounce off the ground instead.
const USE = ["air", "not standing"];

fn ready(me) { !this.master_of(me, 2, "bluntmastery", 2) }

fn start(me) {
    if me.stage == 0 {
        this.left = me.fixed(0);
        if this.master_of(me, 1, "blademastery", 1) {
            this.left += 1;
        }
    }
    me.turn();
    me.play("etc", 23 + me.stage % 2);
    me.strike_as("jump attack", 0);
    me.percent(if me.stage < me.fixed(0) { me.info(0) } else { me.info_of("blademastery", 3) });
    me.reaction("damage");
    me.leap(90);
    me.weapon_sound(0);
    me.sound("R_TSLASH");
}

fn tick(me) {
    if me.stage + 1 < this.left && me.frame >= 2 && (me.pressed("skill") || me.pressed("attack")) { me.enter(me.stage + 1); }
}

fn land(me) { me.done(); }
