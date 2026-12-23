// The Mage statue (82). `[int data]`: the level of its Lantern Firebomb (its angle and way are the Mage's own), how
// long it charges it, how strong it is and how large the pumpkin and its burst are, in thousandths.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number == 0 && this.at(me, 3) {
        me.make(30568, 40, 1, 45, #{ size: me.number(5) / 10.0, blow_size: me.number(6) / 10.0 });
    }
}
