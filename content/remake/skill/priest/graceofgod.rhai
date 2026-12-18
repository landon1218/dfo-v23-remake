// Grace of God: increases resistance to all abnormal statuses by fixed(0) (10).
fn passive(me) {
    me.gift(#{ all_active_status_resistance: me.fixed(0) });
}
