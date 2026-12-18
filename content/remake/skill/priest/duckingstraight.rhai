// Ducking Straight Punch: a lunging straight punch out of Ducking Dash or Sway.
// Columns: 0 percent. Fixed: 0 and 1 slide. Code: 0070cb60 (skill 0x38, etc motion 14, etc attack 11).
const USE = ["skill", "not standing"];

fn ready(me) { me.using("ducking") || me.using("sway") }

fn start(me) {
    me.play("etc", 14);
    me.strike(11);
    me.percent(me.info(0));
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_DSTRAIGHT");
    me.sound("DSTRAIGHT");
}

fn frame(me, n) { if n == 3 { me.effect("luckystraightglowglove", 1); } }
