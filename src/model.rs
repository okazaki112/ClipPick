//! 数据层：剪贴板历史模型。纯逻辑，不依赖 cpui，可独立单测。
//!
//! 设计约束（来自事实取证）：
//! - ui.clipboard_text() 每帧可读；无内部剪贴板时回退系统剪贴板。
//! - 自动监听须去重：相同内容重复出现不产生新条目，且刷新其时间/顺序。
//! - 收藏置顶、过滤、删除、清空均为纯函数式操作，UI 只负责调用。

/// 一条剪贴板历史记录。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipItem {
    /// 稳定唯一 id，用于动效 key 与删除定位（避免按索引删除导致错位）。
    pub id: u64,
    /// 文本内容。
    pub text: String,
    /// 是否收藏（收藏项置顶）。
    pub favorite: bool,
    /// 记录时的序号，用于展示"最近"排序；越大越新。
    pub seq: u64,
    /// 被复制次数，作为丰富场景内容的一部分。
    pub copies: u32,
    /// 0.0.3 标签分类：用户自定义的标签集合（如 代码/链接/文本）。
    pub tags: Vec<String>,
    /// 0.2.1 QcClip 参考：用户备注（易辨认的说明）。
    pub note: String,
    /// 0.2.1 QcClip 参考：来源应用名（可按来源搜索）。
    pub source: String,
}

/// 0.0.4 内容类型：用于搜索过滤与展示。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentKind {
    Link,
    Code,
    Email,
    Phone,
    Number,
    Text,
}

impl ClipItem {
    /// 0.0.4/0.1.6 启发式内容类型识别（纯字符串判断，不影响原数据）。
    pub fn kind(&self) -> ContentKind {
        let t = self.text.trim();
        if t.starts_with("http://") || t.starts_with("https://") || t.starts_with("www.") {
            ContentKind::Link
        } else if t.contains('@') && t.contains('.') && !t.contains(' ') {
            ContentKind::Email
        } else if t.chars().all(|c| c.is_ascii_digit() || c == '-' || c == ' ' || c == '+')
            && t.chars().filter(|c| c.is_ascii_digit()).count() >= 7
        {
            ContentKind::Phone
        } else if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
            ContentKind::Number
        } else if t.contains("fn ") || t.contains("let ") || t.contains("const ")
            || t.contains("{\"") || t.contains(";") || t.contains("= ") || t.contains("()")
        {
            ContentKind::Code
        } else {
            ContentKind::Text
        }
    }
    pub fn new(id: u64, text: String, seq: u64) -> Self {
        Self {
            id,
            text,
            favorite: false,
            seq,
            copies: 0,
            tags: Vec::new(),
            note: String::new(),
            source: String::new(),
        }
    }

    /// 0.0.3 切换标签：存在则移除，不存在则加入，返回切换后是否含该标签。
    pub fn toggle_tag(&mut self, tag: &str) -> bool {
        if let Some(pos) = self.tags.iter().position(|t| t == tag) {
            self.tags.remove(pos);
            false
        } else {
            self.tags.push(tag.to_owned());
            true
        }
    }

    /// 单行摘要：取首行，去掉首尾空白，过长截断。
    pub fn summary(&self, max_chars: usize) -> String {
        let first = self.text.lines().next().unwrap_or("").trim();
        let chars: Vec<char> = first.chars().collect();
        if chars.len() <= max_chars {
            first.to_owned()
        } else {
            let head: String = chars[..max_chars].iter().collect();
            format!("{head}…")
        }
    }

    /// 全文字符数（含换行）。
    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }
}

/// 0.1.5 高亮分段：把文本按 query（不区分大小写）切成 (片段, 是否匹配) 序列。
/// query 为空返回单段 (text, false)。
pub fn highlight_segments(text: &str, query: &str) -> Vec<(String, bool)> {
    if query.trim().is_empty() {
        return vec![(text.to_owned(), false)];
    }
    let lower_text = text.to_lowercase();
    let needle = query.trim().to_lowercase();
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = lower_text[pos..].find(&needle) {
        let start = pos + rel;
        let end = start + needle.len();
        if start > pos {
            out.push((text[pos..start].to_owned(), false));
        }
        out.push((text[start..end].to_owned(), true));
        pos = end;
    }
    if pos < text.len() {
        out.push((text[pos..].to_owned(), false));
    }
    if out.is_empty() {
        out.push((text.to_owned(), false));
    }
    out
}

/// 0.1.0 快捷短语：预定义的 (触发器, 展开文本) 列表。
pub const SNIPPETS: &[(&str, &str)] = &[
    (";sig", "此致\n敬礼\nClipPick · 拾零"),
    (";mail", "您好，\n\n此致\nClipPick"),
    (";todo", "待办：\n- [ ] "),
    (";code", "// clip-pick snippet\nfn main() {}"),
];

/// 0.1.0 短语展开：输入以触发器开头则返回展开文本，否则 None。
pub fn expand_snippet(input: &str) -> Option<&'static str> {
    let t = input.trim();
    SNIPPETS.iter().find(|(trigger, _)| t == *trigger).map(|(_, text)| *text)
}

/// 0.0.6 隐私忽略：文本命中任一关键词（不区分大小写）则忽略。
/// 纯函数，不改历史数据；关键词为空或文本为空均返回 false。
pub fn should_ignore(text: &str, keywords: &[String]) -> bool {
    if text.is_empty() || keywords.is_empty() {
        return false;
    }
    let lower = text.to_lowercase();
    keywords.iter().any(|k| !k.is_empty() && lower.contains(&k.to_lowercase()))
}

/// 内存中的剪贴板历史。
pub struct History {
    pub items: Vec<ClipItem>,
    next_id: u64,
    seq: u64,
    /// 上限：超出后淘汰最旧的未收藏项。
    limit: usize,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
            seq: 0,
            limit: limit.max(1),
        }
    }

    /// 观察一次剪贴板内容。
    ///
    /// 返回 `true` 表示产生了新条目（调用方据此触发入场动效与提示）。
    ///
    /// 规则：
    /// - 空内容忽略；
    /// - 与当前最新条目内容相同则忽略（去重，防止一次复制被多帧重复记录）；
    /// - 内容在历史中已存在（非最新）则把它提升到最新、刷新序号、不清空收藏；
    /// - 真正新内容则插入为最新条目。
    pub fn observe(&mut self, text: Option<&str>) -> bool {
        let Some(text) = text else {
            return false;
        };
        let text = text.trim();
        if text.is_empty() {
            return false;
        }

        self.seq += 1;

        // 命中已有条目：提升到最新，刷新序号。
        if let Some(pos) = self.items.iter().position(|it| it.text == text) {
            let is_latest = pos + 1 == self.items.len();
            if is_latest {
                // 最新且内容一致：仅刷新时间，不产生新条目。
                self.items[pos].seq = self.seq;
                return false;
            }
            let mut item = self.items.remove(pos);
            item.seq = self.seq;
            self.items.push(item);
            self.trim_to_limit();
            return false;
        }

        let id = self.next_id;
        self.next_id += 1;
        self.items.push(ClipItem::new(id, text.to_owned(), self.seq));
        self.trim_to_limit();
        true
    }

    /// 0.0.7 复用热度：按 copies 降序取 Top N（仅 copies>0）。
    pub fn top_copied(&self, n: usize) -> Vec<&ClipItem> {
        let mut v: Vec<&ClipItem> = self.items.iter().filter(|it| it.copies > 0).collect();
        v.sort_by(|a, b| b.copies.cmp(&a.copies).then(b.seq.cmp(&a.seq)));
        v.into_iter().take(n).collect()
    }

    /// 0.0.7 复用率：被复制过的条目数 / 总条目数。
    pub fn reuse_rate(&self) -> f32 {
        if self.items.is_empty() {
            return 0.0;
        }
        let reused = self.items.iter().filter(|it| it.copies > 0).count();
        reused as f32 / self.items.len() as f32
    }

    /// 0.0.7 编辑条目文本：保留 id/seq/copies/tags/favorite 不变，仅替换 text。
    /// 空白内容视为无效（返回 false），避免空条目污染历史。
    pub fn update_text(&mut self, id: u64, new_text: &str) -> bool {
        let t = new_text.trim();
        if t.is_empty() {
            return false;
        }
        if let Some(it) = self.items.iter_mut().find(|it| it.id == id) {
            it.text = t.to_owned();
            true
        } else {
            false
        }
    }

    /// 0.1.3 从已保存数据整体恢复历史（供持久化加载使用）。
    pub fn replace_all(&mut self, items: Vec<ClipItem>, limit: usize) {
        self.limit = limit.max(1);
        self.items = items;
        self.next_id = self.items.iter().map(|it| it.id + 1).max().unwrap_or(1);
        self.seq = self.items.iter().map(|it| it.seq).max().unwrap_or(0);
        self.trim_to_limit();
    }

    /// 0.1.2 调整容量上限并立即裁剪到新上限（复用既有淘汰逻辑）。
    pub fn set_limit(&mut self, n: usize) {
        self.limit = n.max(1);
        self.trim_to_limit();
    }

    /// 0.1.2 读取当前容量上限。
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// 0.0.3 切换某条目的标签，返回切换后该条目是否含此标签。
    pub fn toggle_tag(&mut self, id: u64, tag: &str) -> Option<bool> {
        self.items.iter_mut().find(|it| it.id == id).map(|it| it.toggle_tag(tag))
    }

    /// 0.0.3 汇总当前所有已用标签（去重、按首次出现顺序）。
    pub fn all_tags(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for it in &self.items {
            for t in &it.tags {
                if !out.contains(t) {
                    out.push(t.clone());
                }
            }
        }
        out
    }

    /// 0.0.3 按标签过滤（标签为空视为不过滤），复用 visible 的排序。
    pub fn visible_by_tag<'a>(&'a self, query: &str, tag: &str) -> Vec<&'a ClipItem> {
        let mut result: Vec<&ClipItem> = self
            .visible(query)
            .into_iter()
            .filter(|it| tag.is_empty() || it.tags.iter().any(|t| t == tag))
            .collect();
        result.sort_by(|a, b| b.favorite.cmp(&a.favorite).then(b.seq.cmp(&a.seq)));
        result
    }

    /// 0.0.4 按内容类型过滤（None=不过滤），复用标签过滤结果。
    pub fn visible_by_kind<'a>(
        &'a self,
        query: &str,
        tag: &str,
        kind: Option<ContentKind>,
    ) -> Vec<&'a ClipItem> {
        self.visible_by_tag(query, tag)
            .into_iter()
            .filter(|it| kind.map_or(true, |k| it.kind() == k))
            .collect()
    }

    /// 记录一次"复制回剪贴板"的成功操作，累加计数。
    pub fn mark_copied(&mut self, id: u64) -> bool {
        if let Some(item) = self.items.iter_mut().find(|it| it.id == id) {
            item.copies += 1;
            true
        } else {
            false
        }
    }

    /// 0.2.1 设置备注（QcClip 参考）。
    pub fn set_note(&mut self, id: u64, note: &str) -> bool {
        if let Some(it) = self.items.iter_mut().find(|it| it.id == id) {
            it.note = note.trim().to_owned();
            true
        } else {
            false
        }
    }

    /// 0.2.1 设置来源应用名（QcClip 参考）。
    pub fn set_source(&mut self, id: u64, source: &str) -> bool {
        if let Some(it) = self.items.iter_mut().find(|it| it.id == id) {
            it.source = source.trim().to_owned();
            true
        } else {
            false
        }
    }

    /// 0.2.1 按保留代数清理旧记录（QcClip 参考）：保留最近 max_age 代 seq，收藏项豁免。
    /// 返回清理条数。
    pub fn prune_older_than(&mut self, max_age: u64) -> usize {
        let newest = self.seq;
        let before = self.items.len();
        self.items.retain(|it| it.favorite || newest.saturating_sub(it.seq) <= max_age);
        before - self.items.len()
    }

    /// 0.2.1 移动条目（收藏排序，QcClip 参考）：dir<0 上移，dir>0 下移。返回是否移动。
    pub fn move_item(&mut self, id: u64, dir: i32) -> bool {
        let pos = match self.items.iter().position(|it| it.id == id) {
            Some(p) => p,
            None => return false,
        };
        let target = if dir < 0 { pos.saturating_sub(1) } else { (pos + 1).min(self.items.len() - 1) };
        if target != pos {
            self.items.swap(pos, target);
            true
        } else {
            false
        }
    }

    /// 0.2.1 全文搜索：内容 + 备注 + 来源（QcClip 参考），复用现有排序。
    pub fn visible_full<'a>(&'a self, query: &str) -> Vec<&'a ClipItem> {
        if query.trim().is_empty() {
            return self.visible("");
        }
        let q = query.trim().to_lowercase();
        let mut v: Vec<&ClipItem> = self.items.iter().filter(|it| {
            it.text.to_lowercase().contains(&q)
                || it.note.to_lowercase().contains(&q)
                || it.source.to_lowercase().contains(&q)
        }).collect();
        v.sort_by(|a, b| b.favorite.cmp(&a.favorite).then(b.seq.cmp(&a.seq)));
        v
    }

    /// 切换收藏状态，返回切换后的状态；找不到返回 None。
    pub fn toggle_favorite(&mut self, id: u64) -> Option<bool> {
        let item = self.items.iter_mut().find(|it| it.id == id)?;
        item.favorite = !item.favorite;
        Some(item.favorite)
    }

    /// 删除指定 id，返回被删除的条目。
    pub fn remove(&mut self, id: u64) -> Option<ClipItem> {
        let pos = self.items.iter().position(|it| it.id == id)?;
        Some(self.items.remove(pos))
    }

    /// 清空全部历史。
    pub fn clear(&mut self) -> usize {
        let n = self.items.len();
        self.items.clear();
        n
    }

    /// 过滤 + 排序：收藏项在前，组内按 seq 降序（最新在前）。
    /// 查询为空时返回全部；否则按文本子串匹配（不区分大小写）。
    pub fn visible(&self, query: &str) -> Vec<&ClipItem> {
        let q = query.trim().to_lowercase();
        let mut result: Vec<&ClipItem> = self
            .items
            .iter()
            .filter(|it| q.is_empty() || it.text.to_lowercase().contains(&q))
            .collect();
        result.sort_by(|a, b| b.favorite.cmp(&a.favorite).then(b.seq.cmp(&a.seq)));
        result
    }

    /// 收藏项数量。
    pub fn favorite_count(&self) -> usize {
        self.items.iter().filter(|it| it.favorite).count()
    }

    /// 全部文本字符数之和。
    pub fn total_chars(&self) -> usize {
        self.items.iter().map(|it| it.char_count()).sum()
    }

    /// 淘汰最旧的未收藏项，直到数量不超过 limit。
    /// 若全是收藏项则保留（收藏不自动淘汰）。
    fn trim_to_limit(&mut self) {
        while self.items.len() > self.limit {
            let victim = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, it)| !it.favorite)
                .min_by_key(|(_, it)| it.seq)
                .map(|(i, _)| i);
            match victim {
                Some(i) => {
                    self.items.remove(i);
                }
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observe_adds_new_item() {
        let mut h = History::new(10);
        assert!(h.observe(Some("hello")));
        assert_eq!(h.items.len(), 1);
        assert_eq!(h.items[0].text, "hello");
        assert_eq!(h.items[0].id, 1);
    }

    #[test]
    fn observe_ignores_empty_and_none() {
        let mut h = History::new(10);
        assert!(!h.observe(None));
        assert!(!h.observe(Some("")));
        assert!(!h.observe(Some("   \n  ")));
        assert!(h.items.is_empty());
    }

    #[test]
    fn observe_deduplicates_latest() {
        let mut h = History::new(10);
        assert!(h.observe(Some("same")));
        assert!(!h.observe(Some("same")));
        assert_eq!(h.items.len(), 1);
    }

    #[test]
    fn observe_promotes_existing_to_latest() {
        let mut h = History::new(10);
        h.observe(Some("a"));
        h.observe(Some("b"));
        h.observe(Some("c"));
        // "a" 重新出现：提升为最新，不新增条目。
        assert!(!h.observe(Some("a")));
        assert_eq!(h.items.len(), 3);
        assert_eq!(h.items.last().unwrap().text, "a");
    }

    #[test]
    fn trim_evicts_oldest_unfavorite_keeps_favorites() {
        let mut h = History::new(2);
        h.observe(Some("a"));
        let a_id = h.items[0].id;
        h.toggle_favorite(a_id);
        h.observe(Some("b"));
        h.observe(Some("c"));
        // a 被收藏，b/c 中淘汰较旧的 b，保留收藏 a 与最新 c。
        assert_eq!(h.items.len(), 2);
        let texts: Vec<&str> = h.items.iter().map(|it| it.text.as_str()).collect();
        assert!(texts.contains(&"a"));
        assert!(texts.contains(&"c"));
        assert!(!texts.contains(&"b"));
    }

    #[test]
    fn visible_sorts_favorites_first_then_newest() {
        let mut h = History::new(10);
        h.observe(Some("one"));
        h.observe(Some("two"));
        h.observe(Some("three"));
        let two_id = h.items.iter().find(|it| it.text == "two").unwrap().id;
        h.toggle_favorite(two_id);
        let v = h.visible("");
        // two 收藏置顶；其余按 seq 降序：three > one。
        let texts: Vec<&str> = v.iter().map(|it| it.text.as_str()).collect();
        assert_eq!(texts, vec!["two", "three", "one"]);
    }

    #[test]
    fn visible_filters_case_insensitive() {
        let mut h = History::new(10);
        h.observe(Some("Hello World"));
        h.observe(Some("rustlang"));
        let v = h.visible("hello");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].text, "Hello World");
        assert!(h.visible("XYZ").is_empty());
    }

    #[test]
    fn mark_copied_and_remove_and_clear() {
        let mut h = History::new(10);
        h.observe(Some("x"));
        let id = h.items[0].id;
        assert!(h.mark_copied(id));
        assert_eq!(h.items[0].copies, 1);
        assert!(!h.mark_copied(999));
        assert!(h.toggle_favorite(id).unwrap());
        assert!(!h.toggle_favorite(id).unwrap());
        assert_eq!(h.remove(999), None);
        assert_eq!(h.remove(id).unwrap().text, "x");
        h.observe(Some("y"));
        assert_eq!(h.clear(), 1);
        assert!(h.items.is_empty());
    }

    #[test]
    fn summary_handles_multiline_and_unicode() {
        let item = ClipItem::new(1, "第一行\n第二行".to_owned(), 1);
        assert_eq!(item.summary(10), "第一行");
        let item2 = ClipItem::new(2, "你好世界abc".to_owned(), 1);
        assert_eq!(item2.summary(4), "你好世界…");
        assert_eq!(item2.char_count(), 7);
    }

    #[test]
    fn tags_toggle_and_filter() {
        let mut h = History::new(10);
        h.observe(Some("alpha"));
        h.observe(Some("beta"));
        let a = h.items[0].id;
        let b = h.items[1].id;
        assert!(h.toggle_tag(a, "代码").unwrap());
        assert!(h.toggle_tag(a, "链接").unwrap());
        assert!(h.toggle_tag(b, "代码").unwrap());
        // 去重汇总：代码、链接。
        let tags = h.all_tags();
        assert_eq!(tags.len(), 2);
        assert!(tags.contains(&"代码".to_owned()));
        // 按标签过滤：代码有 2 条，链接有 1 条。
        assert_eq!(h.visible_by_tag("", "代码").len(), 2);
        assert_eq!(h.visible_by_tag("", "链接").len(), 1);
        assert_eq!(h.visible_by_tag("", "").len(), 2);
        // 切换移除。
        assert!(!h.toggle_tag(a, "代码").unwrap());
        assert_eq!(h.visible_by_tag("", "代码").len(), 1);
    }

    #[test]
    fn content_kind_detection_and_filter() {
        let mut h = History::new(10);
        h.observe(Some("https://example.com/path"));
        h.observe(Some("fn main() { let x = 1; }"));
        h.observe(Some("Hello world"));
        assert_eq!(h.items[0].kind(), ContentKind::Link);
        assert_eq!(h.items[1].kind(), ContentKind::Code);
        assert_eq!(h.items[2].kind(), ContentKind::Text);
        assert_eq!(h.visible_by_kind("", "", Some(ContentKind::Link)).len(), 1);
        assert_eq!(h.visible_by_kind("", "", Some(ContentKind::Code)).len(), 1);
        assert_eq!(h.visible_by_kind("", "", Some(ContentKind::Text)).len(), 1);
        assert_eq!(h.visible_by_kind("", "", None).len(), 3);
    }

    #[test]
    fn edit_text_preserves_metadata() {
        let mut h = History::new(10);
        h.observe(Some("original"));
        let id = h.items[0].id;
        h.mark_copied(id);
        h.toggle_favorite(id);
        assert!(h.update_text(id, "  edited text  "));
        let it = &h.items[0];
        assert_eq!(it.text, "edited text");
        assert_eq!(it.copies, 1);
        assert!(it.favorite);
        assert_eq!(it.id, id);
        // 空白内容无效。
        assert!(!h.update_text(id, "   "));
        assert_eq!(h.items[0].text, "edited text");
        assert!(!h.update_text(999, "x"));
    }

    #[test]
    fn privacy_ignore_keywords() {
        let kw = vec!["password".to_owned(), "密码".to_owned(), "token".to_owned()];
        assert!(should_ignore("my password is 123", &kw));
        assert!(should_ignore("密码: abc", &kw));
        assert!(should_ignore("API TOKEN=xyz", &kw)); // 不区分大小写
        assert!(!should_ignore("hello world", &kw));
        assert!(!should_ignore("", &kw));
        assert!(!should_ignore("password", &[]));
    }

    #[test]
    fn reuse_heatmap_ranking() {
        let mut h = History::new(10);
        h.observe(Some("a"));
        h.observe(Some("b"));
        h.observe(Some("c"));
        let a = h.items[0].id;
        let b = h.items[1].id;
        h.mark_copied(a);
        h.mark_copied(a);
        h.mark_copied(b);
        let top = h.top_copied(5);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].text, "a"); // 2 次在前
        assert_eq!(top[0].copies, 2);
        assert_eq!(h.top_copied(1).len(), 1);
        assert!((h.reuse_rate() - 2.0 / 3.0).abs() < 0.001);
    }

    #[test]
    fn snippet_expansion() {
        assert_eq!(expand_snippet(";sig"), Some("此致\n敬礼\nClipPick · 拾零"));
        assert_eq!(expand_snippet(";code"), Some("// clip-pick snippet\nfn main() {}"));
        assert_eq!(expand_snippet("  ;mail  "), Some("您好，\n\n此致\nClipPick"));
        assert_eq!(expand_snippet(";unknown"), None);
        assert_eq!(expand_snippet(""), None);
        assert_eq!(SNIPPETS.len(), 4);
    }

    #[test]
    fn capacity_limit_adjustable() {
        let mut h = History::new(200);
        assert_eq!(h.limit(), 200);
        for i in 0..10 {
            h.observe(Some(&format!("item-{i}")));
        }
        assert_eq!(h.items.len(), 10);
        h.set_limit(3);
        assert_eq!(h.limit(), 3);
        assert_eq!(h.items.len(), 3); // 立即裁剪到新上限
        h.set_limit(0);
        assert_eq!(h.limit(), 1); // 下限钳制
    }

    #[test]
    fn highlight_segments_split() {
        let segs = highlight_segments("Hello World hello", "hello");
        assert_eq!(segs.len(), 3);
        assert_eq!(segs[0], ("Hello".to_owned(), true));
        assert_eq!(segs[1], (" World ".to_owned(), false));
        assert_eq!(segs[2], ("hello".to_owned(), true));
        assert_eq!(highlight_segments("abc", ""), vec![("abc".to_owned(), false)]);
        assert_eq!(highlight_segments("abc", "xyz"), vec![("abc".to_owned(), false)]);
    }

    #[test]
    fn extended_kind_detection() {
        let mut h = History::new(10);
        h.observe(Some("https://a.com"));
        h.observe(Some("user@example.com"));
        h.observe(Some("+86 138 0013 8000"));
        h.observe(Some("3.14159"));
        h.observe(Some("fn main() {}"));
        h.observe(Some("hello world"));
        let kinds: Vec<ContentKind> = h.items.iter().map(|it| it.kind()).collect();
        assert_eq!(kinds[0], ContentKind::Link);
        assert_eq!(kinds[1], ContentKind::Email);
        assert_eq!(kinds[2], ContentKind::Phone);
        assert_eq!(kinds[3], ContentKind::Number);
        assert_eq!(kinds[4], ContentKind::Code);
        assert_eq!(kinds[5], ContentKind::Text);
        assert_eq!(h.visible_by_kind("", "", Some(ContentKind::Email)).len(), 1);
    }

    #[test]
    fn qcclip_features_note_source_prune_move_search() {
        let mut h = History::new(200);
        h.observe(Some("alpha"));
        h.observe(Some("beta"));
        h.observe(Some("gamma"));
        let a = h.items[0].id;
        let g = h.items[2].id;
        // 备注与来源。
        assert!(h.set_note(a, "工作用"));
        assert!(h.set_source(a, "Chrome"));
        assert_eq!(h.items[0].note, "工作用");
        assert_eq!(h.items[0].source, "Chrome");
        // 全文搜索：内容 + 备注 + 来源。
        assert_eq!(h.visible_full("alpha").len(), 1);
        assert_eq!(h.visible_full("工作用").len(), 1);
        assert_eq!(h.visible_full("chrome").len(), 1); // 不区分大小写
        // 移动排序：gamma 上移一位。
        let before: Vec<u64> = h.items.iter().map(|it| it.id).collect();
        assert!(h.move_item(g, -1));
        let after: Vec<u64> = h.items.iter().map(|it| it.id).collect();
        assert_ne!(before, after);
        // 按代数清理：max_age=0 保留最新的，收藏豁免。
        let latest = h.items.last().unwrap().id;
        h.toggle_favorite(a);
        let removed = h.prune_older_than(0);
        assert!(removed > 0);
        assert!(h.items.iter().any(|it| it.id == a)); // 收藏保留
        assert_eq!(h.items.len(), 2); // 收藏 + 最新
    }
}
