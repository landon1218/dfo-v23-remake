// Gold Dragon Spear: a spear appears over her, runs everyone ahead through and holds them at its tip, where Dragon
// Chasers (23031) go off one after the other and then all of it (23032). Her motion waits in its last frame.
// Columns: 0 percent of the stab, 1 power of a Chaser, 2 attack speed (%), 3 size of its burst (%), 4 power and 5 size
// of the last one. Fixed: 0 how many Chasers. The times between them are in data/skill/mage.sd.
const FX = "dragonspear/";
const TIP = 320;
const APPEARS = 500;

fn start(me) {
    me.play("etc", 17);
    me.stop();
    me.haste(1 + me.info(2) / 100);
    me.armor("super");
    me.sound("WZ_YELLOWD_01");
    me.sound("YELLOWD_CHARGE");
    for n in 1..=3 { me.effect(global::FX + "spearattack" + n, 1); }
    me.strike(15);
    me.percent(me.info(0));
    this.held = [];
    this.ends_at = 0.0;
}

fn frame(me, n) {
    if n == 7 {
        me.sound("WZ_YELLOWD_02");
        me.sound("YELLOWD_ATK");
    }
    if n != 11 { return; }
    me.disarm();
    for name in ["spearchaser1", "spearchaser2", "spearchaser3"] { me.wear(global::FX + name, 1); }
    let count = me.fixed(0).to_int();
    let gap = me.tuned("ds chaser term");
    let far = me.tuned("ds chaser distance");
    for i in 0..count {
        let at = i * 2 * PI() / count;
        me.make(23031, global::TIP + far * at.cos(), far * at.sin() * 0.4, 0, #{
            after: i * gap, worth: me.info(1), size: me.info(3),
        });
    }
    let last = global::APPEARS + (count - 1) * gap + me.tuned("ds final bomb delay");
    me.make(23032, global::TIP, 0, 0, #{ after: last, worth: me.info(4), size: me.info(5) });
    this.lets_go = me.age + last;
    this.ends_at = me.age + last + me.tuned("ds last delay");
}

fn hit(me, foe) {
    if this.held.some(|h| h.id == foe.id) { return; }
    if me.hold(foe, global::TIP + (this.held.len % 3 - 1) * 20, 0, 10) { this.held.push(foe); }
}

fn tick(me) {
    if this.ends_at <= 0 { return; }
    if me.age >= this.lets_go && this.held.len > 0 { this.free(me); }
    if me.age >= this.ends_at { me.done(); }
}

fn free(me) {
    for foe in this.held {
        me.release(foe);
        me.throw_off(foe, 200, 300);
    }
    this.held = [];
}

fn leave(me) {
    for name in ["spearchaser1", "spearchaser2", "spearchaser3"] { me.drop(global::FX + name); }
    for n in 1..=2 { me.scene("character/mage/effect/animation/" + global::FX + "speardisappear" + n, 0, 1, 0); }
    me.sound("YELLOWD_DISAPPEAR");
    this.free(me);
}
