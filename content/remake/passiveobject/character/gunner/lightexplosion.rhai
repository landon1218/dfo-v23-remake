// A burst of light (22208).
fn start(me) {
    this.fireworks(me, "light");
    me.sound("BOMB_EXPLOSION");
    if this.lightning != () { me.status("lightning", this.lightning); }
}
