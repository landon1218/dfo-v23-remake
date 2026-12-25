// Frigid Chakra: imbues attacks with water and increases intelligence and casting speed. Replaces Passion Chakra.
// Columns: 0 duration ms, 1 int+, 2 cast speed+ (0.1%).
// Code: 00712390 state 0xe skill 0x30 ("PR_CHA_COLD", ChakraOfCalmness/Cast.ani).
fn start(me) {
    if !this.spell(me, 200) {
        me.wear("chakraofcalmness/cast", 1);
        me.sound("PR_CHA_COLD");
        return;
    }
    me.sound("CHAK_OUT_COOL");
    me.drop("chakraofcalmness/cast");
    me.unboost("chakraofpassion");
    me.drop("chakraofpassion/front1");
    me.drop("chakraofpassion/back1");
    me.linger(me.info(0));
}

fn buff_start(me) {
    for n in 2..=3 {
        me.effect("chakraofcalmness/front" + n, n);
        me.effect("chakraofcalmness/back" + n, -n);
    }
    me.wear("chakraofcalmness/front1", 1);
    me.wear("chakraofcalmness/back1", -1);
    me.boost("chakraofcalmness", me.info(0), #{ intelligence: me.info(1), cast_speed: me.info(2), weapon_element: 2 });
}

fn buff_end(me) {
    me.drop("chakraofcalmness/front1");
    me.drop("chakraofcalmness/back1");
    me.unboost("chakraofcalmness");
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("chakraofcalmness/cast"); }
