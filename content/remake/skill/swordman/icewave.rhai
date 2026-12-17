// Ice Wave Sword: a row of ice that grows out of the ground. In the dark of Wave Eye it becomes a spear of light.
fn start(me) {
    if me.lingers("waveeye") {
        me.play("etc", 96);
        me.sound("A_FIREWAVE");
        return;
    }
    me.pace("cast");
    this.draw_wave(me, "icewave", me.fixed(1));
}

fn tick(me) { this.wave_drawn(me); }

fn spear(me) {
    // At the nearest enemy ahead, or just ahead.
    let foes = me.foes(-me.tuned("we spear x min"), me.tuned("we spear x max"), me.tuned("we spear y max"));
    let at = [me.tuned("we spear x default"), 0.0, me.tuned("we spear z default")];
    if !foes.is_empty() { at = [(foes[0].x - me.x) * me.ahead, foes[0].y - me.y, 40.0]; }
    me.make(20055, 0, 0, 80, #{ percent: me.info_of("waveeye", 7), to: at, ms: me.tuned("we spear target time") });
}

fn frame(me, n) {
    if this.picture == () {
        if n == 2 { this.spear(me); }
        return;
    }
    if n == 4 {
        me.sound("SM_ICEWAVE");
        me.make(20002, 100, -4, 0, #{
            power: me.info(3), n: 0, count: me.info(1), wait: me.fixed(0),
            freeze: [me.info(4) / 10, me.info(5), me.info(6)],
        });
    }
}
