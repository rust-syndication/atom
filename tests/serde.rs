#![cfg(feature = "with-serde")]

use atom_syndication::Entry;

#[test]
fn serde_roundtrip_utc_dates() {
    let entry: Entry = r#"<entry xmlns="http://www.w3.org/2005/Atom">
        <id>urn:test</id>
        <title>Title</title>
        <updated>2017-06-03T15:15:44Z</updated>
        <published>2017-06-01T15:15:44-05:00</published>
    </entry>"#
        .parse()
        .unwrap();
    let json = serde_json::to_value(&entry).unwrap();
    assert_eq!(json["updated"], "2017-06-03T15:15:44+00:00");
    assert_eq!(json["published"], "2017-06-01T15:15:44-05:00");
    let back: Entry = serde_json::from_value(json).unwrap();
    assert_eq!(back.to_string(), entry.to_string());
}

#[test]
fn serde_missing_published() {
    let mut json = serde_json::to_value(Entry::default()).unwrap();
    json.as_object_mut().unwrap().remove("published");
    let entry: Entry = serde_json::from_value(json).unwrap();
    assert_eq!(entry.published(), None);
}
