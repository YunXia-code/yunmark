/// File: latex_inline.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 内联公式解析器

use crate::cores::{
    inline_type::{ Inline, TextInline, LatexInline },
    traits::InlineParser
};
use crate::utils::string_pool::intern;


#[derive(Clone)]
pub struct LatexInlineParser;

impl InlineParser for LatexInlineParser {
    fn parse(&self, content: &str) -> Option<(Vec<Inline>, usize)> {
        if !content.starts_with('$') {
            return None;
        }

        let (marker, start_b_offset) = if content.starts_with("$$") {
            ("$$", 2)
        } else { ("$", 1) };
        let mut char_iter = content[start_b_offset..].char_indices();
        let mut escaped = false;

        while let Some((relative_b_offset, char)) = char_iter.next() {
            if escaped {
                escaped = false;
                continue;
            }

            if char == '\\' {
                escaped = true;
                continue;
            }

            if content[start_b_offset + relative_b_offset..].starts_with(marker) {
                let start = start_b_offset;
                let end = start_b_offset + relative_b_offset;
                let latex_text = &content[start..end];

                let origin_start = 0;
                let origin_end = end + marker.len();
                let origin_latex_text = &content[origin_start..origin_end];

                if !latex_text.trim().is_empty() {
                    let latex_node = LatexInline {
                        marker: marker.to_string(),
                        value: origin_latex_text.to_string(),
                        children: vec![
                            Inline::Text(
                                TextInline { 
                                    value: intern(latex_text.trim()).ok()?
                                }
                            )
                        ]
                    };

                    let c_byte = end + marker.len();

                    return Some((vec![
                        Inline::Latex(latex_node)
                    ], c_byte));
                } else { 
                    return None; 
                }
            }
        }

        None
    }
}
