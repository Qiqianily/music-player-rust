//! WBI 签名：B 站 Web 接口风控签名。
//!
//! 算法依据 bilibili-API-collect 的 `docs/misc/sign/wbi.md`（本地副本见 `docs/wbi-ref.md`）：
//! 1. 从 nav 接口的 `wbi_img` 取 img_key / sub_key（每日更替，需缓存刷新）；
//! 2. 按 `MIXIN_KEY_ENC_TAB` 重排拼接并截取前 32 位得到 mixin_key；
//! 3. 请求参数 + wts 按 key 升序排序，encodeURIComponent 编码后拼接 mixin_key，取 MD5 得 w_rid。

/// 重排映射表（64 项）
pub const MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9, 42, 19, 29,
    28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1, 60, 51, 30, 4, 22, 25,
    54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];

/// 由 img_key + sub_key 生成 mixin_key
pub fn get_mixin_key(img_key: &str, sub_key: &str) -> String {
    let raw = format!("{img_key}{sub_key}");
    let bytes = raw.as_bytes();
    // 防御：key 总长不足 64 字节（B 站调整格式时）直接返回空串，
    // 调用方会视为"签名密钥无效"走刷新/报错路径，而不是越界 panic。
    if bytes.len() < 64 {
        return String::new();
    }
    let mut mixed = String::with_capacity(32);
    for &i in MIXIN_KEY_ENC_TAB.iter() {
        mixed.push(bytes[i] as char);
    }
    mixed.truncate(32);
    mixed
}

/// encodeURIComponent 语义：仅保留 `A-Z a-z 0-9 - _ . ! ~ * ' ( )`，
/// 其余字节按 UTF-8 百分号编码，十六进制大写（空格 → `%20`）。
pub fn encode_uri_component(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        let c = *b;
        let unreserved = c.is_ascii_alphanumeric()
            || matches!(
                c,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(c as char);
        } else {
            out.push('%');
            out.push(HEX[(c >> 4) as usize] as char);
            out.push(HEX[(c & 0x0F) as usize] as char);
        }
    }
    out
}

/// 计算签名：参数 + wts 升序排序 → URL 编码 → 拼接 mixin_key → MD5。
/// 返回 `w_rid`。
pub fn calc_w_rid(params: &[(String, String)], mixin_key: &str, wts: i64) -> String {
    let mut all: Vec<(String, String)> = params.to_vec();
    all.push(("wts".to_string(), wts.to_string()));
    // 按 key 升序（key 均为 ASCII，直接按字节序）
    all.sort_by(|a, b| a.0.cmp(&b.0));

    let mut query = String::new();
    for (i, (k, v)) in all.iter().enumerate() {
        if i > 0 {
            query.push('&');
        }
        query.push_str(&encode_uri_component(k));
        query.push('=');
        query.push_str(&encode_uri_component(v));
    }
    query.push_str(mixin_key);

    use md5::{Digest, Md5};
    let digest = Md5::digest(query.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// 完整签名流程：返回 (wts, w_rid, 最终查询串)。
/// 最终查询串 = 原始参数（保持原顺序，不排序）编码 + `&wts=..&w_rid=..`。
pub fn sign(params: &[(String, String)], mixin_key: &str, wts: i64) -> (i64, String, String) {
    let w_rid = calc_w_rid(params, mixin_key, wts);
    let mut query = String::new();
    for (i, (k, v)) in params.iter().enumerate() {
        if i > 0 {
            query.push('&');
        }
        query.push_str(&encode_uri_component(k));
        query.push('=');
        query.push_str(&encode_uri_component(v));
    }
    query.push_str(&format!("&wts={wts}&w_rid={w_rid}"));
    (wts, w_rid, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMG_KEY: &str = "7cd084941338484aae1ad9425b84077c";
    const SUB_KEY: &str = "4932caff0ff746eab6f01bf08b70ac45";
    const MIXIN_KEY: &str = "ea1db124af3c7062474693fa704f4ff8";

    fn p(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    /// 官方文档示例：img_key + sub_key → mixin_key
    #[test]
    fn mixin_key_from_docs() {
        assert_eq!(get_mixin_key(IMG_KEY, SUB_KEY), MIXIN_KEY);
    }

    /// 官方文档 Python 示例（bar/baz/foo + wts）。
    /// 注：文档打印的 d3cbd2a2... 是示例作者用当时在线拉取的 key 生成的，
    /// 用规范示例 key（IMG_KEY/SUB_KEY）复算得到本期望值（.NET MD5 独立验证）。
    #[test]
    fn w_rid_vector_from_docs() {
        let params = vec![p("bar", "514"), p("baz", "1919810"), p("foo", "114")];
        let w_rid = calc_w_rid(&params, MIXIN_KEY, 1702204169);
        assert_eq!(w_rid, "6149fdadf571698ca7e6a567265cd0ee");
    }

    /// 官方文档 Rust 示例向量：中文 + 空格编码（值为"世 界"，含空格）
    #[test]
    fn w_rid_vector_chinese_and_space() {
        let params = vec![p("bar", "514"), p("foo", "114"), p("hello", "世 界")];
        let w_rid = calc_w_rid(&params, MIXIN_KEY, 1744823207);
        assert_eq!(w_rid, "93acf59d85f74453e40cea00056c3daf");
    }

    /// 官方文档示例：aid 单参数
    #[test]
    fn w_rid_vector_single_param() {
        let params = vec![p("aid", "2")];
        let w_rid = calc_w_rid(&params, MIXIN_KEY, 1744823207);
        assert_eq!(w_rid, "a3cd246bd42c066932752b24694eaf0d");
    }

    /// 编码规则：encodeURIComponent 语义（中文大写十六进制、空格 %20、保留字符不转义）
    #[test]
    fn encode_uri_component_rules() {
        assert_eq!(
            encode_uri_component("五一四"),
            "%E4%BA%94%E4%B8%80%E5%9B%9B"
        );
        assert_eq!(encode_uri_component("one one four"), "one%20one%20four");
        assert_eq!(
            encode_uri_component("A-Z_a-z0-9-_.!~*'()"),
            "A-Z_a-z0-9-_.!~*'()"
        );
        assert_eq!(encode_uri_component("+"), "%2B");
        assert_eq!(encode_uri_component("&"), "%26");
    }

    /// 排序稳定性：改变参数顺序应得到相同 w_rid
    #[test]
    fn order_independent() {
        let a = vec![p("foo", "114"), p("bar", "514"), p("baz", "1919810")];
        let b = vec![p("baz", "1919810"), p("bar", "514"), p("foo", "114")];
        assert_eq!(
            calc_w_rid(&a, MIXIN_KEY, 1702204169),
            calc_w_rid(&b, MIXIN_KEY, 1702204169)
        );
    }

    /// 完整签名输出：wts 与 w_rid 追加在原始参数之后
    #[test]
    fn sign_appends_wts_and_w_rid() {
        let params = vec![p("bar", "514"), p("foo", "114")];
        let (wts, w_rid, query) = sign(&params, MIXIN_KEY, 1702204169);
        assert_eq!(wts, 1702204169);
        assert_eq!(w_rid.len(), 32);
        assert_eq!(query, format!("bar=514&foo=114&wts={wts}&w_rid={w_rid}"));
    }
}
