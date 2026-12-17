// Mind Snap!: blows taken make clever and bring mana back faster, up to three times over.
fn buff_hurt(me, foe, amount) {
    this.n = ((this.n ?? 0) + 1) % me.fixed(0);
    me.boost("mind snap " + this.n, me.info(1), #{ intelligence: me.info(0) });
    this.m = ((this.m ?? 0) + 1) % me.fixed(1);
    me.boost("mana snap " + this.m, me.info(3), #{ mp_regen_speed: me.info(2) });
}
