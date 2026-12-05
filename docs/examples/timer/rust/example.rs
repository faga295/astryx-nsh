use astryx_nsh::TimerFormat;
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let started = nsh_core::time::unix_ms() - 95_000.;
    view()
        .gap(px(8.))
        .child(
            astryx_nsh::timer()
                .start_time(Some(started))
                .format(TimerFormat::Elapsed),
        )
        .child(
            astryx_nsh::timer()
                .start_time(Some(started))
                .format(TimerFormat::Clock),
        )
}
