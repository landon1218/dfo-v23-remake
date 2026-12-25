// Revenge of Light thunderbolt (24012): strikes once with light magic and lightning shock status.
fn start(me) {
    me.sound("LIGH_LIGHTNING");
    me.strike(0);
    me.power(this.power);
    if this.lightning != () && this.lightning[0] > 0 {
        me.status("lightning", this.lightning);
    }
}
