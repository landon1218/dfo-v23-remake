// Platany (3001). Attack 1 gets ready for a tackle, whose motion and blow are attack 4's. `[int data]`: how fast it begins
// (0); below 40 percent of her health she loses so much of her defences and is so much faster (1 to 4); in the tackle the
// ground shakes from one frame (5) on each so many frames (6). At what health that is, and what attacks 2 and 3 throw (a
// rock from the ground where her target stands, 30068, and a blade of stone, 30026), is a guess.
fn buff_tick(me) {
    this.begins(me);
    if this.angry != true && me.hp < me.hp_max * 0.4 {
        this.angry = true;
        me.boost("anger", 0, #{
            equipment_physical_defense: `-${me.number(1)}%`, equipment_magical_defense: `-${me.number(2)}%`,
            attack_speed: `${me.number(3)}%`, move_speed: `${me.number(4)}%`,
        });
    }
    let n = me.attack_number;
    if n == 1 {
        if this.part == 0 && this.at(me, me.frames - 1) {
            this.part = 1;
            this.shaken = -1;
            me.play("attack", 4);
            me.strike_as("attack", 4);
            me.slide(me.number(0), 300);
        } else if this.part == 1 && me.frame != this.shaken && me.frame >= me.number(5) && (me.frame - me.number(5)) % me.number(6) == 0 {
            this.shaken = me.frame;
            me.shake(2, 200);
            if me.frame > me.number(5) { me.again(); }
        }
    } else if n == 2 && this.at(me, 2) {
        this.make_at_target(me, 30068, 400, #{});
    } else if n == 3 && this.at(me, 2) {
        me.fling("monster/new_golem/particle/stoneblade.ptl", 30026, 60, 1, 80);
    }
}
