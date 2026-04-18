/// File: image_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联图片解析器

use std::sync::Arc;

use crate::cores::{
    inline_type::{ Inline, ImageInline },
    traits::InlineParser
};

// 当前的解析规则：
// 1. ![Alt Text](URL)
// 2. ![Alt Text](URL "Title")
// 3. ![Alt Text](<URL> 'Title')


/// 常量定义
const SPACE_CHAR: u8 = b' ';
const TAB_CHAR: u8 = b'\t';
const ESCAPE_CHAR: u8 = b'\\';

const IMAGE_LINK_START_ONE: u8 = b'!';
const IMAGE_LINK_START_TWO: u8 = b'[';
const IMAGE_LINK_CLOSE: u8 = b']';
const IMAGE_LINK_URL_OPEN: u8 = b'(';
const IMAGE_LINK_URL_CLOSE: u8 = b')';
const IMAGE_LINK_URL_DELIM_START: u8 = b'<';
const IMAGE_LINK_URL_DELIM_END: u8 = b'>';
const IMAGE_LINK_TITLE_DELIM_CHAR: u8 = b'"';


/// ### 解析图片链接空白字符
/// - bytes 输入字节组
/// - index 当前索引位置
/// ### Returns
/// * 返回下一个非空白字符的索引位置
fn parse_image_link_ws(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && matches!(bytes[index], SPACE_CHAR | TAB_CHAR) {
        index += 1;
    }
    index
}

/// ### 解析图片链接未转义字符
/// - bytes 输入字节组
/// - index 当前索引位置
/// - target 目标字符
/// ### Returns
/// * 返回目标字符的索引位置，如果未找到则返回 None
fn parse_image_link_unescaped(bytes: &[u8], mut index: usize, target: u8) -> Option<usize> {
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
pub struct ImageInlineParser;

impl InlineParser for ImageInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        let bytes = content.as_bytes();
        // Prerequisite One: check the bytes sequence of the "!["
        if bytes.len() < 4 || (bytes.first() != Some(&IMAGE_LINK_START_ONE) || bytes.get(1) != Some(&IMAGE_LINK_START_TWO)) {
            return None;
        }

        // this is skip the "![" and continue to check backward
        let alt_end_index = parse_image_link_unescaped(bytes, 2, IMAGE_LINK_CLOSE)?;
        // Prerequsite Two: check the bytes sequence of the "("
        if alt_end_index + 1 >= bytes.len() || bytes[alt_end_index + 1] != IMAGE_LINK_URL_OPEN {
            return None;
        }

        let alt_text = &content[2..alt_end_index];

        // here the search starts immediately following the "]("
        let mut url_start_index = alt_end_index + 2;
        // 跳过可能的前导空格等
        url_start_index = parse_image_link_ws(bytes, url_start_index);
        if url_start_index >= bytes.len() {
            return None;
        }

        // commonMark规范
        // 在正式内容开始往后查找
        let (url_start, url_end, url_end_next_idx) = if bytes[url_start_index] == IMAGE_LINK_URL_DELIM_START {
            let u_content_s = url_start_index + 1;
            let u_e = parse_image_link_unescaped(bytes, u_content_s, IMAGE_LINK_URL_DELIM_END)?;
            (u_content_s, u_e, u_e + 1)
        }
        // 普通URL解析
        else {
            let k = url_start_index;
            let mut l = url_start_index;
            let mut depth: usize = 0;

            while l < bytes.len() {
                match bytes[l] {
                    ESCAPE_CHAR => l = l.saturating_add(2),
                    IMAGE_LINK_URL_OPEN => {
                        depth += 1;
                        l += 1;
                    }
                    IMAGE_LINK_URL_CLOSE => {
                        if depth == 0 {
                            break;
                        } else {
                            depth -= 1;
                            l += 1;
                        }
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

        // 解析commonMark规范的标题
        let mut title: Option<Arc<str>> = None;
        let mut next_index = parse_image_link_ws(bytes, url_end_next_idx);

        if next_index < bytes.len() && bytes[next_index] == IMAGE_LINK_TITLE_DELIM_CHAR || bytes[next_index] == b'\'' {
            let title_delim = bytes[next_index];
            let title_start = next_index + 1;
            let title_end = parse_image_link_unescaped(bytes, title_start, title_delim)?;
            let title_text = &content[title_start..title_end];
            title = Some(Arc::from(title_text));
            next_index = title_end + 1;
            // 跳过 '"' 与 ")" 之间的空白符
            next_index = parse_image_link_ws(bytes, next_index);
        }

        // 结束条件
        if next_index >= bytes.len() || bytes[next_index] != IMAGE_LINK_URL_CLOSE {
            return None;
        }

        let url_text = &content[url_start..url_end];
        if url_text.trim().is_empty() {
            return None;
        }

        let image_node = ImageInline {
            alt: alt_text.to_string(),
            url: url_text.to_string(),
            title: title,
            children: None
        };

        Some((vec![Inline::Image(image_node)], next_index + 1))
    }
}