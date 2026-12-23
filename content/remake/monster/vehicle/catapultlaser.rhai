// The Laser Cannon (273): a beam (30015), or a stronger one after two seconds (30036).
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 4 && this.at(me, 0) { me.effect("monster/vehicle/lasercataani/chargedlaserfireeffect", 1); }
    if n >= 3 && this.at(me, 2) { me.make(if n == 3 { 30015 } else { 30036 }, 75, 1, 45); }
}
