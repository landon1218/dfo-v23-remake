// The zealots' bell (1026). `[int data]` 7: after how many blows it breaks. What its ringing does to zealots is not known.
fn start(me) { this.endure(me); this.blows = 0; me.wear(2, -1); }

fn hurt(me, foe, amount) {
    this.endure(me);
    if this.blows >= me.number(7) { return; }
    this.blows += 1;
    if this.blows >= me.number(7) {
        me.sound("BREAK_BELL");
        me.burst("passiveobject/mapobject/trap/particle/belldestroy.ptl", 0, 0, 0);
        me.play("etc", 5);
        me.invincible(100000000);
    } else {
        me.sound("HIT_BELL");
        me.play("etc", 3);
        me.effect(4, 1);
    }
}

fn over(me) { if this.blows < me.number(7) { me.play("stand"); } }
