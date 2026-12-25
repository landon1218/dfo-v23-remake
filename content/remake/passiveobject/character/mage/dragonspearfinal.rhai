// The last and largest burst of Gold Dragon Spear (23032).
fn start(me) {
    if me.stage == 0 {
        me.disarm();
        me.hide(this.after + 100);
        me.last(max(17, this.after));
        return;
    }
    me.hide(0);
    me.sound("YELLOWD_BALLOUT");
    me.play("waiting");
    me.set_frame(0);
    me.strike(0);
    me.power(this.worth);
    me.size(this.size);
    this.fireworks(me, "none");
    me.shake(12, 500);
}
fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
