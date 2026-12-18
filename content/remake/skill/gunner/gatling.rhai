// M-137 Gatling Gun: draws a rotary cannon and fires rapid shells (22200) while held.
// Columns: 0 flat power, 1 draw ms, 2 max fire ms, 3 percent. Fixed: 0 shots/sec (7), 1 post delay.
// Gunner etc motions 19 (SubWeaponFrontRapid1), 20 (SubWeaponFrontRapid2).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 19);
        me.stop();
        this.crusher_hit(me);
        me.last(max(120, me.info(1)));
        return;
    }
    me.disarm();
    me.play("etc", 20);
    this.gap = 1000.0 / max(1, me.fixed(0));
    this.next = 0.0;
    me.last(me.info(2));
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.age > 350 && !me.holds("skill") { return me.done(); }
    if me.age >= this.next {
        this.next += this.gap;
        let rate = this.heavy_rate(me);
        me.make(22200, 75, me.random(-6, 6), 65, #{
            power: me.info(0) * rate,
            percent: me.info(3) * rate,
        });
    }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
