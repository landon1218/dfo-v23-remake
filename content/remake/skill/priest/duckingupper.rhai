// Ducking Uppercut: a lunging uppercut out of Ducking Dash or Sway that launches enemies.
// Columns: 0 percent, 1 lift. Fixed: 0 and 1 slide. Code: 0070cb60 (skill 0x3a, etc motion 16, etc attack 13).
const USE = ["skill", "not standing"];

fn ready(me) { me.using("ducking") || me.using("sway") }

fn start(me) {
    me.play("etc", 16);
    me.strike(13);
    me.percent(me.info(0));
    me.raise(me.info(1));
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_DUPPER");
    me.sound("DUPPER");
}
