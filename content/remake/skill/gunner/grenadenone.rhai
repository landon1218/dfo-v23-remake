// G-14 Buster: loads grenades (first cast), then throws a high-explosive grenade (22219) on each press (works in air too!).
// Columns: 0 power, 1 range diameter. Fixed: 0 ammo per load (5), 3 fuse ms (500), 5 throw cd (2000), 6 obj (22219).
const USE = ["air"];

fn start(me) {
    let left = me.recall("gren_none");
    if left <= 0 {
        if me.in_air { return me.done(); }
        if !this.spell(me, 150) { return; }
        me.remember("gren_none", me.fixed(0));
        me.cool();
        return;
    }
    me.remember("gren_none", left - 1);
    me.play("throw", 1);
    me.make(22219, 30, 0, 75, #{ power: me.info(0), fuse: me.fixed(3) });
    if me.in_air { me.leap(me.fixed(8)); }
    me.cool(if me.in_air { me.fixed(7) } else { me.fixed(5) });
    me.last(me.fixed(2));
}

fn over(me) {
    if me.stage == 0 && me.recall("gren_none") <= 0 { me.enter(1); } else { me.done(); }
}
