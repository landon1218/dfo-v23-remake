// Zealous Creature: empowers all summons in range with strength, intelligence, attack speed, and move speed.
// Columns: 0 duration, 1 str+, 2 int+, 3 atk speed+, 4 move speed+. Fixed: 0 range diameter.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, 400) {
        me.effect("summonmonsterreckless1", 1);
        me.sound("WZ_HWANSU_01");
        return;
    }
    me.effect("summonmonsterreckless2", 1);
    let r = me.fixed(0) / 2;
    for sum in me.made(0) {
        if !sum.is_object && abs(sum.x - me.x) <= r {
            sum.boost("summonmonsterreckless", me.info(0), #{
                strength: me.info(1),
                intelligence: me.info(2),
                attack_speed: me.info(3),
                move_speed: me.info(4),
            });
        }
    }
}

fn over(me) { this.after_cast(me); }
