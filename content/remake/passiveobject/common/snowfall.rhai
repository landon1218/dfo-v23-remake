// Snow that comes down (48045). `[int data]`: how fast.
fn start(me) { me.move_at(0, 0, -me.number(0)); }
fn land(me) {
    if this.down == true { return; }
    this.down = true;
    me.stop();
    me.set_frame(1);
    me.sound("R_SNOW_SLIDE");
}
fn over(me) { me.done(); }
