// Land Runner of Mech Drop (60017) that gives mana to everyone of its side around it when it goes off. How far that
// reaches is a guess.
fn buff_start(me) { me.play("etc", 3); }

fn buff_tick(me) {
    if !this.robot_is_due(me, 5000, 430) || this.burst == true { return; }
    this.burst = true;
    let m = me.master;
    if m != () {
        for friend in me.friends_round(200) {
            friend.restore(m.info_of("mechadrop", 14));
            friend.effect("monster/gunner/robot/healrx78_ani/heal", 1);
        }
    }
    me.burst("monster/gunner/robot/particle/rx78_boom.ptl", 0, 0, 20);
    me.fade(0);
}
