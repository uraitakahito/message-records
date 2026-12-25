//! DB のメッセージの記録の行（[`crate::db::MessageRow`]）を、定義の `Message` にする（ListMessages の行・PutMessage の答え・
//! 新着の知らせで同じ形。[`message`]・[`put_message_output`]）。送り手の欄は、ある時だけ。
use message_records_sdk::model::{Message, Sender, SessionSummary};
use message_records_sdk::output::PutMessageOutput;

use crate::datetime;
use crate::db::MessageRow;

/// 送り手の列（senders を left join した物）を、答えの送り手の欄にする。付随する id が無ければ無い。
/// castlist の答え（セッションと答えた時刻）は、ある時だけ（古い名 `actor` は 4.0.0 で落とした）。
fn sender(
    issuer: Option<String>,
    r#ref: Option<String>,
    session: (Option<String>, Option<String>, Option<String>),
    resolved_at: Option<&str>,
) -> Result<Option<Sender>, String> {
    let (Some(issuer), Some(r#ref)) = (issuer, r#ref) else {
        return Ok(None);
    };
    let session = match session {
        (Some(id), Some(name), Some(kind)) => Some(SessionSummary { id, name, kind }),
        _ => None,
    };
    Ok(Some(Sender {
        issuer,
        r#ref,
        resolved_at: session.as_ref().and(resolved_at.map(datetime).transpose()?),
        session,
    }))
}

/// DB のメッセージの記録の行を、答えの記録にする。直せなければ（DB の時刻が読めない）、その訳の字。
pub fn message(r: MessageRow) -> Result<Message, String> {
    let time = |t: Option<&str>| t.map(datetime).transpose();
    let ceo_input_at = time(r.ceo_input_at.as_deref())?;
    Ok(Message {
        sent_at: datetime(&r.sent_at)?,
        delivered_at: time(r.delivered_at.as_deref())?,
        relayed_at: time(r.relayed_at.as_deref())?,
        // 前の名 `pmInputAt` にも同じ値を載せる（5.0.x までを読む呼び手のため。C4 で外す）。
        pm_input_at: ceo_input_at,
        ceo_input_at,
        created_at: datetime(&r.created_at)?,
        updated_at: datetime(&r.updated_at)?,
        sender: sender(
            r.session_issuer,
            r.session_ref,
            (r.session_id, r.session_name, r.session_kind),
            r.resolved_at.as_deref(),
        )?,
        project: r.project,
        id: r.message_id,
        key: r.key,
        heading: r.heading,
        from: r.from_name,
        to: r.to_name,
        text: r.text,
        state: r.state,
        via: r.via,
        // 1 以上の数（定義が見てある）。i32 に入らない数は置けない。
        deliveries: r.deliveries.and_then(|n| i32::try_from(n).ok()),
        reply_to: r.reply_to,
        to_project: r.to_project,
        route_id: r.route_id,
        cause_id: r.cause_id,
        cause_by: r.cause_by,
    })
}

/// 置いた・書き足した答え（`status` は 201 か 200）。
pub fn put_message_output(m: Message, status: i32) -> PutMessageOutput {
    PutMessageOutput {
        project: m.project,
        id: m.id,
        key: m.key,
        heading: m.heading,
        from: m.from,
        to: m.to,
        text: m.text,
        sent_at: m.sent_at,
        state: m.state,
        delivered_at: m.delivered_at,
        via: m.via,
        deliveries: m.deliveries,
        reply_to: m.reply_to,
        to_project: m.to_project,
        route_id: m.route_id,
        cause_id: m.cause_id,
        cause_by: m.cause_by,
        relayed_at: m.relayed_at,
        pm_input_at: m.pm_input_at,
        ceo_input_at: m.ceo_input_at,
        created_at: m.created_at,
        updated_at: m.updated_at,
        sender: m.sender,
        status,
    }
}
