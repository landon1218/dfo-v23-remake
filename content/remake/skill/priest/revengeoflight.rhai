// Revenge of Light: raises magical defense and spirit, and calls lightning down on enemies when hit or attacking.
// Columns: 0 duration, 1 mdef+, 2 spirit+, 3 on-hit power, 4-7 on-hit lightning (chance 0.1%, lv, ms, dmg),
// 8 on-attack power, 9-12 on-attack lightning. Fixed: 0 range, 1 rest, 2 on-hit chance 0.1%, 3 on-attack chance 0.1%, 6 attack cd.
// Code: 00712390 state 0xa skill 0x17.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("revengeoflight/cast", 1);
        me.sound("PR_REVENGE");
        me.sound("GET_01");
        return;
    }
    me.sound("ROL_OUT");
    me.drop("revengeoflight/cast");
    me.linger(me.info(0));
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("revengeoflight", me.info(0), #{ equipment_magical_defense: me.info(1), spirit: me.info(2) });
        friend.effect("revengeoflight/buffstart1", 1);
        friend.effect("revengeoflight/buffstart2", -1);
    }
}

fn buff_start(me) {
    me.wear("revengeoflight/buffloop", 1);
    this.last_bolt = -9999;
}

fn buff_end(me) { me.drop("revengeoflight/buffloop"); }

fn buff_hurt(me, foe, amount) {
    if !foe.alive || !me.chance(me.fixed(2) / 10) { return; }
    let dx = (foe.x - me.x) * me.ahead;
    let dy = foe.y - me.y;
    me.make(24012, dx, dy, 0, #{
        power: me.info(3),
        lightning: [me.info(4) / 10, me.info(5), me.info(6), me.info(7)],
    });
}

fn buff_hit(me, foe) {
    if !foe.alive || me.age - this.last_bolt < me.fixed(6) || !me.chance(me.fixed(3) / 10) { return; }
    this.last_bolt = me.age;
    let dx = (foe.x - me.x) * me.ahead;
    let dy = foe.y - me.y;
    me.make(24012, dx, dy, 0, #{
        power: me.info(8),
        lightning: [me.info(9) / 10, me.info(10), me.info(11), me.info(12)],
    });
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("revengeoflight/cast"); }
