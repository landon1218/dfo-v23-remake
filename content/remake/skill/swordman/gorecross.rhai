// Gore Cross: two cuts crosswise, and a cross of blood that flies off. With Vim and Vigor it costs blood and
// makes enemies bleed more often.
fn start(me) {
    me.play("etc", 25);
    me.stop();
    this.blow(me, 24, me.info(0) * this.frenzied(me, 13) / 100);
    me.effect("gorecross/slash1", 1);
    me.effect("gorecross/slash2", 2);
    me.sound("R_TSLASH");
    me.sound("SM_GORECROSS");
    if me.level_of("bloodyvigorous") > 0 { me.bleed(me.info(6)); }
}

fn frame(me, n) {
    if n == 6 {
        this.blow(me, 23, me.info(0) * this.frenzied(me, 13) / 100);
        me.sound("R_TSLASH");
    }
    if n == 8 {
        let blood = this.bleeding(me, 2);
        blood[0] += me.fixed_of("bloodyvigorous", 0) / 10;
        me.make(20028, 85, 1, 82, #{ percent: me.info(1) * this.frenzied(me, 13) / 100, blood: blood });
    }
}
