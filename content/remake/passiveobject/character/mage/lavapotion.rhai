// The pool of lava (23044): it spreads (0), bubbles (1, 2) and dries up (5, 6); 3 and 7 are the splashes of a great one.
fn start(me) {
    this.part = 0;
    me.size(this.wide);
    me.effect(0, 1);
    if this.roll == 2 { for n in [3, 4] { me.effect(n, 1); } }
    me.sound("LAVA_MEDICINE_CREATE");
}

fn tick(me) { if this.part == 1 && me.every(this.gap) { me.again(); } }

fn hit(me, foe) {
    foe.boost("lavapotion", this.gap + 200, #{
        move_speed: -this.less[0], jump_power: -this.less[1], fire_resistance: -this.less[2],
    });
}

fn over(me) {
    this.part += 1;
    if this.part == 1 {
        me.play("etc", 1);
        me.wear(2, 1);
        me.strike(0);
        me.no_status();
        me.power(this.lava);
        return me.last(me.age + this.life);
    }
    if this.part == 2 {
        me.disarm();
        me.drop(2);
        me.play("etc", 5);
        me.effect(6, 1);
        if this.roll == 2 { for n in [7, 8] { me.effect(n, 1); } }
        me.sound("LAVA_MEDICINE_DISAPPEARANCE");
        return me.last(me.age + 860);
    }
    me.done();
}
