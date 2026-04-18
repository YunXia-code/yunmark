
use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use yunmark::ParserSession;

// // 同步解析性能测试
fn bench_full_parse(c: &mut Criterion) {
    let input_path = include_str!("../test_txt/spec.txt");
    let parser_session = ParserSession::new();
    
    c.benchmark_group("解析器性能")
        .bench_function("解析中型文档", |b| {
            b.iter(|| {
                let input = black_box(input_path);
                let result = parser_session.full_to_json(input);
                let _ = black_box(result);
            })
        });
}

// 增量解析性能测试
fn bench_incremental_parse(c: &mut Criterion) {
    let input_path = include_str!("../test_txt/spec.txt");
    let parser_session = ParserSession::new();

    fn chunk_text(text: &str, chunk_size: usize) -> Vec<String> {
        text.chars().collect::<Vec<char>>().chunks(chunk_size)
        .map(|c| c.iter().collect()).collect()
    }

    let small_chunk = chunk_text(input_path, 16);
    let msg_id = "performance_test_msg";

    c.benchmark_group("增量解析器性能")
        .bench_function("中型增量解析流程", |b| {
            b.iter(|| {
                let chunks = black_box(&small_chunk);
                let mut count = 0usize;
                
                for (i, chunk) in chunks.iter().enumerate() {
                    let is_final = i == chunks.len() - 1;
                    let result = parser_session.incremental_to_json(
                        msg_id, 
                        chunk, 
                        is_final);
                    if let Ok(Some(_json_data)) = result {
                        count += 1;
                    };
                }
                black_box(count);
            });
        });
}

criterion_group!(benches, bench_full_parse, bench_incremental_parse);
criterion_main!(benches);