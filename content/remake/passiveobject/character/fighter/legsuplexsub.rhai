// The shockwave of Air Steiner: round where a kick landed, or beside the one who was thrown.
fn start(me) {
    this.splash(me, 2);
    if this.kick == true { for i in 1..=2 { me.effect("legsuplexsubkick" + i, if i == 1 { 2 } else { -1 }); } }
    else { me.effect("legsuplexsubthrow", 2); }
}
