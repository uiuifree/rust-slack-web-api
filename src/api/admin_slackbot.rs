// このファイルは codegen/generate.py が生成する。手で編集しない

#![allow(unused_imports)]

use crate::objects::*;
use crate::{
    CursorPaginated, NextCursor, ResponseMetadata, SlackApiMethod, SlackClient, SlackError,
};
use serde::{Deserialize, Serialize};

/// Arguments for the Slack Web API method [`admin.slackbot.skills.list`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.list): Lists metadata for Slackbot skills owned by an organization.
///
/// Send it with [`SlackClient::admin_slackbot_skills_list`].
#[doc(alias = "admin.slackbot.skills.list")]
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct AdminSlackbotSkillsListRequest {
    /// Only return skills in this built-in category. Cannot be combined with `custom_category_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Continuation from the previous page. Keep all filters and sorting unchanged. Pages can be empty while a continuation remains; continue until next\_cursor is empty. Changes during traversal may move results; pagination is not a snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The maximum number of skills to return. Fewer may be returned even when more remain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only return skills created by these users. Accepts U or W user IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_ids: Option<Vec<String>>,
    /// Filter by publication to the org catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish_status: Option<String>,
    /// Filter by org deployment, independently of publication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_enabled_status: Option<String>,
    /// Sort across the inventory. Name uses case-insensitive ordering. Unedited skills use their creation date for date\_updated sorting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Sort direction; file ID breaks ties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
    /// Only return skills in this custom category from the caller's organization. Requires custom categories to be enabled for the caller. Cannot be combined with `category`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_category_id: Option<String>,
}

impl AdminSlackbotSkillsListRequest {
    pub fn new() -> Self {
        Self {
            category: None,
            cursor: None,
            limit: None,
            creator_ids: None,
            publish_status: None,
            auto_enabled_status: None,
            sort: None,
            sort_dir: None,
            custom_category_id: None,
        }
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

    pub fn creator_ids(mut self, creator_ids: Vec<String>) -> Self {
        self.creator_ids = Some(creator_ids);
        self
    }

    pub fn publish_status(mut self, publish_status: impl Into<String>) -> Self {
        self.publish_status = Some(publish_status.into());
        self
    }

    pub fn auto_enabled_status(mut self, auto_enabled_status: impl Into<String>) -> Self {
        self.auto_enabled_status = Some(auto_enabled_status.into());
        self
    }

    pub fn sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    pub fn sort_dir(mut self, sort_dir: impl Into<String>) -> Self {
        self.sort_dir = Some(sort_dir.into());
        self
    }

    pub fn custom_category_id(mut self, custom_category_id: impl Into<String>) -> Self {
        self.custom_category_id = Some(custom_category_id.into());
        self
    }
}

impl SlackApiMethod for AdminSlackbotSkillsListRequest {
    const METHOD: &'static str = "admin.slackbot.skills.list";
    type Response = AdminSlackbotSkillsListResponse;
}

impl CursorPaginated for AdminSlackbotSkillsListRequest {
    fn set_cursor(&mut self, cursor: String) {
        self.cursor = Some(cursor);
    }
}

impl NextCursor for AdminSlackbotSkillsListResponse {
    fn next_cursor(&self) -> Option<&str> {
        self.response_metadata.as_ref()?.next_cursor.as_deref()
    }
}

/// Successful response of the Slack Web API method [`admin.slackbot.skills.list`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.list).
#[doc(alias = "admin.slackbot.skills.list")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminSlackbotSkillsListResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub skills: Vec<AdminSlackbotSkillsListResponseSkills>,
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
pub struct AdminSlackbotSkillsListResponseSkills {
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
    pub category: Option<String>,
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
    pub visibility: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_official: Option<bool>,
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
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub auto_enabled: Option<AdminSlackbotSkillsListResponseSkillsAutoEnabled>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminSlackbotSkillsListResponseSkillsAutoEnabled {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub usergroup_ids: Vec<String>,
}

/// Arguments for the Slack Web API method [`admin.slackbot.skills.publish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.publish): Publishes Slackbot skills to an organization's catalog.
///
/// Send it with [`SlackClient::admin_slackbot_skills_publish`].
#[doc(alias = "admin.slackbot.skills.publish")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AdminSlackbotSkillsPublishRequest {
    /// One to 50 skill IDs. Successful items are not rolled back if other items fail.
    pub skill_ids: Vec<String>,
}

impl AdminSlackbotSkillsPublishRequest {
    pub fn new(skill_ids: Vec<String>) -> Self {
        Self { skill_ids }
    }
}

impl SlackApiMethod for AdminSlackbotSkillsPublishRequest {
    const METHOD: &'static str = "admin.slackbot.skills.publish";
    type Response = AdminSlackbotSkillsPublishResponse;
}

/// Successful response of the Slack Web API method [`admin.slackbot.skills.publish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.publish).
#[doc(alias = "admin.slackbot.skills.publish")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminSlackbotSkillsPublishResponse {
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

/// Arguments for the Slack Web API method [`admin.slackbot.skills.setAutoEnabled`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.setAutoEnabled): Sets who a Slackbot skill is automatically turned on for.
///
/// Send it with [`SlackClient::admin_slackbot_skills_set_auto_enabled`].
#[doc(alias = "admin.slackbot.skills.setAutoEnabled")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AdminSlackbotSkillsSetAutoEnabledRequest {
    /// Canvas skill to deploy.
    pub skill_id: String,
    /// Deployment audience.
    pub permission_type: String,
    /// One to 100 user groups for named\_entities. Duplicates count toward the input limit and are stored once. Omit for other permission types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usergroup_ids: Option<Vec<String>>,
}

impl AdminSlackbotSkillsSetAutoEnabledRequest {
    pub fn new(skill_id: impl Into<String>, permission_type: impl Into<String>) -> Self {
        Self {
            skill_id: skill_id.into(),
            permission_type: permission_type.into(),
            usergroup_ids: None,
        }
    }

    pub fn usergroup_ids(mut self, usergroup_ids: Vec<String>) -> Self {
        self.usergroup_ids = Some(usergroup_ids);
        self
    }
}

impl SlackApiMethod for AdminSlackbotSkillsSetAutoEnabledRequest {
    const METHOD: &'static str = "admin.slackbot.skills.setAutoEnabled";
    type Response = AdminSlackbotSkillsSetAutoEnabledResponse;
}

/// Successful response of the Slack Web API method [`admin.slackbot.skills.setAutoEnabled`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.setAutoEnabled).
#[doc(alias = "admin.slackbot.skills.setAutoEnabled")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminSlackbotSkillsSetAutoEnabledResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub skill_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permission_type: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub usergroup_ids: Vec<String>,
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

/// Arguments for the Slack Web API method [`admin.slackbot.skills.unpublish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.unpublish): Removes Slackbot skills from the org catalog, preserving access, libraries, and deployments.
///
/// Send it with [`SlackClient::admin_slackbot_skills_unpublish`].
#[doc(alias = "admin.slackbot.skills.unpublish")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AdminSlackbotSkillsUnpublishRequest {
    /// One to 50 skill IDs. Successful items are not rolled back if other items fail.
    pub skill_ids: Vec<String>,
}

impl AdminSlackbotSkillsUnpublishRequest {
    pub fn new(skill_ids: Vec<String>) -> Self {
        Self { skill_ids }
    }
}

impl SlackApiMethod for AdminSlackbotSkillsUnpublishRequest {
    const METHOD: &'static str = "admin.slackbot.skills.unpublish";
    type Response = AdminSlackbotSkillsUnpublishResponse;
}

/// Successful response of the Slack Web API method [`admin.slackbot.skills.unpublish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.unpublish).
#[doc(alias = "admin.slackbot.skills.unpublish")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdminSlackbotSkillsUnpublishResponse {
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

impl SlackClient {
    /// Calls the Slack Web API method [`admin.slackbot.skills.list`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.list): Lists metadata for Slackbot skills owned by an organization.
    ///
    /// Required scopes:
    ///
    /// - user token: `admin.skills:read`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "admin.slackbot.skills.list")]
    pub async fn admin_slackbot_skills_list(
        &self,
        request: &AdminSlackbotSkillsListRequest,
    ) -> Result<AdminSlackbotSkillsListResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`admin.slackbot.skills.publish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.publish): Publishes Slackbot skills to an organization's catalog.
    ///
    /// Required scopes:
    ///
    /// - user token: `admin.skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "admin.slackbot.skills.publish")]
    pub async fn admin_slackbot_skills_publish(
        &self,
        request: &AdminSlackbotSkillsPublishRequest,
    ) -> Result<AdminSlackbotSkillsPublishResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`admin.slackbot.skills.setAutoEnabled`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.setAutoEnabled): Sets who a Slackbot skill is automatically turned on for.
    ///
    /// Required scopes:
    ///
    /// - user token: `admin.skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "admin.slackbot.skills.setAutoEnabled")]
    pub async fn admin_slackbot_skills_set_auto_enabled(
        &self,
        request: &AdminSlackbotSkillsSetAutoEnabledRequest,
    ) -> Result<AdminSlackbotSkillsSetAutoEnabledResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`admin.slackbot.skills.unpublish`](https://docs.slack.dev/reference/methods/admin.slackbot.skills.unpublish): Removes Slackbot skills from the org catalog, preserving access, libraries, and deployments.
    ///
    /// Required scopes:
    ///
    /// - user token: `admin.skills:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "admin.slackbot.skills.unpublish")]
    pub async fn admin_slackbot_skills_unpublish(
        &self,
        request: &AdminSlackbotSkillsUnpublishRequest,
    ) -> Result<AdminSlackbotSkillsUnpublishResponse, SlackError> {
        self.call(request).await
    }
}
