#![no_std]
#![forbid(unsafe_code)]
#![deny(unused_must_use)]

use sagnir_core::{BoundedName, ChangeId};

mod title;

pub use title::{ChangeTitle, TITLE_MAX_BYTES};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ChangeState {
    Open,
    Sealed,
    Quarantined,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChangeRef<'a> {
    id: ChangeId,
    title: ChangeTitle<'a>,
    state: ChangeState,
}

impl<'a> ChangeRef<'a> {
    #[must_use]
    pub const fn new(id: ChangeId, title: BoundedName<'a>, state: ChangeState) -> Self {
        Self::with_title(id, ChangeTitle::from_name(title), state)
    }

    #[must_use]
    pub const fn with_title(id: ChangeId, title: ChangeTitle<'a>, state: ChangeState) -> Self {
        Self { id, title, state }
    }

    #[must_use]
    pub const fn title(self) -> ChangeTitle<'a> {
        self.title
    }

    #[must_use]
    pub const fn id(self) -> ChangeId {
        self.id
    }

    #[must_use]
    pub const fn state(self) -> ChangeState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sagnir_core::{BoundedName, ID_BYTES};

    #[test]
    fn change_ref_records_state() {
        let id = ChangeId::new([4; ID_BYTES]);
        let title = BoundedName::new("seal-object-format");
        let change = title.map(|name| ChangeRef::new(id, name, ChangeState::Open));
        assert_eq!(change.map(ChangeRef::state), Ok(ChangeState::Open));
        assert_eq!(
            change.map(ChangeRef::title),
            ChangeTitle::new("seal-object-format")
        );
    }

    #[test]
    fn human_titles_are_exposed_only_on_request() -> Result<(), sagnir_core::SagnirError> {
        extern crate std;
        let id = ChangeId::new([1; ID_BYTES]);
        let title = ChangeTitle::new("add login timeout")?;
        let change = ChangeRef::with_title(id, title, ChangeState::Open);
        assert_eq!(change.id(), id);
        assert_eq!(change.title().as_str(), "add login timeout");
        assert!(!std::format!("{change:#?}").contains("login"));
        Ok(())
    }
}
