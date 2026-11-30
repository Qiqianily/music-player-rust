use player::{models::track::TrackInfo, network::fetch::fetch_audio_url};
// [1] 《西楼别序》(03:46) bvid: BV1oZqqBZEGZ cid: 34856567673 演唱: 赵兮月 上传者:夕照影音
// [2] 《长大成人》(03:36) bvid: BV1rU4y1Y71M cid: 794672205 演唱: 范茹 上传者:OYMusicChannel
// [3] 《天高地厚》(05:01) bvid: BV1b14y1Z7Uh cid: 1116042344 演唱: 信乐团 上传者:知己音乐
// [4] 《青花瓷》(04:02) bvid: BV1r7411p7R4 cid: 321818216 演唱: 周杰伦 上传者:音乐无限
// [5] 《漂洋过海来看你》(04:31) bvid: BV16K411d7PR cid: 898162929 演唱: 刘明湘 上传者:大头音乐8090
// [6] 《一眼万年》(04:29) bvid: BV1qTsEzoEZw cid: 33341048728 演唱: SHE 上传者:甄爱SHE
// [7] 《老鼠爱大米》(04:35) bvid: BV1Uqz7BbEuk cid: 35527919968 演唱: 王启文 上传者:简爱·音乐
// [8] 《爱情呼叫转移》(04:15) bvid: BV1n1QPYJENp cid: 28848360105 演唱: 陈奕迅 上传者:时光音乐阁
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let track_info = TrackInfo {
        bvid: "BV1r7411p7R4".to_string(),
        cid: "321818216".to_string(),
        title: "青花瓷".to_string(),
        artist: Some("周杰伦".to_string()),
        owner: "音乐无限".to_string(),
        pic: None,
        duration: 242, // 04:02 = 4*60+2
    };
    let client = reqwest::Client::new();
    let url = fetch_audio_url(&client, &track_info.bvid, &track_info.cid).await?;
    println!("{}", url);
    Ok(())
}
