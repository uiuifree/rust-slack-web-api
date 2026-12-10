// このファイルは codegen/generate.py が生成する。手で編集しない

#![allow(unused_imports)]

use crate::objects::*;
use crate::{
    CursorPaginated, NextCursor, ResponseMetadata, SlackApiMethod, SlackClient, SlackError,
};
use serde::{Deserialize, Serialize};

/// Arguments for the Slack Web API method [`agents.conversations.archive`](https://docs.slack.dev/reference/methods/agents.conversations.archive): Archives a code channel, optionally recording a summary message on the channel.
///
/// Send it with [`SlackClient::agents_conversations_archive`].
#[doc(alias = "agents.conversations.archive")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsArchiveRequest {
    /// ID of the code channel to archive.
    pub channel_id: String,
    /// Timestamp of a message in the code channel to share back as a thread reply on the origin message. Requires the channel to have an `origin_link` set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_message_ts: Option<String>,
}

impl AgentsConversationsArchiveRequest {
    pub fn new(channel_id: impl Into<String>) -> Self {
        Self {
            channel_id: channel_id.into(),
            summary_message_ts: None,
        }
    }

    pub fn summary_message_ts(mut self, summary_message_ts: impl Into<String>) -> Self {
        self.summary_message_ts = Some(summary_message_ts.into());
        self
    }
}

impl SlackApiMethod for AgentsConversationsArchiveRequest {
    const METHOD: &'static str = "agents.conversations.archive";
    type Response = AgentsConversationsArchiveResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.archive`](https://docs.slack.dev/reference/methods/agents.conversations.archive).
#[doc(alias = "agents.conversations.archive")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsArchiveResponse {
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

/// Arguments for the Slack Web API method [`agents.conversations.create`](https://docs.slack.dev/reference/methods/agents.conversations.create): Creates a dedicated code channel for an agent session.
///
/// Send it with [`SlackClient::agents_conversations_create`].
#[doc(alias = "agents.conversations.create")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsCreateRequest {
    /// A friendly display name for the code channel. Optional when `origin_channel_id` and `origin_message_ts` are provided — in that case the channel is named from the origin message and re-titled automatically. Required when no origin link is given.
    pub name: String,
    /// Encoded team id to create the channel in. Required for org tokens when `origin_channel_id` is not provided. When omitted, the workspace is derived from the origin channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
    /// An opaque identifier for the agent session. When provided, the call is idempotent: if a channel already exists for this `session_id`, it is returned instead of creating a new one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Whether the code channel is private. When omitted, the channel matches the privacy of `origin_channel_id`, or is public if no origin is given. An explicit value is always honored, even if it differs from the origin channel's privacy: passing `false` creates a public channel from a private origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_private: Option<bool>,
    /// The channel ID where the agent session was initiated from. Must be provided together with `origin_message_ts`. The channel must be accessible to the calling user and must not be externally shared (Slack Connect). When `team_id` is omitted with an org token, the channel is created in the same workspace as this origin channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_channel_id: Option<String>,
    /// The message timestamp in the origin channel that started the agent session. Must be provided together with `origin_channel_id`. The author of this message is automatically invited to the newly created code channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_message_ts: Option<String>,
}

impl AgentsConversationsCreateRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            team_id: None,
            session_id: None,
            is_private: None,
            origin_channel_id: None,
            origin_message_ts: None,
        }
    }

    pub fn team_id(mut self, team_id: impl Into<String>) -> Self {
        self.team_id = Some(team_id.into());
        self
    }

    pub fn session_id(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    pub fn is_private(mut self, is_private: bool) -> Self {
        self.is_private = Some(is_private);
        self
    }

    pub fn origin_channel_id(mut self, origin_channel_id: impl Into<String>) -> Self {
        self.origin_channel_id = Some(origin_channel_id.into());
        self
    }

    pub fn origin_message_ts(mut self, origin_message_ts: impl Into<String>) -> Self {
        self.origin_message_ts = Some(origin_message_ts.into());
        self
    }
}

impl SlackApiMethod for AgentsConversationsCreateRequest {
    const METHOD: &'static str = "agents.conversations.create";
    type Response = AgentsConversationsCreateResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.create`](https://docs.slack.dev/reference/methods/agents.conversations.create).
#[doc(alias = "agents.conversations.create")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsCreateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_id: Option<String>,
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

/// Arguments for the Slack Web API method [`agents.conversations.getCanvas`](https://docs.slack.dev/reference/methods/agents.conversations.getCanvas): Fetches a canvas attached to an agent session channel in a single round-trip.
///
/// Send it with [`SlackClient::agents_conversations_get_canvas`].
#[doc(alias = "agents.conversations.getCanvas")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsGetCanvasRequest {
    /// ID of the agent session channel the canvas belongs to.
    pub channel: String,
    /// Encoded ID of the canvas to fetch.
    pub canvas_id: String,
    /// Format to render the canvas content in. Defaults to markdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_format: Option<String>,
    /// Whether to include resolved comment threads in the response. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_resolved: Option<bool>,
}

impl AgentsConversationsGetCanvasRequest {
    pub fn new(channel: impl Into<String>, canvas_id: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            canvas_id: canvas_id.into(),
            content_format: None,
            include_resolved: None,
        }
    }

    pub fn content_format(mut self, content_format: impl Into<String>) -> Self {
        self.content_format = Some(content_format.into());
        self
    }

    pub fn include_resolved(mut self, include_resolved: bool) -> Self {
        self.include_resolved = Some(include_resolved);
        self
    }
}

impl SlackApiMethod for AgentsConversationsGetCanvasRequest {
    const METHOD: &'static str = "agents.conversations.getCanvas";
    type Response = AgentsConversationsGetCanvasResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.getCanvas`](https://docs.slack.dev/reference/methods/agents.conversations.getCanvas).
#[doc(alias = "agents.conversations.getCanvas")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsGetCanvasResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub canvas_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub content: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub comments: Vec<AgentsConversationsGetCanvasResponseComments>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub has_more_comments: Option<bool>,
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
pub struct AgentsConversationsGetCanvasResponseComments {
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
    pub ts: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub text: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub quoted_text: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub is_resolved: Option<bool>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub replies: Vec<AgentsConversationsGetCanvasResponseCommentsReplies>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_bool",
        skip_serializing_if = "Option::is_none"
    )]
    pub has_more_replies: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsGetCanvasResponseCommentsReplies {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub ts: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub user_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub text: Option<String>,
}

/// Arguments for the Slack Web API method [`agents.conversations.listViews`](https://docs.slack.dev/reference/methods/agents.conversations.listViews): Lists the views currently attached to a code channel.
///
/// Send it with [`SlackClient::agents_conversations_list_views`].
#[doc(alias = "agents.conversations.listViews")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsListViewsRequest {
    /// ID of the code channel to list views for.
    pub channel_id: String,
}

impl AgentsConversationsListViewsRequest {
    pub fn new(channel_id: impl Into<String>) -> Self {
        Self {
            channel_id: channel_id.into(),
        }
    }
}

impl SlackApiMethod for AgentsConversationsListViewsRequest {
    const METHOD: &'static str = "agents.conversations.listViews";
    type Response = AgentsConversationsListViewsResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.listViews`](https://docs.slack.dev/reference/methods/agents.conversations.listViews).
#[doc(alias = "agents.conversations.listViews")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsListViewsResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub views: Vec<AgentsConversationsListViewsResponseViews>,
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub session_views: Vec<AgentsConversationsListViewsResponseSessionViews>,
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
pub struct AgentsConversationsListViewsResponseViews {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_key: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub file_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub label: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_version: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_added: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsListViewsResponseSessionViews {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_id: Option<String>,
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
    pub view_key: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub name: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub file_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub owner_bot_user_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_version: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_added: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub pr_url: Option<String>,
}

/// Arguments for the Slack Web API method [`agents.conversations.removeView`](https://docs.slack.dev/reference/methods/agents.conversations.removeView): Removes a view from a code channel.
///
/// Send it with [`SlackClient::agents_conversations_remove_view`].
#[doc(alias = "agents.conversations.removeView")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsRemoveViewRequest {
    /// ID of the code channel to remove the view from.
    pub channel_id: String,
    /// Agent-assigned key of the view to remove. For a `canvas` or `list` view, pass the canvas or list ID. The Code tab diff has no `view_key`, so this never removes it. Provide exactly one of view\_key or view\_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_key: Option<String>,
    /// Encoded channel tab ID of the view to remove, as returned by `agents.conversations.setView` or `agents.conversations.listViews`. The Code tab diff's ID is always `code`; a keyed diff's ID is its tab's ID. Provide exactly one of view\_key or view\_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_id: Option<String>,
}

impl AgentsConversationsRemoveViewRequest {
    pub fn new(channel_id: impl Into<String>) -> Self {
        Self {
            channel_id: channel_id.into(),
            view_key: None,
            view_id: None,
        }
    }

    pub fn view_key(mut self, view_key: impl Into<String>) -> Self {
        self.view_key = Some(view_key.into());
        self
    }

    pub fn view_id(mut self, view_id: impl Into<String>) -> Self {
        self.view_id = Some(view_id.into());
        self
    }
}

impl SlackApiMethod for AgentsConversationsRemoveViewRequest {
    const METHOD: &'static str = "agents.conversations.removeView";
    type Response = AgentsConversationsRemoveViewResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.removeView`](https://docs.slack.dev/reference/methods/agents.conversations.removeView).
#[doc(alias = "agents.conversations.removeView")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsRemoveViewResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_id: Option<String>,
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

/// Arguments for the Slack Web API method [`agents.conversations.setCanvasContent`](https://docs.slack.dev/reference/methods/agents.conversations.setCanvasContent): Replaces the full markdown content of a canvas attached to a code channel, preserving the comment threads on the sections your agent didn't change.
///
/// Send it with [`SlackClient::agents_conversations_set_canvas_content`].
#[doc(alias = "agents.conversations.setCanvasContent")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsSetCanvasContentRequest {
    /// ID of the agent session channel the canvas is attached to.
    pub channel: String,
    /// Encoded ID of the canvas whose content to replace.
    pub canvas_id: String,
    /// The full new canvas content as markdown. The server diffs this against the current content and applies only the changed sections.
    pub content: String,
}

impl AgentsConversationsSetCanvasContentRequest {
    pub fn new(
        channel: impl Into<String>,
        canvas_id: impl Into<String>,
        content: impl Into<String>,
    ) -> Self {
        Self {
            channel: channel.into(),
            canvas_id: canvas_id.into(),
            content: content.into(),
        }
    }
}

impl SlackApiMethod for AgentsConversationsSetCanvasContentRequest {
    const METHOD: &'static str = "agents.conversations.setCanvasContent";
    type Response = AgentsConversationsSetCanvasContentResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.setCanvasContent`](https://docs.slack.dev/reference/methods/agents.conversations.setCanvasContent).
#[doc(alias = "agents.conversations.setCanvasContent")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsSetCanvasContentResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub canvas_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub sections_changed_count: Option<i64>,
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

/// Arguments for the Slack Web API method [`agents.conversations.setCommands`](https://docs.slack.dev/reference/methods/agents.conversations.setCommands): Registers the set of slash commands your agent offers in a code channel.
///
/// Send it with [`SlackClient::agents_conversations_set_commands`].
#[doc(alias = "agents.conversations.setCommands")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsSetCommandsRequest {
    /// ID of the code channel to register commands for.
    pub channel_id: String,
    /// Full set of commands to register for the calling agent in this channel, replacing that agent's previously registered set. Pass an empty array to clear the agent's commands. At most 10 commands may exist across all agents in the channel; names must be unique within the set and must not collide with builtin Slack commands.
    #[serde(serialize_with = "crate::form::as_json")]
    pub commands: Vec<serde_json::Value>,
}

impl AgentsConversationsSetCommandsRequest {
    pub fn new(channel_id: impl Into<String>, commands: Vec<serde_json::Value>) -> Self {
        Self {
            channel_id: channel_id.into(),
            commands,
        }
    }
}

impl SlackApiMethod for AgentsConversationsSetCommandsRequest {
    const METHOD: &'static str = "agents.conversations.setCommands";
    type Response = AgentsConversationsSetCommandsResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.setCommands`](https://docs.slack.dev/reference/methods/agents.conversations.setCommands).
#[doc(alias = "agents.conversations.setCommands")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsSetCommandsResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub command_count: Option<i64>,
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

/// Arguments for the Slack Web API method [`agents.conversations.setProperties`](https://docs.slack.dev/reference/methods/agents.conversations.setProperties): Sets properties on a code channel: context bar items and external resource details.
///
/// Send it with [`SlackClient::agents_conversations_set_properties`].
#[doc(alias = "agents.conversations.setProperties")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsSetPropertiesRequest {
    /// ID of the code channel to update.
    pub channel_id: String,
    /// New display title for the agent session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New status for the agent session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Code channel properties to set. Only provided fields are updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_channel: Option<serde_json::Value>,
    /// Agent resource properties to set. Only provided fields are updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_resource: Option<serde_json::Value>,
}

impl AgentsConversationsSetPropertiesRequest {
    pub fn new(channel_id: impl Into<String>) -> Self {
        Self {
            channel_id: channel_id.into(),
            title: None,
            status: None,
            code_channel: None,
            agent_resource: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn code_channel(mut self, code_channel: serde_json::Value) -> Self {
        self.code_channel = Some(code_channel);
        self
    }

    pub fn agent_resource(mut self, agent_resource: serde_json::Value) -> Self {
        self.agent_resource = Some(agent_resource);
        self
    }
}

impl SlackApiMethod for AgentsConversationsSetPropertiesRequest {
    const METHOD: &'static str = "agents.conversations.setProperties";
    type Response = AgentsConversationsSetPropertiesResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.setProperties`](https://docs.slack.dev/reference/methods/agents.conversations.setProperties).
#[doc(alias = "agents.conversations.setProperties")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsSetPropertiesResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_id: Option<String>,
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

/// Arguments for the Slack Web API method [`agents.conversations.setView`](https://docs.slack.dev/reference/methods/agents.conversations.setView): Creates or updates a view in a code channel. Views can render HTML, diffs, Block Kit, canvases, Slack Lists, or GitHub pull requests as tabs alongside the conversation.
///
/// Send it with [`SlackClient::agents_conversations_set_view`].
#[doc(alias = "agents.conversations.setView")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsConversationsSetViewRequest {
    /// ID of the code channel to render the view in.
    pub channel_id: String,
    /// The kind of view to create or update: `html`, `diff`, `block_kit`, `canvas`, `list`, or `pull_request`. Defaults to `html`. Determines which other arguments are required: `html` requires exactly one of `content` or `file_id`, `diff` requires `content`, `block_kit` requires `blocks`, `canvas` requires `canvas_id`, `list` requires `list_id`, and `pull_request` requires `pr_url` and `view_key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Agent-assigned stable identity for the view (for example, the source file path on the agent's machine, or `owner/repo#number` for a pull request). Used as the upsert key: calls with the same `view_key` and `type` update the same view. Required for `html`, `block_kit`, and `pull_request` views. Optional for `diff`: omit it to write the channel's Code tab diff, or pass one to create or update a keyed diff with its own tab. Ignored for `canvas` and `list` (the canvas or list identifies the view).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_key: Option<String>,
    /// View content. For `html`, a full self-contained HTML document; for `diff`, raw unified diff text. Capped at 1,000,000 bytes; larger content returns `content_too_large`. The cap is enforced by the handler (not schema `maxLength`) so the documented error code actually surfaces instead of a generic argument-validation failure. Required when `type` is `diff`. For `html`, pass exactly one of `content` or `file_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// For `html` views: ID of an HTML file your bot uploaded, attached as the view instead of `content`. Subject to the same 1,000,000 byte cap as `content`, and can't be combined with `csp`. Your app owns the file: to change the view, upload a new file and call again with the same `view_key`. Ignored for other view types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Block Kit blocks to render in the view tab. Required when `type` is `block_kit`; ignored otherwise.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::as_json"
    )]
    pub blocks: Option<Vec<crate::blocks::Block>>,
    /// Encoded ID of the canvas to attach as the view. Required when `type` is `canvas`; ignored otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas_id: Option<String>,
    /// Encoded ID of the Slack List to attach as the view. Required when `type` is `list`; ignored otherwise. The list must be one the calling agent created or one already shared in the channel. If the list already has a tab in the channel, that tab is reused and keeps its access level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// For `pull_request` views: URL of the pull request to show, such as `https://github.com/borant/billing/pull/42`. Must be a pull request on `github.com`. Slack stores it in canonical form. Required when `type` is `pull_request`; ignored otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_url: Option<String>,
    /// For `canvas` views: access level granted to the channel for the canvas tab. Defaults to `write`. Use `comment` to grant channel members comment access (read and comment, no editing) so the agent remains the sole author of the canvas text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_level: Option<String>,
    /// For `canvas` views: hash of the canvas-derived markdown the agent last wrote, recorded so the agent can later detect human edits to the canvas. Opaque to the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_content_hash: Option<String>,
    /// For `diff` views: base branch name for display purposes. With no `view_key`, it is the channel's base branch; with a `view_key`, it is stored on that diff only. If omitted, a keyed diff keeps its stored branch, or shows the channel's. An empty string clears a keyed diff's stored branch, so it shows the channel's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_branch: Option<String>,
    /// For `diff` views: head branch name for display purposes. With no `view_key`, it is the channel's head branch; with a `view_key`, it is stored on that diff only. If omitted, a keyed diff keeps its stored branch, or shows the channel's. An empty string clears a keyed diff's stored branch, so it shows the channel's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_branch: Option<String>,
    /// Display label for the view tab. Preferred over the legacy `label` argument (`name` wins if both are supplied). For `html`, `block_kit`, and `pull_request` views, defaults to the last path segment of `view_key`, stripped of any `.html` or `.htm` extension; a keyed diff defaults to `Diff`. For `canvas` and `list` views there is no default: without a `name`, the tab shows the canvas or list's own title. Ignored for the Code tab diff (a `diff` with no `view_key`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Deprecated alias for `name`. Display label for the view tab. Defaults to the last path segment of `view_key`, stripped of any `.html` or `.htm` extension; a keyed diff defaults to `Diff`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Content-Security-Policy domain declarations for the view. Domains are validated server-side (`https://` only, no private or internal hosts) and persisted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub csp: Option<serde_json::Value>,
}

impl AgentsConversationsSetViewRequest {
    pub fn new(channel_id: impl Into<String>) -> Self {
        Self {
            channel_id: channel_id.into(),
            r#type: None,
            view_key: None,
            content: None,
            file_id: None,
            blocks: None,
            canvas_id: None,
            list_id: None,
            pr_url: None,
            access_level: None,
            agent_content_hash: None,
            base_branch: None,
            head_branch: None,
            name: None,
            label: None,
            csp: None,
        }
    }

    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    pub fn view_key(mut self, view_key: impl Into<String>) -> Self {
        self.view_key = Some(view_key.into());
        self
    }

    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn file_id(mut self, file_id: impl Into<String>) -> Self {
        self.file_id = Some(file_id.into());
        self
    }

    pub fn blocks(mut self, blocks: Vec<crate::blocks::Block>) -> Self {
        self.blocks = Some(blocks);
        self
    }

    pub fn canvas_id(mut self, canvas_id: impl Into<String>) -> Self {
        self.canvas_id = Some(canvas_id.into());
        self
    }

    pub fn list_id(mut self, list_id: impl Into<String>) -> Self {
        self.list_id = Some(list_id.into());
        self
    }

    pub fn pr_url(mut self, pr_url: impl Into<String>) -> Self {
        self.pr_url = Some(pr_url.into());
        self
    }

    pub fn access_level(mut self, access_level: impl Into<String>) -> Self {
        self.access_level = Some(access_level.into());
        self
    }

    pub fn agent_content_hash(mut self, agent_content_hash: impl Into<String>) -> Self {
        self.agent_content_hash = Some(agent_content_hash.into());
        self
    }

    pub fn base_branch(mut self, base_branch: impl Into<String>) -> Self {
        self.base_branch = Some(base_branch.into());
        self
    }

    pub fn head_branch(mut self, head_branch: impl Into<String>) -> Self {
        self.head_branch = Some(head_branch.into());
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn csp(mut self, csp: serde_json::Value) -> Self {
        self.csp = Some(csp);
        self
    }
}

impl SlackApiMethod for AgentsConversationsSetViewRequest {
    const METHOD: &'static str = "agents.conversations.setView";
    type Response = AgentsConversationsSetViewResponse;
}

/// Successful response of the Slack Web API method [`agents.conversations.setView`](https://docs.slack.dev/reference/methods/agents.conversations.setView).
#[doc(alias = "agents.conversations.setView")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsConversationsSetViewResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub channel_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub view_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub file_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub canvas_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub content_version: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub r#type: Option<String>,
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

/// Arguments for the Slack Web API method [`agents.sessions.rename`](https://docs.slack.dev/reference/methods/agents.sessions.rename): Rename an agent session.
///
/// Send it with [`SlackClient::agents_sessions_rename`].
#[doc(alias = "agents.sessions.rename")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsSessionsRenameRequest {
    /// New title for the agent session (1-200 characters). For a session channel, this also renames the channel.
    pub title: String,
    /// ID of the channel containing the agent session. Required for public channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// Timestamp of the thread root message the session is scoped to. Required for thread-based sessions in regular channels and DMs. Must be omitted for session channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_ts: Option<String>,
}

impl AgentsSessionsRenameRequest {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            channel_id: None,
            thread_ts: None,
        }
    }

    pub fn channel_id(mut self, channel_id: impl Into<String>) -> Self {
        self.channel_id = Some(channel_id.into());
        self
    }

    pub fn thread_ts(mut self, thread_ts: impl Into<String>) -> Self {
        self.thread_ts = Some(thread_ts.into());
        self
    }
}

impl SlackApiMethod for AgentsSessionsRenameRequest {
    const METHOD: &'static str = "agents.sessions.rename";
    type Response = AgentsSessionsRenameResponse;
}

/// Successful response of the Slack Web API method [`agents.sessions.rename`](https://docs.slack.dev/reference/methods/agents.sessions.rename).
#[doc(alias = "agents.sessions.rename")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsSessionsRenameResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub title: Option<String>,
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

/// Arguments for the Slack Web API method [`agents.sessions.setStatus`](https://docs.slack.dev/reference/methods/agents.sessions.setStatus): Set an agent session's lifecycle status, creating the session if needed.
///
/// Send it with [`SlackClient::agents_sessions_set_status`].
#[doc(alias = "agents.sessions.setStatus")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct AgentsSessionsSetStatusRequest {
    /// The lifecycle status to set.
    pub status: String,
    /// ID of the channel containing the agent session. Required for public channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// Timestamp of the thread root message the session is scoped to. Required for thread-based sessions in regular channels and DMs. Must be omitted for session channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_ts: Option<String>,
    /// Title for the agent session (max 200 characters). Only used when creating a new session; ignored if the session already exists. To rename an existing session, use `agents.sessions.rename`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The user who initiated the session. Only used when creating a new session; ignored if the session already exists. Must be a member of the channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiator_user_id: Option<String>,
    /// Emoji to use as the agent's icon. Takes priority over `icon_url`. Remains in effect until you clear it (pass `null`) or set a new value. Requires the `chat:write.customize` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_emoji: Option<String>,
    /// URL to an image to use as the agent's icon. Remains in effect until you clear it (pass `null`) or set a new value. Requires the `chat:write.customize` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// Display name override for the agent (max 200 characters). Remains in effect until you clear it (pass `null`) or set a new value. Requires the `chat:write.customize` scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
}

impl AgentsSessionsSetStatusRequest {
    pub fn new(status: impl Into<String>) -> Self {
        Self {
            status: status.into(),
            channel_id: None,
            thread_ts: None,
            title: None,
            initiator_user_id: None,
            icon_emoji: None,
            icon_url: None,
            username: None,
        }
    }

    pub fn channel_id(mut self, channel_id: impl Into<String>) -> Self {
        self.channel_id = Some(channel_id.into());
        self
    }

    pub fn thread_ts(mut self, thread_ts: impl Into<String>) -> Self {
        self.thread_ts = Some(thread_ts.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn initiator_user_id(mut self, initiator_user_id: impl Into<String>) -> Self {
        self.initiator_user_id = Some(initiator_user_id.into());
        self
    }

    pub fn icon_emoji(mut self, icon_emoji: impl Into<String>) -> Self {
        self.icon_emoji = Some(icon_emoji.into());
        self
    }

    pub fn icon_url(mut self, icon_url: impl Into<String>) -> Self {
        self.icon_url = Some(icon_url.into());
        self
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }
}

impl SlackApiMethod for AgentsSessionsSetStatusRequest {
    const METHOD: &'static str = "agents.sessions.setStatus";
    type Response = AgentsSessionsSetStatusResponse;
}

/// Successful response of the Slack Web API method [`agents.sessions.setStatus`](https://docs.slack.dev/reference/methods/agents.sessions.setStatus).
#[doc(alias = "agents.sessions.setStatus")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AgentsSessionsSetStatusResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub agent_status: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub title: Option<String>,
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
    /// Calls the Slack Web API method [`agents.conversations.archive`](https://docs.slack.dev/reference/methods/agents.conversations.archive): Archives a code channel, optionally recording a summary message on the channel.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.archive")]
    pub async fn agents_conversations_archive(
        &self,
        request: &AgentsConversationsArchiveRequest,
    ) -> Result<AgentsConversationsArchiveResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.create`](https://docs.slack.dev/reference/methods/agents.conversations.create): Creates a dedicated code channel for an agent session.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.create")]
    pub async fn agents_conversations_create(
        &self,
        request: &AgentsConversationsCreateRequest,
    ) -> Result<AgentsConversationsCreateResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.getCanvas`](https://docs.slack.dev/reference/methods/agents.conversations.getCanvas): Fetches a canvas attached to an agent session channel in a single round-trip.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.getCanvas")]
    pub async fn agents_conversations_get_canvas(
        &self,
        request: &AgentsConversationsGetCanvasRequest,
    ) -> Result<AgentsConversationsGetCanvasResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.listViews`](https://docs.slack.dev/reference/methods/agents.conversations.listViews): Lists the views currently attached to a code channel.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.listViews")]
    pub async fn agents_conversations_list_views(
        &self,
        request: &AgentsConversationsListViewsRequest,
    ) -> Result<AgentsConversationsListViewsResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.removeView`](https://docs.slack.dev/reference/methods/agents.conversations.removeView): Removes a view from a code channel.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.removeView")]
    pub async fn agents_conversations_remove_view(
        &self,
        request: &AgentsConversationsRemoveViewRequest,
    ) -> Result<AgentsConversationsRemoveViewResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.setCanvasContent`](https://docs.slack.dev/reference/methods/agents.conversations.setCanvasContent): Replaces the full markdown content of a canvas attached to a code channel, preserving the comment threads on the sections your agent didn't change.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.setCanvasContent")]
    pub async fn agents_conversations_set_canvas_content(
        &self,
        request: &AgentsConversationsSetCanvasContentRequest,
    ) -> Result<AgentsConversationsSetCanvasContentResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.setCommands`](https://docs.slack.dev/reference/methods/agents.conversations.setCommands): Registers the set of slash commands your agent offers in a code channel.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.setCommands")]
    pub async fn agents_conversations_set_commands(
        &self,
        request: &AgentsConversationsSetCommandsRequest,
    ) -> Result<AgentsConversationsSetCommandsResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.setProperties`](https://docs.slack.dev/reference/methods/agents.conversations.setProperties): Sets properties on a code channel: context bar items and external resource details.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.setProperties")]
    pub async fn agents_conversations_set_properties(
        &self,
        request: &AgentsConversationsSetPropertiesRequest,
    ) -> Result<AgentsConversationsSetPropertiesResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.conversations.setView`](https://docs.slack.dev/reference/methods/agents.conversations.setView): Creates or updates a view in a code channel. Views can render HTML, diffs, Block Kit, canvases, Slack Lists, or GitHub pull requests as tabs alongside the conversation.
    ///
    /// Required scopes:
    ///
    /// - bot token: `code_channels:manage`
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.conversations.setView")]
    pub async fn agents_conversations_set_view(
        &self,
        request: &AgentsConversationsSetViewRequest,
    ) -> Result<AgentsConversationsSetViewResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.sessions.rename`](https://docs.slack.dev/reference/methods/agents.sessions.rename): Rename an agent session.
    ///
    /// Required scopes:
    ///
    /// - bot token: `chat:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.sessions.rename")]
    pub async fn agents_sessions_rename(
        &self,
        request: &AgentsSessionsRenameRequest,
    ) -> Result<AgentsSessionsRenameResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`agents.sessions.setStatus`](https://docs.slack.dev/reference/methods/agents.sessions.setStatus): Set an agent session's lifecycle status, creating the session if needed.
    ///
    /// Required scopes:
    ///
    /// - bot token: `chat:write`
    ///
    /// Rate limit: Tier 5 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "agents.sessions.setStatus")]
    pub async fn agents_sessions_set_status(
        &self,
        request: &AgentsSessionsSetStatusRequest,
    ) -> Result<AgentsSessionsSetStatusResponse, SlackError> {
        self.call(request).await
    }
}
