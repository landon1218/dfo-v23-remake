// Sun Burst: a great light that breaks out around her. She holds the pose until it is over, and it goes out if she is
// interrupted. Columns: 0-1 percent plain and full, 2-3 its size in 0.1%. Fixed: 0 time to gather fully.
// Source: state 0xa of the Mage's skill code, skill 0x1f; the light looks after her stage (client 005cffc0, 005cfd10).
fn start(me) {
    if !this.cast(me, 3, 3, me.fixed(0), 0, 10000) {
        me.effect("sunburstcast1", 1);
        me.effect("sunburstcast2", 1);
        me.effect("sunburstfloor1", -1);
        me.sound("R_WZ_SUNBURST_READY");
        return;
    }
    me.sound("R_WZ_SUNBURST");
    this.eb_mark(me, 3);
    this.cool_spell(me, "sunburst");
    me.scene("sunburstfloor2", 0, 0, 0);
    me.make(23015, 0, 0, 0, #{
        percent: this.mastered(me, "sunburst", 3, this.by_charge(me, 0, 1)), size: this.by_charge(me, 2, 3) / 10,
    });
    this.voice(me, "R_WZ_SUNBURST", 400);
}

fn tick(me) {
    this.gather(me);
    if me.stage == 1 && me.age > 100 && me.made(23015).len == 0 { me.done(); }
}

fn over(me) { this.after_cast(me); }

fn leave(me) { for light in me.made(23015) { light.fade(0); } }
