use std::collections::BTreeMap;

use kit::{BoundedMap, BoundedString, BoundedVec, LimitExceeded};

/// covers: KIT-001
#[test]
fn bounded_string_accepts_at_limit_and_refuses_past_limit() {
    let at_limit = BoundedString::<4>::parse("abcd".to_owned());
    assert_eq!(at_limit.as_ref().map(BoundedString::as_str), Ok("abcd"));

    let past_limit = BoundedString::<4>::parse("abcde".to_owned());
    assert_eq!(
        past_limit,
        Err(LimitExceeded::TooLong { max: 4, actual: 5 })
    );
}

/// covers: KIT-002
#[test]
fn bounded_vec_accepts_at_limit_and_refuses_past_limit() {
    let at_limit = BoundedVec::<u32, 3>::parse(vec![1, 2, 3]);
    assert_eq!(at_limit.as_ref().map(BoundedVec::len), Ok(3));

    let past_limit = BoundedVec::<u32, 3>::parse(vec![1, 2, 3, 4]);
    assert_eq!(
        past_limit,
        Err(LimitExceeded::TooLong { max: 3, actual: 4 })
    );
}

/// covers: KIT-003
#[test]
fn bounded_map_accepts_at_limit_and_preserves_sorted_order() {
    let mut raw = BTreeMap::new();
    raw.insert("b", 2_u32);
    raw.insert("a", 1_u32);
    let map = BoundedMap::<&str, u32, 2>::parse(raw).expect("within limit");
    let keys: Vec<&&str> = map.iter().map(|(k, _)| k).collect();
    assert_eq!(keys, vec![&"a", &"b"]);

    let mut over = BTreeMap::new();
    over.insert("a", 1_u32);
    over.insert("b", 2_u32);
    over.insert("c", 3_u32);
    assert_eq!(
        BoundedMap::<&str, u32, 2>::parse(over),
        Err(LimitExceeded::TooLong { max: 2, actual: 3 })
    );
}
