// Acid Rain: a cloud (23041) that rains acid on whoever stands beneath it, and hurls bolts (23042) too if the brew is a
// great success. Its rain weakens.
// Columns: 0 how long, 1 power of a bolt, 2-4 of the rain for a failure, a success and a great one, 5 how long they are
// weakened, 6-8 physical attack, physical defence and water resistance less. Fixed: 6 rest after, 7-9 where the cloud is,
// 10-11 how far bolts reach along and across, 12 time between bolts, 13 between two strokes of rain.
fn start(me) {
    if !this.cast(me, 1, 1, 0, 0, me.fixed(6)) { return me.sound("WZ_ACID_CLOUD"); }
    me.sound("ACIDCLOUD_CREATE");
    let roll = this.witch_roll(me, "friendlyjackfrost");
    this.outcome(me, roll);
    this.turned_out(me, "acidcloud", roll, 40, -100);
    let life = me.info(0);
    if me.level_of("friendlyjackfrost") > 0 { life += me.info_of("friendlyjackfrost", 4); }
    me.make(23041, me.fixed(7), me.fixed(8), me.fixed(9), #{
        roll: roll, life: life, rain: me.info(2 + roll), bolt: me.info(1), rain_gap: me.fixed(13), bolt_gap: me.fixed(12),
        wide: me.fixed(10) / 2, deep: me.fixed(11) / 2, less: [me.info(5), me.info(6), me.info(7), me.info(8)],
    });
}

fn over(me) { this.after_cast(me); }
