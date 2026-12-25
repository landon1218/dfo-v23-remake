// The explosion of fire that a spirit leaves when it is given up (30550), or that a higher one brings about.
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/monster/spirit/particle/fireexplosionparticle" + n + ".ptl", 0, 0, 0); }
    if this.brings != () { me.status("burn", this.brings); }
}
