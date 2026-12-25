// Fastest Gun: draws and fires an immediate quick-draw shot with boosted speed.
// Columns: 0 atk speed boost (0.1%).
fn start(me) {
    this.voice(me, "GN_FASTESTGUN", "FG_FGUN");
    me.effect("fastshoot/" + this.own(me, "", "at") + "normalstart", 1);
    this.one_shot(me, #{ percent: 110 }, 150, 1.0 + me.info(0) / 1000);
}

fn tick(me) {
    if this.one_shot_tick(me) {
        me.effect("fastshoot/" + this.own(me, "", "at") + if this.low { "finishdown" } else { "finishup" }, 1);
    }
}
fn over(me) { this.one_shot_over(me); }
