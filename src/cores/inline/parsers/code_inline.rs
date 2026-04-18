/// File: code_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联代码解析器

use crate::cores::{
    inline_type::{ Inline, TextInline, CodeInline },
    traits::{ InlineParser }
};
use crate::utils::string_pool::intern;

/// 常量定义
const CODE_INLINE_CHAR: u8 = b'`';

#[derive(Clone)]
pub struct CodeInlineParser;

impl InlineParser for CodeInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        let bytes = content.as_bytes();
        if bytes.first() != Some(&CODE_INLINE_CHAR) {
            return None;
        }

        // 开栏数量记录
        let mut open_fence_len: usize = 0;
        while open_fence_len < bytes.len() && bytes[open_fence_len] == CODE_INLINE_CHAR {
            open_fence_len += 1;
        }

        let mut content_idx: usize = open_fence_len;
        while content_idx < bytes.len() {
            // 持续推进查找闭栏位置
            if bytes[content_idx] == CODE_INLINE_CHAR {
                let close_fence_start = content_idx;
                while content_idx < bytes.len() && bytes[content_idx] == CODE_INLINE_CHAR {
                    content_idx += 1;
                }

                let close_fence_len = content_idx - close_fence_start;

                if close_fence_len == open_fence_len {
                    let code_text = &content[open_fence_len..close_fence_start];
                    if code_text.is_empty() {
                        return None;
                    }

                    let code_node = CodeInline {
                        children: vec![Inline::Text(TextInline {
                            value: intern(code_text).ok()?
                        })]
                    };

                    return Some((vec![Inline::Code(code_node)], content_idx + 1));
                }
                continue;
            }
            content_idx += 1;
        }
        None
    }
}