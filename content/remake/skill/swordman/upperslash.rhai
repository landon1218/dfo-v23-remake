// Upward Slash: throws the enemy into the air. Masters of the short sword can cut once more.
// Columns: 0 percent, 1 lift, 2 push. Fixed: 0 speed, 1 slowdown, 2 and 3 the same with forward held.
fn start(me) {
    if me.stage == 1 { return this.second_cut(me); }
    me.play("attack", 2);
    me.strike("character/swordman/attackinfo/upperslash.atk");
    me.percent(me.info(0));
    me.raise(me.info(1));
    me.push(me.info(2));
    let more = if me.holds("forward") { 1 } else { 0 };
    me.slide(me.fixed(0) + me.fixed(2) * more, me.fixed(1) + me.fixed(3) * more);
    me.sound("SM_UPPER_SLASH");
    me.sound("UPPER_SLASH_01");
}

fn second_cut(me) {
    me.play("etc", 16);
    this.blow(me, 19, me.info_of("shortswordmastery", 2));
    me.raise(me.info_of("shortswordmastery", 3));
    let more = if me.holds("forward") { 1 } else { 0 };
    if more == 1 || !me.holds("back") { me.slide(me.fixed(0) + me.fixed(2) * more, me.fixed(1) + me.fixed(3) * more); }
    me.sound("UPPER_SLASH_02");
    me.sound("SM_UPPERSLASH_ADD");
}

fn tick(me) {
    if me.stage == 0 && me.frame >= me.tuned("upper slash start frame") && (me.pressed("skill") || me.pressed("attack"))
        && this.master_of(me, 0, "shortswordmastery", 2) { me.enter(1); }
}

fn frame(me, n) {
    if me.stage == 0 && n == 2 {
        me.effect("upperslash1", 1);
        me.effect("upperslash2", 1);
    }
}
