// Hammer Kick: one strong kick that sends the enemy flying. Columns: 0 push, 1 lift, 2 percent, 3 damage.
// Fixed: 0 and 1 slide, 2 and 3 slide with forward held.
fn start(me) {
    me.play("etc", 42);
    me.strike(12);
    me.percent(me.info(2));
    me.plus(me.info(3));
    me.push(me.info(0));
    me.raise(me.info(1));
    this.lunge(me, me.fixed(0), me.fixed(1), me.fixed(2), me.fixed(3));
    me.effect("singlekick", 1);
    me.sound("FT_HAMMER_KICK");
}
