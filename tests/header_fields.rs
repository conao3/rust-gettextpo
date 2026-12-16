use gettextpo::header::{field, set_field};

#[test]
fn distinguishes_missing_and_empty_fields() {
    let header = c"Language: fr\nX-Empty: \n";
    assert_eq!(field(header, c"Language").as_deref(), Some(c"fr"));
    assert_eq!(field(header, c"X-Empty").as_deref(), Some(c""));
    assert_eq!(field(header, c"Language-Team"), None);
    assert_eq!(field(c"", c"Language"), None);
}

#[test]
fn setting_one_field_preserves_the_other_fields_and_original() {
    let header = c"Language: fr\nLanguage-Team: French contributors\n";
    let replaced = set_field(header, c"Language", c"de");
    let extended = set_field(&replaced, c"X-Project", c"synthetic");

    assert_eq!(field(&replaced, c"Language").as_deref(), Some(c"de"));
    assert_eq!(field(&replaced, c"X-Project"), None);
    assert_eq!(
        field(&extended, c"X-Project").as_deref(),
        Some(c"synthetic")
    );
    assert_eq!(
        field(&extended, c"Language-Team").as_deref(),
        Some(c"French contributors")
    );
    assert_eq!(field(header, c"Language").as_deref(), Some(c"fr"));
}

#[test]
fn preserves_non_utf8_field_values_after_dropping_the_input() {
    let value = c"caf\xe9";
    let extracted = {
        let header = set_field(c"", c"X-Name", value);
        field(&header, c"X-Name").unwrap()
    };
    assert_eq!(extracted.as_c_str(), value);
}
