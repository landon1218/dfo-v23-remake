// Steyr AMR: a shell (22203) that sticks in whom it hits and goes off after a while (22218, hers 22262).
// Columns: 0 power, 1 power of the burst, 2 ms to take it out, 3 percent, 4 percent of the burst. Fixed: 0 how far it turns
// towards someone (degrees), 3 size of the burst, 4 ms until it.
fn start(me) {
    if me.stage == 0 {
        this.draw_gun(me, "steyrheavyrifle", 17, "frontonce1", max(100, me.info(2)));
        return this.voice(me, "GN_STEYR", "FG_STEYR");
    }
    me.disarm();
    me.play("etc", 18);
    this.heavy_gun(me, "steyrheavyrifle", "frontonce2", false);
    this.flare(me, "shooteffect/steyrshoot", 1, "steyr");
    me.sound("STEYR_SHOT");
    let rate = this.heavy_rate(me);
    let at = this.barrel(me, "steyr");
    let given = #{
        power: me.info(0) * rate,
        percent: me.info(3) * rate,
        blast_power: me.info(1) * rate,
        blast_pct: me.info(4) * rate,
        blast_size: me.fixed(3),
        blast_id: this.own(me, 22218, 22262),
        wait: me.fixed(4),
        near: at[0] - 20,
        aside: this.aside(me, me.fixed(0)),
    };
    me.make(22203, at[0], 0, at[1], given);
    me.slide(-160, 420);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
