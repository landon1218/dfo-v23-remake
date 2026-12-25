// Gravitas: a machine (23047) that turns gravity round. Those near it fly up, are hit again as they come down (23048), and
// at last it blows up (23050).
// Columns: 0-2 power of a failure, a success and a great one, which is of the dark, 3 of the explosion, 4 of the fall.
// Fixed: 6 rest after, 7-8 how high they fly at no weight and at a weight of 200000 and more.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 40);
        me.sound("WZ_ANTIGRAVITY_STARTER");
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    let roll = this.witch_roll(me, "friendlyblackcat");
    this.outcome(me, roll);
    me.make(23047, 110, 0, 0, #{
        roll: roll, worth: me.info(roll), blast: me.info(3), fall: me.info(4), high: [me.fixed(7), me.fixed(8)],
        wide: if me.level_of("friendlyblackcat") > 0 { me.info_of("friendlyblackcat", 14) } else { 100 },
    });
    me.last(me.fixed(6));
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
