#![allow(unused_variables)]
#![allow(unused_imports)]
#![allow(dead_code)]

/// File: inline_type.rs
/// Created: 2026/04/09
/// 
/// ### Description
/// 
/// 1. 内联结构定义


use serde::Serialize;
use std::sync::{ Arc, Mutex };
use crate::utils::serialize::{serialize_arc_str, serialize_opt_arc_str, serialize_opt_vec_arc_str, serialize_vec_arc_str};

/// ### 文本内联结构体
/// - value: 存储文本内容，使用serialize_arc_str序列化
#[derive(Debug, Clone, Serialize)]
pub struct TextInline {
    #[serde(serialize_with = "serialize_arc_str")]
    pub value: Arc<str> 
}

/// ### 加粗内联结构体
/// - marker: 存储加粗标记符
/// - children: 存储加粗内联元素的子元素列表
#[derive(Debug, Clone, Serialize)]
pub struct StrongInline {
    pub marker: String,
    pub children: Vec<Inline>
}

/// ### 斜体内联结构体
/// - marker: 存储斜体标记符
/// - children: 存储斜体内联元素的子元素列表
#[derive(Debug, Clone, Serialize)]
pub struct EmInline {
    pub marker: String,
    pub children: Vec<Inline>
}

/// ### 代码内联结构体
/// - children: 存储代码内联元素的子元素列表
#[derive(Debug, Clone, Serialize)]
pub struct CodeInline {
    pub children: Vec<Inline>
}

/// ### 链接内联结构体
/// - alt: 存储链接的替代文本
/// - url: 存储链接的URL地址
/// - children: 可选的内联元素列表，存储链接内的内联结构
#[derive(Debug, Clone, Serialize)]
pub struct LinkInline {
    pub alt: String,
    pub url: String,
    #[serde(serialize_with = "serialize_opt_arc_str")]
    pub title: Option<Arc<str>>,
    pub children: Option<Vec<Inline>>
}

/// ### 图片内联结构体
/// - alt: 存储图片的替代文本
/// - url: 存储图片的URL地址
/// - title: 可选的图片标题
/// - children: 可选的内联元素列表，存储图片内的内联结构
#[derive(Debug, Clone, Serialize)]
pub struct ImageInline {
    pub alt: String,
    pub url: String,
    #[serde(serialize_with = "serialize_opt_arc_str")]
    pub title: Option<Arc<str>>,
    pub children: Option<Vec<Inline>>
}

/// !!!删除线解析器并未有任何实现
/// ### 删除线内联结构体
/// - marker: 可选的删除线标记符，存储删除线的标
/// - children: 存储删除线内联元素的子元素列表
#[derive(Debug, Clone, Serialize)]
pub struct StrikeInline {
    pub marker: Option<String>,
    pub children: Vec<Inline>
}

/// ### 公式内联结构体
/// - marker: 存储公式标记符
/// - value: 存储公式的原始文本内容
/// - children: 存储公式内联元素的子元素列表
#[derive(Debug, Clone, Serialize)]
pub struct LatexInline {
    pub marker: String,
    pub value: String,
    pub children: Vec<Inline>
}

/// ### 块内联模型枚举
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum Inline {
    #[serde(rename = "Text")]
    Text(TextInline),
    #[serde(rename = "Strong")]
    Strong(StrongInline),
    #[serde(rename = "Em")]
    Em(EmInline),
    #[serde(rename = "Code")]
    Code(CodeInline),
    #[serde(rename = "Link")]
    Link(LinkInline),
    #[serde(rename = "Image")]
    Image(ImageInline),
    #[serde(rename = "Strike")]
    Strike(StrikeInline),
    #[serde(rename = "Latex")]
    Latex(LatexInline)
}