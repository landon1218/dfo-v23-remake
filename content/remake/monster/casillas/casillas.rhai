// Kasijas the Conqueror (60024). Three cuts; when his time is up he waits (motion 5), goes through everyone ahead at once (6) and puts his
// sword away while the cut strikes again and again (7), and swords rain down (30567) as he comes.
// `[int data]`: how far that goes and how often it strikes.
const FX = "monster/casillas/animation/";
const NAME = "summoncasillas";

fn buff_start(me) {
    for name in ["appear/normal2", "appear/normal1", "appear/dodge"] { me.effect(global::FX + name, 1); }
    me.burst("monster/casillas/particle/appear.ptl", 0, 0, 0);
    me.act(0);
    me.sound("CASILLAS_DOOR_OPEN");
    me.sound("CASILLAS_DOOR_FLASH");
    me.shake(12, 500);
    me.rest(0, 1500);
    this.rain(me);
}

// Those that fall straight and those that fall at a slant, about him: a guess.
fn rain(me) {
    for i in 0..6 { me.make(30567, 100 + i * 50, (i % 3 - 1) * 45, 0, #{ after: 300 + i * 90, kind: i }); }
}

fn buff_tick(me) {
    if this.called_by(me, global::NAME, [-1, -1, -1], 5) {
        let n = me.attack_number + 1;
        me.effect(global::FX + "slash/slash" + n + "-1", 1);
        if n == 2 { me.effect(global::FX + "slash/slash2-3", -1); }
        this.sheathed = false;
    }
    if me.attack_number >= 0 && this.sheathed == false && me.frame >= me.frames - 1 {
        this.sheathed = true;
        me.effect(global::FX + "slash/slash" + (me.attack_number + 1) + "-2", 1);
    }
    if this.shut != true && me.age > 2400 { this.shut = true; me.sound("CASILLAS_DOOR_CLOSE"); }
    let act = me.act_number;
    if this.end == () {
        if me.life_left > 0 && me.life_left < 3400 && me.act(5) {
            this.end = 0;
            me.armor("unbreakable");
            me.effect(global::FX + "moveslash/ready", 1);
        }
        return;
    }
    if this.end == 0 && act < 0 && me.act(6) {
        this.end = 1;
        me.strike(1);
        me.effect(global::FX + "moveslash/line", 1);
        me.slide(me.number(0) / 0.28, 0);
    } else if this.end == 1 && act < 0 && me.act(7) {
        this.end = 2;
        this.cuts = 0;
        me.stop();
        me.strike(2);
        me.effect(global::FX + "moveslash/bladein", 1);
    } else if this.end == 2 && act == 7 && this.cuts < me.number(1) && me.every(110) {
        this.cuts += 1;
        me.again();
        for n in 1..5 { me.effect(global::FX + "moveslash/slash" + n, 1, -me.pick(400), 0); }
        for foe in me.foes(450, 80, 60) { me.hit(foe); }
    }
}
