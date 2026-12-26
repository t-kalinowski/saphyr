use saphyr::{LoadableYamlNode, Yaml};

#[test]
fn f() {
    use saphyr::Tag;
    let parse = |s| Yaml::load_from_str(s).unwrap().into_iter().next().unwrap();

    let custom_tag = &Tag {
        handle: "!".into(),
        suffix: "custom".into(),
    };
    assert!(
        matches!(parse("!custom 3"), Yaml::Tagged(tag, node) if tag.as_ref() == custom_tag && node.is_integer())
    );
    assert!(
        matches!(parse("!custom 'foo'"), Yaml::Tagged(tag, node) if tag.as_ref() == custom_tag && node.is_string())
    );
    assert!(
        matches!(parse("!custom foo"), Yaml::Tagged(tag, node) if tag.as_ref() == custom_tag && node.is_string())
    );
    assert!(
        matches!(parse("!custom ~"), Yaml::Tagged(tag, node) if tag.as_ref() == custom_tag && node.is_null())
    );
    assert!(
        matches!(parse("!custom '3'"), Yaml::Tagged(tag, node) if tag.as_ref() == custom_tag && node.is_string())
    );
}

#[test]
fn on_scalar() {
    let s = "
- !degree 45
- foo
";
    let docs = Yaml::load_from_str(s).unwrap();
    let doc = &docs[0];

    assert!(doc.is_sequence());
    let items = doc.as_sequence().unwrap();

    let foo = &items[1];
    assert!(foo.as_str().is_some_and(|s| s == "foo"));

    let degrees = &items[0];
    let Yaml::Tagged(tag, degree) = degrees else {
        panic!("Not a Tagged")
    };
    let tag = tag.as_ref();
    assert!(tag.handle == "!");
    assert!(tag.suffix == "degree");
    assert!(degree.as_integer().is_some_and(|x| x == 45));
}

#[test]
fn on_collection() {
    let s = "
- !degrees [45, 30]
- foo
";
    let docs = Yaml::load_from_str(s).unwrap();
    let doc = &docs[0];

    assert!(doc.is_sequence());
    let items = doc.as_sequence().unwrap();

    let foo = &items[1];
    assert!(foo.as_str().is_some_and(|s| s == "foo"));

    let degrees = &items[0];
    let Yaml::Tagged(tag, degrees) = degrees else {
        panic!("Not a Tagged")
    };
    let tag = tag.as_ref();
    assert!(tag.handle == "!");
    assert!(tag.suffix == "degrees");

    let arr = degrees.as_sequence().unwrap();
    assert!(arr[0].as_integer().is_some_and(|x| x == 45));
    assert!(arr[1].as_integer().is_some_and(|x| x == 30));
}

#[test]
fn on_collection_and_item() {
    let s = "
- !degrees [45, !inner_tag 30, 'untagged_string']
- foo
";
    let docs = Yaml::load_from_str(s).unwrap();
    let doc = &docs[0];

    assert!(doc.is_sequence());
    let items = doc.as_sequence().unwrap();

    let foo = &items[1];
    assert!(foo.as_str().is_some_and(|s| s == "foo"));

    let collection = &items[0];
    let Yaml::Tagged(tag, degrees) = collection else {
        panic!("Not a Tagged")
    };
    let tag = tag.as_ref();
    assert!(tag.handle == "!");
    assert!(tag.suffix == "degrees");

    let arr = degrees.as_sequence().unwrap();
    assert!(arr[0].as_integer().is_some_and(|x| x == 45));
    assert!(arr[2].as_str().is_some_and(|s| s == "untagged_string"));

    let Yaml::Tagged(ref inner_tag, ref degree) = arr[1] else {
        panic!("Not a tagged")
    };
    assert!(inner_tag.handle == "!");
    assert!(inner_tag.suffix == "inner_tag");
    assert!(degree.as_integer().is_some_and(|x| x == 30));
}

#[test]
fn core_schema_collection_tag() {
    let s = "
- !!seq []
- !!str 12
- !!int 12
";
    let docs = Yaml::load_from_str(s).unwrap();
    let doc = &docs[0];

    assert!(doc.is_sequence());
    let items = doc.as_sequence().unwrap();
    assert!(items[0].as_sequence().is_some_and(Vec::is_empty));
    assert!(items[1].as_str().is_some_and(|s| s == "12"));
    assert!(items[2].as_integer().is_some_and(|i| i == 12));
}

#[test]
fn verbatim_core_tags_match_shorthand() {
    let parse = |s| Yaml::load_from_str(s).unwrap();
    assert_eq!(
        parse("[!<tag:yaml.org,2002:str> true, !<tag:yaml.org,2002:int> 2]"),
        parse("[!!str true, !!int 2]")
    );
    assert_eq!(parse("!<tag:yaml.org,2002:map> {}"), parse("!!map {}"));

    let docs = parse("!<tag:yaml.org,2002:foo> 1");
    let tag = docs[0].get_tag().unwrap();
    assert!(tag.handle.is_empty());
    assert_eq!(tag.suffix, "tag:yaml.org,2002:foo");
}

#[test]
fn preserve_non_core_collection_tags() {
    let docs = Yaml::load_from_str("!!omap [!!set {a, b}]").unwrap();
    let Yaml::Tagged(tag, seq) = &docs[0] else {
        panic!("expected tagged sequence");
    };
    assert_eq!(tag.handle, "tag:yaml.org,2002:");
    assert_eq!(tag.suffix, "omap");
    let Yaml::Tagged(tag, map) = &seq[0] else {
        panic!("expected tagged mapping");
    };
    assert_eq!(tag.handle, "tag:yaml.org,2002:");
    assert_eq!(tag.suffix, "set");
    assert_eq!(map.as_mapping().unwrap().len(), 2);
}
