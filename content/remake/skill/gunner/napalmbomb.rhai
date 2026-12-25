// Napalm, hers Photon Bomb: a bomb (22209, hers 22258) that bursts on the ground and leaves it burning. Holding the key
// makes it larger; it goes off by itself when held too long.
// Columns: 0 percent of the burst, 1 how wide it is, 2 how wide the ground burns, 3 slower, 4 jumping less (0.1%), 5 power
// of the ground, 6 how long it burns. Fixed: 0 ms between its blows, 1 longest charge, 2 how long it can then be held, 3, 4
// and 5 percent of the burst, its width and that of the ground when full.
// Which gun he holds is not in the files; that it is the one of the Steyr is ours.
fn start(me) {
    if me.stage == 0 {
        this.draw_gun(me, "steyrheavyrifle", 17, "frontonce1", 250);
        this.held = 0.0;
        return this.voice(me, "GN_NAPALM", "FG_LIGHTSHOT");
    }
    me.disarm();
    me.play("etc", 18);
    this.heavy_gun(me, "steyrheavyrifle", "frontonce2", false);
    let at = this.barrel(me, "steyr");
    me.effect(this.own(me, "", "at") + "napalmbombshoot", 1, at[0], -at[1]);
    me.sound("NAPALM_SHOT");
    let share = min(1.0, this.held / me.fixed(1));
    let more = |n| (100 + (me.fixed(n) - 100) * share) / 100.0;
    me.fling("character/gunner/particle/napalmbomb.ptl", this.own(me, 22209, 22258), at[0], 0, at[1], #{
        burst: this.own(me, 22210, 22259),
        percent: me.info(0) * more.call(3) * this.heavy_rate(me),
        burst_wide: me.info(1) * more.call(4),
        wide: me.info(2) * more.call(5),
        strength: me.info(5) * this.heavy_rate(me),
        life: me.info(6),
        gap: me.fixed(0),
        slower: me.info(3),
        lower: me.info(4),
    });
    me.slide(-140, 400);
}

fn tick(me) {
    if me.stage != 0 || me.age < 250 { return; }
    me.pause();
    this.held += 1000.0 / 60;
    if !me.holds("skill") || this.held >= me.fixed(1) + me.fixed(2) { me.enter(1); }
}

fn over(me) { if me.stage == 1 { me.done(); } }
