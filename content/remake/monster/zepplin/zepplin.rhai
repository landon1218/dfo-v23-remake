// Dorniar (280), a zeppelin: gets ready above its prey (`[etc motion]` 4), drops onto it (5, `[etc attack info]` 0) with a
// crash (6 under it and 7 over it), and rises again. His file has no other attack left. How often he does is a guess.
fn buff_tick(me) {
    if me.act_number != 4 {
        if this.part != 0 { this.part = 0; me.hover(true); }
        let foe = me.target;
        if foe != () && abs(foe.x - me.x) < 200 && abs(foe.y - me.y) < 60 && this.feels_like(me, 1500, 50) { me.act(4); }
        return;
    }
    if this.part == 0 {
        this.part = 1;
        let way = this.toward(me, 200.0);
        me.move_at(way[0] / 0.6, way[1] / 0.6, 0);
    } else if this.part == 1 && me.frame >= 5 {
        this.part = 2;
        me.hover(false);
        me.play("etc", 5);
        me.strike(0);
        me.move_at(0, 0, -500);
    } else if this.part == 2 && me.z <= 0 {
        this.part = 3;
        me.stop();
        me.effect("monster/zepplin/commonani/crashunder", -1);
        me.effect("monster/zepplin/commonani/crashover", 1);
        me.shake(5, 300);
    }
}
