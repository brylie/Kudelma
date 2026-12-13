use super::*;
use loom_core::SlotData;
use std::sync::Arc;

/// A panel reading with `name` in the slot (or the default with `None`)
/// and the link state `link`.
fn words(text: fn(&PanelRead<'_>) -> String, name: Option<&str>, link: Option<LinkState>) -> String {
    let data = [name.map_or(SlotData::Empty, |name| SlotData::Text(Arc::from(name)))];
    text(&PanelRead {
        displays: &[],
        params: &[],
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: 0,
        data: &data,
        link,
    })
}

/// The Send's readout and spoken line say its name and its Receives
/// (routing.md, Send and receive, rule 10).
#[test]
fn a_send_says_its_receives() {
    let three = Some(LinkState::Send { receives: 3 });
    assert_eq!(words(send_readout, Some("drums"), three), "drums → 3");
    assert_eq!(words(send_spoken, Some("drums"), three), "Send drums: 3 receives");
    let none = Some(LinkState::Send { receives: 0 });
    assert_eq!(words(send_readout, None, none), "send → none");
    assert_eq!(words(send_spoken, None, none), "Send send: no receives");
    let one = Some(LinkState::Send { receives: 1 });
    assert_eq!(words(send_spoken, Some("bus"), one), "Send bus: 1 receive");
    let taken = Some(LinkState::SendTaken);
    assert_eq!(words(send_readout, Some("drums"), taken), "drums: used by another send");
    assert_eq!(words(send_readout, Some(""), Some(LinkState::NoName)), "No name");
}

/// The Receive's readout names its Send, or says it has none (rule 10).
#[test]
fn a_receive_names_its_send() {
    assert_eq!(
        words(receive_readout, Some("drums"), Some(LinkState::Joined)),
        "← drums"
    );
    assert_eq!(
        words(receive_spoken, Some("drums"), Some(LinkState::Joined)),
        "Receive drums"
    );
    let missing = Some(LinkState::NoSend);
    assert_eq!(words(receive_readout, Some("drums"), missing), "No send named drums");
    assert_eq!(
        words(receive_spoken, Some("drums"), missing),
        "Receive: No send named drums"
    );
}
