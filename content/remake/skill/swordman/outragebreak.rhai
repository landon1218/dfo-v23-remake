// Outrage Break: in Frenzy, a great sword of blood comes down and the ground bursts twice.
fn ready(me) { me.lingers("frenzy") && me.hp > me.info(3) }

fn start(me) {
    me.stop();
    me.armor("super");
    if me.stage == 0 {
        me.bleed(me.info(3));
        me.play("etc", 66);
        me.effect("outragebreak/sword_ready_ldodge", 1);
        me.effect("outragebreak/sword_ready_none", 2);
        me.sound("SM_OUTRAGE_BREAK_01");
        return me.sound("OUTRAGE_READY");
    }
    me.play("etc", 67);
    me.sound("SM_OUTRAGE_BREAK_02");
    me.pace("fixed");
    me.gravity(0);
    this.blow(me, 57, me.info(0));
    me.effect("outragebreak/sword_slash_ldodge", 1);
    me.effect("outragebreak/sword_slash_none", 2);
    this.down = me.ms_until(5);
    this.lands = false;
    me.move_at(me.fixed(0) * 1000 / this.down, 0, 0);
}

fn tick(me) {
    if me.stage != 1 || this.lands { return; }
    if me.age < this.down {
        let part = me.age / this.down * 2 - 1;
        return me.set_height(max(0.5, me.fixed(1) * (1 - part * part)));
    }
    this.lands = true;
    me.set_height(0);
    me.stop();
    me.sound("OUTRAGE_SWING");
    me.sound("OUTRAGE_CRASH");
    me.shake(5, 300);
    me.effect("outragebreak/sword_slash_impact_ldodge", 3);
    me.effect("outragebreak/sword_slash_impact_none", 4);
    me.effect("outragebreak/sword_slash_stone", 6, 121, 10);
    me.burst("character/swordman/effect/particle/outragebreak_stone_part.ptl", 150, 0, 0);
    me.make(20043, 150, 0, 0, #{ power: me.info(1), second: me.info(2), hits: me.fixed(3), layers: [[0, 1], [1, 2]] });
}

fn over(me) { if me.stage == 0 { me.enter(1); } else { me.done(); } }
fn leave(me) { me.invincible(me.fixed(2)); }
