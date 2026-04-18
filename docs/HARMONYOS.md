# HarmonyOS 编译与集成指南

本文档介绍如何将 YunMark 编译为 HarmonyOS 可用的动态链接库（`.so`），并集成到 ArkTS 项目中。

## 环境准备

### 1. 检查 OpenHarmony SDK

确保 DevEco Studio 已安装，并确认 SDK 中包含交叉编译工具链。

默认路径（请根据实际安装位置调整）：
`...\DevEco Studio\sdk\default\openharmony\native\llvm\x86_64-linux-ohos\bin`

检查以下目录是否存在：
- `aarch64-linux-ohos` 工具链（arm64 真机/模拟器）
- `x86_64-linux-ohos` 工具链（x86 模拟器）

### 2. 添加 Rust 编译目标

```bash
rustup target add aarch64-unknown-linux-ohos
rustup target add x86_64-unknown-linux-ohos
```

## Rust 配置
1. 修改 Cargo.toml
``` toml
[lib]
crate-type = ["rlib", "cdylib"](编译为动态链接库，鸿蒙需要)

[package.metadata.ohos]
target = ["arm64-v8a", "x86_64"]

[dependencies]
napi-ohos = "1.1.6"
napi-derive-ohos = "1.1.6"

[build-dependencies]
napi-build-ohos = "1.1.6"
```

2. 创建 .cargo/config.toml 并将下列配置写入
```toml
// 目标平台及链接器文件
[target.aarch64-unknown-linux-ohos]
linker = "自行补全路径连接到脚本文件/aarch64-unknown-linux-ohos-clang.bat"

[target.x86_64-unknown-linux-ohos]
linker = "自行补全路径连接到脚本文件/x86_64-unknown-linux-ohos.bat"
```

3. 创建链接器脚本（Windows）
```bat
// aarch64-unknown-linux-ohos-clang.bat
@echo off
"D:\...\DevEco_Studio\DevEco Studio\sdk\default\openharmony\native\llvm\bin\clang.exe" ^
  -target aarch64-linux-ohos ^
  --sysroot="D:\...\DevEco Studio\sdk\default\openharmony\native\sysroot" ^
  -Wl,--no-undefined ^
  -D__MUSL__ ^
  %*
  
// x86_64-unknown-linux-ohos-clang.bat
@echo off
"D:\...\DevEco Studio\sdk\default\openharmony\native\llvm\bin\clang.exe" ^
  -target x86_64-linux-ohos ^
  --sysroot="D:\...\DevEco_Studio\DevEco Studio\sdk\default\openharmony\native\sysroot" ^
  -Wl,--no-undefined ^
  -D__MUSL__ ^
  %*
```
> 请将 D:\\...替换为你的实际的SDK安装路径。

4. 在根目录下创建build.rs并写入
```rust
fn main() {
    napi_build_ohos::setup();
}
```

5. 示例代码
```rust
#![allow(dead_code)]

use std::sync::Arc;
use crate::entry::system_entry::system_api::ParserSession;
use napi_derive_ohos::napi;
use napi_ohos;

#[napi]
pub struct OhosMdParser {
    session: Arc<ParserSession>,
}

impl OhosMdParser {
    pub fn new() -> Self {
        Self {
            session: Arc::new(ParserSession::new()),
        }
    }

    pub fn incremental_json_process(&self, msg_id: String, chunk: String, is_final: bool) -> napi_ohos::Result<Option<String>> {
        let opt_value = self
            .session
            .incremental_to_json(&msg_id, &chunk, is_final)
            .map_err(|e| {
                napi_ohos::Error::from_reason(format!("Incremental process error: {}", e))
            })?;

        match opt_value {
            Some(v) => serde_json::to_string(&v)
                .map(Some)
                .map_err(|e| napi_ohos::Error::from_reason(e.to_string())),
            None => Ok(None),
        }
    }

    pub fn full_json_process(&self, block: String) -> napi_ohos::Result<Option<String>> {
        let opt_value = self
            .session
            .full_to_json(block.as_str())
            .map_err(|e| napi_ohos::Error::from_reason(format!("Full process error: {}", e)))?;

        match opt_value {
            Some(v) => serde_json::to_string(&v)
                .map(Some)
                .map_err(|e| napi_ohos::Error::from_reason(e.to_string())),
            None => Ok(None),
        }
    }
}

#[napi]
pub fn create_md_parser() -> OhosMdParser {
    OhosMdParser::new()
}

#[napi]
pub fn mark_full_to_json(parser: &OhosMdParser, block: String) -> napi_ohos::Result<Option<String>> {
    parser.full_json_process(block)
}

#[napi]
pub fn mark_incremental_to_json(parser: &OhosMdParser, msg_id: String, chunk: String, is_final: bool) -> napi_ohos::Result<Option<String>> {
    parser.incremental_json_process(msg_id, chunk, is_final)
}
```

6. 编译
```bash
cargo build --target aarch64-unknown-linux-ohos --release
cargo build --target x86_64-unknown-linux-ohos --release
```

7. 编译包位置

- aarch64：`target/aarch64-unknown-linux-ohos/release/`
- x86_64同理


## HarmonyOS 项目集成
1. 将 .so 文件放入  HarmonyOS 项目对应目录：
```text
entry/libs/arm64-v8a/
entry/libs/x86_64/
```

2. 创建 TypeScript 声明文件
> 注意：声明文件后缀必须为 `.d.ts`，不可以是 `.ets`。

```typescript
declare module 'libyunmark.so' {
  export interface IOhosMdParser {}
  export function createMdParser(): IOhosMdParser;
  export function mark_full_to_json(parser: IOhosMdParser, block: string): string | null
  export function mark_incremental_to_json(parser: IOhosMdParser, msg_id: string, chunk: string, bool: boolean): string | null
}
```

3. 调用示例
```ts
import { IOhosMdParser, createMdParser, mark_full_to_json, mark_incremental_to_json } from 'libyunmark.so';

const parser: IOhosMdParser = createMdParser();

// 全量解析
const result_1: string | null = mark_full_to_json(parser, "# Hello\n\nWorld!");
console.log(result_1);

// 增量解析
const chunks = ["# Hello", "\n\n", "**World**"];
const msgId = "doc-001";

chunks.forEach((chunk, index) => {
  const isFinal = index === chunks.length - 1;
  const result_2: string | null = mark_incremental_to_json(parser, msgId, chunk, isFinal);
  if (result_2) {
    console.log(`实时输出: ${result}`);
  }
});
```