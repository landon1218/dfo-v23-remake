// The possessed statue's grenade (30536): it rolls where it lands and goes off after so many ms (`[int data]`).
fn tick(me) {
    if this.blown == true { return; }
    if this.rolling != true && this.is_down(me) {
        this.rolling = true;
        me.stop();
        me.disarm();
        me.play("etc", 0);
    }
    if me.age < me.number(0) { return; }
    this.blown = true;
    me.stop();
    me.play("etc", 1);
    me.strike(0);
    me.effect(2, 1);
    me.shake(6, 180);
}
fn over(me) { if this.blown == true { me.done(); } }
