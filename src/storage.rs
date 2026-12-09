//! 持久化存储（0.1.3）：自研轻量文本格式，无外部依赖（Cargo 仅 cpui/png）。
//!
//! 格式：首行 `CP1\t<limit>`，其后每行一条记录：
//!   `<id>\t<seq>\t<copies>\t<fav 0/1>\t<tags 逗号分隔>\t<text 转义后>`
//! 文本转义：`\` → `\\`，换行 → `\n`，制表 → `\t`（反序列化时逆序还原）。
//! 纯函数 serialize/deserialize + 单测；文件 IO 在 ui 层调用（固定路径）。

use crate::model::{ClipItem, History};

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => { out.push('\\'); out.push(other); }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// 序列化历史为文本（供写盘）。
pub fn serialize(h: &History) -> String {
    let mut lines = vec![format!("CP2\t{}", h.limit())];
    for it in &h.items {
        let fav = if it.favorite { 1 } else { 0 };
        let tags = it.tags.join(",");
        // CP2 格式：新增 note、source 两个字段（0.2.1）。
        lines.push(format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            it.id, it.seq, it.copies, fav, escape(&tags), escape(&it.text),
            escape(&it.note), escape(&it.source)
        ));
    }
    lines.join("\n")
}

/// 导出为可读文本（人类阅读/分享用，区别于 CP1 机器格式）。
pub fn export_readable(h: &History) -> String {
    let mut out = String::new();
    out.push_str("ClipPick · 拾零 — 剪贴板历史导出\n");
    out.push_str(&format!("导出条数：{} · 容量上限：{}\n", h.items.len(), h.limit()));
    out.push_str("========================================\n\n");
    for it in &h.visible("") {
        out.push_str(&format!("[{}] {}\n", it.seq, it.text));
        let mut meta = format!("    {} 字符 · 复制 {} 次", it.char_count(), it.copies);
        if it.favorite { meta.push_str(" · 已收藏"); }
        if !it.tags.is_empty() { meta.push_str(&format!(" · 标签: {}", it.tags.join(", "))); }
        if !it.note.is_empty() { meta.push_str(&format!(" · 备注: {}", it.note)); }
        if !it.source.is_empty() { meta.push_str(&format!(" · 来源: {}", it.source)); }
        out.push_str(&meta);
        out.push_str("\n\n");
    }
    out
}

/// 反序列化文本为历史；格式错误返回 None（不污染现有数据）。
pub fn deserialize(data: &str) -> Option<History> {
    let mut lines = data.lines();
    let header = lines.next()?;
    let (magic, limit) = header.split_once('\t')?;
    if magic != "CP2" && magic != "CP1" {
        return None;
    }
    let is_v2 = magic == "CP2";
    let limit: usize = limit.parse().ok()?;
    let mut items = Vec::new();
    for line in lines {
        let parts: Vec<&str> = line.splitn(8, '\t').collect();
        // CP2 需 8 字段；CP1 旧格式 6 字段。
        if parts.len() < 6 || (!is_v2 && parts.len() < 6) || (is_v2 && parts.len() < 8) {
            return None;
        }
        let id: u64 = parts[0].parse().ok()?;
        let seq: u64 = parts[1].parse().ok()?;
        let copies: u32 = parts[2].parse().ok()?;
        let favorite = parts[3] == "1";
        let tags_raw = unescape(parts[4]);
        let tags: Vec<String> = if tags_raw.is_empty() {
            Vec::new()
        } else {
            tags_raw.split(',').map(|t| t.to_owned()).collect()
        };
        let text = unescape(parts[5]);
        let mut item = ClipItem::new(id, text, seq);
        item.copies = copies;
        item.favorite = favorite;
        item.tags = tags;
        if is_v2 {
            item.note = unescape(parts[6]);
            item.source = unescape(parts[7]);
        }
        items.push(item);
    }
    let mut h = History::new(limit);
    h.replace_all(items, limit);
    Some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_all_fields() {
        let mut h = History::new(200);
        h.observe(Some("第一行\n第二行\t带制表\\反斜杠"));
        let id = h.items[0].id;
        h.mark_copied(id);
        h.toggle_favorite(id);
        h.toggle_tag(id, "代码");
        h.set_note(id, "备注测试");
        h.set_source(id, "Edge");
        let text = serialize(&h);
        let restored = deserialize(&text).expect("round trip");
        assert_eq!(restored.limit(), 200);
        assert_eq!(restored.items.len(), 1);
        let it = &restored.items[0];
        assert_eq!(it.text, "第一行\n第二行\t带制表\\反斜杠");
        assert_eq!(it.copies, 1);
        assert!(it.favorite);
        assert_eq!(it.tags, vec!["代码"]);
        assert_eq!(it.note, "备注测试");
        assert_eq!(it.source, "Edge");
    }

    #[test]
    fn cp1_backward_compat() {
        // 旧 CP1 6 字段格式仍可读，note/source 为空。
        let old = "CP1\t100\n1\t1\t0\t0\t代码\thello";
        let restored = deserialize(old).expect("cp1 compat");
        assert_eq!(restored.limit(), 100);
        assert_eq!(restored.items.len(), 1);
        assert_eq!(restored.items[0].text, "hello");
        assert_eq!(restored.items[0].tags, vec!["代码"]);
        assert_eq!(restored.items[0].note, "");
    }

    #[test]
    fn readable_export_contains_content_and_meta() {
        let mut h = History::new(200);
        h.observe(Some("hello\nworld"));
        let id = h.items[0].id;
        h.mark_copied(id);
        h.toggle_favorite(id);
        h.toggle_tag(id, "代码");
        let text = export_readable(&h);
        assert!(text.contains("ClipPick"));
        assert!(text.contains("hello\nworld"));
        assert!(text.contains("复制 1 次"));
        assert!(text.contains("已收藏"));
        assert!(text.contains("代码"));
    }

    #[test]
    fn empty_and_bad_input() {
        let h = History::new(50);
        let text = serialize(&h);
        let restored = deserialize(&text).unwrap();
        assert_eq!(restored.limit(), 50);
        assert!(restored.items.is_empty());
        assert!(deserialize("BAD\t50").is_none());
        assert!(deserialize("").is_none());
        assert!(deserialize("CP1\tx").is_none());
    }
}
