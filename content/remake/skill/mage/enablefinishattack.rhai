// Pole Master's Expertise: the Battle Mage's own chain of basic attacks (remake/form/polemaster.etc), and no falling
// over when a running attack meets nobody. Fixed: 0 how much faster she is across in a jump, 1 how much higher she jumps.
fn passive(me) { me.gift(#{ jump_power: me.fixed(1) }); }

fn buff_tick(me) {
    if this.on == true { return; }
    this.on = true;
    me.take_form("polemaster");
}
