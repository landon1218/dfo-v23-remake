// Death by Revolver: increases critical damage with Revolvers for its duration (applied in gunner/common.rhai).
// Columns: 0 duration ms, 1 extra critical damage %.
fn start(me) {
    if !this.spell(me, 200) { return; }
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }
