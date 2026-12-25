// Raging Fury: the ground around bursts with blood, strongest in the middle.
fn start(me) {
    let more = this.frenzied(me, 11) / 100;
    if me.stage == 0 {
        me.play("throw", 2);
        me.stop();
        let ms = me.info(1) / me.cast_speed;
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        me.make(20031, 0, 0, 0, #{ power: me.info(2) * more, layers: [[0, 1]] });
        return me.sound("SM_BLOOD_CAST");
    }
    me.play("throw", 3);
    me.last(me.fixed(3));
    me.armor("super");
    me.make(20010, 0, 0, 0, #{ power: me.info(0) * more, raise: me.fixed(2), hits: me.fixed(0) });
    me.make(20009, 50, 0, 0, #{
        power: me.info(0) * more, raise: me.fixed(1), from: 10, to: 13, hits: me.fixed(0),
        layers: [[0, 1], [1, 2], [2, -1], [3, -2], [4, -3]], sound: "BLOOD_SPREAD",
    });
    me.shake(5, 800);
}

fn over(me) { this.after_spell(me); }
