mod common;
use std::cell::Cell;

use common::*;
use thin_cell::unsync::*;

testcases!();

#[cfg(feature = "weak")]
#[test]
fn test_weak_unsized_trait_object() {
    let cell = unsafe { ThinCell::<dyn Greeter>::new_unsize(Robot { id: 1 }, |p| p as _) };
    let weak = cell.downgrade();

    {
        let upgraded = weak.upgrade().unwrap();
        upgraded.borrow().set_id(2);
        upgraded.borrow().greet();
    }

    drop(cell);
    assert!(weak.upgrade().is_none());
    drop(weak);
}
