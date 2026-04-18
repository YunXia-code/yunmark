/// File: strong_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联粗体解析器

use crate::cores::{
    inline_type::{ Inline, TextInline, StrongInline },
    traits::InlineParser 
};
use crate::utils::string_pool::intern;


#[derive(Clone)]
pub struct StrongInlineParser;

impl InlineParser for StrongInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        if !content.starts_with("**") && !content.starts_with("__") {
            return None;
        }

        let marker = if content.starts_with("**") {
            "**"
        } else { "__" };
        let mut char_iter = content[2..].char_indices();

        while let Some((relative_b_offset, _)) = char_iter.next() {
            if content[2 + relative_b_offset..].starts_with(marker) {
                let start = 2;
                let end = 2 + relative_b_offset;
                let strong_text = &content[start..end];

                if !strong_text.trim().is_empty() {
                    let strong_node = StrongInline {
                        marker: marker.to_string(),
                        children: vec![
                            Inline::Text(
                                TextInline { 
                                    value: intern(strong_text).ok()?
                                }
                            )
                        ]
                    };

                    let c_byte = end + 2;

                    return Some((vec![
                        Inline::Strong(strong_node)
                    ], c_byte));
                } else { 
                    return None; 
                }
            }
        }

        None
    }
}
