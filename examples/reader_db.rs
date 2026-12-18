use player::db::{connect::connect_db, query::query_all};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = connect_db().await?;
    let musics = query_all(&pool).await?;
    for (index, music) in musics.into_iter().enumerate() {
        println!("第 {} 首：{}", index + 1, music.title);
    }
    Ok(())
}
