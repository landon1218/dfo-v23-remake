// Meteor Dash: charges, waiting in frame 7 of her motion, dashes through everyone with her palm ahead, and leaps back to
// where she was. Columns: 0-1 percent, plain and charged, 2-3 lift likewise. Fixed: 0 how fast she dashes, 1 how that
// slows, 2 the longest charge, 3 how much faster when charged. How long the leap back takes is that motion's.
const FX = "strengthhandstrike/";

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 15);
        me.stop();
        me.sound("WZ_RAIDP_01");
        me.sound("RAIDP_CHARGE_LOOP");
        me.effect(global::FX + "start_back", -1);
        me.effect(global::FX + "start_front", 1);
        this.x = me.x;
        return;
    }
    me.disarm();
    me.stop();
    me.drop(global::FX + "attack_long");
    me.play("etc", 16);
    me.last(400);
    me.invincible(400);
    me.effect(global::FX + "end_body_fade", 1);
    me.move_at(-(me.x - this.x) * me.ahead / 0.4, 0, 0);
}

fn tick(me) {
    if me.stage != 0 || this.gone == true { return; }
    if me.age > 360 && this.loops != true && me.frame <= 7 {
        this.loops = true;
        me.wear(global::FX + "loop_back", -1);
        me.wear(global::FX + "loop_front", 1);
    }
    if !this.charging(me, 7, me.fixed(2)) { return; }
    this.gone = true;
    this.unlight(me);
    if this.r >= 1 {
        me.armor("super");
        me.effect(global::FX + "fullcharge_back", -1);
        me.effect(global::FX + "fullcharge_front", 1);
    }
    me.set_frame(8);
    me.sound("WZ_RAIDP_02");
    me.sound("RAIDP_ATK");
    me.scene("character/mage/effect/animation/" + global::FX + "start_body_fade", 0, -1, 0);
    me.wear(global::FX + "attack_long", 1);
    me.slide(me.fixed(0) + me.fixed(3) * this.r, me.fixed(1));
    me.strike(14);
    me.percent(lerp(me.info(0), me.info(1), this.r, 1));
    me.raise(lerp(me.info(2), me.info(3), this.r, 1));
}

fn unlight(me) {
    me.drop(global::FX + "loop_back");
    me.drop(global::FX + "loop_front");
}

fn hit(me, foe) { foe.scene("character/mage/effect/animation/" + global::FX + "damage", 0, 1, foe.height / 2); }

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }

fn leave(me) {
    this.unlight(me);
    me.drop(global::FX + "attack_long");
}
