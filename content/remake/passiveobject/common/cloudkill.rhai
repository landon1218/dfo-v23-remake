// Poisonous smoke (48003). It lasts as long as its particles come out and touches each once a second; both are a guess.
fn start(me) { me.last(3000); me.burst("passiveobject/common/particle/poisongas.ptl", 0, 0, 0); }
fn tick(me) { if me.every(1000) { me.again(); } }
fn over(me) { if me.age >= 3000 { me.done(); } else { me.play("stand"); } }
