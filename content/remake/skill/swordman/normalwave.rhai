// Neutral Wave Sword: one cut that throws enemies over. In the dark of Wave Eye it becomes Wings of Light.
fn start(me) {
    if me.lingers("waveeye") { return this.wings(me); }
    me.pace("cast");
    this.draw_wave(me, "normalwaveslash", me.fixed(0));
}

fn wings(me) {
    me.play("etc", 95);
    this.blow(me, 66, me.info_of("waveeye", 6));
    me.effect("waveeye/wing1", -1, 0, -80);
    me.effect("waveeye/wing2", 1, 0, -80);
    let speed = me.tuned("we wing y velocity");
    for foe in me.foes(0, 300, 80) { me.pull(foe, 0, if foe.y > me.y { -speed } else { speed }, 300); }
}

fn tick(me) { this.wave_drawn(me); }

fn frame(me, n) {
    if this.picture == () { return; }
    if n == 1 { me.slide(me.fixed(1), me.fixed(2)); }
    if n == 3 {
        me.sound("HADOUKEN");
        me.make(20001, 0, 0, 0, #{ percent: me.info(2), plus: me.info(0), size: me.info(1) });
    }
}
