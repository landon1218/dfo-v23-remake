// Shadow Clone: summons shadow images that echo the Monk's attacks for extra physical hits.
// Columns: 0 duration ms, 1 damage power. Fixed: 0 base clones (1). Double Shadow adds another clone at its %.
// Code: 00712390 state 0xe skill 0x23 ("PR_SBOXER"), priest.sd "sb shadow delay" (150 ms).
fn start(me) {
    if !this.spell(me, 200) {
        me.sound("PR_SBOXER");
        return;
    }
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

fn buff_hit(me, foe) {
    if !foe.alive { return; }
    let delay = max(50, me.tuned("sb shadow delay"));
    let dx = (foe.x - me.x) * me.ahead;
    let dy = foe.y - me.y;
    let power = me.info(1);
    me.make(24007, dx, dy, 0, #{ after: delay, power: power, life: 150 });
    if me.level_of("doubleshadowboxer") > 0 {
        let rate = me.info_of("doubleshadowboxer", 1) / 100.0;
        me.make(24007, dx, dy, 0, #{ after: delay * 2, power: power * rate, life: 150 });
    }
}
