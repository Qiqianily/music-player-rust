//! B 站 API 数据模型（serde 反序列化）。

use serde::Deserialize;

/// 统一响应外壳：code=0 表示成功
#[derive(Debug, Deserialize)]
pub struct ApiResp<T> {
    pub code: i64,
    #[serde(default)]
    pub message: String,
    pub data: Option<T>,
}
// ---------- nav（登录态 + WBI key） ----------

#[derive(Debug, Deserialize)]
pub struct NavData {
    /// JSON 字段为驼峰 isLogin，serde 需显式 rename（否则 default 兜底为 false，登录态永远判为未登录）
    #[serde(default, rename = "isLogin")]
    pub is_login: bool,
    #[serde(default)]
    pub face: String,
    #[serde(default)]
    pub uname: String,
    #[serde(default)]
    pub mid: i64,
    #[serde(default)]
    pub wbi_img: WbiImg,
}

#[derive(Debug, Default, Deserialize)]
pub struct WbiImg {
    #[serde(default)]
    pub img_url: String,
    #[serde(default)]
    pub sub_url: String,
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
