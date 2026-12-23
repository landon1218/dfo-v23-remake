// Hollow Eye (211). Attack 1 bites whom it touches and holds on (`[etc motion]` 0 and 1), between so many times
// (`[int data]` 0 and 1); attack 2 throws an eye (30004).
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 && this.part == 1 && this.drain(me, 0, 0, 480) { this.part = 2; me.play("etc", 1); me.disarm(); return; }
    if n != 1 { this.let_go(me); }
    if n != 2 { return; }
    if this.at(me, 0) { me.effect(2, 1); me.effect(3, 1); }
    if this.at(me, 7) { me.fling("monster/zombie/particle/zombieeye.ptl", 30004, 25, 1, 70, #{ blow: 0 }); }
}
fn buff_hit(me, foe) { if me.attack_number == 1 { this.catch_hold(me, foe, 25, -1, round(me.by_level(0, 1)), 480); } }
fn buff_end(me) { this.let_go(me); }
