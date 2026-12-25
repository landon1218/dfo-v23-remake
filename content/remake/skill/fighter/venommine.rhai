// Venom Mine: a row of poison mines bursts out of the ground before her. Columns: 0 percent, 1 how many, 2 poison
// chance in percent, 3 poison time, 4 damage, 5 level. Fixed: 0 where the first is, 1 how far apart, 2 untouchable
// after.
fn start(me) {
    me.play("etc", 38);
    me.sound("FT_THROW_MINE");
    me.armor("super");
    this.thrown = false;
}

fn frame(me, n) {
    if this.thrown || n < 2 { return; }
    this.thrown = true;
    me.sound("VM_THROW");
    me.effect("venommine/venomminepounddust", 1);
    for i in 0..me.info(1).to_int() {
        me.make(21028, me.fixed(0) + me.fixed(1) * i, 0, 0, #{
            percent: me.info(0), after: 100 * i,
            poison: [me.info(2), me.info(5), me.info(3), me.info(4) * this.poison_bonus(me)],
        });
    }
}

fn leave(me) { me.invincible(me.fixed(2)); }
