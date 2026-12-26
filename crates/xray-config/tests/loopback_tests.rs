//! Xray `loopback` outbound settings, as Xray-core v26.10.31 reads them.

use serde_json::{json, Value};
use xray_config::{parse_xray_json, LoopbackOutboundSettings, OutboundSettings};

fn config(outbound: Value) -> String {
    json!({"inbounds": [], "outbounds": [outbound]}).to_string()
}

fn settings(outbound: Value) -> LoopbackOutboundSettings {
    let parsed = parse_xray_json(&config(outbound.clone()))
        .unwrap_or_else(|error| panic!("{outbound} should parse: {:?}", error.diagnostics));
    match &parsed.config.outbounds[0].settings {
        OutboundSettings::Loopback(settings) => settings.clone(),
        other => panic!("expected loopback settings, got {other:?}"),
    }
}

fn rejection(outbound: Value) -> String {
    let error = parse_xray_json(&config(outbound.clone()))
        .expect_err(&format!("{outbound} should be rejected"));
    error.diagnostics[0].path.clone().unwrap_or_default()
}

#[test]
fn loopback_settings_read_as_xray_core_reads_them() {
    let tag = |outbound: Value| settings(outbound).inbound_tag;
    assert_eq!(
        tag(json!({"protocol": "loopback", "settings": {"inboundTag": "again"}})),
        "again"
    );
    // The protocol name ignores case, as for every outbound.
    assert_eq!(
        tag(json!({"protocol": "Loopback", "settings": {"inboundTag": "again"}})),
        "again"
    );
    for outbound in [
        json!({"protocol": "loopback"}),
        json!({"protocol": "loopback", "settings": null}),
        json!({"protocol": "loopback", "settings": {}}),
        json!({"protocol": "loopback", "settings": {"inboundTag": null}}),
    ] {
        assert_eq!(tag(outbound.clone()), "", "{outbound}");
    }
    // Sniffing that is off, or `null`, is accepted.
    for sniffing in [
        json!(null),
        json!({}),
        json!({"enabled": false, "destOverride": ["tls"]}),
    ] {
        let outbound = json!({"protocol": "loopback",
            "settings": {"inboundTag": "again", "sniffing": sniffing}});
        assert_eq!(tag(outbound.clone()), "again");
        assert!(settings(outbound).sniffing.is_none());
    }
    // Enabled sniffing is stored for the loopback to apply before routing
    // again, with the settings an inbound's sniffing reads.
    let parsed = settings(json!({"protocol": "loopback", "settings": {
        "inboundTag": "again",
        "sniffing": {"enabled": true, "destOverride": ["http", "tls"], "routeOnly": true}
    }}));
    let sniffing = parsed
        .sniffing
        .expect("enabled loopback sniffing is stored");
    assert!(sniffing.enabled);
    assert!(sniffing.route_only);
    assert_eq!(
        sniffing.dest_override,
        vec![
            xray_config::SniffingDestination::Http,
            xray_config::SniffingDestination::Tls,
        ]
    );
}

#[test]
fn loopback_settings_reject_what_the_parser_refuses() {
    let base = "$.outbounds[0].settings";
    for (outbound, path) in [
        (
            json!({"protocol": "loopback", "settings": "x"}),
            base.to_owned(),
        ),
        (
            json!({"protocol": "loopback", "settings": {"inboundTag": 1}}),
            format!("{base}.inboundTag"),
        ),
        (
            json!({"protocol": "loopback", "settings": {"sniffing": "x"}}),
            format!("{base}.sniffing"),
        ),
        (
            json!({"protocol": "loopback", "settings": {"sniffing": {"destOverride": ["ftp"]}}}),
            format!("{base}.sniffing.destOverride[0]"),
        ),
    ] {
        assert_eq!(rejection(outbound.clone()), path, "{outbound}");
    }
}
