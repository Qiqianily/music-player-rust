use player::{
    db::{connect::connect_db, insert::insert},
    models::track::{MusicInfo, TrackInfo},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = connect_db().await?;
    let musics = vec![
        TrackInfo {
            bvid: "BV1oZqqBZEGZ".into(),
            cid: "BV1oZqqBZEGZ".into(),
            title: "西楼别序".into(),
            artist: Some("赵兮月".into()),
            owner: "夕照影音".into(),
            pic: None,
            duration: 226,
        }, // 《西楼别序》-03:46-BV1oZqqBZEGZ-34856567673-赵兮月-夕照影音
        TrackInfo {
            bvid: "BV1rU4y1Y71M".into(),
            cid: "BV1rU4y1Y71M".into(),
            title: "长大成人".into(),
            artist: Some("范茹".into()),
            owner: "OYMusicChannel".into(),
            pic: None,
            duration: 216,
        }, // 《长大成人》-03:36-BV1rU4y1Y71M-794672205-范茹-OYMusicChannel
        TrackInfo {
            bvid: "BV1b14y1Z7Uh".into(),
            cid: "BV1b14y1Z7Uh".into(),
            title: "天高地厚".into(),
            artist: Some("信乐团".into()),
            owner: "知己音乐".into(),
            pic: None,
            duration: 301,
        }, // 《天高地厚》-05:01-BV1b14y1Z7Uh-1116042344-信乐团-知己音乐
        TrackInfo {
            bvid: "BV1r7411p7R4".into(),
            cid: "BV1r7411p7R4".into(),
            title: "青花瓷".into(),
            artist: Some("周杰伦".into()),
            owner: "音乐无限".into(),
            pic: None,
            duration: 242,
        }, // 《青花瓷》-04:02-BV1r7411p7R4-321818216-周杰伦-音乐无限
        TrackInfo {
            bvid: "BV1Uqz7BbEuk".into(),
            cid: "BV1Uqz7BbEuk".into(),
            title: "老鼠爱大米".into(),
            artist: Some("王启文".into()),
            owner: "简爱·音乐".into(),
            pic: None,
            duration: 275,
        }, // 《老鼠爱大米》-04:35-BV1Uqz7BbEuk-35527919968-王启文-简爱·音乐
        TrackInfo {
            bvid: "BV1n1QPYJENp".into(),
            cid: "BV1n1QPYJENp".into(),
            title: "爱情呼叫转移".into(),
            artist: Some("陈奕迅".into()),
            owner: "时光音乐阁".into(),
            pic: None,
            duration: 255,
        }, // 《爱情呼叫转移》-04:15-BV1n1QPYJENp-28848360105-陈奕迅-时光音乐阁
        TrackInfo {
            bvid: "BV1VFVf6sE3d".into(),
            cid: "BV1VFVf6sE3d".into(),
            title: "漂洋过海来看你".into(),
            artist: Some("刘明湘".into()),
            owner: "huanhome".into(),
            pic: None,
            duration: 271,
        }, // 《漂洋过海来看你》-04:31-BV1VFVf6sE3d-38770183012-刘明湘-huanhome
        TrackInfo {
            bvid: "BV1NP411S7LM".into(),
            cid: "BV1NP411S7LM".into(),
            title: "一眼万年".into(),
            artist: Some("SHE".into()),
            owner: "JLRS-LeoFM".into(),
            pic: None,
            duration: 269,
        }, // 《一眼万年》-04:29-BV1NP411S7LM-1098216525-SHE-JLRS-LeoFM
    ];
    for music in musics.into_iter() {
        let music_info: MusicInfo = music.into();
        let res = insert(&pool, &music_info).await?;
        println!("{} 插入成功！", res.title);
    }
    Ok(())
}
// 《西楼别序》-03:46-BV1oZqqBZEGZ-34856567673-赵兮月-夕照影音
// 《长大成人》-03:36-BV1rU4y1Y71M-794672205-范茹-OYMusicChannel
// 《天高地厚》-05:01-BV1b14y1Z7Uh-1116042344-信乐团-知己音乐
// 《青花瓷》-04:02-BV1r7411p7R4-321818216-周杰伦-音乐无限
// 《老鼠爱大米》-04:35-BV1Uqz7BbEuk-35527919968-王启文-简爱·音乐
// 《爱情呼叫转移》-04:15-BV1n1QPYJENp-28848360105-陈奕迅-时光音乐阁
// 《漂洋过海来看你》-04:31-BV1VFVf6sE3d-38770183012-刘明湘-huanhome
// 《一眼万年》-04:29-BV1NP411S7LM-1098216525-SHE-JLRS-LeoFM
