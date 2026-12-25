// Summoner's Train (Follow Me): buffs the Summoner and her summons' defense and vitality; when she is struck,
// summons rally with boosted move/attack speed.
// Columns: 0 duration, 1 rally duration, 2-3 rally move/atk (0.1%), 4 how much readier to fight, 5 how much further they
// see, 6 how much oftener they strike (0.1%), 7-9 summon pdef/mdef/vit, 10-12 owner pdef/mdef/vit.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, 300) {
        me.effect("followmecast", 1);
        me.sound("R_WZ_FOLLOW_ME");
        return;
    }
    me.linger(me.info(0));
}

// Where the flag is: over her head, a guess.
fn flag(me) { -me.height - 12 }

fn buff_tick(me) { if me.after(300) { me.wear("followmeflag2", 1, 0, this.flag(me)); } }

fn buff_start(me) {
    let ms = me.info(0);
    me.effect("followmeflag1", 1, 0, this.flag(me));
    me.boost("followme_self", ms, #{
        equipment_physical_defense: me.info(10),
        equipment_magical_defense: me.info(11),
        vitality: me.info(12),
    });
    for sum in me.made(0) {
        if !sum.is_object {
            sum.boost("followme_sum", ms, #{
                equipment_physical_defense: me.info(7),
                equipment_magical_defense: me.info(8),
                vitality: me.info(9),
            });
        }
    }
}

fn buff_hurt(me, foe, amount) {
    for sum in me.made(0) {
        if !sum.is_object {
            sum.boost("followme_rally", me.info(1), #{
                move_speed: this.share(me.info(2) / 10), attack_speed: this.share(me.info(3) / 10),
                warlike: me.info(4) + me.info(6) / 10, sight: me.info(5),
            });
            if foe != () { foe.provoke(sum, 300); }
        }
    }
}

fn buff_end(me) {
    me.unboost("followme_self");
    me.drop("followmeflag2");
    me.effect("followmeflag3", 1);
}
fn over(me) { this.after_cast(me); }
