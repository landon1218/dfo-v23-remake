// Twister of Judgment: an uppercut that calls up a twister which chases enemies, striking again and again.
// Columns: 0 the uppercut's percent, 1 the twister's damage, 2 how long it lasts. Fixed: 0 ms between its blows,
// 1 and 2 its speed across and in depth, 3 percent against the undead, demons and spirits.
// Code: 00712390 and 0070d7d0 state 0x22; frame and distance from data/skill/priest.sd.
fn start(me) {
    me.play("etc", 21);
    me.strike(19);
    me.percent(me.info(0));
    this.made = false;
    me.sound("PR_HURRICANE");
}

fn frame(me, n) {
    if this.made || n < me.tuned("hoj create frame index") { return; }
    this.made = true;
    me.make(24008, me.tuned("hoj create x offset"), 0, 0, #{
        power: me.info(1), life: me.info(2), every: me.fixed(0), speed: me.fixed(1), deep: me.fixed(2), unholy: me.fixed(3),
    });
    me.sound("GC_03");
}
