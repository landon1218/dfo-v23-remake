// Zealous Creature: empowers all summons in range with strength, intelligence, attack speed, and move speed.
// Columns: 0 duration, 1 str+, 2 int+, 3 atk speed+, 4 move speed+. Fixed: 0 range diameter, 1-2 how much less their
// attacks rest in percent and for how long, 3-4 how much less health they can have afterwards in percent and for how long.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, 400) {
        me.effect("summonmonsterreckless1", 1);
        for n in ["d1", "d2", "n1", "n2"] { me.effect("summonmonsterreckless/h_down_" + n, 1); }
        me.sound("R_WZ_HWANSU");
        return;
    }
    me.effect("summonmonsterreckless2", 1);
    for n in ["d1", "d2", "n1", "n2"] { me.effect("summonmonsterreckless/h_up_" + n, 1); }
    let r = me.fixed(0) / 2;
    for sum in me.made(0) {
        if !sum.is_object && abs(sum.x - me.x) <= r {
            for n in ["d", "n"] { sum.effect("character/mage/effect/animation/summonmonsterreckless/h_m_up_" + n, 1); }
            sum.boost("summonmonsterreckless", me.info(0), #{
                strength: me.info(1),
                intelligence: me.info(2),
                attack_speed: me.info(3),
                move_speed: me.info(4),
            });
            sum.remember("rage", me.fixed(1));
            sum.remember("rage until", sum.age + me.fixed(2));
            sum.remember("tired", me.fixed(3));
            sum.remember("tired from", sum.age + me.info(0));
        }
    }
}

// Those whose rage is over are tired.
fn buff_tick(me) {
    if !me.every(250) { return; }
    for sum in me.made(0) {
        if sum.is_object || sum.recall("tired") == 0 || sum.age < sum.recall("tired from") { continue; }
        sum.boost("tired", me.fixed(4), #{ hp_max: -sum.recall("tired") + "%" });
        sum.remember("tired", 0);
    }
}

fn over(me) { this.after_cast(me); }
