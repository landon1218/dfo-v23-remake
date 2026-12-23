// The Flame Cannon (272). Attack 0 throws what sets the ground on fire (`[int data]`: 30037); attack 2 is its flame.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 0 { return; }
    if this.at(me, 0) { me.effect(0, 1); me.effect(1, 1); }
    if this.at(me, 3) { me.fling("monster/vehicle/particle/cannonballangle.ptl", me.number(0), 75, 1, 45); }
}
