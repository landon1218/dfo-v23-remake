// Pole Master's Expertise: the Battle Mage's own chain of basic attacks (see [battle] in class/mage.cls). Fixed: 0 how
// much faster she is across in a jump, 1 how much higher she jumps.
fn passive(me) { me.gift(#{ jump_power: me.fixed(1) }); }
