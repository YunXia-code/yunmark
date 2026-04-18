/// File: quote.rs
/// Created: /
/// 
/// ### Description
/// 
/// 1. 块引用解析器

// 引用解析器
use crate::cores::{
    block_type::{ Line, Lines, Block, QuoteBlock },
    traits::{ BlockParser, ParseStrategy, ParserData, ParsingContext }
};

// 特殊说明：在引用块中如果引用块是最后一行的话，那么测试时手动加上一行任意数据，在实际生产中会由主调度器自行解决
// 当前的引用块无嵌套层级，需改进，用栈维护

// fn parse_quote_line(bytes: &[u8]) -> bool {
    
// }

// =============== 实现 ==============
#[derive(Debug, Clone)]
pub struct QuoteParser;

impl BlockParser for QuoteParser {
    fn parse_strategy_ability(&self) -> ParseStrategy {
        ParseStrategy::Incremental
    }

    fn detect(&self, lines: &[Line], start: usize) -> bool {
        if let Some(line) = lines.get(start) {
            line.trim_start().starts_with('>')
        } else { 
            false 
        }
    }

    fn start_data(&self, lines: &[Line], start: usize) -> Option<(ParserData, Option<String>)> {
        if let Some(line) = lines.get(start) {
            if line.trim_start().starts_with('>') {
                Some((ParserData::Quote { lines: vec![line.clone()] }, None))
            } else { 
                None 
            }
        } else { 
            None 
        }
    }

    fn can_continue(&self, context: &ParsingContext) -> bool {
        matches!(context.open_data, Some(ParserData::Quote { .. }))
    }

    fn continue_parse(&self, context: &mut ParsingContext, lines: &[Line], mut start: usize) -> Option<(Block, usize)> {
        let ParserData::Quote { 
            lines: quote_lines
        } = context.open_data.as_mut()? else { return None; };

        while start < lines.len() {
            let line = &lines[start];

            if line.trim_start().starts_with('>') {
                quote_lines.push(line.clone());
                start += 1;
            } else {
                if !quote_lines.is_empty() {
                    let block = Block::Quote(QuoteBlock {
                        lines: std::mem::take(quote_lines)
                    });

                    context.open_block = None;
                    context.open_data = None;
                    return Some((block, start));
                } else {
                    break;
                }
            }
        }

        None
    }

    fn parse(&self, lines: &[Line], start: usize) -> Option<(Block, usize)> {
        if let Some(line) = lines.get(start) {
            if line.trim_start().starts_with('>') {
                let mut quote_lines: Lines = vec![];
                let mut end_line_index = start;

                while end_line_index < lines.len() {
                    if let Some(current_line) = lines.get(end_line_index) {
                        if current_line.trim_start().starts_with('>') {
                            quote_lines.push(current_line.clone());
                            end_line_index += 1;
                        } else { 
                            break; 
                        }
                    } else { 
                        break; 
                    }
                }

                if quote_lines.is_empty() {
                    return None;
                }

                let block = QuoteBlock {
                    lines: quote_lines
                };

                Some((Block::Quote(block), end_line_index))
            } else { 
                None 
            }
        } else { 
            None 
        }
    }

}