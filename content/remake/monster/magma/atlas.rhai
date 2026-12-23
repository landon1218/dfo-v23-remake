// Atlas (50030). Attack 2 throws a net (30110). `[int data]`: below so many percent of his health his attacks and steps are
// half as fast again, and the level of the net.
fn buff_tick(me) {
    this.begins(me);
    if this.angry != true && me.hp < me.hp_max * me.number(0) / 100 {
        this.angry = true;
        me.boost("anger", 0, #{ move_speed: "50%", attack_speed: "50%" });
    }
    if me.attack_number == 2 && this.at(me, 2) { this.throw_net(me, me.number(1)); }
}
