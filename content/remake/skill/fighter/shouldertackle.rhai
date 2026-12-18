// Shoulder Tackle: gather strength while the key is held, then rush; enemies struck fly and hurt those they meet.
// Columns: 0 and 1 percent, 2 and 3 what the flying ones do, each without and with all the strength.
// Fixed: 0 longest gathering, 1 slowing down meanwhile, 2 and 3 rush speed, 4 how fast it stops.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.slide(me.came_at, me.fixed(1));
        me.sound("FT_TK_READY");
        return;
    }
    let part = min(this.held, me.fixed(0)) / me.fixed(0);
    this.part = part;
    me.set_frame(2);
    me.resume();
    me.strike(14);
    me.percent(lerp(me.info(0), me.info(1), part, 1));
    me.slide(lerp(me.fixed(2), me.fixed(3), part, 1), me.fixed(4));
    if part >= 1 {
        me.armor("super");
        me.outline([255, 220, 220]);
    }
    me.effect("shouldertackle", 1);
    me.sound("FT_TK");
    me.sound("QUICK_MOTION_02");
    this.first = true;
}

fn tick(me) {
    if me.stage == 0 {
        if me.frame >= 1 { me.pause(); }
        if me.age >= me.fixed(0) || (!me.holds("skill") && me.age > 100) {
            this.held = me.age;
            me.enter(1);
        }
        return;
    }
    if me.speed >= 20 && me.every(200) { me.burst("common/commoneffect/particle/dustmove.ptl", -20, 0, 0); }
}

fn hit(me, foe) {
    if me.stage != 1 { return; }
    foe.effect("character/fighter/effect/animation/shouldertacklehit", 1);
    if this.first {
        this.first = false;
        me.sound("R_FT_PAM_BREAST");
    }
    me.make(48028, foe.x - me.x, 0, 0, #{ foe: foe, spare: foe, power: lerp(me.info(2), me.info(3), this.part, 1) });
}

fn leave(me) { me.no_outline(); }
