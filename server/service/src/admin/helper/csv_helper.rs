//! CSV 拼装工具

/// 转义单个 CSV 单元格
pub fn escape(value: &str) -> String {
    if value.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// 拼装 CSV 文本，带 UTF-8 BOM 便于 Excel 直接打开
pub fn build(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut output = String::from("\u{feff}");
    output.push_str(
        &headers
            .iter()
            .map(|header| escape(header))
            .collect::<Vec<_>>()
            .join(","),
    );
    output.push_str("\r\n");

    for row in rows {
        output.push_str(
            &row.iter()
                .map(|cell| escape(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
        output.push_str("\r\n");
    }

    output
}
