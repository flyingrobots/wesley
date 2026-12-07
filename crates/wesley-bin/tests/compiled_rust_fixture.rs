//! Compile the reviewed emitted Rust model as a consumer of the workspace.

/// Consumer types from the Rust emitter's domain-empty golden fixture.
#[expect(
    missing_docs,
    reason = "compile the unmodified consumer-facing emitter fixture"
)]
#[path = "fixtures/domain-empty.generated.rs"]
pub mod emitted;

#[test]
fn consumes_a_response_from_the_emitted_rust_model() {
    let published_at = "2026-01-01T00:00:00Z";
    let response: emitted::QueryContractResponse = serde_json::from_value(serde_json::json!({
        "id": "contract-1",
        "name": "Example contract",
        "state": "ACTIVE",
        "tags": ["example"],
        "publishedAt": published_at
    }))
    .expect("the emitted response should deserialize");

    let record = response.expect("the contract record should be present");
    assert_eq!(record.published_at.as_deref(), Some(published_at));
}
