use super::*;

const MINUTE: i64 = 60_000;

#[test]
fn stall_between_elapsed_and_wall_does_not_expire_a_live_message() {
    let mut f = F::new(10_000, T0, DAY);
    let mut s = f.serving();
    f.submit(&mut s).unwrap();
    drop(s);
    f.host.advance(DAY - 15 * MINUTE);
    f.new_process();

    let host = f.host.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == "startup.after_r1a" {
            host.stall_after_elapsed(10 * MINUTE);
        }
        Act::Go
    })));
    let result = f.startup();
    crash::set_hook(None);
    result.unwrap();

    assert_eq!(f.m.relay_time().unwrap(), f.host.wall());
    let mut s = f.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn forward_step_after_tick_sample_is_counted_on_adoption() {
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    let host = f.host.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == "mutable.devices.phase1" {
            host.step_wall(T0 + HOUR);
        } else if point == "final.before_commit" {
            host.step_wall(T0);
        }
        Act::Go
    })));
    let result = f.tick();
    crash::set_hook(None);
    result.unwrap();

    assert_eq!(f.record().hw.3, T0 + HOUR);
    assert_eq!(f.record().anomalies, before.anomalies + 1);
}

#[test]
fn forward_step_visible_to_tick_is_counted_once() {
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.step_wall(T0 + HOUR);
    f.tick().unwrap();
    assert_eq!(f.record().hw.3, T0 + HOUR);
    assert_eq!(f.record().anomalies, before.anomalies + 1);
    f.tick().unwrap();
    assert_eq!(f.record().anomalies, before.anomalies + 1);
}

#[test]
fn same_boot_startup_counts_its_adopted_step() {
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.step_wall(T0 + HOUR);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.record().hw.3, T0 + HOUR);
    assert_eq!(f.record().anomalies, before.anomalies + 1);
}

#[test]
fn cross_boot_anomaly_survives_interruption_after_baseline_commit() {
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.reboot([0x42; 16], MINUTE, T0);
    f.new_process();

    crash::set_hook(Some(Box::new(|point| {
        if point == "r1b.after_baseline" {
            Act::Fail
        } else {
            Act::Go
        }
    })));
    let interrupted = f.startup();
    crash::set_hook(None);
    assert!(interrupted.is_err());
    assert_eq!(f.record().hw.3, T0 + MINUTE);
    assert_eq!(f.record().anomalies, before.anomalies + 1);

    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.record().anomalies, before.anomalies + 1);
    assert_eq!(f.record().missed, before.missed + 1);
}

#[test]
fn long_downtime_does_not_budget_moves_for_unassigned_windows() {
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.reboot([0x42; 16], MINUTE, T0 + 365 * DAY);
    f.new_process();
    f.startup().unwrap();
    assert!(f.m.healthy());
    assert_eq!(f.record().seq, before.seq + 1);
}
