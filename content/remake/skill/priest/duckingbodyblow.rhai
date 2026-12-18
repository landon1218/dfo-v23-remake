// Ducking Body Blow: a lunging body blow out of Ducking Dash or Sway that extends hit stun and may stun.
// Columns: 0 percent, 1 hit delay rate in 0.1%, 2 stun chance in 0.1%, 3 stun level, 4 stun time.
// Fixed: 0 and 1 slide. Code: 0070cb60 (skill 0x39, etc motion 10, etc attack 12).
const USE = ["skill", "not standing"];

fn ready(me) { me.using("ducking") || me.using("sway") }

fn start(me) {
    me.play("etc", 10);
    me.strike(12);
    me.percent(me.info(0));
    me.stun(me.info(1) / 1000);
    me.status("stun", [me.info(2) / 10, me.info(3), me.info(4)]);
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_DBODY");
    me.sound("DBBLOW");
}
