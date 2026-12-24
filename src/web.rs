//! Reading other websites.

/// Turns the bytes of a page into text, in the encoding that it names.
pub fn decode(body: &[u8], content_type: &str, is_html: bool) -> String {
    use encoding_rs::{Encoding, UTF_8};
    let named = |text: &str| {
        let label = text.split("charset=").nth(1)?.trim_start_matches(['"', '\'']);
        let label = label.split(|c: char| !(c.is_ascii_alphanumeric() || "-_:".contains(c))).next()?;
        Encoding::for_label(label.as_bytes())
    };
    // Pages may name their encoding near the top instead of in the header.
    let top = || String::from_utf8_lossy(&body[..body.len().min(1024)]).to_ascii_lowercase();
    let encoding = named(content_type).or_else(|| if is_html { named(&top()) } else { None }).unwrap_or(UTF_8);
    encoding.decode(body).0.into_owned()
}
