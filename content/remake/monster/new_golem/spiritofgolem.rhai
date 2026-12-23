// The Spirit of Golem (77). Attack 1 gets ready for a dash (`[etc motion]` 0, `[etc attack info]` 0). `[int data]`: how far
// it goes, how fast it begins and by how much it slows down.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 1 { return; }
    if this.part == 0 && this.at(me, me.frames - 1) {
        this.part = 1;
        this.from = me.x;
        me.play("etc", 0);
        me.strike(0);
        me.slide(me.number(1), me.number(2));
    } else if this.part == 1 && (abs(me.x - this.from) >= me.number(0) || me.blocked || me.speed < 20) {
        this.part = 2;
        me.stop();
        me.done();
    }
}
