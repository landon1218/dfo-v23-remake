// Tiger Chain Strike: after the attack out of a run, elbow and fist follow when the key is pressed again; with Tiger's
// Roar there are four blows. Columns: 0-3 percent of each. Fixed: 0 and 1 slide of the first, 2 and 3 of the third,
// 4 and 5 without keys held.
const USE = ["attack", "not standing"];

fn ready(me) { me.doing("dash attack") }

fn start(me) {
    let n = me.stage;
    me.play("etc", 62 + n);
    me.strike(30 + n);
    me.percent(me.info(n));
    me.sound("R_FT_ATK");
    me.weapon_sound(3);
    if n == 3 { me.sound("FT_HOSHIN"); }
    let first = if n == 2 { 2 } else { 0 };
    if n != 1 && n != 3 { this.lunge(me, me.fixed(4), me.fixed(5), me.fixed(first), me.fixed(first + 1)); }
    me.effect(`dashafterdash/dashafterdash${n + 1}lb`, 1);
    if n > 0 { me.effect(`dashafterdash/dashafterdash${n + 1}ls`, 2); }
}

fn tick(me) {
    let most = if me.level_of("dashafterdashextension") > 0 { 3 } else { 1 };
    if me.stage < most && me.frame >= 1 && (me.pressed("skill") || me.pressed("attack")) { me.enter(me.stage + 1); }
}

fn leave(me) { me.cool(); }
