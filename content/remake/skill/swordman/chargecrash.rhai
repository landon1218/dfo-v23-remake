// Charge Crash: ram ahead, cut upwards, and for masters of great swords and clubs a last blow that can be charged.
fn start(me) {
    me.stop();
    let size = switch me.weapon { 3 => 1.3, 0 => 1.2, _ => 1.25 };
    switch me.stage {
        0 => {
            me.play("etc", 43);
            this.blow(me, 42, me.info(0));
            me.slide(me.fixed(0), me.fixed(1));
            me.effect("chargecrash/dash", 1);
            me.effect("chargecrash/dustdash", 2);
            me.sound("SM_CHARGE_CRASH");
            me.sound("CCRASH_MOVING");
        }
        1 => {
            me.play("etc", 44);
            this.blow(me, 43, me.info(1));
            me.effect("chargecrash/up-slash", 1, 0, 0, size);
            me.sound("SM_CHARGE_CRASH_UP");
        }
        2 => {
            me.play("etc", 45);
            me.pause();
            me.wear("chargecrash/charge", 1, -55, -130);
            me.sound("CCRASH_GET");
        }
        _ => {
            me.play("etc", 45);
            me.set_frame(3);
            me.drop("chargecrash/charge");
            let skill = this.mastery;
            let first = if skill == "bluntmastery" { 5 } else { 8 };
            this.blow(me, 44, lerp(me.info_of(skill, first), me.info_of(skill, first + 1), this.part, 1));
            me.effect("chargecrash/down-slash", 1, 135, 10, size);
            me.sound("SM_CHARGE_CRASH_DOWN");
            me.sound("JAKYEOL_SWING");
            me.sound("CCRASH_CRASH");
            me.shake(8, 500);
            if this.part >= 1 {
                let power = me.info_of(skill, if skill == "bluntmastery" { 4 } else { 2 });
                me.make(20030, 120, 0, 0, #{ power: power, layers: [[0, 1]] });
            }
        }
    }
}

fn tick(me) {
    if me.stage == 0 && me.every(me.fixed(2)) { me.again(); }
    if me.stage == 2 {
        this.part = min(1.0, me.age / me.fixed(3));
        if !me.holds("skill") || me.age > 3000 { me.enter(3); }
    }
}

// The mastery that allows the last blow.
fn mastery_for(me) {
    if this.master_of(me, 3, "heavyswordmastery", 2) { return "heavyswordmastery"; }
    if this.master_of(me, 2, "bluntmastery", 1) { return "bluntmastery"; }
}

fn over(me) {
    if me.stage == 0 { return me.enter(1); }
    if me.stage == 1 && me.holds("skill") {
        this.mastery = this.mastery_for(me);
        if this.mastery != () { return me.enter(2); }
    }
    me.done();
}

fn leave(me) { me.drop("chargecrash/charge"); }
