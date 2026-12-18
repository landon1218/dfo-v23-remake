// Palm Blast (Hand Strike): slides forward and strikes with a palm wave (23029); holding charges it.
// Spawns a Fire Chaser on hit.
// Columns: 0-1 direct %, 2 push, 3 lift, 4 atk speed (0.1%), 5-6 indirect %. Fixed: 0 slide, 1 brake, 2 max charge, 5 charge speed+.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 4);
        me.pause();
        me.stop();
        this.charged = 0.0;
        return;
    }
    me.resume();
    me.haste(1 + me.info(4) / 1000);
    let r = min(1.0, this.charged / max(1, me.fixed(2)));
    me.slide(me.fixed(0) + me.fixed(5) * r, me.fixed(1));
    me.strike(3);
    me.percent(lerp(me.info(0), me.info(1), r, 1));
    me.push(me.info(2));
    me.raise(me.info(3));
    me.effect("handstrike", 1);
    me.sound("WZ_PALMFLASH_01");
    me.make(23029, 40, 0, 50, #{ percent: lerp(me.info(5), me.info(6), r, 1) });
}

fn tick(me) {
    if me.stage != 0 { return; }
    this.charged += 1000.0 / 60;
    if !me.holds("skill") || this.charged >= me.fixed(2) { me.enter(1); }
}

fn hit(me, foe) {
    this.spawn_chaser(me, 1);
}

fn over(me) { if me.stage == 1 { me.done(); } }
