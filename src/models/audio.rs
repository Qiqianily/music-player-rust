#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct DashAudio {
    /// 音频质量 id：
    /// - 30250 无损
    /// - 30280 高码率  6.5M
    /// - 30232 杜比    3.0M
    /// - 30216 标准    1.6M
    /// - 30211 低码率
    pub id: u32,
    #[serde(default)]
    pub base_url: Option<String>, // 主播放地址
    #[serde(default)]
    pub backup_url: Vec<String>, // 备用播放地址
    #[serde(default)]
    pub codecs: String, // 音频编解码器标识
}
