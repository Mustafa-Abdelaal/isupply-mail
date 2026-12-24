//! Chinese, Japanese and Korean legacy charsets
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use mail_core::mime::parse;

// T10-AC3
#[test]
fn t10_ac3_gbk_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?GBK?B?sai827Wl?=\r\n\
               Content-Type: text/plain; charset=GBK\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               sai827Wl\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("报价单"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("报价单"));
}

// T10-AC3
#[test]
fn t10_ac3_gb18030_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?gb18030?B?t6LGsQ==?=\r\n\
               Content-Type: text/plain; charset=gb18030\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               t6LGsQ==\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("发票"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("发票"));
}

// T10-AC3
#[test]
fn t10_ac3_big5_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?Big5?B?s/i7+bPm?=\r\n\
               Content-Type: text/plain; charset=Big5\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               s/i7+bPm\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("報價單"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("報價單"));
}

// T10-AC3
#[test]
fn t10_ac3_shift_jis_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?Shift_JIS?B?jKmQz4+R?=\r\n\
               Content-Type: text/plain; charset=Shift_JIS\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               jKmQz4+R\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("見積書"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("見積書"));
}

// T10-AC3
#[test]
fn t10_ac3_iso_2022_jp_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?ISO-2022-JP?B?GyRCQEE1YT1xGyhC?=\r\n\
               Content-Type: text/plain; charset=ISO-2022-JP\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               GyRCQEE1YT1xGyhC\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("請求書"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("請求書"));
}

// T10-AC3
#[test]
fn t10_ac3_euc_kr_decodes_in_the_subject_and_body() {
    let raw = "Subject: =?EUC-KR?B?sN/A+7yt?=\r\n\
               Content-Type: text/plain; charset=EUC-KR\r\n\
               Content-Transfer-Encoding: base64\r\n\r\n\
               sN/A+7yt\r\n";
    let message = parse(raw.as_bytes());
    assert_eq!(message.subject.as_deref(), Some("견적서"));
    assert_eq!(message.body.text.as_deref().map(str::trim), Some("견적서"));
}
