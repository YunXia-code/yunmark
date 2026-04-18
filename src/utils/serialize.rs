// ============================================= //
// File: serilize.rs
// Created: ***
// 
// Description: 
// 1. 序列化工具 
// 
// - 序列化使用示例
// 在目标字段上方使用：#[serde(serialize_with = "serialize_vec_arc_str")]
// 
// ============================================= //


use std::sync::Arc;
use serde::Serializer;
use serde::ser::SerializeSeq;


/// ### 用于序列化 Arc<str>，将 Arc<str> 转换为普通字符串进行序列化
/// - arc: 输入的 Arc<str> 引用
/// - serializer: serde 序列化器
/// ### Returns
/// * serde 序列化结果，成功时为序列化后的字符串，失败时为序列化错误
pub fn serialize_arc_str<S>(arc: &Arc<str>, serializer: S) -> Result<S::Ok, S::Error> 
where S: Serializer {
    serializer.serialize_str(arc)
}

/// ### 用于序列化 Option<Arc<str>>，将 Option<Arc<str>> 转换为 Option<String> 进行序列化
/// - opt_arc_str: 输入的 Option<Arc<str>> 引用
/// - serializer: serde 序列化器
/// ### Returns
/// * serde 序列化结果，成功时为序列化后的字符串或 null，失败时为序列化错误
pub fn serialize_opt_arc_str<S>(opt_arc_str: &Option<Arc<str>>, serializer: S) -> Result<S::Ok, S::Error>
where S: Serializer {
    match opt_arc_str {
        Some(arc) => serializer.serialize_str(arc.as_ref()),
        None => serializer.serialize_none()
    }
}

/// ### 用于序列化 Vec<Arc<str>>，将 Vec<Arc<str>> 转换为 Vec<String> 进行序列化
/// - arc_vec: 输入的 Vec<Arc<str>> 引用
/// - serializer: serde 序列化器
/// ### Returns
/// * serde 序列化结果，成功时为序列化后的字符串数组，失败时为序列化错误
pub fn serialize_vec_arc_str<S>(arc_vec: &Vec<Arc<str>>, serializer: S) -> Result<S::Ok, S::Error>
where S: Serializer {
    let mut seq = serializer.serialize_seq(Some(arc_vec.len()))?;

    for arc in arc_vec {
        seq.serialize_element(arc.as_ref())?;
    }
    seq.end()
}


/// ### 用于序列化 Option<Vec<Arc<str>>>，将 Option<Vec<Arc<str>>> 转换为 Option<Vec<String>> 进行序列化
/// - opt_vec_arc_str: 输入的 Option<Vec<Arc<str>>> 引用
/// - serializer: serde 序列化器
/// ### Returns
/// * serde 序列化结果，成功时为序列化后的字符串数组或 null，失败时为序列化错误
pub fn serialize_opt_vec_arc_str<S>(opt_vec_arc_str: &Option<Vec<Arc<str>>>, serializer: S) -> Result<S::Ok, S::Error>
where S: Serializer {
    match opt_vec_arc_str {
        Some(arc_vec) => {
            let mut seq = serializer.serialize_seq(Some(arc_vec.len()))?;

            for arc in arc_vec {
                seq.serialize_element(arc.as_ref())?;
            }
            seq.end()
        }
        None => serializer.serialize_none()
    }
}