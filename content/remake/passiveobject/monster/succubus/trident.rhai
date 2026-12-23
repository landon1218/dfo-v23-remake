// Azuriness's trident (30516), down to where its target stood.
fn start(me) {
    me.gravity(0);
    me.move_at(500, 0, -60.0 * 500 / max(this.far, 100));
}
