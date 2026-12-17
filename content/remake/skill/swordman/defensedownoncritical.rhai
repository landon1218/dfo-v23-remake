// Iron Strike: every critical hit wears the enemy's defense down, up to five times over.
fn buff_hit(me, foe) {
    if !me.struck_hard { return; }
    this.n = ((this.n ?? 0) + 1) % me.fixed(0);
    foe.boost("iron strike " + this.n, me.fixed(1), #{ equipment_physical_defense: -me.info(0) });
}
