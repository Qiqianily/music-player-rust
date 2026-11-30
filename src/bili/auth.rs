//! 扫码登录与会话存储：QR 生成/轮询，会话经 keyring 加密保存（Linux 无钥匙串时降级 0600 文件）。
//! 1. 二维码登录；
//! 2. 登录态会话模型；
//! 3. 会话持久化。

use anyhow::Context as _;
use reqwest::cookie::CookieStore;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::{
    bili::client::BiliClient,
    constants::{ACCOUNT, BILI_HOME, PASSPORT_HOST, SERVICE},
};

// ---------- 会话层 ----------

/// 登录会话 = 一组 cookie
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub cookies: Vec<(String, String)>,
    pub saved_at: i64,
    #[serde(default)]
    pub uname: String,
}

impl Session {
    /// 按名称查找 Cookie
    pub fn find_cookie_by_name(&self, name: &str) -> anyhow::Result<Option<&str>> {
        let res = self
            .cookies
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str());
        Ok(res)
    }
    /// 判断是否存在有效的 SESSDATA
    /// 这里的 Cookie 会保存到系统层，而不是只保存在当前进程内
    pub fn has_sessdata(&self) -> anyhow::Result<bool> {
        Ok(self
            .find_cookie_by_name("SESSDATA")?
            .map(|v| !v.is_empty())
            .unwrap_or(false))
    }
}

/// 会话存储位置
/// 使用系统钥匙串 keyring，优先
/// 本地文件（0600）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Storage {
    /// 系统钥匙串（keyring）
    Keyring,
    /// 降级为本地文件（0600）
    File,
}

/// 返回用户根目录/SERVICE/session.json
/// Linux: $XDG_DATA_HOME or $HOME/.local/share
/// macOS: $HOME/Library/Application Support
/// Windows: {FOLDERID_RoamingAppData}
fn file_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(SERVICE)
        .join("session.json")
}

/// 原子写会话文件：先写临时文件再 rename，避免中途崩溃留下半截 JSON。
fn save_session_file(json: &str) -> anyhow::Result<()> {
    let path = file_path();
    if let Some(dir) = path.parent() {
        // 创建目录
        std::fs::create_dir_all(dir)
            .with_context(|| format!("创建数据目录失败: {}", dir.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).with_context(|| format!("写入会话文件失败: {}", tmp.display()))?;
    std::fs::rename(&tmp, &path)
        .with_context(|| format!("会话文件落盘失败: {}", path.display()))?;
    // Unix 下收紧权限为 0600
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}
/// 保存会话信息
pub fn save_session(session: &Session) -> anyhow::Result<Storage> {
    let json = serde_json::to_string(session)?;
    match keyring::Entry::new(SERVICE, ACCOUNT) {
        Ok(entry) => match entry.set_password(&json) {
            Ok(()) => Ok(Storage::Keyring),
            Err(e) => {
                eprintln!("[警告] 钥匙串不可用（{e}），会话将降级保存为本地文件");
                save_session_file(&json)?;
                Ok(Storage::File)
            }
        },
        Err(e) => {
            eprintln!("[警告] 钥匙串不可用（{e}），会话将降级保存为本地文件");
            save_session_file(&json)?;
            Ok(Storage::File)
        }
    }
}

/// 加载会话；钥匙串与降级文件同时存在时取 `saved_at` 较新的（避免旧会话覆盖新会话）。
/// 如果没有找到任何会话，返回 None。
/// 如果找到了，返回 Some((Session, Storage))。
/// Storage 是一个枚举，用来记录这个会话是从哪读出来的（Storage::Keyring 还是 Storage::File），方便后续保存或登出时知道该操作哪一边。
pub fn load_session() -> anyhow::Result<Option<(Session, Storage)>> {
    // 如果没有找到任何会话，返回 None
    let mut best: Option<(Session, Storage)> = None;
    // 钥匙串，三步有任何一个出错就继续走文件解析
    if let Ok(entry) = keyring::Entry::new(SERVICE, ACCOUNT) // 尝试连接系统的钥匙串
        && let Ok(json) = entry.get_password() // 尝试读取密码字符串。
        && let Ok(session) = serde_json::from_str::<Session>(&json)
    // 尝试把字符串反序列化成 Session 结构体。
    {
        best = Some((session, Storage::Keyring));
    }
    // 降级文件（损坏时容忍——不因半截 JSON 阻止启动，能用钥匙串就用钥匙串）
    let path = file_path();
    // 如果文件存在，读取，反序列化为 Session 结构体
    if path.exists()
        && let Ok(raw) = std::fs::read_to_string(&path)
        && let Ok(session) = serde_json::from_str::<Session>(&raw)
    {
        // 时间戳仲裁
        let file_newer = match &best {
            // 如果从文件读取到的 Session 时间是最新的，就用文件中的 Session
            Some((k, _)) => session.saved_at > k.saved_at,
            None => true,
        };
        // 如果是文件中读取的，且是最新的，就返回 Storage::File
        if file_newer {
            best = Some((session, Storage::File));
        }
    }
    Ok(best)
}
/// 返回清除过程中遇到的错误（NoEntry 不算错误）。
pub fn clear_session_verbose() -> anyhow::Result<Vec<String>> {
    let mut errors: Vec<String> = Vec::new();

    // 1) 钥匙串
    match keyring::Entry::new(SERVICE, ACCOUNT) {
        Ok(entry) => {
            if let Err(e) = entry.delete_credential() {
                let msg = e.to_string();
                // 不同平台文案不同，"NoEntry"/"not found" 都视为正常
                if !msg.contains("No entry") && !msg.contains("not found") {
                    errors.push(format!("钥匙串: {msg}"));
                }
            }
        }
        Err(e) => errors.push(format!("连接钥匙串: {e}")),
    }

    // 2) 降级文件
    let path = file_path();
    if path.exists()
        && let Err(e) = std::fs::remove_file(&path)
    {
        errors.push(format!("会话文件: {e}"));
    }

    Ok(errors)
}
// ---------- 扫码登录 ----------

/// 生成二维码的连接和 key
#[derive(Debug, Deserialize)]
struct QrGenerateData {
    url: String,
    qrcode_key: String,
}

/// 轮询响应：顶层 code 恒为 0，真实状态码在 data.code（86101 未扫 / 86090 已扫 /
/// 86038 过期 / 0 成功）。需手动解析以读取非零状态码。
#[derive(Debug, Deserialize)]
struct QrPollResp {
    #[serde(default)]
    message: String,
    #[serde(default)]
    data: Option<QrPollData>,
}

#[derive(Debug, Default, Deserialize)]
struct QrPollData {
    /// 真实扫码状态码
    #[serde(default)]
    code: i64,
    /// 登录成功后的回调 URL（内含 token 参数）
    #[serde(default)]
    url: String,
}

/// 轮询结果
#[derive(Debug)]
pub enum QrPoll {
    /// 登录成功，附登录回调 URL（内含 token 参数）
    Success(String),
    /// 已扫码，等待确认
    Scanned,
    /// 二维码过期
    Expired,
    /// 未扫码，继续轮询
    NotScanned,
}
/// https://passport.bilibili.com/x/passport-login/web/qrcode/generate
/// 生成二维码：返回 (二维码内容 url, qrcode_key)
pub async fn qr_generate(client: &BiliClient) -> anyhow::Result<(String, String)> {
    let data: QrGenerateData = client
        .get_json_at(PASSPORT_HOST, "/x/passport-login/web/qrcode/generate", &[])
        .await
        .with_context(|| "生成登录二维码失败")?;
    if data.url.is_empty() || data.qrcode_key.is_empty() {
        return Err(anyhow::anyhow!("二维码接口返回为空"));
    }
    Ok((data.url, data.qrcode_key))
}

/// 轮询扫码状态（手动解析信封，非零 code 是正常状态而非错误）
pub async fn qr_poll(client: &BiliClient, qrcode_key: &str) -> anyhow::Result<QrPoll> {
    let resp = client
        .get_raw(
            &format!("{PASSPORT_HOST}/x/passport-login/web/qrcode/poll"),
            &[("qrcode_key", qrcode_key.to_string())],
            false,
        )
        .await
        .with_context(|| "轮询扫码状态失败")?;
    let status = resp.status();
    let body = resp.bytes().await?;
    if !status.is_success() {
        return Err(anyhow::anyhow!(
            "HTTP {status}: {}",
            String::from_utf8_lossy(&body)
        ));
    }
    let parsed: QrPollResp = serde_json::from_slice(crate::bili::client::trim_json_prefix(&body))
        .with_context(|| "解析轮询响应失败")?;
    // data 缺失（风控 -412 等顶层错误、或响应结构异常）时绝不能默认成"成功"——
    // 否则会把未扫码误判为 Success("")，错误被吞。明确报错，让用户重试。
    let Some(data) = parsed.data else {
        return Err(anyhow::anyhow!(
            "轮询响应缺少 data（可能被风控拦截）：{}",
            parsed.message
        ));
    };
    match data.code {
        0 => Ok(QrPoll::Success(data.url)),
        86038 => Ok(QrPoll::Expired),
        86090 => Ok(QrPoll::Scanned),
        86101 => Ok(QrPoll::NotScanned),
        other => Err(anyhow::anyhow!(
            "轮询异常（code={other}）：{}",
            parsed.message
        )),
    }
}
/// 完成登陆后校验并取用户名，然后保存 Cookies
pub async fn finish_login(
    client: &BiliClient,
    login_url: &str,
) -> anyhow::Result<(Session, Storage)> {
    let mut session = build_session_from_login_url(login_url, client)?;
    if !session.has_sessdata()? {
        anyhow::bail!("登陆成功但未取得 SESSDATA，请重试");
    }
    client.set_cookies(&session.cookies);
    let nav = client
        .check_login()
        .await?
        .ok_or_else(|| anyhow::anyhow!("登录态校验失败：B 站未认可本次会话"))?;
    session.uname = nav.uname;
    let storage = save_session(&session)?;
    Ok((session, storage))
}

/// 登录成功后：收集会话 cookie。
/// 来源优先级：poll 响应 Set-Cookie（reqwest jar 已自动存储，编码正确）> 回调 URL query。
/// 注意：cookie 值必须以"编码形态"存储/发送（如 SESSDATA 中的逗号是 %2C），
/// 不能 percent-decode 后再写回，否则 `;`/`,` 会把 cookie 值截断。
pub fn build_session_from_login_url(
    login_url: &str,
    client: &BiliClient,
) -> anyhow::Result<Session> {
    // 创建一个空的 cookie
    let mut cookies: Vec<(String, String)> = Vec::new();

    // 1) 优先：jar 中已有的 cookie（poll 响应的 Set-Cookie，域/编码均正确）
    if let Ok(url) = reqwest::Url::parse(BILI_HOME)
        && let Some(header) = client.jar.cookies(&url)
        && let Ok(header) = header.to_str()
    {
        // 按照 ; 来切分
        for part in header.split(';') {
            if let Some((k, v)) = part.trim().split_once('=')
                && !k.is_empty()
                && !v.is_empty()
            {
                cookies.push((k.to_string(), sanitize_cookie_value(v)?));
            }
        }
    }

    // 2) 兜底：回调 URL 的原始 query（保持百分号编码原样，不做 query_pairs 解码）。
    //    过滤掉 `code` 等非 cookie 参数（回调 URL 的 code=0 是登录结果码，不是 cookie）。
    if let Ok(url) = reqwest::Url::parse(login_url)
        && let Some(query) = url.query()
    {
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                if k == "code" {
                    continue;
                }
                if !k.is_empty() && !v.is_empty() && !cookies.iter().any(|(ck, _)| ck == k) {
                    cookies.push((k.to_string(), sanitize_cookie_value(v)?));
                }
            }
        }
    }

    Ok(Session {
        cookies,
        saved_at: now_ts(),
        uname: String::new(),
    })
}

/// 兜底转义：cookie 值不允许 `;` `,` 空格 `"` 及非 ASCII 字节，
/// 若输入未编码（理论上是编码形态，防御性处理），把这些字节百分号编码。
fn sanitize_cookie_value(v: &str) -> anyhow::Result<String> {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        if matches!(b, b';' | b',' | b' ' | b'"') || !b.is_ascii() {
            // 注意：非 ASCII 字节按字节编码（逐字节 %XX），不破坏多字节 UTF-8 语义，
            // 且输出保持纯 ASCII 合法 cookie 值
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        } else {
            out.push(b as char);
        }
    }
    Ok(out)
}

pub fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::bili::model::ApiResp;

    #[test]
    fn session_cookie_lookup() -> anyhow::Result<()> {
        let session = Session {
            cookies: vec![
                ("SESSDATA".to_string(), "abc".to_string()),
                ("bili_jct".to_string(), "xyz".to_string()),
            ],
            saved_at: 0,
            uname: String::new(),
        };
        assert_eq!(session.find_cookie_by_name("SESSDATA")?, Some("abc"));
        assert_eq!(session.find_cookie_by_name("missing")?, None);
        assert!(session.has_sessdata()?);
        Ok(())
    }
    #[test]
    fn session_json_roundtrip() -> anyhow::Result<()> {
        let session = Session {
            cookies: vec![("SESSDATA".to_string(), "abc".to_string())],
            saved_at: 123,
            uname: "测试".to_string(),
        };
        let json = serde_json::to_string(&session)?;
        let back: Session = serde_json::from_str(&json)?;
        assert_eq!(back.saved_at, 123);
        assert_eq!(back.uname, "测试");
        assert_eq!(back.cookies.len(), 1);
        Ok(())
    }
    /// 复现：解析 qrcode/generate 的真实响应体（get_json_at 已拆信封，T 应为 data 部分）
    #[test]
    fn parse_qr_generate_response() -> anyhow::Result<()> {
        let raw = r#"{"code":0,"message":"OK","ttl":1,"data":{"url":"https://account.bilibili.com/h5/account-h5/auth/scan-web?navhide=1\u0026callback=close\u0026qrcode_key=8fb9fe381881eecbba63c322ceebf398\u0026from=","qrcode_key":"8fb9fe381881eecbba63c322ceebf398"}}"#;
        let parsed: ApiResp<QrGenerateData> = serde_json::from_str(raw).expect("解析失败");
        assert_eq!(parsed.code, 0);
        let data = parsed.data.expect("data 为空");
        assert_eq!(data.qrcode_key, "8fb9fe381881eecbba63c322ceebf398");
        assert!(!data.url.is_empty());
        Ok(())
    }
    /// 登录回调 URL 的 SESSDATA 含 %2C（逗号）时必须保持编码形态
    #[test]
    fn login_url_cookies_keep_encoding() -> anyhow::Result<()> {
        let client = BiliClient::new()?;
        let url = "https://passport.bilibili.com/3rd/login?code=0&SESSDATA=abc%2Cdef%3Bghi&bili_jct=xyz&DedeUserID=123&from=";
        let session = build_session_from_login_url(url, &client)?;
        assert_eq!(
            session.find_cookie_by_name("SESSDATA")?,
            Some("abc%2Cdef%3Bghi")
        );
        assert_eq!(session.find_cookie_by_name("bili_jct")?, Some("xyz"));
        assert_eq!(session.find_cookie_by_name("from")?, None, "空值参数应跳过");
        Ok(())
    }
    /// 防御：未编码的非法字符会被百分号编码
    #[test]
    fn sanitize_cookie_value_escapes() -> anyhow::Result<()> {
        assert_eq!(sanitize_cookie_value("abc,def;ghi")?, "abc%2Cdef%3Bghi");
        assert_eq!(sanitize_cookie_value("abc%2Cdef")?, "abc%2Cdef");
        assert_eq!(sanitize_cookie_value("plain")?, "plain");
        Ok(())
    }
    /// 轮询响应：顶层 code 恒为 0，状态码在 data.code（86101 未扫 / 86090 已扫 / 86038 过期）
    #[test]
    fn parse_qr_poll_statuses() -> anyhow::Result<()> {
        for code in [86101i64, 86090, 86038] {
            let raw = format!(
                r#"{{"code":0,"message":"OK","data":{{"url":"","code":{code},"message":"m"}}}}"#
            );
            let parsed: QrPollResp = serde_json::from_str(&raw)?;
            assert_eq!(parsed.data.unwrap().code, code);
        }
        let ok_raw = r#"{"code":0,"message":"OK","data":{"url":"https://passport.bilibili.com/3rd/login?SESSDATA=abc&bili_jct=xyz","code":0,"message":"OK"}}"#;
        let parsed: QrPollResp = serde_json::from_str(ok_raw)?;
        let data = parsed.data.unwrap();
        assert_eq!(data.code, 0);
        assert!(data.url.contains("SESSDATA=abc"));
        Ok(())
    }
}
