// Lava Potion No. 9: throws a flask (23046) that spawns a bubbling lava pool (23044) slowing enemies & lowering fire res,
// or explodes in fire (23045) on fail!
// Columns: 0 duration, 1 lava power, 2 fail blast power, 3 great size %, 4-10 burn, 11 move-, 12 jump-, 13 fire res-.
// Fixed: 6 rest, 7 damage interval (1000), 8 ok size % (150).
fn start(me) {
    if !this.cast(me, 0, 0, 0, 0, me.fixed(6)) { return; }
    let roll = this.witch_roll(me, "friendlyjol");
    let life = me.info(0) + if me.level_of("friendlyjol") > 0 { me.info_of("friendlyjol", 6) } else { 0 };
    me.make(23046, 36, 0, 60, #{
        roll: roll,
        life: life,
        lava: me.info(1),
        fail_blast: me.info(2),
        size: if roll == 2 { me.info(3) } else { me.fixed(8) },
        gap: me.fixed(7),
        burn: [me.info(4) / 10, me.info(5), me.info(6), me.info(7)],
        move_down: me.info(11),
        jump_down: me.info(12),
        fres_down: me.info(13),
    });
}

fn over(me) { this.after_cast(me); }
