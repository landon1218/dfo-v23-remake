// Phase Shift: warps away when reeling or lying down, leaving a Decoy (23001) and gaining brief invincibility and haste.
// Columns: 0 post-warp delay, 6-9 haste (level, ms, move+, attack+). Fixed: 0 invincibility ms, 1 warp distance.
const USE = ["hurt", "not standing"];

fn start(me) {
    let dir = if me.holds("left") { -1 } else if me.holds("right") { 1 } else { -me.ahead };
    me.make(23001, 0, 0, 0, #{ life: 3000 });
    me.shift(dir * me.fixed(1) * me.ahead, me.way_y * 80);
    me.invincible(me.fixed(0));
    me.play("etc", 0);
    me.last(max(120, me.info(0)));
    me.sound("WZ_PHASE_SHIFT");
    me.sound("PHASE_SHIFT");
    me.boost("phaseshift_haste", me.info(7), #{ move_speed: me.info(8) * 10, attack_speed: me.info(9) * 10 });
}

fn over(me) { me.done(); }
