// Bloody Cross: the less health is left, the stronger and harder to hit.
fn buff_tick(me) {
    let left = me.hp / me.hp_max * 100;
    let below = me.fixed(0);
    if left > below || me.hp <= 0 {
        if me.boosted("bloody cross") { me.unboost("bloody cross"); }
        return;
    }
    if !me.every(200) && me.boosted("bloody cross") { return; }
    let gone = below - left;
    me.boost("bloody cross", 0, #{
        strength: lerp(me.info(0), me.info(1), gone, below),
        evasion: lerp(me.info(2), me.info(3), gone, below),
    });
}
