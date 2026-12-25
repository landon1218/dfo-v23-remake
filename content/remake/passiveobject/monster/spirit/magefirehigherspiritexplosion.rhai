// The explosion that the Summoner's higher spirit of fire brings about (30563).
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/monster/spirit/particle/magefirehigherspiritexplosion" + n + ".ptl", 0, 0, 0); }
    if this.burns != () { me.status("burn", this.burns); }
}
