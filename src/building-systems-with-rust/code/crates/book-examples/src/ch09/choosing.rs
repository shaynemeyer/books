//! Section 9.9: choosing the right collection.

use std::collections::{BTreeMap, HashMap, HashSet};

/// Splits a line such as `10:15 ana /home` into time, user and path.
pub fn parse(line: &str) -> Option<(&str, &str, &str)> {
    let mut words = line.split_whitespace();
    Some((words.next()?, words.next()?, words.next()?))
}

/// Three answers about one log, each in the collection that suits it.
#[derive(Debug, Default)]
pub struct Report<'a> {
    pub per_hour: BTreeMap<&'a str, u32>,
    pub paths: HashMap<&'a str, Vec<&'a str>>,
    pub users: Vec<&'a str>,
}

pub fn report(log: &str) -> Report<'_> {
    let mut report = Report::default();
    let mut seen = HashSet::new();
    for (time, user, path) in log.lines().filter_map(parse) {
        *report.per_hour.entry(&time[..2]).or_insert(0) += 1;
        report.paths.entry(user).or_default().push(path);
        if seen.insert(user) {
            report.users.push(user);
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "10:15 cem /home\n09:40 ana /search\n10:20 cem /search\n09:55 ben /home";

    #[test]
    fn each_question_gets_its_own_collection() {
        let report = report(LOG);
        assert!(report.per_hour.into_iter().eq([("09", 2), ("10", 2)]));
        assert_eq!(report.paths["cem"], ["/home", "/search"]);
        assert_eq!(report.users, ["cem", "ana", "ben"]);
    }

    #[test]
    fn a_short_line_is_left_out() {
        assert_eq!(parse("10:15 cem"), None);
    }
}
