// Light Affinity: light hurts less, darkness more.
fn passive(me) { me.gift(#{ light_resistance: me.fixed(0), dark_resistance: me.fixed(1) }); }
