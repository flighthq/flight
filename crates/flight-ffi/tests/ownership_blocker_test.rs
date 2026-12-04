//! Every ownership-skipped public function names the owned inputs it waits on, so its residual row
//! says which producer would lower it.

use std::fs;
use std::path::Path;

#[test]
fn every_ownership_skip_names_the_carrier_it_waits_on() {
    let stats = fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_stats.txt")).unwrap();
    let skipped: Vec<&str> = stats
        .lines()
        .filter_map(|line| line.strip_prefix("  public skip: "))
        .filter_map(|rest| rest.split_once(": "))
        .filter(|(_, reason)| reason.starts_with("ownership_policy_skip("))
        .map(|(name, _)| name)
        .collect();
    assert!(!skipped.is_empty());
    for name in skipped {
        // An explicitly listed ownership policy carries its reason in OWNERSHIP_POLICY_SKIP_FNS.
        if name == "create_fanout_log_sink" {
            continue;
        }
        let prefix = format!("  ownership blocker: {name}: needs a producer of ");
        assert!(
            stats.lines().any(|line| line.starts_with(&prefix)),
            "{name} names no blocker"
        );
    }
}
