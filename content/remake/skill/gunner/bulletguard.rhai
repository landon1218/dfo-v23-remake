// Gun Guard: raises guns defensively to absorb a high share of physical and magical damage while held.
// Columns: 0 phys absorb %, 1 mag absorb %. Gunner etc motion 16 (BulletGuard.ani).
fn start(me) {
    me.play("etc", 16);
    me.stop();
    me.ward(me.info(0), me.info(1));
    me.last(1500);
}

fn tick(me) {
    if me.age > 200 && !me.holds("skill") { me.done(); }
}

fn over(me) { me.done(); }
