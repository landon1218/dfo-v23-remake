// The cursed spider (1092). `[int data]`: of its webs 40 percent are poisonous, 30 turn to stone and the others hold.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 1 { return; }
    if this.at(me, 0) { me.effect("monster/spider/cursedspiderani/ef_spitout", 1); }
    if !this.at(me, 2) { return; }
    let luck = me.pick(100);
    let web = if luck < me.number(2) { 30017 } else if luck < me.number(2) + me.number(3) { 30101 } else { 30016 };
    me.fling("monster/spider/particle/web.ptl", web, 60, 1, 25);
}
