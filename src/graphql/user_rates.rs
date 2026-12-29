use super::{schema, types::EntitySort};

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "UserRateTargetTypeEnum", rename_all = "PascalCase")]
pub enum UserRateTargetType {
    Anime,
    Manga,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "UserRateOrderFieldEnum", rename_all = "snake_case")]
pub enum UserRateOrderField {
    /// By id
    Id,

    /// By updated_at
    UpdatedAt,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "VideoKindEnum", rename_all = "snake_case")]
pub enum VideoKind {
    Pv,
    CharacterTrailer,
    Cm,
    Op,
    Ed,
    OpEdClip,
    Clip,
    EpisodePreview,
    Other,
}

#[derive(cynic::Enum, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "UserRateStatusEnum", rename_all = "snake_case")]
pub enum UserRateStatus {
    Planned,
    Watching,
    Rewatching,
    Completed,
    OnHold,
    Dropped,
}

#[derive(cynic::InputObject, Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cynic(graphql_type = "UserRateOrderInputType")]
pub struct UserRateOrderInput {
    pub field: UserRateOrderField,
    pub order: EntitySort,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_user_rate_order_input() {
        let input = UserRateOrderInput {
            field: UserRateOrderField::UpdatedAt,
            order: EntitySort::Desc,
        };

        assert_eq!(
            serde_json::to_value(input).unwrap(),
            serde_json::json!({ "field": "updated_at", "order": "desc" })
        );
    }
}
