use crate::rules::json_report;

#[test]
fn json_report_groups_rules_with_codes_and_descriptions() {
    let report = json_report();
    let value = serde_json::to_value(&report).expect("rules report should serialize");
    let categories = value["categories"]
        .as_array()
        .expect("categories should be an array");

    assert!(!categories.is_empty());

    for category in categories {
        assert!(category["code"].is_string());
        assert!(category["name"].is_string());

        let rules = category["rules"]
            .as_array()
            .expect("rules should be an array");
        assert!(!rules.is_empty());

        for rule in rules {
            assert!(rule["code"].is_string());
            assert!(rule["name"].is_string());
            assert!(rule["description"].is_string());
        }
    }

    assert!(value.to_string().contains("R001"));
}
