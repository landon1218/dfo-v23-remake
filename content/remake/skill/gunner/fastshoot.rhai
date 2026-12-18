// Fastest Gun: draws and fires an immediate quick-draw shot with boosted speed.
// Columns: 0 atk speed boost (0.1%).
fn start(me) {
    this.one_shot(me, #{ percent: 110 }, 150, 1.0 + me.info(0) / 1000);
}

fn tick(me) { this.one_shot_tick(me); }
fn over(me) { this.one_shot_over(me); }
