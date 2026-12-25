// A Dragon Chaser (23031) by those on the spear: it appears, waits its turn and goes off.
const FX = "character/mage/effect/animation/dragonspear/";
fn start(me) {
    if me.stage == 0 {
        me.disarm();
        me.hide(1000);
        me.last(max(17, this.after));
        return;
    }
    if me.stage == 1 {
        me.sound("YELLOWD_BALLIN");
        me.scene(global::FX + "chaser1", 0, 1, 50);
        me.scene(global::FX + "chaser2", 0, 1, 50);
        me.last(500);
        return;
    }
    me.hide(0);
    me.play("waiting");
    me.set_frame(0);
    me.strike(0);
    me.power(this.worth);
    me.size(this.size);
}
fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }
