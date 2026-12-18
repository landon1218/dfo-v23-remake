// G-18C Freeze Grenade: loads cryo grenades, then throws freezing grenades (22221) inflicting Freeze.
// Columns: 0 power, 1 range, 2-4 freeze (chance 0.1%, lv, ms). Fixed: 0 ammo (3), 3 fuse (500), 5 throw cd.
const USE = ["air"];

fn start(me) {
    let left = me.recall("gren_water");
    if left <= 0 {
        if me.in_air { return me.done(); }
        if !this.spell(me, 150) { return; }
        me.remember("gren_water", me.fixed(0));
        me.cool();
        return;
    }
    me.remember("gren_water", left - 1);
    me.play("throw", 1);
    me.make(22221, 30, 0, 75, #{
        power: me.info(0),
        fuse: me.fixed(3),
        freeze: [me.info(2) / 10, me.info(3), me.info(4)],
    });
    if me.in_air { me.leap(me.fixed(8)); }
    me.cool(if me.in_air { me.fixed(7) } else { me.fixed(5) });
    me.last(me.fixed(2));
}

fn over(me) {
    if me.stage == 0 && me.recall("gren_water") <= 0 { me.enter(1); } else { me.done(); }
}
