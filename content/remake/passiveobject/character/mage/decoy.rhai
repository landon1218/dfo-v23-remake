// Phase Shift Decoy (23001): stands briefly where the Mage warped from and vanishes.
fn start(me) {
    me.last(if this.life != () { this.life } else { 2000 });
}
