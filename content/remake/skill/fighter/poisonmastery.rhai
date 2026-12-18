// Deadly Blood: poison resists her better and hurts more; her blows that draw blood may spill poisoned blood, more
// likely on bleeding enemies. Columns: 0 chance in 0.1%, 1-4 the blood's poison: level, chance in 0.1%, time, damage,
// 5 poison damage in percent. Fixed: 0 poison resistance, 1 drops, 2 how far they splash, 3 how long they last,
// 4 more chance in 0.1% on the bleeding.
fn passive(me) { me.gift(#{ poison_resistance: me.fixed(0) }); }

fn buff_hit(me, foe) {
    let chance = me.info(0) + if foe.suffers("bleeding") { me.fixed(4) } else { 0 };
    if !me.chance(chance / 10) { return; }
    for i in 0..me.fixed(1).to_int() {
        let far = me.fixed(2);
        me.make(21020, foe.x - me.x + me.random(-far, far) * me.ahead, foe.y - me.y + me.random(-far, far) / 4, -me.z, #{
            life: me.fixed(3), spare: (),
            poison: [me.info(2) / 10, me.info(1), me.info(3), me.info(4) * this.poison_bonus(me)],
        });
    }
}
