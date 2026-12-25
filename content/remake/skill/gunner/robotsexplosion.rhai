// Robot Detonation: every Land Runner, Time Bomb and Viper of his within so far blows up at once, as it would by itself.
// Columns: 0 how wide around. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "R_GN_ONEMORE_BOMB", "FG_ROBOTFIRE"); }
    for n in 1..=3 { me.effect("robotsexplosion" + n, if n == 1 { -1 } else { 1 }); }
    let far = me.info(0) / 2;
    for kind in [60002, 60003, 60004, 60013, 60014, 60015] {
        for bot in me.made(kind) {
            if abs(bot.x - me.x) <= far { bot.remember("boom", 1); }
        }
    }
    me.shake(8, 250);
}

fn over(me) { this.after_spell(me); }
