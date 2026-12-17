// Fire Wave Sword: a wave of fire that bursts at its end. In the dark of Wave Eye it becomes Heavenly Claws.
fn start(me) {
    if me.lingers("waveeye") {
        me.play("etc", 94);
        return;
    }
    me.pace("cast");
    this.draw_wave(me, "firewavebig-sword-effect", me.fixed(0));
}

fn tick(me) { this.wave_drawn(me); }

fn claws(me) {
    let count = me.tuned("we claw count").to_int();
    let wide = me.tuned("we claw y term");
    for i in 0..count {
        me.make(20056, me.tuned("we claw x init offset") - i * me.tuned("we claw x term"), me.random(-wide, wide), 0, #{
            after: i * me.tuned("we claw create term"), percent: me.info_of("waveeye", 5), last: i + 1 == count,
        });
    }
}

fn frame(me, n) {
    if this.picture == () {
        if n == 2 { this.claws(me); }
        return;
    }
    if n == 4 {
        me.sound("SM_FIREWAVE");
        me.make(20024, 0, 0, 0, #{ power: me.info(0), blast: me.info(1) });
    }
}
