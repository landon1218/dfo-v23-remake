// Crouch: duck under blows for a while, sliding to a stop. Attack meanwhile bumps with the shoulder.
// Columns: 0 longest time, 1 how fast she stops, 2 shoulder percent. Fixed: 0 out of reach after getting up.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 0);
        me.slide(me.came_at, me.info(1));
        me.last(me.info(0));
        me.sound("FT_SIT");
        return;
    }
    me.play("dash attack");
    me.strike_as("dash attack", 0);
    me.percent(me.info(2));
    me.slide(300, 3000);
}

fn tick(me) {
    if me.stage != 0 { return; }
    if me.pressed("attack") { return me.enter(1); }
    if me.age > 100 && !me.holds("skill") { me.done(); }
}

fn leave(me) { if me.stage == 0 { me.invincible(me.fixed(0)); } }
