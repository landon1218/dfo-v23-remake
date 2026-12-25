// Eagle Eye (SubWeaponStuckDown): raises Hit Rate and boosts Heavy Firearm damage (checked via heavy_rate).
// Columns: 0 duration ms, 1 hit rate+ (0.1%), 2 heavy firearm damage+ %.
fn start(me) {
    if !this.spell(me, 200) { return this.voice(me, "GN_MVISION", "FG_MVISION"); }
    me.sound("MIRACLE_BUFF");
    me.effect("subweaponstuckdown", 1);
    for part in ["eye_effect", "eye_ligit", "hand_effect"] { me.effect("subweaponstuckdown/" + part, 1); }
    me.linger(me.info(0));
}

fn buff_start(me) {
    me.boost("subweaponstuckdown", me.info(0), #{ hit_rate: me.info(1) / 10 });
}

fn buff_end(me) { me.unboost("subweaponstuckdown"); }
fn over(me) { this.after_spell(me); }
