use super::*;
use crate::{HashAlgorithm, ObjectId};
use sagnir_core::ID_BYTES;

fn id(object_type: ObjectType, byte: u8) -> ObjectId {
    ObjectId::new(HashAlgorithm::Sha256, object_type, [byte; ID_BYTES])
}

#[test]
fn graph_verifies_complete_small_graph() {
    let tree = id(ObjectType::Tree, 1);
    let blob = id(ObjectType::Blob, 2);
    let mut graph = ObjectGraph::<4, 4>::new();

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(tree)), Ok(()));
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(blob)), Ok(()));
    assert_eq!(
        ObjectReference::new(tree, blob, ObjectType::Blob)
            .and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );

    assert_eq!(graph.verify(), ObjectGraphReport::Complete);
    assert_eq!(graph.entry_len(), 2);
    assert_eq!(graph.reference_len(), 1);
}

#[test]
fn graph_reports_exact_missing_reference() {
    let tree = id(ObjectType::Tree, 1);
    let blob = id(ObjectType::Blob, 2);
    let mut graph = ObjectGraph::<4, 4>::new();
    let reference = ObjectReference::new(tree, blob, ObjectType::Blob);

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(tree)), Ok(()));
    assert_eq!(
        reference.and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );

    let other = id(ObjectType::Tree, 3);
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(other)), Ok(()));
    assert_eq!(
        graph.contains_path(tree, other),
        Err(SagnirError::InvalidValue)
    );
    assert_eq!(
        graph.contains_path(tree, tree),
        Err(SagnirError::InvalidValue)
    );
    assert_eq!(
        graph.verify(),
        ObjectGraphReport::MissingReference(ObjectReference {
            source: tree,
            target: blob,
            target_type: ObjectType::Blob,
        })
    );
}

#[test]
fn graph_rejects_reference_type_mismatch() {
    let tree = id(ObjectType::Tree, 1);
    let blob = id(ObjectType::Blob, 2);

    assert_eq!(
        ObjectReference::new(tree, blob, ObjectType::Tree),
        Err(SagnirError::InvalidValue)
    );
}

#[test]
fn graph_rejects_blob_as_reference_source() {
    let blob = id(ObjectType::Blob, 1);
    let tree = id(ObjectType::Tree, 2);
    let mut graph = ObjectGraph::<4, 4>::new();

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(blob)), Ok(()));
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(tree)), Ok(()));
    assert_eq!(
        ObjectReference::new(blob, tree, ObjectType::Tree)
            .and_then(|reference| graph.insert_reference(reference)),
        Err(SagnirError::InvalidValue)
    );
}

#[test]
fn graph_reports_cycle() {
    let left = id(ObjectType::Tree, 1);
    let right = id(ObjectType::Tree, 2);
    let mut graph = ObjectGraph::<4, 4>::new();

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(left)), Ok(()));
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(right)), Ok(()));
    assert_eq!(
        ObjectReference::new(left, right, ObjectType::Tree)
            .and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );
    assert_eq!(
        ObjectReference::new(right, left, ObjectType::Tree)
            .and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );

    assert_eq!(graph.verify(), ObjectGraphReport::Cycle(left));
    assert_eq!(
        graph.contains_path(left, right),
        Err(SagnirError::InvalidValue)
    );
}

#[test]
fn all_three_node_graphs_match_transitive_closure() -> Result<(), SagnirError> {
    let nodes = [
        id(ObjectType::Tree, 0),
        id(ObjectType::Tree, 1),
        id(ObjectType::Tree, 2),
    ];
    for edges in 0..(1 << 9) {
        let mut graph = ObjectGraph::<3, 9>::new();
        let mut paths = [[false; 3]; 3];
        for node in nodes {
            graph.insert_entry(ObjectGraphEntry::new(node))?;
        }
        for (i, &source) in nodes.iter().enumerate() {
            for (j, &target) in nodes.iter().enumerate() {
                if edges & (1 << (3 * i + j)) != 0 {
                    graph.insert_reference(ObjectReference::new(
                        source,
                        target,
                        ObjectType::Tree,
                    )?)?;
                    paths[i][j] = true;
                }
            }
        }
        for k in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    paths[i][j] |= paths[i][k] && paths[k][j];
                }
            }
        }
        let cyclic = (0..3).any(|i| paths[i][i]);
        assert_eq!(
            matches!(graph.verify(), ObjectGraphReport::Cycle(_)),
            cyclic
        );
        for (i, &source) in nodes.iter().enumerate() {
            for (j, &target) in nodes.iter().enumerate() {
                let expected = if cyclic {
                    Err(SagnirError::InvalidValue)
                } else {
                    Ok(i == j || paths[i][j])
                };
                assert_eq!(
                    graph.contains_path(source, target),
                    expected,
                    "{edges} {i} {j}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn traversal_supports_every_admitted_slot_and_parallel_edges() -> Result<(), SagnirError> {
    let mut graph = ObjectGraph::<OBJECT_GRAPH_ENTRIES_MAX, OBJECT_GRAPH_REFS_MAX>::new();
    for i in 0..=u8::MAX {
        let node = id(ObjectType::Tree, i);
        graph.insert_entry(ObjectGraphEntry::new(node))?;
        if i > 0 {
            let edge = ObjectReference::new(id(ObjectType::Tree, i - 1), node, ObjectType::Tree)?;
            graph.insert_reference(edge)?;
            graph.insert_reference(edge)?;
        }
    }
    let start = id(ObjectType::Tree, 0);
    let end = id(ObjectType::Tree, u8::MAX);
    let edge = ObjectReference::new(start, end, ObjectType::Tree)?;
    graph.insert_reference(edge)?;
    graph.insert_reference(edge)?;
    assert_eq!(graph.reference_len(), OBJECT_GRAPH_REFS_MAX);
    assert_eq!(graph.contains_path(start, end), Ok(true));
    assert_eq!(graph.contains_path(end, start), Ok(false));
    assert_eq!(
        ObjectGraph::<0, 0>::new().contains_path(start, end),
        Err(SagnirError::InvalidValue)
    );
    Ok(())
}

#[test]
fn graph_traversal_follows_references() {
    let world = id(ObjectType::World, 1);
    let tree = id(ObjectType::Tree, 2);
    let blob = id(ObjectType::Blob, 3);
    let mut graph = ObjectGraph::<4, 4>::new();

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(world)), Ok(()));
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(tree)), Ok(()));
    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(blob)), Ok(()));
    assert_eq!(
        ObjectReference::new(world, tree, ObjectType::Tree)
            .and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );
    assert_eq!(
        ObjectReference::new(tree, blob, ObjectType::Blob)
            .and_then(|reference| graph.insert_reference(reference)),
        Ok(())
    );

    assert_eq!(graph.contains_path(world, blob), Ok(true));
    assert_eq!(graph.contains_path(blob, world), Ok(false));
}

#[test]
fn graph_verifies_long_linear_chain_iteratively() {
    let mut graph = ObjectGraph::<64, 63>::new();
    let mut index = 0_u8;
    while index < 64 {
        assert_eq!(
            graph.insert_entry(ObjectGraphEntry::new(id(ObjectType::Tree, index))),
            Ok(())
        );
        index += 1;
    }

    index = 0;
    while index < 63 {
        let source = id(ObjectType::Tree, index);
        let target = id(ObjectType::Tree, index + 1);
        assert_eq!(
            ObjectReference::new(source, target, ObjectType::Tree)
                .and_then(|reference| graph.insert_reference(reference)),
            Ok(())
        );
        index += 1;
    }

    assert_eq!(graph.verify(), ObjectGraphReport::Complete);
    assert_eq!(
        graph.contains_path(id(ObjectType::Tree, 0), id(ObjectType::Tree, 63)),
        Ok(true)
    );
}

#[test]
fn graph_rejects_capacity_overflow_and_duplicate_entries() {
    let one = id(ObjectType::Tree, 1);
    let two = id(ObjectType::Tree, 2);
    let mut graph = ObjectGraph::<1, 1>::new();

    assert_eq!(graph.insert_entry(ObjectGraphEntry::new(one)), Ok(()));
    assert_eq!(
        graph.insert_entry(ObjectGraphEntry::new(one)),
        Err(SagnirError::InvalidValue)
    );
    assert_eq!(
        graph.insert_entry(ObjectGraphEntry::new(two)),
        Err(SagnirError::InvalidValue)
    );
}
