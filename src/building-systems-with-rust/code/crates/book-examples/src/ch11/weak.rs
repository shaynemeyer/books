//! Section 11.4: reference cycles, and `Weak` to break them.
//!
//! A `Weak` doesn't lead to the value by itself:
//!
//! ```compile_fail,E0609
//! use std::rc::{Rc, Weak};
//! struct Group {
//!     name: String,
//! }
//! let alerts = Rc::new(Group { name: String::from("alerts") });
//! let group: Weak<Group> = Rc::downgrade(&alerts);
//! let name = group.name.clone();
//! ```

use super::shared::Filter;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// The first try: each member owns its group, and the group owns its members.
pub mod cycle {
    use super::Filter;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// A named set of filters, such as all the alerts.
    pub struct Group {
        pub name: String,
        pub members: RefCell<Vec<Rc<Member>>>,
    }

    /// A filter that belongs to a group, and owns it.
    pub struct Member {
        pub name: String,
        pub filter: Rc<Filter>,
        pub group: Rc<Group>,
    }
}

/// A named set of filters, such as all the alerts.
pub struct Group {
    pub name: String,
    pub members: RefCell<Vec<Rc<Member>>>,
}

/// A filter that belongs to a group, without owning it.
pub struct Member {
    pub name: String,
    pub filter: Rc<Filter>,
    pub group: Weak<Group>,
}

impl Member {
    /// Describes `line` if it passes, with the names of the group and the member.
    pub fn alert(&self, line: &str) -> Option<String> {
        if !self.filter.matches(line) {
            return None;
        }
        let group = match self.group.upgrade() {
            Some(group) => group.name.clone(),
            None => String::from("no group"),
        };
        Some(format!("[{group}/{}] {line}", self.name))
    }
}

/// Makes an empty group.
pub fn group(name: &str) -> Rc<Group> {
    Rc::new(Group {
        name: String::from(name),
        members: RefCell::new(Vec::new()),
    })
}

/// Adds a member to `group`, which holds it, and returns another owner of it.
pub fn join(group: &Rc<Group>, name: &str, filter: Rc<Filter>) -> Rc<Member> {
    let member = Rc::new(Member {
        name: String::from(name),
        filter,
        group: Rc::downgrade(group),
    });
    group.members.borrow_mut().push(Rc::clone(&member));
    member
}

#[cfg(test)]
mod tests {
    use super::super::shared::word;
    use super::*;
    use std::mem::size_of;

    #[test]
    fn a_cycle_is_never_freed() {
        let alerts = Rc::new(cycle::Group {
            name: String::from("alerts"),
            members: RefCell::new(Vec::new()),
        });
        let disk = Rc::new(cycle::Member {
            name: String::from("disk"),
            filter: word("disk full"),
            group: Rc::clone(&alerts),
        });
        alerts.members.borrow_mut().push(Rc::clone(&disk));
        assert_eq!(Rc::strong_count(&alerts), 2);
        assert_eq!(Rc::strong_count(&disk), 2);
        assert_eq!(disk.group.name, "alerts");
        assert_eq!(alerts.members.borrow()[0].name, "disk");
        assert!(disk.filter.matches("error: disk full"));

        let watch_alerts = Rc::downgrade(&alerts);
        let watch_disk = Rc::downgrade(&disk);
        drop(alerts);
        drop(disk);
        assert_eq!(watch_alerts.strong_count(), 1);
        assert_eq!(watch_disk.strong_count(), 1);
        assert!(watch_alerts.upgrade().is_some());
    }

    #[test]
    fn weak_breaks_the_cycle() {
        let alerts = group("alerts");
        let disk = join(&alerts, "disk", word("disk full"));
        assert_eq!(Rc::strong_count(&alerts), 1);
        assert_eq!(Rc::weak_count(&alerts), 1);
        assert_eq!(Rc::strong_count(&disk), 2);
        assert_eq!(Rc::weak_count(&disk), 0);
        assert_eq!(
            disk.alert("error: disk full").as_deref(),
            Some("[alerts/disk] error: disk full")
        );
        assert_eq!(disk.alert("info: started"), None);

        let watch_disk = Rc::downgrade(&disk);
        drop(disk);
        drop(alerts);
        assert!(watch_disk.upgrade().is_none());
    }

    #[test]
    fn a_member_outlives_its_group() {
        let alerts = group("alerts");
        let disk = join(&alerts, "disk", word("disk full"));
        drop(alerts);
        assert_eq!(
            disk.alert("error: disk full").as_deref(),
            Some("[no group/disk] error: disk full")
        );
        assert_eq!(disk.group.strong_count(), 0);
        assert_eq!(disk.group.weak_count(), 0);
        assert_eq!(Rc::strong_count(&disk), 1);
    }

    #[test]
    fn an_upgrade_keeps_the_value_while_it_lives() {
        let alerts = group("alerts");
        let disk = join(&alerts, "disk", word("disk full"));
        let held = disk.group.upgrade().unwrap();
        drop(alerts);
        assert_eq!(held.name, "alerts");
        assert_eq!(disk.group.strong_count(), 1);
        drop(held);
        assert!(disk.group.upgrade().is_none());
    }

    #[test]
    fn an_empty_weak_never_upgrades() {
        let empty: Weak<Group> = Weak::new();
        assert!(empty.upgrade().is_none());
        assert_eq!(empty.strong_count(), 0);
    }

    #[test]
    fn new_cyclic_gives_a_value_a_weak_to_itself() {
        struct Node {
            me: Weak<Node>,
        }
        let node = Rc::new_cyclic(|me| Node { me: me.clone() });
        assert!(Rc::ptr_eq(&node.me.upgrade().unwrap(), &node));
        assert_eq!(Rc::strong_count(&node), 1);
        assert_eq!(Rc::weak_count(&node), 1);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes_on_64_bit_targets() {
        assert_eq!(size_of::<Weak<Group>>(), 8);
        assert_eq!(size_of::<Rc<Group>>(), 8);
    }
}
