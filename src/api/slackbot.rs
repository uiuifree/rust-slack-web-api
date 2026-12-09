// このファイルは codegen/generate.py が生成する。手で編集しない

#![allow(unused_imports)]

use crate::objects::*;
use crate::{
    CursorPaginated, NextCursor, ResponseMetadata, SlackApiMethod, SlackClient, SlackError,
};
use serde::{Deserialize, Serialize};

/// Arguments for the Slack Web API method [`slackbot.skillSets.create`](https://docs.slack.dev/reference/methods/slackbot.skillSets.create): Creates an empty, private Slackbot skill set and attempts to add it to the caller's library.
///
/// Send it with [`SlackClient::slackbot_skill_sets_create`].
#[doc(alias = "slackbot.skillSets.create")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsCreateRequest {
    /// Human-readable label, 1 to 255 characters. Not unique.
    pub display_name: String,
    /// What the skill set is for. Max 2,000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl SlackbotSkillSetsCreateRequest {
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            description: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillSetsCreateRequest {
    const METHOD: &'static str = "slackbot.skillSets.create";
    type Response = SlackbotSkillSetsCreateResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.create`](https://docs.slack.dev/reference/methods/slackbot.skillSets.create).
#[doc(alias = "slackbot.skillSets.create")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsCreateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_set: Option<SlackbotSkillSetsCreateResponseSkillSet>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsCreateResponseSkillSet {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_in_library: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.delete`](https://docs.slack.dev/reference/methods/slackbot.skillSets.delete): Deletes a Slackbot skill set. The skills in it, and their library entries, are kept.
///
/// Send it with [`SlackClient::slackbot_skill_sets_delete`].
#[doc(alias = "slackbot.skillSets.delete")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsDeleteRequest {
    /// Skill set to delete.
    pub skill_set_id: String,
}

impl SlackbotSkillSetsDeleteRequest {
    pub fn new(skill_set_id: impl Into<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsDeleteRequest {
    const METHOD: &'static str = "slackbot.skillSets.delete";
    type Response = SlackbotSkillSetsDeleteResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.delete`](https://docs.slack.dev/reference/methods/slackbot.skillSets.delete).
#[doc(alias = "slackbot.skillSets.delete")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsDeleteResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.info`](https://docs.slack.dev/reference/methods/slackbot.skillSets.info): Returns one Slackbot skill set and the skills in it, in display order.
///
/// Send it with [`SlackClient::slackbot_skill_sets_info`].
#[doc(alias = "slackbot.skillSets.info")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsInfoRequest {
    /// Skill set to fetch.
    pub skill_set_id: String,
}

impl SlackbotSkillSetsInfoRequest {
    pub fn new(skill_set_id: impl Into<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsInfoRequest {
    const METHOD: &'static str = "slackbot.skillSets.info";
    type Response = SlackbotSkillSetsInfoResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.info`](https://docs.slack.dev/reference/methods/slackbot.skillSets.info).
#[doc(alias = "slackbot.skillSets.info")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsInfoResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_set: Option<SlackbotSkillSetsInfoResponseSkillSet>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub items: Vec<SlackbotSkillSetsInfoResponseItems>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsInfoResponseSkillSet {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_in_library: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsInfoResponseItems {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill: Option<SlackbotSkillSetsInfoResponseItemsSkill>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsInfoResponseItemsSkill {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub example_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub mcp_servers: Vec<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub library_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.items.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.add): Adds skills to a Slackbot skill set.
///
/// Send it with [`SlackClient::slackbot_skill_sets_items_add`].
#[doc(alias = "slackbot.skillSets.items.add")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsItemsAddRequest {
    /// Skill set to add the skills to.
    pub skill_set_id: String,
    /// 1 to 20 canvas skill IDs. Each distinct ID is processed once, in the order it first appears. Successful items are not rolled back if other items fail.
    pub skill_ids: Vec<String>,
}

impl SlackbotSkillSetsItemsAddRequest {
    pub fn new(skill_set_id: impl Into<String>, skill_ids: Vec<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
            skill_ids,
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsItemsAddRequest {
    const METHOD: &'static str = "slackbot.skillSets.items.add";
    type Response = SlackbotSkillSetsItemsAddResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.items.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.add).
#[doc(alias = "slackbot.skillSets.items.add")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsItemsAddResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.items.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.remove): Removes skills from a Slackbot skill set.
///
/// Send it with [`SlackClient::slackbot_skill_sets_items_remove`].
#[doc(alias = "slackbot.skillSets.items.remove")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsItemsRemoveRequest {
    /// Skill set to remove the skills from.
    pub skill_set_id: String,
    /// 1 to 20 skill IDs. Each distinct ID is processed once. Successful items are not rolled back if other items fail.
    pub skill_ids: Vec<String>,
}

impl SlackbotSkillSetsItemsRemoveRequest {
    pub fn new(skill_set_id: impl Into<String>, skill_ids: Vec<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
            skill_ids,
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsItemsRemoveRequest {
    const METHOD: &'static str = "slackbot.skillSets.items.remove";
    type Response = SlackbotSkillSetsItemsRemoveResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.items.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.remove).
#[doc(alias = "slackbot.skillSets.items.remove")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsItemsRemoveResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.library.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.add): Adds a Slackbot skill set to the caller's library.
///
/// Send it with [`SlackClient::slackbot_skill_sets_library_add`].
#[doc(alias = "slackbot.skillSets.library.add")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsLibraryAddRequest {
    /// Skill set to add to the caller's library.
    pub skill_set_id: String,
}

impl SlackbotSkillSetsLibraryAddRequest {
    pub fn new(skill_set_id: impl Into<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsLibraryAddRequest {
    const METHOD: &'static str = "slackbot.skillSets.library.add";
    type Response = SlackbotSkillSetsLibraryAddResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.library.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.add).
#[doc(alias = "slackbot.skillSets.library.add")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsLibraryAddResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.remove): Removes a Slackbot skill set from the caller's library.
///
/// Send it with [`SlackClient::slackbot_skill_sets_library_remove`].
#[doc(alias = "slackbot.skillSets.library.remove")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsLibraryRemoveRequest {
    /// Skill set to remove from the caller's library.
    pub skill_set_id: String,
}

impl SlackbotSkillSetsLibraryRemoveRequest {
    pub fn new(skill_set_id: impl Into<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillSetsLibraryRemoveRequest {
    const METHOD: &'static str = "slackbot.skillSets.library.remove";
    type Response = SlackbotSkillSetsLibraryRemoveResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.remove).
#[doc(alias = "slackbot.skillSets.library.remove")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsLibraryRemoveResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.list`](https://docs.slack.dev/reference/methods/slackbot.skillSets.list): Lists Slackbot skill sets from the caller's point of view. The skills in each set are not included.
///
/// Send it with [`SlackClient::slackbot_skill_sets_list`].
#[doc(alias = "slackbot.skillSets.list")]
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct SlackbotSkillSetsListRequest {
    /// `library`: skill sets in the caller's library. `owned`: skill sets the caller created. `editable`: skill sets the caller can edit. `accessible`: skill sets the caller can view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Paginate through collections of data by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request's `response_metadata`. Must be used with the same `filter`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The maximum number of skill sets to return. Fewer may be returned even when more remain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl SlackbotSkillSetsListRequest {
    pub fn new() -> Self {
        Self {
            filter: None,
            cursor: None,
            limit: None,
        }
    }

    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl SlackApiMethod for SlackbotSkillSetsListRequest {
    const METHOD: &'static str = "slackbot.skillSets.list";
    type Response = SlackbotSkillSetsListResponse;
}

impl CursorPaginated for SlackbotSkillSetsListRequest {
    fn set_cursor(&mut self, cursor: String) {
        self.cursor = Some(cursor);
    }
}

impl NextCursor for SlackbotSkillSetsListResponse {
    fn next_cursor(&self) -> Option<&str> {
        self.response_metadata.as_ref()?.next_cursor.as_deref()
    }
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.list`](https://docs.slack.dev/reference/methods/slackbot.skillSets.list).
#[doc(alias = "slackbot.skillSets.list")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsListResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub skill_sets: Vec<SlackbotSkillSetsListResponseSkillSets>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsListResponseSkillSets {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_in_library: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skillSets.update`](https://docs.slack.dev/reference/methods/slackbot.skillSets.update): Changes a Slackbot skill set's display name or description.
///
/// Send it with [`SlackClient::slackbot_skill_sets_update`].
#[doc(alias = "slackbot.skillSets.update")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillSetsUpdateRequest {
    /// Skill set to change.
    pub skill_set_id: String,
    /// Human-readable label, 1 to 255 characters. Not unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// What the skill set is for. Max 2,000 characters. Send an empty string to clear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl SlackbotSkillSetsUpdateRequest {
    pub fn new(skill_set_id: impl Into<String>) -> Self {
        Self {
            skill_set_id: skill_set_id.into(),
            display_name: None,
            description: None,
        }
    }

    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillSetsUpdateRequest {
    const METHOD: &'static str = "slackbot.skillSets.update";
    type Response = SlackbotSkillSetsUpdateResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skillSets.update`](https://docs.slack.dev/reference/methods/slackbot.skillSets.update).
#[doc(alias = "slackbot.skillSets.update")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsUpdateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_set: Option<SlackbotSkillSetsUpdateResponseSkillSet>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillSetsUpdateResponseSkillSet {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_in_library: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.create`](https://docs.slack.dev/reference/methods/slackbot.skills.create): Creates a skill from markdown instructions, or turns an existing canvas the caller owns into a skill.
///
/// Send it with [`SlackClient::slackbot_skills_create`].
#[doc(alias = "slackbot.skills.create")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsCreateRequest {
    /// Human-readable label. Max 255 characters; not unique.
    pub display_name: String,
    /// Markdown body of the skill. Send exactly one of `instructions` or `canvas_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Canvas the caller owns to turn into a skill. Send exactly one of `instructions` or `canvas_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas_id: Option<String>,
    /// When Slackbot should use the skill. Max 400 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// One of the skill categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Max 200 characters. May contain `{skill}`, which becomes the skill mention.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example_prompt: Option<String>,
    /// Apps the skill needs, capped at the caller's MCP server limit. Declaring an app doesn't grant access to it.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::as_json"
    )]
    pub mcp_servers: Option<Vec<serde_json::Value>>,
    /// An existing custom category ID from the caller's organization. Requires custom categories to be enabled for the caller. Cannot be combined with `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_category_id: Option<String>,
}

impl SlackbotSkillsCreateRequest {
    pub fn new(display_name: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            instructions: None,
            canvas_id: None,
            description: None,
            category: None,
            example_prompt: None,
            mcp_servers: None,
            custom_category_id: None,
        }
    }

    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    pub fn canvas_id(mut self, canvas_id: impl Into<String>) -> Self {
        self.canvas_id = Some(canvas_id.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn example_prompt(mut self, example_prompt: impl Into<String>) -> Self {
        self.example_prompt = Some(example_prompt.into());
        self
    }

    pub fn mcp_servers(mut self, mcp_servers: Vec<serde_json::Value>) -> Self {
        self.mcp_servers = Some(mcp_servers);
        self
    }

    pub fn custom_category_id(mut self, custom_category_id: impl Into<String>) -> Self {
        self.custom_category_id = Some(custom_category_id.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillsCreateRequest {
    const METHOD: &'static str = "slackbot.skills.create";
    type Response = SlackbotSkillsCreateResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.create`](https://docs.slack.dev/reference/methods/slackbot.skills.create).
#[doc(alias = "slackbot.skills.create")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsCreateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill: Option<SlackbotSkillsCreateResponseSkill>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsCreateResponseSkill {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub example_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub mcp_servers: Vec<SlackbotSkillsCreateResponseSkillMcpServers>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub library_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsCreateResponseSkillMcpServers {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub service_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub app_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub server_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_available: Option<bool>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.delete`](https://docs.slack.dev/reference/methods/slackbot.skills.delete): Deletes a Slackbot skill and its canvas, and removes it from every library, skill set, and the org catalog.
///
/// Send it with [`SlackClient::slackbot_skills_delete`].
#[doc(alias = "slackbot.skills.delete")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsDeleteRequest {
    /// Skill to delete.
    pub skill_id: String,
}

impl SlackbotSkillsDeleteRequest {
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillsDeleteRequest {
    const METHOD: &'static str = "slackbot.skills.delete";
    type Response = SlackbotSkillsDeleteResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.delete`](https://docs.slack.dev/reference/methods/slackbot.skills.delete).
#[doc(alias = "slackbot.skills.delete")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsDeleteResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.info`](https://docs.slack.dev/reference/methods/slackbot.skills.info): Returns one Slackbot skill, including its instructions.
///
/// Send it with [`SlackClient::slackbot_skills_info`].
#[doc(alias = "slackbot.skills.info")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsInfoRequest {
    /// Skill to fetch: a canvas file ID or a `builtin:` reference.
    pub skill_id: String,
}

impl SlackbotSkillsInfoRequest {
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
        }
    }
}

impl SlackApiMethod for SlackbotSkillsInfoRequest {
    const METHOD: &'static str = "slackbot.skills.info";
    type Response = SlackbotSkillsInfoResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.info`](https://docs.slack.dev/reference/methods/slackbot.skills.info).
#[doc(alias = "slackbot.skills.info")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsInfoResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill: Option<SlackbotSkillsInfoResponseSkill>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsInfoResponseSkill {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub example_prompt: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub instructions: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub mcp_servers: Vec<SlackbotSkillsInfoResponseSkillMcpServers>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub library_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsInfoResponseSkillMcpServers {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub service_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub app_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub server_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_available: Option<bool>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.library.add`](https://docs.slack.dev/reference/methods/slackbot.skills.library.add): Turns a skill on in the caller's Slackbot library.
///
/// Send it with [`SlackClient::slackbot_skills_library_add`].
#[doc(alias = "slackbot.skills.library.add")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsLibraryAddRequest {
    /// Skill to turn on for the caller.
    pub skill_id: String,
    /// Encoded ID of an agent app. Turns the skill on for that agent only, leaving the caller's own library unchanged. A token issued to an app can only pass that app's own ID. Seamless user tokens can't pass `app_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
}

impl SlackbotSkillsLibraryAddRequest {
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            app_id: None,
        }
    }

    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillsLibraryAddRequest {
    const METHOD: &'static str = "slackbot.skills.library.add";
    type Response = SlackbotSkillsLibraryAddResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.library.add`](https://docs.slack.dev/reference/methods/slackbot.skills.library.add).
#[doc(alias = "slackbot.skills.library.add")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsLibraryAddResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skills.library.remove): Turns a skill off in the caller's Slackbot library.
///
/// Send it with [`SlackClient::slackbot_skills_library_remove`].
#[doc(alias = "slackbot.skills.library.remove")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsLibraryRemoveRequest {
    /// Skill to turn off for the caller.
    pub skill_id: String,
    /// Encoded ID of an agent app. Turns the skill off for that agent only, leaving the caller's own library unchanged. A token issued to an app can only pass that app's own ID. Seamless user tokens can't pass `app_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
}

impl SlackbotSkillsLibraryRemoveRequest {
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            app_id: None,
        }
    }

    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillsLibraryRemoveRequest {
    const METHOD: &'static str = "slackbot.skills.library.remove";
    type Response = SlackbotSkillsLibraryRemoveResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skills.library.remove).
#[doc(alias = "slackbot.skills.library.remove")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsLibraryRemoveResponse {
    /// Fields returned by Slack. This method has no documented response example.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.list`](https://docs.slack.dev/reference/methods/slackbot.skills.list): Lists Slackbot skills from the caller's point of view. Instructions are not included.
///
/// Send it with [`SlackClient::slackbot_skills_list`].
#[doc(alias = "slackbot.skills.list")]
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct SlackbotSkillsListRequest {
    /// `library`: skills enabled for the caller, including auto-enabled skills and skills from skill sets. `owned`: skills the caller created. `catalog`: the organization's official skills.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Only return skills in this built-in category. Cannot be combined with `custom_category_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Paginate through collections of data by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request's `response_metadata`. Must be used with the same `filter` and `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The maximum number of skills to return. Fewer may be returned even when more remain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only return skills in this custom category from the caller's organization. Requires custom categories to be enabled for the caller. Cannot be combined with `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_category_id: Option<String>,
    /// Encoded ID of an agent app. Returns only the skills the caller turned on for that agent, instead of the caller's own library. `filter` must be `library` (the default). A token issued to an app can only pass that app's own ID. Seamless user tokens can't pass `app_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
}

impl SlackbotSkillsListRequest {
    pub fn new() -> Self {
        Self {
            filter: None,
            category: None,
            cursor: None,
            limit: None,
            custom_category_id: None,
            app_id: None,
        }
    }

    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn custom_category_id(mut self, custom_category_id: impl Into<String>) -> Self {
        self.custom_category_id = Some(custom_category_id.into());
        self
    }

    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillsListRequest {
    const METHOD: &'static str = "slackbot.skills.list";
    type Response = SlackbotSkillsListResponse;
}

impl CursorPaginated for SlackbotSkillsListRequest {
    fn set_cursor(&mut self, cursor: String) {
        self.cursor = Some(cursor);
    }
}

impl NextCursor for SlackbotSkillsListResponse {
    fn next_cursor(&self) -> Option<&str> {
        self.response_metadata.as_ref()?.next_cursor.as_deref()
    }
}

/// Successful response of the Slack Web API method [`slackbot.skills.list`](https://docs.slack.dev/reference/methods/slackbot.skills.list).
#[doc(alias = "slackbot.skills.list")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsListResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub skills: Vec<SlackbotSkillsListResponseSkills>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsListResponseSkills {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub example_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub mcp_servers: Vec<SlackbotSkillsListResponseSkillsMcpServers>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub library_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsListResponseSkillsMcpServers {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub service_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub app_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub server_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_available: Option<bool>,
}

/// Arguments for the Slack Web API method [`slackbot.skills.update`](https://docs.slack.dev/reference/methods/slackbot.skills.update): Changes a Slackbot skill's instructions or metadata.
///
/// Send it with [`SlackClient::slackbot_skills_update`].
#[doc(alias = "slackbot.skills.update")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SlackbotSkillsUpdateRequest {
    /// Skill to change.
    pub skill_id: String,
    /// Human-readable label. Max 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Markdown that replaces the whole document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// When Slackbot should use the skill. Max 400 characters. Send an empty string to clear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// One of the skill categories. Send an empty string to clear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Max 200 characters. May contain `{skill}`. Send an empty string to clear.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example_prompt: Option<String>,
    /// Apps the skill needs. Replaces the whole list; send `[]` to clear.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::as_json"
    )]
    pub mcp_servers: Option<Vec<serde_json::Value>>,
    /// An existing custom category ID from the caller's organization. Replaces the current category. Requires custom categories to be enabled for the caller. Cannot be combined with `category`; omit both fields to leave the category unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_category_id: Option<String>,
}

impl SlackbotSkillsUpdateRequest {
    pub fn new(skill_id: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            display_name: None,
            instructions: None,
            description: None,
            category: None,
            example_prompt: None,
            mcp_servers: None,
            custom_category_id: None,
        }
    }

    pub fn display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = Some(display_name.into());
        self
    }

    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn example_prompt(mut self, example_prompt: impl Into<String>) -> Self {
        self.example_prompt = Some(example_prompt.into());
        self
    }

    pub fn mcp_servers(mut self, mcp_servers: Vec<serde_json::Value>) -> Self {
        self.mcp_servers = Some(mcp_servers);
        self
    }

    pub fn custom_category_id(mut self, custom_category_id: impl Into<String>) -> Self {
        self.custom_category_id = Some(custom_category_id.into());
        self
    }
}

impl SlackApiMethod for SlackbotSkillsUpdateRequest {
    const METHOD: &'static str = "slackbot.skills.update";
    type Response = SlackbotSkillsUpdateResponse;
}

/// Successful response of the Slack Web API method [`slackbot.skills.update`](https://docs.slack.dev/reference/methods/slackbot.skills.update).
#[doc(alias = "slackbot.skills.update")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsUpdateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill: Option<SlackbotSkillsUpdateResponseSkill>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub response_metadata: Option<ResponseMetadata>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsUpdateResponseSkill {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub category: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub example_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<serde_json::Value>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub access: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub mcp_servers: Vec<SlackbotSkillsUpdateResponseSkillMcpServers>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub library_count: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub creator_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_created: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_updated: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlackbotSkillsUpdateResponseSkillMcpServers {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub service_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub app_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub server_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub display_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_available: Option<bool>,
}

impl SlackClient {
    /// Calls the Slack Web API method [`slackbot.skillSets.create`](https://docs.slack.dev/reference/methods/slackbot.skillSets.create): Creates an empty, private Slackbot skill set and attempts to add it to the caller's library.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.create")]
    pub async fn slackbot_skill_sets_create(
        &self,
        request: &SlackbotSkillSetsCreateRequest,
    ) -> Result<SlackbotSkillSetsCreateResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.delete`](https://docs.slack.dev/reference/methods/slackbot.skillSets.delete): Deletes a Slackbot skill set. The skills in it, and their library entries, are kept.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.delete")]
    pub async fn slackbot_skill_sets_delete(
        &self,
        request: &SlackbotSkillSetsDeleteRequest,
    ) -> Result<SlackbotSkillSetsDeleteResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.info`](https://docs.slack.dev/reference/methods/slackbot.skillSets.info): Returns one Slackbot skill set and the skills in it, in display order.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:read`
    /// - user token: `skills:read`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.info")]
    pub async fn slackbot_skill_sets_info(
        &self,
        request: &SlackbotSkillSetsInfoRequest,
    ) -> Result<SlackbotSkillSetsInfoResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.items.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.add): Adds skills to a Slackbot skill set.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.items.add")]
    pub async fn slackbot_skill_sets_items_add(
        &self,
        request: &SlackbotSkillSetsItemsAddRequest,
    ) -> Result<SlackbotSkillSetsItemsAddResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.items.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.items.remove): Removes skills from a Slackbot skill set.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.items.remove")]
    pub async fn slackbot_skill_sets_items_remove(
        &self,
        request: &SlackbotSkillSetsItemsRemoveRequest,
    ) -> Result<SlackbotSkillSetsItemsRemoveResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.library.add`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.add): Adds a Slackbot skill set to the caller's library.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.library.add")]
    pub async fn slackbot_skill_sets_library_add(
        &self,
        request: &SlackbotSkillSetsLibraryAddRequest,
    ) -> Result<SlackbotSkillSetsLibraryAddResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skillSets.library.remove): Removes a Slackbot skill set from the caller's library.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.library.remove")]
    pub async fn slackbot_skill_sets_library_remove(
        &self,
        request: &SlackbotSkillSetsLibraryRemoveRequest,
    ) -> Result<SlackbotSkillSetsLibraryRemoveResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.list`](https://docs.slack.dev/reference/methods/slackbot.skillSets.list): Lists Slackbot skill sets from the caller's point of view. The skills in each set are not included.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:read`
    /// - user token: `skills:read`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.list")]
    pub async fn slackbot_skill_sets_list(
        &self,
        request: &SlackbotSkillSetsListRequest,
    ) -> Result<SlackbotSkillSetsListResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skillSets.update`](https://docs.slack.dev/reference/methods/slackbot.skillSets.update): Changes a Slackbot skill set's display name or description.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skillSets.update")]
    pub async fn slackbot_skill_sets_update(
        &self,
        request: &SlackbotSkillSetsUpdateRequest,
    ) -> Result<SlackbotSkillSetsUpdateResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.create`](https://docs.slack.dev/reference/methods/slackbot.skills.create): Creates a skill from markdown instructions, or turns an existing canvas the caller owns into a skill.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.create")]
    pub async fn slackbot_skills_create(
        &self,
        request: &SlackbotSkillsCreateRequest,
    ) -> Result<SlackbotSkillsCreateResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.delete`](https://docs.slack.dev/reference/methods/slackbot.skills.delete): Deletes a Slackbot skill and its canvas, and removes it from every library, skill set, and the org catalog.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.delete")]
    pub async fn slackbot_skills_delete(
        &self,
        request: &SlackbotSkillsDeleteRequest,
    ) -> Result<SlackbotSkillsDeleteResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.info`](https://docs.slack.dev/reference/methods/slackbot.skills.info): Returns one Slackbot skill, including its instructions.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:read`
    /// - user token: `skills:read`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.info")]
    pub async fn slackbot_skills_info(
        &self,
        request: &SlackbotSkillsInfoRequest,
    ) -> Result<SlackbotSkillsInfoResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.library.add`](https://docs.slack.dev/reference/methods/slackbot.skills.library.add): Turns a skill on in the caller's Slackbot library.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.library.add")]
    pub async fn slackbot_skills_library_add(
        &self,
        request: &SlackbotSkillsLibraryAddRequest,
    ) -> Result<SlackbotSkillsLibraryAddResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.library.remove`](https://docs.slack.dev/reference/methods/slackbot.skills.library.remove): Turns a skill off in the caller's Slackbot library.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.library.remove")]
    pub async fn slackbot_skills_library_remove(
        &self,
        request: &SlackbotSkillsLibraryRemoveRequest,
    ) -> Result<SlackbotSkillsLibraryRemoveResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.list`](https://docs.slack.dev/reference/methods/slackbot.skills.list): Lists Slackbot skills from the caller's point of view. Instructions are not included.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:read`
    /// - user token: `skills:read`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.list")]
    pub async fn slackbot_skills_list(
        &self,
        request: &SlackbotSkillsListRequest,
    ) -> Result<SlackbotSkillsListResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`slackbot.skills.update`](https://docs.slack.dev/reference/methods/slackbot.skills.update): Changes a Slackbot skill's instructions or metadata.
    ///
    /// Required scopes:
    ///
    /// - bot token: `skills:write`
    /// - user token: `skills:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "slackbot.skills.update")]
    pub async fn slackbot_skills_update(
        &self,
        request: &SlackbotSkillsUpdateRequest,
    ) -> Result<SlackbotSkillsUpdateResponse, SlackError> {
        self.call(request).await
    }
}
