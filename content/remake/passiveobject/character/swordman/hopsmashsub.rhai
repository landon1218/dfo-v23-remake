fn start(me) {
    me.status("bleeding", this.blood);
    for n in 1..=2 { me.effect("hopsmashsubback" + n, n - 3); }
}
