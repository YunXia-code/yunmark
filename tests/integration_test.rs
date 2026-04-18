
use std::fs;
use yunmark::ParserSession;

#[test]
fn incremental_test() -> Result<(), Box<dyn std::error::Error>> {
    let input_path = "test_txt.txt";
    let output_path = "incremental_test_output.json";

    let parser_session = ParserSession::new();
    let content = fs::read_to_string(input_path)?;
    let chars: Vec<char> = content.chars().collect();
    let mut chunks = vec![];

    for chunk_chars in chars.chunks(5) {
        chunks.push(chunk_chars.iter().collect::<String>());
    }

    let msg_id = "test_message_001";
    for (i, chunk) in chunks.iter().enumerate() {
        let is_final = i == chunks.len() - 1;

        match parser_session.incremental_to_json(msg_id, chunk, is_final) {
            Ok(Some(json_data)) => {
                let json_result = serde_json::to_string_pretty(&json_data)?;
                fs::write(output_path, json_result)?;
            },
            Ok(None) => {
                // 没有新的输出
            },
            Err(e) => {
                eprintln!("解析错误: {}", e);
            }
        }
    }
    Ok(())
}


#[test]
fn full_test() -> Result<(), Box<dyn std::error::Error>> {
    let input_path = "test_txt.txt";
    let output_path = "full_test_output.json";

    let parser_session = ParserSession::new();
    let content = fs::read_to_string(input_path)?;

    match parser_session.full_to_json(&content) {
        Ok(Some(value)) => {
            let json_result = serde_json::to_string_pretty(&value)?;
            fs::write(output_path, json_result)?;
        },
        Ok(None) => {
            eprintln!("全量解析完成，没有生成内容")
        },
        Err(_e) => {
            eprintln!("全量解析错误")
        }
    }
    Ok(())
}
