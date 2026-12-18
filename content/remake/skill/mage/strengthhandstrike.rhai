// Meteor Dash (Strength Hand Strike): charges energy then dashes through enemies, launching them high.
// Columns: 0-1 percent plain/full, 2-3 lift plain/full. Fixed: 0 slide (800), 1 brake (-500), 2 max charge, 3 charge speed+.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 15);
        me.pause();
        me.stop();
        this.charged = 0.0;
        return;
    }
    if me.stage == 1 {
        me.resume();
        let r = min(1.0, this.charged / max(1, me.fixed(2)));
        me.slide(me.fixed(0) + me.fixed(3) * r, me.fixed(1));
        me.strike(14);
        me.percent(lerp(me.info(0), me.info(1), r, 1));
        me.raise(lerp(me.info(2), me.info(3), r, 1));
        me.armor("super");
        me.effect("handstrike", 1);
        return;
    }
    me.stop();
    me.disarm();
    me.play("etc", 16);
}

fn tick(me) {
    if me.stage != 0 { return; }
    this.charged += 1000.0 / 60;
    if !me.holds("skill") || this.charged >= me.fixed(2) { me.enter(1); }
}

fn over(me) {
    if me.stage == 1 { me.enter(2); } else if me.stage == 2 { me.done(); }
}
