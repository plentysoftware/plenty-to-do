//! Who can do what with a list (0.20.4's `TodoSync.canChange` and `canShare`, on the shared `Sharing` rules):
//! view-only lists can't be changed anywhere, only a list's owner (the household's: its admins) says who it's
//! shared with or deletes it.
//!
//! [`Share`] reads a `share` value as the server and every Plenty app do (`private`, `household`,
//! `household:view`, `household:view;<id>=edit`, `people:<id>=edit,<id>=view`). Plenty Core's `plenty-model`
//! reads them too; this small copy keeps the engine free of Plenty Core, and its tests are the same cases.

use crate::record::TodoList;

/// What someone can do with something shared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Right {
    /// Add, change and delete what's in it.
    Edit,
    /// Only see it.
    View,
}

impl Right {
    fn parse(s: &str, default: Right) -> Right {
        match s {
            "edit" => Right::Edit,
            "view" => Right::View,
            _ => default,
        }
    }
}

/// A `share` value, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Share {
    /// Only you.
    Private,
    /// Everyone in the household with `everyone`'s right, but for the people named.
    Household {
        /// Everyone's right.
        everyone: Right,
        /// The exceptions, in order.
        rights: Vec<(String, Right)>,
    },
    /// Just these people, each with their own right.
    People(Vec<(String, Right)>),
}

impl Share {
    /// Reads a `share` value; anything it can't read is private.
    pub fn parse(share: &str) -> Share {
        let (base0, extra) = share.split_once(';').unwrap_or((share, ""));
        let (base, view) = match base0.strip_suffix(":view") {
            Some(b) => (b, true),
            None => (base0, false),
        };
        let default = if view { Right::View } else { Right::Edit };
        let parts = |s: &str| -> Vec<(String, Right)> {
            let mut out: Vec<(String, Right)> = Vec::new();
            for p in s.split(',').filter(|p| !p.trim().is_empty()) {
                let (id, r) = p.split_once('=').unwrap_or((p, ""));
                if id.is_empty() {
                    continue;
                }
                let right = Right::parse(r, default);
                match out.iter_mut().find(|(i, _)| i == id) {
                    Some(e) => e.1 = right,
                    None => out.push((id.to_string(), right)),
                }
            }
            out
        };
        if base == "household" {
            Share::Household {
                everyone: default,
                rights: parts(extra),
            }
        } else if let Some(people) = base.strip_prefix("people:") {
            let m = parts(people);
            if m.is_empty() {
                Share::Private
            } else {
                Share::People(m)
            }
        } else {
            Share::Private
        }
    }

    /// Shared with anyone.
    pub fn is_shared(&self) -> bool {
        !matches!(self, Share::Private)
    }

    /// What `person` can do (not counting owning it).
    pub fn right_of(&self, person: Option<&str>) -> Option<Right> {
        match self {
            Share::Private => None,
            Share::Household { everyone, rights } => Some(
                person
                    .and_then(|p| rights.iter().find(|(i, _)| i == p).map(|(_, r)| *r))
                    .unwrap_or(*everyone),
            ),
            Share::People(rights) => {
                person.and_then(|p| rights.iter().find(|(i, _)| i == p).map(|(_, r)| *r))
            }
        }
    }

    /// Written back (the shared `Sharing.format`).
    pub fn format(&self) -> String {
        let word = |r: &Right| match r {
            Right::Edit => "edit",
            Right::View => "view",
        };
        match self {
            Share::Private => "private".into(),
            Share::Household { everyone, rights } => {
                let ex: Vec<String> = rights
                    .iter()
                    .filter(|(_, r)| r != everyone)
                    .map(|(i, r)| format!("{i}={}", word(r)))
                    .collect();
                let mut s = String::from("household");
                if *everyone == Right::View {
                    s.push_str(":view");
                }
                if !ex.is_empty() {
                    s.push(';');
                    s.push_str(&ex.join(","));
                }
                s
            }
            Share::People(rights) => {
                let all: Vec<String> = rights
                    .iter()
                    .map(|(i, r)| format!("{i}={}", word(r)))
                    .collect();
                format!("people:{}", all.join(","))
            }
        }
    }
}

/// Can `me` change something `owner` owns, shared this way? Owners always can.
pub fn can_edit(share: &str, owner: Option<&str>, me: Option<&str>) -> bool {
    match owner {
        None | Some("") => true,
        Some(o) if Some(o) == me => true,
        _ => Share::parse(share).right_of(me) == Some(Right::Edit),
    }
}

/// Who you are on Plenty Connect, as last heard (for what you can do with lists).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Me {
    /// Your person id on the server, when joined.
    pub person: Option<String>,
    /// You're an admin (admins change every household list).
    pub admin: bool,
}

/// Can you add to and change this list? Not if it's shared view only (unless you're an admin and it's the
/// household's). No list (a list only named by to-dos) can be changed.
pub fn can_change(list: Option<&TodoList>, me: &Me) -> bool {
    let Some(l) = list else { return true };
    if l.local || l.owner.is_none() {
        return true;
    }
    if l.is_household() && me.admin {
        return true;
    }
    can_edit(&l.share, l.owner.as_deref(), me.person.as_deref())
}

/// Can you change who this list is shared with, and delete it? Only its owner (the household's: its admins).
pub fn can_share(list: Option<&TodoList>, me: &Me) -> bool {
    match list {
        None => true,
        Some(l) => l.owner.is_none() || (l.is_household() && me.admin),
    }
}

/// Can these selected lists be deleted (§6.2)? Only when every one is yours to delete.
pub fn can_delete_all(lists: &[&TodoList], me: &Me) -> bool {
    lists.iter().all(|l| can_share(Some(l), me))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::HOUSEHOLD;

    #[test]
    fn reading_shares_as_every_plenty_app() {
        assert_eq!(Share::parse("private"), Share::Private);
        assert_eq!(Share::parse(""), Share::Private);
        assert_eq!(Share::parse("people:"), Share::Private);
        assert_eq!(Share::parse("nonsense"), Share::Private);
        let h = Share::parse("household");
        assert!(h.is_shared());
        assert_eq!(h.right_of(Some("p")), Some(Right::Edit));
        assert_eq!(h.right_of(None), Some(Right::Edit));
        let v = Share::parse("household:view;sarah=edit");
        assert_eq!(v.right_of(Some("sarah")), Some(Right::Edit));
        assert_eq!(v.right_of(Some("dad")), Some(Right::View));
        let p = Share::parse("people:sarah=edit,dad=view,odd=?");
        assert_eq!(p.right_of(Some("sarah")), Some(Right::Edit));
        assert_eq!(p.right_of(Some("dad")), Some(Right::View));
        assert_eq!(p.right_of(Some("odd")), Some(Right::Edit));
        assert_eq!(p.right_of(Some("nobody")), None);
        for s in [
            "private",
            "household",
            "household:view",
            "household:view;sarah=edit",
            "people:a=edit,b=view",
        ] {
            assert_eq!(Share::parse(s).format(), s);
        }
        // exceptions that say the same as everyone are dropped
        assert_eq!(Share::parse("household;a=edit").format(), "household");
    }

    #[test]
    fn who_can_change_and_delete() {
        let me = Me {
            person: Some("me".into()),
            admin: false,
        };
        let admin = Me {
            person: Some("me".into()),
            admin: true,
        };
        let mine = TodoList::new("House");
        assert!(can_change(Some(&mine), &me) && can_share(Some(&mine), &me));
        assert!(can_change(None, &me));
        let mut theirs = TodoList::new("Sarah's");
        theirs.owner = Some("sarah".into());
        theirs.share = "people:me=view".into();
        assert!(!can_change(Some(&theirs), &me));
        assert!(!can_share(Some(&theirs), &admin));
        theirs.share = "people:me=edit".into();
        assert!(can_change(Some(&theirs), &me));
        assert!(!can_share(Some(&theirs), &me));
        let mut house = TodoList::new("Groceries");
        house.owner = Some(HOUSEHOLD.into());
        house.share = "household:view".into();
        assert!(!can_change(Some(&house), &me));
        assert!(can_change(Some(&house), &admin));
        assert!(!can_share(Some(&house), &me));
        assert!(can_share(Some(&house), &admin));
        // this phone only: always yours
        let mut local = theirs.clone();
        local.local = true;
        local.share = "people:me=view".into();
        assert!(can_change(Some(&local), &me));
        assert!(can_delete_all(&[&mine], &me));
        assert!(!can_delete_all(&[&mine, &house], &me));
        assert!(can_delete_all(&[&mine, &house], &admin));
    }
}
