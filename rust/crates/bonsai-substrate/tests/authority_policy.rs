//! Policy-map verdicts for agent-authored choice and name facts.

use bonsai_substrate::authority::{effective_policy, policy_decision};
use bonsai_substrate::events::{EventType, FactKind, Preset};

fn verdict(preset: Preset, event: EventType, kind: FactKind) -> Option<&'static str> {
    let policy = effective_policy(preset);
    policy_decision(&policy, "agent", event.as_str(), Some(kind.as_str()))
}

#[test]
fn first_party_allows_choice_and_name_facts() {
    for event in [EventType::FactAdded, EventType::FactReplaced] {
        for kind in [FactKind::Choice, FactKind::Name] {
            assert_eq!(
                verdict(Preset::FirstParty, event, kind),
                Some("allow"),
                "{event:?} / {kind:?}"
            );
        }
    }
}

#[test]
fn suggestions_keeps_choice_queued_and_name_forbidden() {
    for event in [EventType::FactAdded, EventType::FactReplaced] {
        assert_eq!(
            verdict(Preset::Suggestions, event, FactKind::Choice),
            Some("require-approval"),
            "{event:?} / choice"
        );
        assert_eq!(
            verdict(Preset::Suggestions, event, FactKind::Name),
            None,
            "{event:?} / name"
        );
    }
}

#[test]
fn forbidden_clears_choice_and_name_facts() {
    for event in [EventType::FactAdded, EventType::FactReplaced] {
        for kind in [FactKind::Choice, FactKind::Name] {
            assert_eq!(
                verdict(Preset::Forbidden, event, kind),
                None,
                "{event:?} / {kind:?}"
            );
        }
    }
}
