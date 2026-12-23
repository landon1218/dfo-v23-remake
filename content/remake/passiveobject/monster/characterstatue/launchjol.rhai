// The Mage statue's pumpkin (30568). The statue tells how strong and large it is and its explosion (30569).
fn start(me) {
    if me.stage == 0 { me.effect(1, -2); if this.size != () { me.size(this.size); } return; }
    me.play("etc", 0);
    me.wear(2, -1);
    me.gravity(0);
    me.move_at(320, 0, -25);
    me.last(this.flight ?? 1000);
}
fn tick(me) { if me.stage == 1 && this.is_down(me) { this.blow_up(me); } }
fn hit(me, foe) { this.blow_up(me); }
fn over(me) { if me.stage == 0 { me.enter(1); } else { this.blow_up(me); } }
fn blow_up(me) { this.turn_into(me, 30569, #{ size: this.blow_size }); me.done(); }
