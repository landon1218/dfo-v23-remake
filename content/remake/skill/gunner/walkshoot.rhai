// Moving Shot (Walk Shoot): draws both guns and fires rapidly while walking freely; press attack/skill to fire.
// Columns: 0 percent, 1 move speed+ (0.1%), 2 max duration, 3-7 shot count by weapon.
// Gunner etc motions 25..33.
const USE = ["again"];

fn start(me) {
    me.play("etc", 25);
    let w = if me.weapon >= 0 && me.weapon <= 4 { me.weapon.to_int() } else { 0 };
    this.left = max(8, me.info(3 + w));
    this.next = 0.0;
    me.steer(143 * (1 + me.info(1) / 1000), 114 * (1 + me.info(1) / 1000));
    me.last(min(me.info(2), 6000));
    me.cool();
}

fn tick(me) {
    if me.pressed("jump") { return me.done(); }
    if (me.holds("attack") || me.holds("skill") || me.pressed("attack") || me.pressed("skill")) && me.age >= this.next {
        this.left -= 1;
        this.next = me.age + 140;
        me.play("etc", if this.left % 2 == 0 { 28 } else { 31 });
        me.shoot("level", #{ percent: me.info(0), hand: this.left % 2 == 0 });
        if this.left <= 0 { me.done(); }
    }
}

fn over(me) { me.done(); }
