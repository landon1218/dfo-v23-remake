// The Beast Master Looger (1014) chokes with attack 1 and throws down with 2 (see `bantu_holds`); 4 throws a bone upwards
// (30417), from which many fall.
fn buff_tick(me) {
    this.begins(me);
    if this.bantu_holds(me, 1, 2) { return; }
    if me.attack_number == 4 && this.at(me, 1) { me.make(30417, 20, 1, 90); }
}
fn buff_hit(me, foe) { this.bantu_hit(me, foe, 1, 2); }
fn buff_end(me) { this.let_go(me); }
