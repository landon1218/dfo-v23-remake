// White dragon's heads (1038, 1042, 1046) spit balls of energy. `[int data]`: strength, when it breaks, and where its mouth is.
// How often is a guess.
fn start(me) { this.turn(me); }
fn tick(me) {
    if me.worn > 0 || !me.every(this.soon(me, 3000)) { return; }
    let up = me.index == 1046;
    let path = "passiveobject/mapobject/trap/particle/dragonheadenergyball" + if up { "vertical.ptl" } else { ".ptl" };
    me.fling(path, if up { 30083 } else { 30082 }, if up { 0 } else { me.number(9) }, 1, me.number(10));
}
fn over(me) { }
