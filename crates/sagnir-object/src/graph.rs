use sagnir_core::SagnirError;

use crate::{ObjectId, ObjectType};

/// Recommended maximum object graph entries for one in-memory admission pass.
pub const OBJECT_GRAPH_ENTRIES_MAX: usize = 256;
/// Recommended maximum object graph references for one in-memory admission pass.
pub const OBJECT_GRAPH_REFS_MAX: usize = 512;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectGraphEntry {
    id: ObjectId,
}

impl ObjectGraphEntry {
    #[must_use]
    pub const fn new(id: ObjectId) -> Self {
        Self { id }
    }

    #[must_use]
    pub const fn id(self) -> ObjectId {
        self.id
    }

    #[must_use]
    pub const fn object_type(self) -> ObjectType {
        self.id.object_type()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectReference {
    source: ObjectId,
    target: ObjectId,
    target_type: ObjectType,
}

impl ObjectReference {
    pub fn new(
        source: ObjectId,
        target: ObjectId,
        target_type: ObjectType,
    ) -> Result<Self, SagnirError> {
        if target.object_type() != target_type {
            return Err(SagnirError::InvalidValue);
        }

        Ok(Self {
            source,
            target,
            target_type,
        })
    }

    #[must_use]
    pub const fn source(self) -> ObjectId {
        self.source
    }

    #[must_use]
    pub const fn target(self) -> ObjectId {
        self.target
    }

    #[must_use]
    pub const fn target_type(self) -> ObjectType {
        self.target_type
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjectGraphReport {
    Complete,
    MissingReference(ObjectReference),
    Cycle(ObjectId),
    InvalidEntry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum VisitState {
    Unseen,
    Visiting,
    Done,
}

const _: () = assert!(OBJECT_GRAPH_ENTRIES_MAX <= u8::MAX as usize + 1);

/// Fixed-capacity object relationship graph.
///
/// `N` and `R` are compile-time storage bounds. Production callers should stay
/// at or below `OBJECT_GRAPH_ENTRIES_MAX` and `OBJECT_GRAPH_REFS_MAX` unless a
/// release gate explicitly admits a larger stack and runtime budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectGraph<const N: usize, const R: usize> {
    entries: [Option<ObjectGraphEntry>; N],
    references: [Option<ObjectReference>; R],
    entry_len: usize,
    reference_len: usize,
}

impl<const N: usize, const R: usize> ObjectGraph<N, R> {
    const STACK_GUARD: () = assert!(
        N <= OBJECT_GRAPH_ENTRIES_MAX && R <= OBJECT_GRAPH_REFS_MAX,
        "ObjectGraph exceeds admitted stack budget"
    );

    #[must_use]
    pub const fn new() -> Self {
        let () = Self::STACK_GUARD;
        Self {
            entries: [None; N],
            references: [None; R],
            entry_len: 0,
            reference_len: 0,
        }
    }

    pub fn insert_entry(&mut self, entry: ObjectGraphEntry) -> Result<(), SagnirError> {
        if self.entry_len >= N || self.node_index(entry.id()).is_some() {
            return Err(SagnirError::InvalidValue);
        }

        self.entries[self.entry_len] = Some(entry);
        self.entry_len += 1;
        Ok(())
    }

    pub fn insert_reference(&mut self, reference: ObjectReference) -> Result<(), SagnirError> {
        if self.reference_len >= R
            || self.node_index(reference.source()).is_none()
            || reference.source().object_type() == ObjectType::Blob
        {
            return Err(SagnirError::InvalidValue);
        }

        self.references[self.reference_len] = Some(reference);
        self.reference_len += 1;
        Ok(())
    }

    #[must_use]
    pub fn contains_entry(&self, id: ObjectId) -> bool {
        self.node_index(id).is_some()
    }

    #[must_use]
    pub const fn entry_len(&self) -> usize {
        self.entry_len
    }

    #[must_use]
    pub const fn reference_len(&self) -> usize {
        self.reference_len
    }

    /// Checks the supplied relationships, not the contents or origin of the objects.
    #[must_use]
    pub fn verify(&self) -> ObjectGraphReport {
        match self.checked_edges() {
            Ok(_) => ObjectGraphReport::Complete,
            Err(report) => report,
        }
    }

    /// Reachability is defined only for a complete acyclic batch. A missing
    /// edge must not become evidence that two objects are unrelated.
    pub fn contains_path(&self, source: ObjectId, target: ObjectId) -> Result<bool, SagnirError> {
        let start = self.node_index(source).ok_or(SagnirError::InvalidValue)?;
        let end = self.node_index(target).ok_or(SagnirError::InvalidValue)?;
        let edges = self
            .checked_edges()
            .map_err(|_| SagnirError::InvalidValue)?;

        let mut stack = [0_usize; N];
        let mut queued = [false; N];
        let mut depth = 1;
        stack[0] = start;
        queued[start] = true;
        while depth > 0 {
            depth -= 1;
            let index = stack[depth];
            if index == end {
                return Ok(true);
            }
            for &(from, to) in &edges[..self.reference_len] {
                let next = usize::from(to);
                if usize::from(from) == index && !queued[next] {
                    // A node is queued at most once, including in a diamond.
                    stack[depth] = next;
                    queued[next] = true;
                    depth += 1;
                }
            }
        }
        Ok(false)
    }

    fn node_index(&self, id: ObjectId) -> Option<usize> {
        self.entries[..self.entry_len]
            .iter()
            .position(|entry| entry.is_some_and(|entry| entry.id() == id))
    }

    // Resolve fixed-size IDs once. Traversal then compares compact indexes
    // instead of repeatedly comparing every digest for each visited node.
    fn checked_edges(&self) -> Result<[(u8, u8); R], ObjectGraphReport> {
        let mut edges = [(0_u8, 0_u8); R];
        for (index, edge) in edges.iter_mut().enumerate().take(self.reference_len) {
            let reference = self.references[index].ok_or(ObjectGraphReport::InvalidEntry)?;
            let source = self
                .node_index(reference.source())
                .ok_or(ObjectGraphReport::InvalidEntry)?;
            let target = self
                .node_index(reference.target())
                .ok_or(ObjectGraphReport::MissingReference(reference))?;
            *edge = (
                u8::try_from(source).map_err(|_| ObjectGraphReport::InvalidEntry)?,
                u8::try_from(target).map_err(|_| ObjectGraphReport::InvalidEntry)?,
            );
        }

        let mut states = [VisitState::Unseen; N];
        let mut stack = [(0_usize, 0_usize); N];
        for start in 0..self.entry_len {
            if states[start] == VisitState::Done {
                continue;
            }
            states[start] = VisitState::Visiting;
            stack[0] = (start, 0);
            let mut depth = 1;
            while depth > 0 {
                let (node, cursor) = &mut stack[depth - 1];
                let Some(&(from, to)) = edges[..self.reference_len].get(*cursor) else {
                    states[*node] = VisitState::Done;
                    depth -= 1;
                    continue;
                };
                *cursor += 1;
                if usize::from(from) != *node {
                    continue;
                }
                let next = usize::from(to);
                match states[next] {
                    VisitState::Done => {}
                    VisitState::Visiting => {
                        let id = self.entry_id(next).ok_or(ObjectGraphReport::InvalidEntry)?;
                        return Err(ObjectGraphReport::Cycle(id));
                    }
                    VisitState::Unseen => {
                        let frame = stack
                            .get_mut(depth)
                            .ok_or(ObjectGraphReport::InvalidEntry)?;
                        *frame = (next, 0);
                        states[next] = VisitState::Visiting;
                        depth += 1;
                    }
                }
            }
        }
        Ok(edges)
    }

    fn entry_id(&self, index: usize) -> Option<ObjectId> {
        self.entries
            .get(index)
            .and_then(|entry| entry.map(|entry| entry.id()))
    }
}

impl<const N: usize, const R: usize> Default for ObjectGraph<N, R> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
