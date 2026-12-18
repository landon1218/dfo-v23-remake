// FM-92 Stinger (Male) / FM-92 mk2 Lancer (Female): launches a cluster rocket (22240 / 22260) into the sky
// that splits into 4 descending bomblets (22241 / 22261).
// Columns: 0 percent, 1 power+, 2 lift. Fixed: 0 pre delay (400), 1 post delay (1000), 4 sub bombs (4).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 21);
        me.stop();
        this.crusher_hit(me);
        me.last(max(120, me.fixed(0)));
        return;
    }
    me.disarm();
    me.play("etc", 22);
    let rate = this.heavy_rate(me);
    let female = this.female(me);
    me.make(if female { 22260 } else { 22240 }, 65, 0, 95, #{
        percent: me.info(0) * rate,
        power: me.info(1) * rate,
        lift: me.info(2),
        count: max(1, me.fixed(4).to_int()),
        sub_id: if female { 22261 } else { 22241 },
    });
    me.last(min(500, me.fixed(1)));
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
