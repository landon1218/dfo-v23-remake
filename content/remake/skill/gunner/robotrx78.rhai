// RX-78 Land Runner: deploys a walking bomb robot (monster 60002). Secret/Backup Land Runner can spawn a bonus one.
// Columns: 0 robot level, 1 explosion %, 2 max life ms. Gunner etc motion 34 (SetRobot.ani).
fn start(me) {
    if !this.spell(me, 150) { return this.voice(me, "GN_LADNRUNNER", "R_FG_LRUNNER"); }
    me.sound("LANDRUNNER_OUT");
    me.play("etc", 34);
    me.summon(60002, me.info(0), 40, 0, 0);
    if me.level_of("rx78ofcrisis") > 0 && me.chance(me.info_of("rx78ofcrisis", 1) / 10) {
        me.summon(60002, me.info(0), 55, 18, 0);
    }
}

fn over(me) { this.after_spell(me); }
