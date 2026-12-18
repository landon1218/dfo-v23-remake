// Elemental Mastery: Fire. The Elementalist's own spells of this element cost less mana and, through `mastered` in
// common.rhai, do more damage. Columns: 0 less mana, 1 more damage, both in percent, 2 her own resistance.
const USE = ["cheaper launchjol", "cheaper halloweenbuster", "cheaper flamestrike"];

fn passive(me) { me.gift(#{ fire_resistance: me.info(2) }); }
