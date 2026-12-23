// A nest of spiders (819) hatches when somebody comes near. That one Marpissa (420) comes out is a guess.
const USE = "own pictures";
fn start(me) { if me.stage > 0 { me.play("etc", me.stage - 1); } }
fn tick(me) { if me.stage == 0 && !me.foes(150, 150, 80).filter(|f| f.is_player).is_empty() { me.enter(1); } }
fn over(me) {
    if me.stage != 1 { return; }
    me.summon(420, me.char_level, 0, 25, 0);
    me.enter(2);
}
