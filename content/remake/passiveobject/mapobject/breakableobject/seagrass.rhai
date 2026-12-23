// Sea grass (258) in one of three heights. `[int data]`: where its pieces fly from, and whether only blows that draw blood cut it.
// Its stone stays.
fn start(me) {
    this.endure(me);
    me.wear(2, -1);
    let n = me.pick(3);
    if n > 0 { me.play("etc", n - 1); }
    me.wear(3 + n, 1);
    this.n = n;
}

fn hurt(me, foe, amount) {
    this.endure(me);
    if this.cut == true || me.number(1) == 1 && !me.bled { return; }
    this.cut = true;
    me.sound("GRASS_HASH");
    me.burst("passiveobject/mapobject/breakableobject/particle/seagrassdestroy.ptl", 0, 0, me.number(0));
    me.drop(3 + this.n);
    me.drop(2);
    me.play("etc", 2);
    me.clear_the_way();
    me.invincible(100000000);
}

fn over(me) { }
