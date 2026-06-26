# pdfana — PDF 全文分析工具

一个使用 Rust 编写的命令行 PDF 全文分析工具。支持提取 PDF 元数据、文本内容，进行统计分析，并以终端彩色输出、Markdown 报告、JSON 数据三种格式呈现结果。

## 功能

- 元数据提取: 标题、作者、主题、创建程序、生产者、PDF 版本、页数
- 全文提取: 逐页提取文本内容（支持中文等多语言 Unicode 字符）
- 统计分析: 总字符数、总词数、总行数、每页统计、语言检测（中/英）、字体使用统计
- 三种输出格式:
  - 终端: 带颜色的格式化摘要（支持 --quiet 简洁模式）
  - Markdown: 完整分析报告 .md 文件
  - JSON: 结构化数据 .json 文件

## 编译与运行

### 前置条件

- Rust 1.70 或更高版本

### 编译

cargo build --release

### 运行

# 终端输出（默认）
cargo run --release -- example.pdf

# 简洁输出
cargo run --release -- example.pdf --quiet

# 生成 Markdown 报告
cargo run --release -- example.pdf --format markdown

# 生成 JSON 数据
cargo run --release -- example.pdf --format json

# 指定输出目录
cargo run --release -- example.pdf --format markdown --output-dir ./reports

## 项目结构

src/
  main.rs            程序入口
  lib.rs             库入口（模块声明）
  cli.rs             CLI 参数解析（clap）与执行流程
  parser/
    mod.rs           PDF 解析器（自定义实现）
    metadata.rs      元数据提取
    content.rs       文本内容提取（Python + 回退策略）
  analysis/
    mod.rs           统计分析入口
    stats.rs         统计计算（含生命周期标注）
    text.rs          文本分析（语言检测）
  output/
    mod.rs           输出格式 trait 定义
    terminal.rs      终端彩色输出
    markdown.rs      Markdown 报告
    json.rs          JSON 序列化

## 依赖

- clap — 命令行参数解析
- serde / serde_json — 数据序列化
- colored — 终端彩色输出
- chrono — 日期时间处理

## Rust 核心特性体现

- 所有权与借用: 函数签名均使用 &str / &[u8] 引用
- struct / enum: AnalysisResult、PageInfo、Metadata、OutputFormat 等
- trait: OutputFormatter trait，三种输出格式分别实现
- 泛型: 数据序列化使用 Serialize 泛型 trait
- 生命周期: TextStats<'a> 结构体持有 &'a str 引用
- 错误处理: 自定义 AppError 枚举，使用 Result + ? 传播

## 测试

cargo test

包含 18 个单元测试和 4 个集成测试。
