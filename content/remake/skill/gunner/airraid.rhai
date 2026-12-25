// Air Raid / Sonic Spike: glides upward with a double spinning kick launching enemies into the air.
// Columns: 0 x speed, 1 y speed, 2 power, 3 lift 1, 4 lift 2. Fixed: 0 hits (2), 2 z speed (400), 3 shift ahead (30).
// Gunner etc motion 46 (AirRaid.ani), etc attack 5 (AirRaid.atk).
const USE = ["skill"];

fn start(me) {
    me.play("etc", 46);
    me.effect(this.own(me, "airraid", "atairraid"), 1);
    if this.female(me) { me.scene("atairraiddust", 0, 0, 0); }
    me.shift(me.fixed(3), 0);
    me.move_at(max(120, me.info(0)), 0, me.fixed(2));
    me.strike(5);
    me.power(me.info(2));
    me.raise(me.info(3));
    this.second = false;
    if this.female(me) { me.sound("FG_SONIC_SPIKE"); }
}

fn frame(me, n) {
    if !this.second && n >= 3 {
        this.second = true;
        me.again();
        me.raise(me.info(4));
    }
}
