use miilo_adapter_sdk::intake::IntakeDetails;
#[test]
fn shared_fixture_decodes_and_validates() {
    let details: IntakeDetails =
        serde_json::from_str(include_str!("../../protocol/fixtures/intake-details.json")).unwrap();
    details.validate().unwrap();
    assert_eq!(details.source.external_id, "TASK-42");
}

#[test]
fn work_context_is_additive_and_activity_never_grants_ownership() {
    use miilo_adapter_sdk::intake::*;
    let mut work: WorkContext =
        serde_json::from_str(include_str!("../../protocol/fixtures/intake-work.json")).unwrap();
    work.validate().unwrap();
    assert!(work.needs_handoff());
    work.owner = WorkOwner::Unclaimed;
    assert!(work.needs_handoff());
    work.links[0].url = "https://user:password@example.com/pull/42".into();
    assert!(work.validate().is_err());
}
