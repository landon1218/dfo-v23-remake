// Chaser Press: calls all Chasers into her hand and presses them into the ground (23030). Her motion waits in frame 6
// until they are in. Columns: 0 percent of what the Chasers are worth together. Fixed: 0 size of the wave without any
// (percent), 1 what each of ordinary size adds.
const HAND_X = 8;
const HAND_Z = 105;
const FX = "chasersexplosion/";

fn ready(me) { this.chasers(me).len > 0 }

fn start(me) {
    me.play("etc", 8);
    me.stop();
    me.sound("WZ_CHASERP_01");
    me.sound("CHASERP_IN");
    this.worth = 0.0;
    this.wide = me.fixed(0);
    this.coming = this.chasers(me);
    this.all = this.coming.len;
    for orb in this.coming {
        orb.remember("gather x", global::HAND_X);
        orb.remember("gather z", global::HAND_Z);
        this.worth += orb.recall("worth");
        this.wide += me.fixed(1) * orb.recall("size") / 100;
    }
    me.casting(me.casting_ms / me.cast_speed);
}

fn tick(me) {
    if this.pressed == true { return; }
    // One after the other.
    let sent = (me.age / 90).to_int();
    for n in 0..this.coming.len { if n <= sent { this.coming[n].remember("gather", 1); } }
    let left = this.coming.filter(|orb| orb.recall("gone") <= 0 && orb.alive);
    let in_hand = this.all - left.len;
    if in_hand > (if this.counted == () { 0 } else { this.counted }) {
        this.counted = in_hand;
        me.effect(global::FX + "sizeup", 1, global::HAND_X, -global::HAND_Z, this.wide / 100);
        if this.glows != true {
            this.glows = true;
            me.wear(global::FX + "charge", 1, global::HAND_X, -global::HAND_Z, this.wide / 100);
        }
    }
    if me.frame < 6 || (left.len > 0 && me.age < 2000) { return; }
    if me.age < me.casting_ms / me.cast_speed { return; }
    this.pressed = true;
    me.drop(global::FX + "charge");
    me.sound("WZ_CHASERP_02");
    me.sound("CHASERP_PRESS");
    me.set_frame(7);
}

fn frame(me, n) {
    if n != 9 || this.done == true { return; }
    this.done = true;
    me.make(23030, 40, 0, 0, #{ power: this.worth * me.info(0) / 100, size: this.wide });
}

fn leave(me) { me.drop(global::FX + "charge"); }
