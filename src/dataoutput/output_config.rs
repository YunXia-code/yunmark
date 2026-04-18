/// File: output_config.rs
/// Created: /
/// Version: 0.1.1
/// 
/// ### Description
/// 
/// 1. 输出配置文件

use xxhash_rust::xxh3::xxh3_64;

/// #### 哈希算法枚举
#[derive(Clone)]
pub enum HashAlgo {
    Xxh3_64
}

/// #### 哈希配置，用于生成块ID等场景
/// - `algo`: 哈希算法，目前支持MD5
/// - `truncate`: 可选的截断长度，生成的哈希值将被截断到指定长度，默认为12字符
pub struct HashConfig {
    pub algo: HashAlgo,
    pub truncate: Option<usize>
}

impl Default for HashConfig {
    fn default() -> Self {
        Self { algo: HashAlgo::Xxh3_64, truncate: Some(12) }
    }
}

/// #### 根据输入的字节和哈希配置生成哈希值
/// - `bytes`: 输入的字节数据
/// - `config`: 哈希配置，指定算法和截断长度
pub fn generate_id_from_bytes(bytes: &[u8], config: &HashConfig) -> String {
    let string_result = match config.algo {
        HashAlgo::Xxh3_64 => {
            format!("{:016x}", xxh3_64(bytes))
        }
    };

    if let Some(n) = config.truncate {
        string_result.chars().take(n).collect()
    } else {
        string_result
    }
}