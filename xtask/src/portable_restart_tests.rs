use super::*;
use ai_ex_domain::{MemoryPage, TurnId};

#[test]
fn probe_configuration_uses_only_the_fresh_store_and_loopback_ports() {
    let control = SocketAddr::from((Ipv4Addr::LOCALHOST, 51231));
    let fixture = SocketAddr::from((Ipv4Addr::LOCALHOST, 51232));
    let config: toml::Value = toml::from_str(&configuration(control, fixture)).unwrap();
    assert_eq!(config["control"]["bind"].as_str(), Some("127.0.0.1:51231"));
    assert_eq!(config["control"]["token_path"].as_str(), Some(TOKEN));
    assert_eq!(config["memory"]["path"].as_str(), Some("restart.jsonl"));
    assert_eq!(
        config["ollama"]["base_url"].as_str(),
        Some("http://127.0.0.1:51232")
    );
    for section in [
        "plugins", "vision", "bilibili", "vts", "obs", "tts", "duplex",
    ] {
        assert_eq!(config[section]["enabled"].as_bool(), Some(false));
    }
    assert_eq!(
        config["safety"]["automation_enabled"].as_bool(),
        Some(false)
    );
}

#[test]
fn restart_requires_one_complete_note_from_the_requested_profile() {
    let page: MemoryPage = serde_json::from_value(json!({
        "profile_id":"default", "enabled":true, "total":1, "offset":0,
        "entries":[{
            "id":TurnId::new(), "turn_id":TurnId::new(), "created_ms":1,
            "source":"user_note", "user_text":NOTE, "assistant_text":""
        }]
    }))
    .unwrap();
    let read = |page| checked_note(MemoryResponse::Page(page));
    assert_eq!(read(page.clone()).unwrap(), page.entries[0]);
    let mut wrong = page.clone();
    wrong.entries[0].profile_id = "other".into();
    assert!(read(wrong).is_err());
    let mut unrelated = page.clone();
    unrelated.entries[0].source = MemorySource::Automatic;
    assert!(read(unrelated).is_err());
    let mut partial = page.clone();
    partial.truncated_ids.push(page.entries[0].id);
    assert!(read(partial).is_err());
    assert!(read(MemoryPage { total: 2, ..page }).is_err());
}
