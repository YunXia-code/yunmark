/// File: em_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联斜体解析器

use crate::cores::{
    inline_type::{ Inline, EmInline, TextInline },
    traits::InlineParser
};
use crate::utils::string_pool::intern;

#[derive(Clone)]
pub struct EmInlineParser;

impl InlineParser for EmInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        let bytes = content.as_bytes();
        if bytes.first() != Some(&b'*') && bytes.first() != Some(&b'_') {
            return None;
        }

        let marker = content.chars().next()?;
        let mut char_iter = content[1..].char_indices();

        while let Some((relative_b_offset, char)) = char_iter.next() {
            if char == marker {
                let start = 1;
                let end = 1 + relative_b_offset;
                let em_text = &content[start..end];

                if !em_text.trim().is_empty() {
                    let em_node = EmInline {
                        marker: marker.to_string(),
                        children: vec![
                            Inline::Text(
                                TextInline { 
                                    value: intern(em_text).ok()?
                                }
                            )
                        ]
                    };

                    let c_byte = end + 1;
                    
                    return Some((vec![
                        Inline::Em(em_node)
                    ], c_byte));
                } else { 
                    return None; 
                }
            }
        }

        None
    }
}