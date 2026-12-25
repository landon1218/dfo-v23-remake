// Gravitas (23047): 0-2 its eyes, sparks and light, 3 the circle, which has the sound, 4-9 the glow of the circle in pairs
// for a failure, a success and a great one. The glow begins after 1200 ms, and so does what it does.
const ANI = "passiveobject/character/mage/animation/antigravity/";
const WIDE = 212;

fn start(me) {
    for n in 0..3 { me.effect(n, 1); }
    me.effect(global::ANI + "tube-" + ["failed", "success", "great"][this.roll], 1);
    this.both_halves(me, global::ANI + "magiccircle");
    for part in ["down", "up"] { this.both_halves(me, global::ANI + "magiccircle-aura-" + part + (this.roll + 1)); }
    for n in 1..=2 { me.burst("passiveobject/character/mage/particle/antigravitystarterparticle-" + n + ".ptl", 0, 0, 0); }
    me.sound("ANTIGRAVITY_STEAM");
    this.up = [];
    this.last_at = 3000;
    me.last(3000);
}

fn tick(me) {
    if this.thrown != true && me.age >= 1200 {
        this.thrown = true;
        me.shake(8, 400);
        me.strike(0);
        me.power(this.worth);
        if this.roll == 2 { me.element("dark"); }
        let wide = global::WIDE * this.wide / 100;
        for foe in me.foes(wide, wide, wide * 0.36) {
            me.hit(foe);
            foe.scene(global::ANI + "target-normal", 0, 1, 0);
            foe.scene(global::ANI + "target-dodge", 0, 1, 0);
            // As high as its weight says.
            let high = this.high[0] + (this.high[1] - this.high[0]) * min(1.0, foe.weight / 200000.0);
            me.throw_off(foe, 0, sqrt(2 * 1500.0 * high) * ((foe.weight - 10000) * 0.0121 + 2100) / 4000);
            this.up.push(foe);
        }
    }
    let falling = [];
    for foe in this.up {
        if !foe.alive { continue; }
        if me.age > 1300 && foe.rising < 0 && foe.z < 25 {
            me.make(23048, (foe.x - me.x) * me.ahead, foe.y - me.y, 0, #{ foe: foe, power: this.fall });
        } else if me.age < this.last_at - 100 { falling.push(foe); }
    }
    this.up = falling;
}

fn over(me) {
    // Its own picture ends sooner.
    if me.age < this.last_at - 20 { return; }
    me.make(23050, 0, 0, 0, #{ power: this.blast });
    me.sound("ANTIGRAVITY_EXP");
    me.shake(8, 300);
    me.done();
}
