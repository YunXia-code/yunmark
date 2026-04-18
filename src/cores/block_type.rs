#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]

/// File: block_type.rs
/// Created: 2026/04/08
/// 
/// ### Description
/// 
/// 1. 块结构定义

use serde::Serialize;
use std::sync::{ Arc, Mutex };
use crate::utils::serialize::{serialize_arc_str, serialize_opt_arc_str, serialize_opt_vec_arc_str, serialize_vec_arc_str};
use super::inline_type::Inline;

pub type Line = Arc<str>;
pub type Lines = Vec<Arc<str>>;


/// ### 段落块结构体
/// - content: 存储段落文本内容，使用Arc<str>以节省内存和提高性能
/// - lines: 可选的行列表，存储段落对应的原始行，使用serialize_vec_arc_str序列化
/// - inline: 可选的内联元素列表，存储段落内的内联结构
#[derive(Debug, Clone, Serialize)]
pub struct ParagraphBlock {
    #[serde(serialize_with = "serialize_arc_str")]
    pub content: Arc<str>,
    #[serde(serialize_with = "serialize_opt_vec_arc_str")]
    pub lines: Option<Lines>,
    pub inline: Option<Vec<Inline>>
}

/// ### 级标题结构体
/// - level: 存储标题级别
/// - content: 存储标题文本内容
/// - lines: 存储标题对应的原始行，使用serialize_vec_arc_str序列化
/// - inline: 可选的内联元素列表，存储标题内的内联
#[derive(Debug, Clone, Serialize)]
pub struct HeadingBlock {
    pub level: usize,
    pub content: String,
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines,
    pub inline: Option<Vec<Inline>>
}

/// ### 代码块结构体
/// - language: 可选的编程语言标识
/// - lines: 存储代码块内容的行列表，使用serialize_vec_arc_str序列化
#[derive(Debug, Clone, Serialize)]
pub struct CodeBlock {
    pub language: Option<String>,
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines
}

/// ### 公式块结构体
/// - value: 存储公式的原始文本内容
/// - lines: 存储公式块内容的行列表，使用serialize_vec_arc_str序列化
#[derive(Debug, Clone, Serialize)]
pub struct LatexBlock {
    pub value: String,
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines
}

/// ### 公式围栏类型枚举
/// - Dollar: 代表$$围栏
/// - Bracket: 代表\[\]围栏
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum LatexFenceKind {
    Dollar,
    Bracket
}

/// ### 分割线结构体
/// - lines: 存储分割线对应的原始行，使用serialize_vec_arc_str序列化
#[derive(Debug, Clone, Serialize)]
pub struct ThematicBlock {
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines
}

/// ### 引用块结构体
/// - lines: 存储引用块内容的行列表，使用serialize_vec_arc_str序列化
#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct QuoteBlock {
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines
}

/// ### 空行块结构体
/// - lines: 存储空行块对应的原始行，使用serialize_vec_arc_str序列化
#[derive(Debug, Clone, Serialize)]
pub struct BlankBlock {
    #[serde(serialize_with = "serialize_vec_arc_str")]
    pub lines: Lines
}

/// ### 列表块结构体
/// - items: 存储构建时的列表项列表
/// - lines: 可选的行列表，存储列表对应的原始行，使用serialize_opt_vec_arc_str序列化
/// - inline: 可选的内联元素列表，存储列表内的内联结构
#[derive(Debug, Clone, Serialize)]
pub struct ListBlock {
    pub items: Vec<UltimatelyListItem>,
    #[serde(serialize_with = "serialize_opt_vec_arc_str")]
    pub lines: Option<Lines>,
    pub inline: Option<Vec<Inline>>
}

/// ### 构建时列表子项
/// - list_type: 列表类型，分有序和无序
/// - indent: 列表项的缩进级别
/// - marker: 列表项的标记符
/// - content: 列表项的文本内容
/// - children: 列表项的子项列表
/// - inline: 可选的内联元素列表，存储列表项内的内联结构
#[derive(Debug, Clone, Serialize)]
pub struct UltimatelyListItem {
    pub list_type: ListType,
    pub indent: usize,
    pub marker: String,
    pub content: String,
    pub children: Vec<UltimatelyListItemChild>,
    pub inline: Option<Vec<Inline>>
}

/// ### 构建时列表子项的枚举
/// - Code: 存储代码块子项
/// - Paragraph: 存储段落块子项
/// - ListItem: 存储子列表项，使用Box包装以支持递归结构
#[derive(Debug, Clone, Serialize)]
pub enum UltimatelyListItemChild {
    Code(CodeBlock),
    Paragraph(ParagraphBlock),
    ListItem(Box<UltimatelyListItem>)  
}

/// ### 输出时列表子项
#[derive(Debug, Clone, Serialize)]
pub struct ListItem {
    pub list_type: ListType,
    pub indent: usize,
    pub marker: String,
    pub content: String,
    pub children: Vec<ListItemChild>,
    pub inline: Option<Vec<Inline>>,
}

/// ### 输出时列表子项的枚举
/// - ListItem: 存放的是子列表项的索引
#[derive(Debug, Clone, Serialize)]
pub enum ListItemChild {
    Code(CodeBlock),
    Paragraph(ParagraphBlock),
    ListItem(usize)
}

/// ### 列表类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum ListType {
    Unordered,
    Ordered
}

/// 块模型枚举
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data")]
#[allow(dead_code)]
pub enum Block {
    #[serde(rename = "heading")]
    Heading(HeadingBlock),
    #[serde(rename = "code")]
    Code(CodeBlock),
    #[serde(rename = "paragraph")]
    Paragraph(ParagraphBlock),
    #[serde(rename = "quote")]
    Quote(QuoteBlock),
    #[serde(rename = "latex")]
    Latex(LatexBlock),
    #[serde(rename = "list")]
    List(ListBlock),
    #[serde(rename = "thematic")]
    Thematic(ThematicBlock),
    #[serde(rename = "blank")]
    Blank(BlankBlock)
}