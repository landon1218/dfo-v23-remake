// Light of Divinity: shields the Crusader in divine light that blocks physical damage.
// Columns: 0 duration ms. Code: 00712390 state 0xe skill 0x16 ("PR_LIGHT", "ROL_GET").
fn start(me) {
    if !this.spell(me, 200) {
        me.sound("PR_LIGHT");
        me.sound("ROL_GET");
        return;
    }
    me.sound("DL_OUT");
    me.effect("divinelight/appear1", 1);
    me.effect("divinelight/appear2", -1);
    me.linger(me.info(0));
}

fn buff_start(me) {
    me.wear("divinelight/stay1", 1);
    me.wear("divinelight/stay2", -1);
    me.wear("divinelight/stay3", -2);
    me.boost("divinelight", me.info(0), #{ physical_cut: 100 });
}

fn buff_hurt(me, foe, amount) {
    for n in 1..=3 { me.effect("divinelight/damage" + n, [1, -1, -2][n - 1]); }
}

fn buff_end(me) {
    me.drop("divinelight/stay1");
    me.drop("divinelight/stay2");
    me.drop("divinelight/stay3");
    me.unboost("divinelight");
    me.effect("divinelight/disappear1", 1);
    me.effect("divinelight/disappear2", -1);
}

fn over(me) { this.after_spell(me); }
