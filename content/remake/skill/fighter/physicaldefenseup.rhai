// Iron Physique. Columns: 0 physical defense of gear, 1 vitality.
fn passive(me) { me.gift(#{ equipment_physical_defense: me.info(0), vitality: me.info(1) }); }
