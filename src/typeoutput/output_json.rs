#![allow(dead_code)]

/// File: output_json.rs
/// Created: 2026-04-11
/// Version: 0.1.0
/// 
/// ### Description
/// 
/// 1. json 输出类型

use crate::{
    cores::block_type::Block, 
    dataoutput::output_doc::{ OutputBlock, generate_id_from_block }, 
    utils::error_handle::error::ParserResult
};

pub fn to_json_block(blocks: Vec<Block>) -> ParserResult<serde_json::Value> {
    let output_blocks = blocks.into_iter().map(|block| {
        let id = generate_id_from_block(&block);
        OutputBlock { id, block }
    }).collect::<Vec<OutputBlock>>();
    
    Ok(serde_json::json!({
        "blocks": output_blocks
    }))
}

pub fn to_json_incremental_block(msg_id: &str, blocks: Vec<Block>) -> ParserResult<serde_json::Value> {
    let output_blocks = blocks.into_iter().map(|block| {
        let id = generate_id_from_block(&block);
        OutputBlock { id, block }
    }).collect::<Vec<OutputBlock>>();
    
    Ok(serde_json::json!({
        "msg_id": msg_id,
        "blocks": output_blocks
    }))
}

