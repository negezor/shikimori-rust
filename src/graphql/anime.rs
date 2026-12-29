use super::schema;

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "AnimeKindEnum", rename_all = "snake_case")]
pub enum AnimeKind {
    Tv,
    TvSpecial,
    Movie,
    Ova,
    Ona,
    Special,
    Music,
    Pv,
    Cm,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "AnimeRatingEnum", rename_all = "snake_case")]
pub enum AnimeRating {
    None,
    G,
    Pg,
    #[cynic(rename = "pg_13")]
    Pg13,
    R,
    #[cynic(rename = "r_plus")]
    RPlus,
    Rx,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "AnimeStatusEnum", rename_all = "snake_case")]
pub enum AnimeStatus {
    #[cynic(rename = "anons")]
    Announce,
    Ongoing,
    Released,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "AnimeOriginEnum", rename_all = "snake_case")]
pub enum AnimeOrigin {
    /// Original
    Original,

    /// Manga
    Manga,

    /// Web manga
    WebManga,

    /// 4-koma manga
    FourKomaManga,

    /// Novel
    Novel,

    /// Web novel
    WebNovel,

    /// Visual novel
    VisualNovel,

    /// Light novel
    LightNovel,

    /// Game
    Game,

    /// Card game
    CardGame,

    /// Music
    Music,

    /// Radio
    Radio,

    /// Book
    Book,

    /// Picture book
    PictureBook,

    /// Mixed media
    MixedMedia,

    /// Other
    Other,

    /// Unknown
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_anime_origin() {
        assert_eq!(
            serde_json::to_value(AnimeOrigin::FourKomaManga).unwrap(),
            "four_koma_manga"
        );
    }
}
