/// File: link_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联链接解析器


use std::sync::Arc;

use crate::cores::{
    inline_type::{ Inline, LinkInline },
    traits::InlineParser
};

/// 常量定义
const SPACE_CHAR: u8 = b' ';
const TAB_CHAR: u8 = b'\t';
const ESCAPE_CHAR: u8 = b'\\';

const LINK_START: u8 = b'[';
const LINK_END: u8 = b']';
const LINK_URL_OPEN: u8 = b'(';
const LINK_URL_CLOSE: u8 = b')';
const LINK_URL_DELIM_START: u8 = b'<';
const LINK_URL_DELIM_END: u8 = b'>';
const LINK_TITLE_DELIM_CHAR: u8 = b'"';

/// ### parse link whitespace character
/// - bytes: input byte array
/// - index: current index position
/// ### Returns
/// * return the index position of the next non-whitespace character
fn parse_link_ws(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && matches!(bytes[index], SPACE_CHAR | TAB_CHAR) {
        index += 1;
    }
    index
}

/// ### parse link unescaped character
/// - bytes: input byte array
/// - index: current index position
/// - target: target character
/// ### Returns
/// * return the index of the target character or None if not found
fn parse_link_unescaped(bytes: &[u8], mut index: usize, target: u8) -> Option<usize> {
    while index < bytes.len() {
        match bytes[index] {
            // 这里跳过被转义的字符，索引指向被转义字符的下一个位置
            ESCAPE_CHAR => index = index.saturating_add(2),
            // 守卫目标字符，如果找到则返回索引位置
            b if b == target => return Some(index),
            _ => index += 1
        }
    }
    None
}


#[derive(Clone)]
pub struct LinkInlineParser;

impl InlineParser for LinkInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        let bytes = content.as_bytes();
        if bytes.first() != Some(&LINK_START) {
            return None;
        }

        let label_end_index = parse_link_unescaped(bytes, 1, LINK_END)?;
        if label_end_index + 1 >= bytes.len() || bytes[label_end_index + 1] != LINK_URL_OPEN {
            return None;
        }

        let label_text = &content[1..label_end_index];

        let mut url_start_index = label_end_index + 2;
        url_start_index = parse_link_ws(bytes, url_start_index);
        if url_start_index >= bytes.len() {
            return None;
        }

        let (url_start, url_end, url_end_next_index) = if bytes[url_start_index] == LINK_URL_DELIM_START {
            let u_content_s = url_start_index + 1;
            let u_e = parse_link_unescaped(bytes, u_content_s, LINK_URL_DELIM_END)?;
            (u_content_s, u_e, u_e + 1)
        }
        else {
            let k = url_start_index;
            let mut l = url_start_index;
            let mut depth: usize = 0;

            while l < bytes.len() {
                match bytes[l] {
                    ESCAPE_CHAR => l = l.saturating_add(2),
                    LINK_URL_OPEN => {
                        depth += 1;
                        l += 1;
                    }
                    LINK_URL_CLOSE => {
                        if depth == 0 {
                            break;
                        }
                        depth -= 1;
                        l += 1;
                    }
                    SPACE_CHAR | TAB_CHAR => break,
                    _ => l += 1
                }
            }
            (k, l, l)
        };

        if url_end <= url_start {
            return None;
        }

        let mut title: Option<Arc<str>> = None;
        let mut next_index = parse_link_ws(bytes, url_end_next_index);

        // 识别 '"' / '''
        if next_index < bytes.len() && bytes[next_index] == LINK_TITLE_DELIM_CHAR || bytes[next_index] == b'\'' {
            let title_delim = bytes[next_index];
            let title_start = next_index + 1;
            let title_end = parse_link_unescaped(bytes, title_start, title_delim)?;
            let title_text = &content[title_start..title_end];
            title = Some(Arc::from(title_text));
            next_index = title_end + 1;

            next_index = parse_link_ws(bytes, next_index);
        }

        if next_index >= bytes.len() || bytes[next_index] != LINK_URL_CLOSE {
            return None;
        }

        let url_text = &content[url_start..url_end];
        if url_text.trim().is_empty() {
            return None;
        }

        let link_node = LinkInline {
            alt: label_text.to_string(),
            url: url_text.to_string(),
            title: title,
            children: None
        };

        Some((vec![Inline::Link(link_node)], next_index + 1))
    }
}