// EX-S Viper: deploys an automated cannon turret (monster 60004) firing 5-round bursts ahead.
// Columns: 0 robot level, 1 bullet %, 2 explosion %, 3 lifetime ms.
fn start(me) {
    if !this.spell(me, 200) { return; }
    me.play("etc", 34);
    me.summon(60004, me.info(0), 50, 0, me.info(3));
}

fn over(me) { this.after_spell(me); }
