// Sparrow Factory: deploys a factory (22255) that manufactures flying Sparrow drones (60025) and explodes on end (22257).
// Columns: 0 duration, 1 factory HP, 2 sparrow lv, 3 bullet %, 4 detonate %, 5 final blast %.
// Fixed: 0 rest, 1 spawn interval (1000), 2 max sparrows (6).
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return; }
    me.play("etc", 34);
    me.make(22255, 70, 0, 0, #{
        life: me.info(0),
        lv: me.info(2),
        max_n: me.fixed(2),
        gap: max(500, me.fixed(1)),
        blast: me.info(5),
    });
}

fn over(me) { this.after_spell(me); }
