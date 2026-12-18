// C4 Remote Control: plants sticky C4 charges (22244) on nearby enemies slowing their move/attack speed;
// pressing again (or holding) detonates all planted charges!
// Columns: 0 blast power, 1 blast scale %, 2 move slow (0.1%), 3 atk slow (0.1%). Fixed: 1 life (30000), 2 max bombs (5).
// Gunner etc motions 47 (ready), 48 (throw); etc attack 6 (C4Remote.atk).
const USE = ["again"];

fn start(me) {
    let bombs = me.made(22244);
    if bombs.len > 0 && (me.holds("skill") || bombs.len >= me.fixed(2)) {
        for b in bombs { b.remember("boom", 1); }
        me.cool();
        return me.done();
    }
    me.play("etc", 48);
    me.strike(6);
    me.make(22244, 65, 0, 35, #{
        power: me.info(0),
        size: me.info(1),
        move_down: me.info(2),
        atk_down: me.info(3),
        life: me.fixed(1),
    });
    if me.made(22244).len == 0 { me.cool(); }
}
