// Headshot: high-powered precision shot with extra critical rate and piercing.
// Columns: 0 percent, 1 atk speed %, 2 crit+ (0.1%), 3 piercing+ (%).
const USE = ["attack"];

fn start(me) {
    this.one_shot(me, #{
        percent: me.info(0),
        critical: me.info(2) / 10,
        pierce: me.info(3),
        sudden: 5,
    }, 300, 1.0 + me.info(1) / 100);
    this.voice(me, "GN_HEAD_SHOT_01", "FG_HSHOT_01");
}

fn tick(me) {
    if this.one_shot_tick(me) {
        let low = this.low == true;
        let way = if low { "low" } else { "level" };
        me.scene(if low { "headshotdown" } else { "headshotup" }, me.gun(way + " ahead"), 0, me.gun(way + " up"));
    }
}
fn over(me) { this.one_shot_over(me); }
