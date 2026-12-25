// Shadow Clone: a shadow does what the Monk does a moment later, and its blows count too; with Double Shadow there are
// two. Columns: 0 how long, 1 a shadow's blow. Fixed: 0 how many shadows. Double Shadow's columns: 0 how many more, 1 the
// share of the first one's blow they have, in percent. `sb shadow delay` and `sb max distance` (how far whom he struck
// can be from there by then) are in data/skill/priest.sd. Code: 00712390 state 0xe skill 0x23.
fn ready(me) { this.planted(me) }

fn start(me) {
    if !this.spell(me, 200) { return me.sound("PR_SBOXER"); }
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    this.more = me.level_of("doubleshadowboxer") > 0;
    me.take_form(if this.more { "shadows" } else { "shadow" });
}

// Only his own blows are repeated, not those of his shadows.
fn buff_hit(me, foe) {
    if !me.by_hand || !foe.alive { return; }
    let delay = me.tuned("sb shadow delay");
    let near = me.tuned("sb max distance");
    this.echo(me, foe, delay, near, me.info(1));
    if this.more { this.echo(me, foe, delay * 2, near, me.info(1) * me.info_of("doubleshadowboxer", 1) / 100); }
}

fn buff_end(me) { me.leave_form(if this.more { "shadows" } else { "shadow" }); }

fn echo(me, foe, delay, near, power) {
    me.make(24007, (foe.x - me.x) * me.ahead, foe.y - me.y, 0, #{ after: delay, power: power, near: near, prey: foe });
}
