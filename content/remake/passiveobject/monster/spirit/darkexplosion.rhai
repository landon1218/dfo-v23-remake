// The explosion of the dark that a spirit leaves when it is given up (30551), or that a higher one brings about.
fn start(me) {
    for n in 1..=4 { me.burst("passiveobject/monster/spirit/particle/darkexplosionparticle" + n + ".ptl", 0, 0, 0); }
    if this.brings != () { me.status("curse", this.brings); }
}
