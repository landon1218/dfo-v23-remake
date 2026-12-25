// Black Tortoise: summons the Black Tortoise god, which restores allies' MP regen and leaps to bite & hold enemies,
// lowering their physical and magical defense.
// Columns: 0 duration ms, 1 hold ms, 2 HP, 3 MP regen+, 4 phys def-, 5 mag def-.
// Fixed: 0 rest after, 1 aura diameter, 2 x speed, 3 y speed, 4 attack cd, 5 sight range, 6-8 champ/named/boss hold %.
// Code: 00712390 state 0xa skill 0x45 (makes 24019 at hm x offset).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_HYUNMU");
        me.sound("GET_01");
        return;
    }
    me.sound("HYUN_IN");
    for old in me.made(24019) { old.fade(0); }
    me.make(24019, me.tuned("hm x offset"), 0, 0, #{
        life: me.info(0),
        hp: me.info(2),
        hold_ms: me.info(1),
        mp_regen: me.info(3),
        pdef_down: me.info(4),
        mdef_down: me.info(5),
        aura_r: me.fixed(1) / 2,
        vx: me.fixed(2),
        vy: me.fixed(3),
        cd_ms: me.fixed(4),
        sight: me.fixed(5),
        champ: me.fixed(6) / 100.0,
        named: me.fixed(7) / 100.0,
        boss: me.fixed(8) / 100.0,
    });
}

fn over(me) { this.after_spell(me); }
