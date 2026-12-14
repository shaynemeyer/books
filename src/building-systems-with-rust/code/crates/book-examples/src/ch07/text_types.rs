//! Section 7.1: string literals, `&str` and `String`.
//!
//! A variable can't hold a plain `str`, because its size isn't known:
//!
//! ```compile_fail,E0277
//! let name: str = *"app.log";
//! ```
//!
//! A literal is a `&str`, not a `String`:
//!
//! ```compile_fail,E0308
//! let name: String = "app.log";
//! ```
//!
//! Text can't be added to a `&str`:
//!
//! ```compile_fail,E0599
//! let name = "app.log";
//! name.push_str(".old");
//! ```
//!
//! `+` needs a `String` on the left:
//!
//! ```compile_fail,E0369
//! let folder = "logs";
//! let path = folder + "/app.log";
//! ```
//!
//! It takes over that `String`:
//!
//! ```compile_fail,E0382
//! let folder = String::from("logs");
//! let path = folder + "/app.log";
//! println!("{folder} {path}");
//! ```
//!
//! What's on the right has to be borrowed:
//!
//! ```compile_fail,E0308
//! let folder = String::from("logs/");
//! let name = String::from("app.log");
//! let path = folder + name;
//! ```
//!
//! A literal can't be a pattern for a `String`:
//!
//! ```compile_fail,E0308
//! let level = String::from("ERROR");
//! match level {
//!     "ERROR" => println!("look at this"),
//!     _ => println!("carry on"),
//! }
//! ```

/// Returns the name for a backup of the file `name`.
pub fn backup_name(name: &str) -> String {
    let mut backup = String::from(name);
    backup.push_str(".old");
    backup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parameter_of_type_str_accepts_both() {
        let literal = "app.log";
        let owned = String::from("db.log");
        assert_eq!(backup_name(literal), "app.log.old");
        assert_eq!(backup_name(&owned), "db.log.old");
        assert_eq!(owned, "db.log");
    }

    #[test]
    fn borrowing_a_string_does_not_copy_its_text() {
        let literal = "app.log";
        let owned = String::from(literal);
        let borrowed: &str = &owned;
        assert_eq!(borrowed.as_ptr(), owned.as_ptr());
        assert_ne!(literal.as_ptr(), owned.as_ptr());
        assert_eq!(literal, owned);
    }

    #[test]
    fn sizes_do_not_depend_on_the_text() {
        let word = size_of::<usize>();
        assert_eq!(size_of::<&str>(), 2 * word);
        assert_eq!(size_of::<String>(), 3 * word);
        assert_eq!(size_of::<&String>(), word);
    }

    #[test]
    fn ways_to_make_a_string_agree() {
        let name = "app.log";
        assert_eq!(String::from(name), name.to_string());
        assert_eq!(String::from(name), name.to_owned());
    }

    #[test]
    fn ways_to_join_text_agree() {
        let folder = String::from("logs");
        let name = String::from("app.log");
        assert_eq!(format!("{folder}/{name}"), "logs/app.log");
        assert_eq!(folder + "/" + &name, "logs/app.log");
    }

    #[test]
    fn a_string_is_matched_as_str() {
        let level = String::from("ERROR");
        let advice = match level.as_str() {
            "ERROR" => "look at this",
            _ => "carry on",
        };
        assert_eq!(advice, "look at this");
    }

    #[test]
    fn literals_can_be_written_in_several_ways() {
        assert_eq!(r"C:\logs\app.log", "C:\\logs\\app.log");
        assert_eq!(r#"level="ERROR""#, "level=\"ERROR\"");
        let help = "textkit counts lines \
                    and bytes";
        assert_eq!(help, "textkit counts lines and bytes");
        let usage = "stats
  search";
        assert_eq!(usage, "stats\n  search");
    }
}
