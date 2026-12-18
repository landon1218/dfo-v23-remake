// Ez-8 Time Bomb: places a timed bomb robot (monster 60003) that explodes after its fuse (holding extends fuse).
// Columns: 0 robot level, 1 explosion %, 2 base life ms, 3 scale %, 4 min extra, 5 max extra.
fn start(me) {
    if !this.spell(me, 150) { return; }
    me.play("etc", 34);
    let extra = if me.holds("skill") { me.info(5) * 0.35 } else { 0 };
    me.summon(60003, me.info(0), 35, 0, me.info(2) + extra);
}

fn over(me) { this.after_spell(me); }
