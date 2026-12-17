// Hostility Detection: hard to blind and to hit from behind; armor lasts longer.
fn passive(me) { me.gift(#{ blind_resistance: me.fixed(0), evasion_behind: me.fixed(1), armor_care: me.fixed(2) }); }
