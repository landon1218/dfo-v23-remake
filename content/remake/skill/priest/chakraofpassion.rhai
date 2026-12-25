// Passion Chakra: imbues attacks with fire and increases strength and hit rate. Replaces Frigid Chakra.
// Columns: 0 duration ms, 1 str+, 2 hit rate+ (0.1%), 3 extra hit stun %.
// Code: 00712390 state 0xe skill 0x2f ("PR_CHA_HOT", ChakraOfPassion/Cast.ani).
fn start(me) {
    if !this.spell(me, 200) {
        me.wear("chakraofpassion/cast", 1);
        me.sound("PR_CHA_HOT");
        return;
    }
    me.sound("CHAK_OUT_HOT");
    me.drop("chakraofpassion/cast");
    me.unboost("chakraofcalmness");
    me.drop("chakraofcalmness/front1");
    me.drop("chakraofcalmness/back1");
    me.linger(me.info(0));
}

fn buff_start(me) {
    for n in 2..=3 {
        me.effect("chakraofpassion/front" + n, n);
        me.effect("chakraofpassion/back" + n, -n);
    }
    me.wear("chakraofpassion/front1", 1);
    me.wear("chakraofpassion/back1", -1);
    me.boost("chakraofpassion", me.info(0), #{ strength: me.info(1), hit_rate: me.info(2), stun_given: me.info(3), weapon_element: 1 });
}

fn buff_end(me) {
    me.drop("chakraofpassion/front1");
    me.drop("chakraofpassion/back1");
    me.unboost("chakraofpassion");
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("chakraofpassion/cast"); }
