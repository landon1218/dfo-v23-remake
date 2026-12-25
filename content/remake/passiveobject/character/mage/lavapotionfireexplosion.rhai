// Lava Potion No. 9 blowing up (23045).
fn start(me) {
    this.own_fireworks(me, "lavapotionfireexplosionparticle");
    me.status("burn", this.burn);
}
