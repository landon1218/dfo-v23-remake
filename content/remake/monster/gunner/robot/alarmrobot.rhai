// The Meta Cow's alarm robot (60011). `[int data]`: 0 how long it lasts, 1 how hard its blast is, 2 the level of a monster
// it calls. Once it sees someone it sounds its siren (`[etc motion]` 1 and 2), and three seconds later, as it says, its
// defense goes off. Which monster comes is not in its files: the call is left out, and the blast is the Ez-8's.
fn buff_tick(me) {
    if this.seen == () {
        if me.age > me.number(0) { me.fade(300); }
        let foe = me.target;
        if me.age < 500 || foe == () || abs(foe.x - me.x) > 300 || abs(foe.y - me.y) > 120 { return; }
        this.seen = me.age;
        me.play("etc", 1);
        me.wear(2, 1);
        me.sound("ROBOT_ALERT_LOOP");
        me.speak(1);
    }
    if me.age - this.seen < 3000 && me.alive || this.burst == true { return; }
    this.burst = true;
    me.make(22215, 0, 0, 30, #{ power: me.number(1) });
    me.burst("monster/gunner/robot/particle/ez8_boom.ptl", 0, 0, 20);
    me.sound("R_BOMB");
    me.fade(0);
}
