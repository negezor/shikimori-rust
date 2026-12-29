use super::schema;

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "ExternalLinkKindEnum", rename_all = "snake_case")]
pub enum ExternalLinkKind {
    /// Official Site
    OfficialSite,

    /// Wikipedia
    Wikipedia,

    /// Anime News Network
    AnimeNewsNetwork,

    /// MyAnimeList
    Myanimelist,

    /// AniDB
    AnimeDb,

    /// World Art
    WorldArt,

    /// KinoPoisk
    Kinopoisk,

    /// Kage Project
    KageProject,

    /// Twitter
    Twitter,

    /// Anime 365
    SmotretAnime,

    /// Shikimori
    Shiki,

    /// Amediateka
    Amediateka,

    /// Crunchyroll
    Crunchyroll,

    /// Amazon
    Amazon,

    /// Hidive
    Hidive,

    /// Hulu
    Hulu,

    /// Ivi
    Ivi,

    /// DEEP
    Deep,

    /// KinoPoisk HD
    KinopoiskHd,

    /// Wink
    Wink,

    /// Netflix
    Netflix,

    /// Okko
    Okko,

    /// Youtube
    Youtube,

    /// ReadManga
    Readmanga,

    /// MangaLib
    Mangalib,

    /// ReManga
    Remanga,

    /// Senkuro
    Senkuro,

    /// Baka-Updates
    Mangaupdates,

    /// MangaDex
    Mangadex,

    /// MangaFox
    Mangafox,

    /// Mangachan
    Mangachan,

    /// Mangahub
    Mangahub,

    /// Novel.tl
    NovelTl,

    /// RuRanobe
    Ruranobe,

    /// RanobeLib
    Ranobelib,

    /// Novel Updates
    Novelupdates,
}
