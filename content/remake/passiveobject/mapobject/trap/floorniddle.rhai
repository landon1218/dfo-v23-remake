// Spikes in the floor (1014). They prick whoever steps on them, and again once nobody stands there any more (a guess: its attack
// has a single picture that lasts, so it can hit once; pricking those who stay would hold them there for good).
fn tick(me) { if me.struck > 0 && this.upon(me, 45, 20).is_empty() { me.again(); } }
fn over(me) { }
