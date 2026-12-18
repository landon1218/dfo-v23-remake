// Steyr AMR: fires an anti-materiel shell (22203) that embeds and detonates in a fiery blast (22218 / 22262 for F.Gunner).
// Columns: 0 direct power, 1 blast power, 2 draw ms, 3 direct %, 4 blast %. Fixed: 3 blast scale (150), 4 delay ms (1000).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.stop();
        this.crusher_hit(me);
        me.last(max(100, me.info(2)));
        return;
    }
    me.disarm();
    me.play("etc", 18);
    let rate = this.heavy_rate(me);
    me.make(22203, 75, 0, 62, #{
        power: me.info(0) * rate,
        percent: me.info(3) * rate,
        blast_power: me.info(1) * rate,
        blast_pct: me.info(4) * rate,
        blast_size: me.fixed(3),
        blast_id: if this.female(me) { 22262 } else { 22218 },
    });
    me.slide(-160, 420);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
