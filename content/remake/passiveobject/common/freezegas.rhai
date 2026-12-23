// Gas (48023). It lasts as long as poisonous smoke does.
fn start(me) { me.last(3000); me.burst("passiveobject/common/particle/freezegas.ptl", 0, 0, 0); }
fn tick(me) { if me.every(1000) { me.again(); } }
fn over(me) { if me.age >= 3000 { me.done(); } else { me.play("stand"); } }
