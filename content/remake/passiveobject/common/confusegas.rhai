// Gas (48021). It lasts as long as poisonous smoke does, and gets everyone once: many clouds that struck again and again
// would never let anybody through a field of flowers.
fn start(me) { me.last(3000); me.burst("passiveobject/common/particle/confusegas.ptl", 0, 0, 0); }
fn over(me) { if me.age >= 3000 { me.done(); } else { me.play("stand"); } }
