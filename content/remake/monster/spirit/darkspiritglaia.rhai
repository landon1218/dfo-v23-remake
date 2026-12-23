// Glaia (50098). Attack 2 gets ready for a dash (3), which ends at whom it reaches: then it rears up (4), falls upon them
// (5) and draws back (6). `[int data]`: how fast it dashes and for how long, and how long it then goes on striking and how
// often. That it gives up a dash that reaches no one is a guess.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 2 { return; }
    let last = me.frame >= me.frames - 1;
    if this.part == 0 && last {
        this.go_to(me, 1, 3);
        me.disarm();
    } else if this.part == 1 {
        me.slide(me.number(0), 0);
        let foe = me.target;
        if foe != () && abs(foe.x - me.x) < 60 && abs(foe.y - me.y) < 25 { me.stop(); this.go_to(me, 2, 4); me.disarm(); }
        else if this.time > me.number(1) || me.blocked { me.stop(); me.done(); }
    } else if this.part == 2 && last {
        this.go_to(me, 3, 5);
        me.strike_as("attack", 5);
    } else if this.part == 3 {
        if (this.time / me.number(3)).floor() > ((this.time - 1000.0 / 60) / me.number(3)).floor() { me.again(); }
        if this.time > me.number(2) { this.go_to(me, 4, 6); me.disarm(); }
    }
}
fn go_to(me, part, motion) { this.part = part; this.time = 0.0; me.play("attack", motion); }
