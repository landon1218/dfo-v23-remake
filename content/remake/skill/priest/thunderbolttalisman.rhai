// Lightning Amulet: summons an amulet that periodically strikes nearby enemies with thunderbolts.
// Columns: 0 duration ms, 1 damage %, 2 max bolts per pulse, 3 amulet HP.
// Fixed: 0 rest after, 1 field diameter, 2 interval ms, 3 warning speed %.
// Code: 00712390 state 0xa skill 0x28 (makes 24011 at tt create x offset).
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.sound("PR_LIGHTNING");
        me.sound("LIGH_GET_01");
        return;
    }
    me.sound("LIGH_GET_02");
    me.make(24011, me.tuned("tt create x offset"), 0, 0, #{
        life: me.info(0),
        percent: me.info(1),
        max_bolts: me.info(2),
        radius: me.fixed(1) / 2,
        gap: me.fixed(2),
    });
}

fn over(me) { this.after_spell(me); }
