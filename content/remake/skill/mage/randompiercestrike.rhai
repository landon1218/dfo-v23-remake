// Punto Wave: stabs again and again, faster the more often the key is pressed, and ends with a swing. Jump breaks it off.
// Columns: 0 percent of a stab, 1-2 of the swing, at the fewest and the most stabs. Fixed: 0 ms between stabs, 1 presses
// a second that count, 2 how fast she then is (%), 3-4 fewest and most stabs.
const USE = ["again"];
const FX = "randompiercestrike/";

fn start(me) {
    me.armor("super");
    if me.stage == 0 {
        me.play("etc", 12);
        me.stop();
        me.sound("WZ_THUNDER_01");
        this.stabs = 0;
        this.most = me.fixed(3);
        this.fast = 0.0;
        return;
    }
    if me.stage == 1 {
        me.play("etc", 13);
        me.strike(12);
        me.percent(me.info(0));
        this.next = 0.0;
        return;
    }
    me.play("etc", 14);
    me.sound("WZ_THUNDER_02");
    me.sound("MAGE_SWING");
    me.effect(global::FX + "swing", 1);
    me.strike(13);
    let r = (this.stabs - me.fixed(3)) / max(1, me.fixed(4) - me.fixed(3));
    me.percent(lerp(me.info(1), me.info(2), max(0.0, r), 1));
}

fn tick(me) {
    if me.pressed("jump") { return me.done(); }
    if me.pressed("skill") {
        this.most = min(me.fixed(4), this.most + 1);
        this.fast = min(1.0, this.fast + 1.0 / me.fixed(1));
    }
    this.fast = max(0.0, this.fast - 1.0 / 60);
    if me.stage != 1 { return; }
    let rate = 1 + (me.fixed(2) / 100 - 1) * this.fast;
    me.haste(rate);
    if me.age < this.next { return; }
    if this.stabs >= this.most { return me.enter(2); }
    this.stabs += 1;
    this.next = me.age + me.fixed(0) / rate / me.attack_speed;
    me.again();
    me.sound("PRICK");
    me.effect(global::FX + "hit", 1, 120 + me.random(-15, 15), -50 + me.random(-20, 20));
}

fn frame(me, n) { if me.stage == 2 && n == 3 { me.effect(global::FX + "dust", 1); } }

fn over(me) {
    if me.stage == 0 { me.enter(1); } else if me.stage == 1 { me.set_frame(0); } else { me.done(); }
}
