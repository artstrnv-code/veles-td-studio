use pvz2_engine::{GameTick, resources::ResourceBank, timers::{TimerBank, TimerMode, duration_ticks}};

#[test]
fn independent_banks_and_keys() {
    let mut a = ResourceBank::default();
    let mut b = ResourceBank::default();
    a.define("energy", 20, 100).unwrap();
    b.define("energy", 5, 10).unwrap();
    a.define("gold", 7, 10).unwrap();
    assert!(a.spend("energy", 10).unwrap());
    assert_eq!(a.balance("gold").unwrap().amount, 7);
    assert_eq!(b.balance("energy").unwrap().amount, 5);
}
#[test]
fn bounds_and_invalid_resources() {
    let mut bank = ResourceBank::default();
    assert!(bank.define("", 0, 10).is_err());
    assert!(bank.define("a", 11, 10).is_err());
    bank.define("a", 9, 10).unwrap();
    assert!(bank.define("a", 0, 10).is_err());
    assert_eq!(bank.credit("a", u64::MAX).unwrap(), 1);
    assert!(!bank.spend("a", 11).unwrap());
    assert_eq!(bank.balance("a").unwrap().amount, 10);
    assert!(bank.credit("missing", 1).is_err());
}
#[test]
fn compound_cost_is_atomic_and_combines_duplicate_keys() {
    let mut bank = ResourceBank::default();
    bank.define("a", 10, 10).unwrap();
    bank.define("b", 5, 5).unwrap();
    assert!(!bank.spend_all(&[("a", 6), ("a", 5), ("b", 1)]).unwrap());
    assert_eq!(bank.balance("b").unwrap().amount, 5);
    assert!(bank.spend_all(&[("a", 1), ("missing", 1)]).is_err());
    assert!(bank.spend_all(&[("a", u64::MAX), ("a", 1)]).is_err());
    assert_eq!(bank.balance("a").unwrap().amount, 10);
    assert!(bank.spend_all(&[("a", 2), ("a", 3), ("b", 5)]).unwrap());
    assert_eq!(bank.balance("a").unwrap().amount, 5);
    assert_eq!(bank.balance("b").unwrap().amount, 0);
}
#[test]
fn exact_ticks_and_stable_order() {
    let mut timers = TimerBank::default();
    timers.start("z", 2, TimerMode::Repeat).unwrap();
    timers.start("a", 2, TimerMode::Once).unwrap();
    assert!(timers.tick().is_empty());
    assert_eq!(timers.tick(), vec![String::from("a"), String::from("z")]);
    assert!(timers.state("a").is_none());
    assert!(timers.tick().is_empty());
    assert_eq!(timers.tick(), vec![String::from("z")]);
}
#[test]
fn pause_restart_cancel() {
    let mut timers = TimerBank::default();
    timers.start("x", 2, TimerMode::Repeat).unwrap();
    timers.tick();
    assert!(timers.set_paused("x", true));
    assert!(timers.tick().is_empty());
    assert_eq!(timers.state("x").unwrap().remaining, 1);
    assert!(timers.restart("x"));
    assert!(timers.set_paused("x", false));
    assert!(timers.tick().is_empty());
    assert_eq!(timers.tick(), vec![String::from("x")]);
    assert!(timers.cancel("x"));
    assert!(!timers.cancel("x"));
    assert!(timers.tick().is_empty());
}
#[test]
fn duration_conversion_and_invalid_timers() {
    assert_eq!(duration_ticks(5., GameTick::Hz30).unwrap(), 150);
    assert_eq!(duration_ticks(5., GameTick::Hz60).unwrap(), 300);
    assert_eq!(duration_ticks(0.001, GameTick::Hz30).unwrap(), 1);
    for n in [0., -1., f64::NAN, f64::INFINITY, f64::MAX] {
        assert!(duration_ticks(n, GameTick::Hz30).is_err());
    }
    let mut timers = TimerBank::default();
    assert!(timers.start("x", 0, TimerMode::Once).is_err());
    assert!(timers.start("", 1, TimerMode::Once).is_err());
    timers.start("x", 1, TimerMode::Once).unwrap();
    assert!(timers.start("x", 2, TimerMode::Repeat).is_err());
    assert_eq!(timers.tick(), vec![String::from("x")]);
}
