// Gravitas (Anti-Gravity Starter): builds a gravity-reversing machine (23047) that launches enemies skyward
// and explodes (23050).
// Columns: 0 fail power, 1 ok power, 2 great shadow power, 3 final blast power, 4 fall body-hit power.
// Fixed: 6 rest after. Mage etc motion 40.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 40);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    let roll = this.witch_roll(me, "friendlyblackcat");
    let size = if me.level_of("friendlyblackcat") > 0 { me.info_of("friendlyblackcat", 14) } else { 100 };
    me.make(23047, 110, 0, 0, #{
        roll: roll,
        power: me.info(roll),
        blast: me.info(3),
        size: size,
    });
    me.last(me.fixed(6));
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
