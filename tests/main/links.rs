use hdf5_pure::{CreationOrder, Error, File, FileBuilder, FileCreateProperties, LinkTarget};
use rstest::rstest;
use test_util_hdf5::session;

#[rstest]
#[case::compact(3)]
#[case::dense(20)]
fn links_report_creation_order_where_the_group_tracks_it(#[case] count: usize) {
    let names: Vec<String> = (0..count).rev().map(|index| format!("d{index}")).collect();
    let mut builder = FileBuilder::new();
    builder.with_create_properties(
        FileCreateProperties::new().with_root_group_link_creation_order(CreationOrder::Tracked),
    );
    for name in &names {
        builder.create_dataset(name).with_data(&[1_i32]);
    }
    let file = File::from_bytes(builder.finish().unwrap()).unwrap();

    let mut links = file.root().links().unwrap();
    links.sort_by_key(|link| link.creation_order().unwrap());
    let ordered: Vec<&str> = links
        .iter()
        .map(|link| link.name().as_str().unwrap())
        .collect();
    assert_eq!(ordered, names);
}

#[test]
fn links_have_no_creation_order_where_the_group_does_not_track_it() {
    let mut builder = FileBuilder::new();
    builder.create_dataset("d").with_data(&[1_i32]);
    let file = File::from_bytes(builder.finish().unwrap()).unwrap();

    let links = file.root().links().unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].creation_order(), None);
}

#[test]
fn links_of_an_empty_group_are_empty() {
    let file = File::from_bytes(FileBuilder::new().finish().unwrap()).unwrap();
    assert_eq!(file.root().links().unwrap(), []);
}

#[test]
fn links_include_staged_objects_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("staged.h5");
    let mut builder = FileBuilder::new();
    builder.create_dataset("kept").with_data(&[1_i32]);
    builder.create_dataset("replaced").with_data(&[2_i32]);
    builder.write(&path).unwrap();

    let file = session::open_rw(&path).unwrap();
    let root = file.root();
    root.delete("replaced").unwrap();
    root.create_group("replaced").unwrap();
    let added = root.create_group("added").unwrap();
    added.create_group("child").unwrap();

    assert_eq!(sorted_names(&root), ["added", "kept", "replaced"]);
    assert_eq!(sorted_names(&added), ["child"]);
    file.commit().unwrap();
    assert_eq!(sorted_names(&root), ["added", "kept", "replaced"]);
    assert_eq!(sorted_names(&added), ["child"]);
    file.close().unwrap();
}

#[test]
fn links_report_a_discarded_creation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("discarded.h5");
    FileBuilder::new().write(&path).unwrap();

    let file = session::open_rw(&path).unwrap();
    let group = file.root().create_group("g").unwrap();
    file.discard_staged_edits().unwrap();

    let err = group.links().unwrap_err();
    assert!(matches!(err, Error::CreationDiscarded(_)), "{err:?}");
    file.close().unwrap();
}

fn sorted_names(group: &hdf5_pure::Group) -> Vec<String> {
    let mut names: Vec<String> = group
        .links()
        .unwrap()
        .iter()
        .inspect(|link| assert_eq!(link.target(), &LinkTarget::Hard))
        .map(|link| link.name().as_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}
