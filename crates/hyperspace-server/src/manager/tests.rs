use super::*;

#[test]
fn names_cannot_leave_the_data_directory() {
    assert!(check_name("alice_my docs-1.0").is_ok());
    for bad in ["", "a_x/../b_y", "a_\\b", "..", "a_b:c", "a_\n"] {
        assert!(check_name(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn test_logical_clock() {
    let mut state = ClusterState::new();
    assert_eq!(state.logical_clock, 0);

    // Tick
    let t1 = state.tick();
    assert_eq!(t1, 1);
    assert_eq!(state.logical_clock, 1);

    // Merge (no change)
    state.merge(0);
    assert_eq!(state.logical_clock, 2); // merge behaves as event (+1)

    // Merge (remote is ahead)
    state.merge(10);
    assert_eq!(state.logical_clock, 11); // max(2, 10) + 1 = 11
}

#[test]
fn test_qps_computation() {
    assert!(CollectionManager::compute_qps(0, 1.0).abs() < 1e-6);
    assert!(CollectionManager::compute_qps(100, 0.0).abs() < 1e-6);
    assert!((CollectionManager::compute_qps(250, 2.5) - 100.0).abs() < 1e-6);
}
