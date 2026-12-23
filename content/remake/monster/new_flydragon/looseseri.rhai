// Looseseri (51). Its attack 1 is the same bite as 0, whose blow it uses.
fn buff_tick(me) { if this.begins(me) && me.attack_number == 1 { me.strike_as("attack", 0); } }
