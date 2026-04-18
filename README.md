# YunMark

[![Crates.io](https://img.shields.io/crates/v/yunmark.svg)](https://crates.io/crates/yunmark)
[![Docs.rs](https://docs.rs/yunmark/badge.svg)](https://docs.rs/yunmark)

**一个支持增量解析的 Markdown 解析库，输出 JSON AST。**

专为实时协作编辑、流式处理、跨平台场景设计。目前已适配 **Tauri** 和 **HarmonyOS**。

## 快速开启

### 安装

```toml
[dependencies]
yunmark = "0.1.0"
```

### 特性
- 增量解析：逐块输入文本，实时输出 JSON AST
- 全量解析：支持传统一次性解析
- 会话管理：通过 `msg_id` 区分多个独立的解析流
- 自动化初始化：解析器自动注册，无需手动配置
- 跨平台：支持 Tauri（桌面端）和 HarmonyOS（移动端）

### 文档
完整API文档请访问

### 目标平台
| 平台 | 状态 | 说明 |
|--|--|--|
| Rust（所有平台）| 稳定 | 核心库 |
| Tauri | 支持 | 桌面端应用 |
| HarmonyOS| 支持 | 移动端应用 |

> 详细的 HarmonyOS 编译与集成指南请参考[HarmonyOS 文档](doce/HARMONYOS.md)

### 支持的 Markdown 语法
#### 块级元素
- 标题
- 代码块
- 公式块
- 列表
- 引用
- 分割线
- 空白行

### 内联元素
- 粗体
- 斜体
- 行内代码
- 行内公式
- 链接
- 图片

### 项目结构
```
src/
├── cores/          # 核心解析器（块级 / 内联调度与解析）
├── entry/          # 库入口（全量 / 增量 API）
├── parserregister/ # 解析器注册与自动初始化
├── dataoutput/     # 输出配置与序列化
├── datapipeline/   # 数据管道
├── typeoutput/     # 输出类型
├── utils/          # 工具模块（错误处理 / 性能监控 / 字符池等）
├── third_party_library_encapsulation/  # 三方库封装
└── lib.rs          # 库根文件
```

### 主要依赖
| 依赖 | 用途 |
|--|--|
| parking_lot |	高性能同步原语 |
| ctor | 库加载时自动初始化解析器 |
| dashmap	| 并发 HashMap |
| serde_json | JSON 序列化 |
| thiserror | 错误处理 |
| tokio |	异步运行时 |

### 许可证
本项目采用**双协议授权**：

- **代码部分**：[MIT](LICENSE-MIT)
- **文档与非商业使用**：[CC BY-NC 4.0](LICENSE-CC)

简言之：
- 个人学习、研究、开源项目可自由使用
- 必须保留作者署名
- 商业产品/SaaS 集成：暂不授权（库仍在完善中）