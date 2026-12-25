// The undead GBL zealot (1040) calls those below (attack 0, which its own table never chooses). `[int data]`: how many kinds, for
// each its number and how many come, how many times, how often it thinks of it, and with what chance;
// then how many levels it loses once whoever called it has fallen.
fn buff_tick(me) { this.begins(me); this.mourn(me, me.number(8)); this.call_others(me); }
