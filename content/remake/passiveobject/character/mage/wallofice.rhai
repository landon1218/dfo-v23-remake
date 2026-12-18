// One of the Ice Walls (23022): front, side or back, with what lies over it. Blows on any of them wear down all, and
// those of fire count for `fixed(4)` percent (client 00666460, 00666860).
fn start(me) {
    let look = this.look.to_int();
    me.play("etc", look);
    me.wear(look + 1, 1);
    if look == 0 { me.wear(2, 2); }
    me.strike("passiveobject/character/mage/attackinfo/wallofice.atk");
    me.percent(this.percent);
    me.toughen(1000000);
    me.last(600000);
}

fn hurt(me, foe, amount) {
    if amount <= 0 { return; }
    me.sound("CHILLINGF_ICEWALL_HIT");
    let all = me.master;
    if all == () { return; }
    if me.hit_by_element == 1 { amount *= me.fixed(4) / 100; }
    all.remember("lost", all.recall("lost") + amount);
}

fn over(me) { me.done(); }
