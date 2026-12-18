// Napalm (Male) / Photon Bomb (Female): fires an incendiary/photon blast (22210 / 22259) leaving a burning/electrified
// hazard field (22209 / 22258) that slows and damages enemies over time.
// Columns: 0 blast %, 1 blast range, 2 field size, 3 move slow (0.1%), 4 jump slow (0.1%), 5 field power, 6 field life.
// Fixed: 0 tick interval (1000), 1 max charge (500), 3 charged power % (120).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.stop();
        this.charged = 0.0;
        return;
    }
    me.play("etc", 18);
    let r = min(1.0, this.charged / max(1, me.fixed(1)));
    let mult = 1.0 + (me.fixed(3) - 100) / 100.0 * r;
    let female = this.female(me);
    me.make(if female { 22259 } else { 22210 }, 110, 0, 0, #{ percent: me.info(0) * mult });
    me.make(if female { 22258 } else { 22209 }, 110, 0, 0, #{
        power: me.info(5) * mult,
        life: me.info(6),
        gap: max(300, me.fixed(0)),
        move_down: me.info(3),
        jump_down: me.info(4),
        radius: me.info(2) / 2,
    });
    me.shake(9, 300);
}

fn tick(me) {
    if me.stage != 0 { return; }
    this.charged += 1000.0 / 60;
    if !me.holds("skill") || this.charged >= me.fixed(1) { me.enter(1); }
}

fn over(me) { if me.stage == 1 { me.done(); } }
