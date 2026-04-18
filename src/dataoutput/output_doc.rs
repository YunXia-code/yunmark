/// File: output_doc.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 
/// 1. 输出格式文件


use serde::Serialize;
use crate::cores::block_type::Block;
use crate::dataoutput::output_config::{ HashConfig, generate_id_from_bytes };


/// 输出块结构体
#[derive(Serialize, Debug)]
pub struct OutputBlock {
    pub id: String,
    #[serde(flatten)]
    pub block: Block,
}


/// 根据块内容生成唯一ID
/// - block 块内容
/// - 返回 生成的唯一ID
pub fn generate_id_from_block(block: &Block) -> String {
    let bytes = match serde_json::to_vec(block) {
        Ok(b) => b,
        Err(_) => {
            format!("{:#?}", block).into_bytes()
        }
    };

    generate_id_from_bytes(&bytes, &HashConfig::default())
}


