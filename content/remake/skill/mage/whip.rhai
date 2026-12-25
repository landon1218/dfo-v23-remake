// Lasher (Whip): cracks a whip in front of the Summoner, dealing 1 damage and buffing summons & allies (move/attack
// speed, strength, intelligence) while damaging and extending hit stun on enemies.
// Columns: 0 duration, 1-2 summon move/atk (0.1%), 6-7 ally move/atk (0.1%), 8 enemy %, 9 enemy +, 10-11 summon str/int, 12 stun+.
// Mage etc motion 5 (Whip.ani), etc attack 6 (WhipToEnemy.atk).
fn start(me) {
    me.play("etc", 5);
    me.strike(6);
    me.percent(me.info(8));
    me.plus(me.info(9));
    me.effect("whiptomonsterswing", 1);
    me.sound("R_WZ_LESSON_START");
    me.sound("LESSON_START");
    this.cracked = false;
}

fn frame(me, n) {
    if this.cracked || n < 3 { return; }
    this.cracked = true;
    let ms = me.info(0);
    for ally in me.friends(40, 220, 90) {
        if ally.is_player {
            ally.boost("whip", ms, #{ move_speed: me.info(6), attack_speed: me.info(7) });
        } else {
            ally.boost("whip", ms, #{
                move_speed: me.info(1),
                attack_speed: me.info(2),
                strength: me.info(10),
                intelligence: me.info(11),
            });
        }
        ally.effect("whiptomonsterhit", 1);
    }
}
