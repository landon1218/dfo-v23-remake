// Goblin Mines (50001 to 50004). `[int data]`: what they turn into and how strong that is.
fn start(me) { me.disarm(); }
fn tick(me) { this.watch(me); }
fn over(me) { this.turn_into(me, me.number(0), #{ power: me.number(1) }); me.done(); }
