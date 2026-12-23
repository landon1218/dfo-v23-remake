// The undead GBL priest (1041) calls those below (attack 0, which its own table never chooses). `[int data]`: how many kinds, for
// each its number and how many come, how many times, how often it thinks of it, and with what chance.
fn buff_tick(me) { this.begins(me); this.call_others(me); }
