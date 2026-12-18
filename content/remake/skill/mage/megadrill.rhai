// Mega Drill: builds and rides a giant ice drill (etc 41 ok / 42 great, attack 28), pulling enemies in and crashing
// with a landing shockwave (23053) and final explosion (23051). Fail explodes immediately!
// Columns: 0 HP, 1 duration, 2 fail blast, 3 ok power, 4 great power, 5 crash shockwave, 6 final blast.
// Fixed: 6 base hit gap (300), 7 max tap gap (150), 10 max x speed (200), 13 y speed (100), 23-24 pull diameter.
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("throw", 2);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    let roll = this.witch_roll(me, "friendlyjackfrost");
    this.roll = roll;
    if roll == 0 {
        me.make(23051, 30, 0, 10, #{ power: me.info(2) });
        me.shake(9, 300);
        return me.done();
    }
    me.play("etc", if roll == 2 { 42 } else { 41 });
    me.armor("super");
    me.strike(28);
    me.power(if roll == 2 { me.info(4) } else { me.info(3) });
    me.make(23053, 0, 0, 0, #{ power: me.info(5) });
    let life = me.info(1) + if me.level_of("friendlyjackfrost") > 0 { me.info_of("friendlyjackfrost", 9) } else { 0 };
    me.last(life);
    me.steer(me.fixed(10), me.fixed(13));
    this.gap = me.fixed(6);
    this.pull_r = me.fixed(if roll == 2 { 24 } else { 23 });
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.pressed("skill") || me.pressed("attack") {
        this.gap = max(me.fixed(7), this.gap - 25);
    }
    if me.every(this.gap) { me.again(); }
    if me.every(150) {
        for foe in me.foes_round(this.pull_r) {
            me.pull(foe, (me.x - foe.x) * me.ahead * 0.35, (me.y - foe.y) * 0.35, 160);
        }
    }
}

fn over(me) {
    if me.stage == 0 {
        me.enter(1);
    } else {
        me.make(23051, 0, 0, 10, #{ power: me.info(6) });
        me.shake(10, 350);
        me.done();
    }
}
