// White Tiger thunderbolt projectile (24021): flies forward striking enemies with magical weapon percent.
fn start(me) {
    me.strike(0);
    me.percent(this.percent);
    me.move_at(520, 0, 0);
    me.last(1200);
}
