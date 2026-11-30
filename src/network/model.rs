#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct VideoData {
    pub bvid: String,
    pub title: String,
    pub cid: i64,
    pub owner: Owner,
    pub pic: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct Owner {
    pub name: String,
}
