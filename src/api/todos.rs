// このファイルは codegen/generate.py が生成する。手で編集しない

#![allow(unused_imports)]

use crate::objects::*;
use crate::{
    CursorPaginated, NextCursor, ResponseMetadata, SlackApiMethod, SlackClient, SlackError,
};
use serde::{Deserialize, Serialize};

/// Arguments for the Slack Web API method [`todos.create`](https://docs.slack.dev/reference/methods/todos.create): Creates a to-do for the calling user, either a free-text to-do or one sourced from a Slack message.
///
/// Send it with [`SlackClient::todos_create`].
#[doc(alias = "todos.create")]
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct TodosCreateRequest {
    /// Plain-text title for the to-do, between 1 and 500 characters. Required for a free-text to-do. Optional for a message-sourced to-do (`channel_id` + `message_ts`), whose title is the source message's preview text; a `title` passed with one is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// When the to-do is due, as a Unix timestamp in seconds. Omit to create a to-do with no due date. Timestamps below 2 are reserved internally and are rejected, and so are timestamps above 4294967295 (a timestamp in milliseconds, usually).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_due: Option<i64>,
    /// Channel of the source message. Provide together with message\_ts to create a message-sourced to-do; omit both for a free-text to-do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// Timestamp of the source message. Provide together with `channel_id`; passing only one of the two returns `invalid_arguments`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_ts: Option<String>,
}

impl TodosCreateRequest {
    pub fn new() -> Self {
        Self {
            title: None,
            date_due: None,
            channel_id: None,
            message_ts: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn date_due(mut self, date_due: i64) -> Self {
        self.date_due = Some(date_due);
        self
    }

    pub fn channel_id(mut self, channel_id: impl Into<String>) -> Self {
        self.channel_id = Some(channel_id.into());
        self
    }

    pub fn message_ts(mut self, message_ts: impl Into<String>) -> Self {
        self.message_ts = Some(message_ts.into());
        self
    }
}

impl SlackApiMethod for TodosCreateRequest {
    const METHOD: &'static str = "todos.create";
    type Response = TodosCreateResponse;
}

/// Successful response of the Slack Web API method [`todos.create`](https://docs.slack.dev/reference/methods/todos.create).
#[doc(alias = "todos.create")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TodosCreateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub todo: Option<TodosCreateResponseTodo>,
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
pub struct TodosCreateResponseTodo {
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
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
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
    pub date_due: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_type: Option<String>,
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
    pub message_ts: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`todos.list`](https://docs.slack.dev/reference/methods/todos.list): Returns the user's to-dos: saved messages and files, manually created to-dos, and Salesforce task to-dos.
///
/// Send it with [`SlackClient::todos_list`].
#[doc(alias = "todos.list")]
#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[non_exhaustive]
pub struct TodosListRequest {
    /// Filter to-dos by status. Defaults to pending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Sort order for to-dos. One of `date_due`, `date_created`. Defaults to date\_due.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    /// Sort direction. `asc` or `desc`. Defaults to asc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_direction: Option<String>,
    /// Number of to-dos per page, between 1 and 50. Defaults to 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Paginate through collections of data by setting the cursor parameter to a next\_cursor attribute returned by a previous request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TodosListRequest {
    pub fn new() -> Self {
        Self {
            status: None,
            sort_by: None,
            sort_direction: None,
            limit: None,
            cursor: None,
        }
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn sort_by(mut self, sort_by: impl Into<String>) -> Self {
        self.sort_by = Some(sort_by.into());
        self
    }

    pub fn sort_direction(mut self, sort_direction: impl Into<String>) -> Self {
        self.sort_direction = Some(sort_direction.into());
        self
    }

    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }
}

impl SlackApiMethod for TodosListRequest {
    const METHOD: &'static str = "todos.list";
    type Response = TodosListResponse;
}

impl CursorPaginated for TodosListRequest {
    fn set_cursor(&mut self, cursor: String) {
        self.cursor = Some(cursor);
    }
}

impl NextCursor for TodosListResponse {
    fn next_cursor(&self) -> Option<&str> {
        self.response_metadata.as_ref()?.next_cursor.as_deref()
    }
}

/// Successful response of the Slack Web API method [`todos.list`](https://docs.slack.dev/reference/methods/todos.list).
#[doc(alias = "todos.list")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TodosListResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub todos: Vec<TodosListResponseTodos>,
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
pub struct TodosListResponseTodos {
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
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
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
    pub date_due: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_type: Option<String>,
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
    pub message_ts: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

/// Arguments for the Slack Web API method [`todos.update`](https://docs.slack.dev/reference/methods/todos.update): Updates one of the user's to-dos: mark it complete, reschedule it, snooze it, or retitle a manual to-do.
///
/// Send it with [`SlackClient::todos_update`].
#[doc(alias = "todos.update")]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct TodosUpdateRequest {
    /// The to-do to update, as returned in the `id` field of an `todos.list` entry.
    pub todo_id: String,
    /// New status for the to-do. `snoozed` also requires `date_snoozed_until`. `pending` un-completes a completed to-do and wakes a snoozed one. Omit to leave the status unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// New plain-text title, up to 500 characters. Only a manual to-do (`source_type` of `manual`) carries a title of its own; a message- or file-sourced to-do takes its title from the source message or file, so passing `title` for one returns `title_not_editable`. Omit to leave the title unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New due date as a Unix timestamp in seconds. Pass `0` to clear the due date: the to-do stays a to-do and keeps appearing in `todos.list`, just without a `date_due` (stored as `date_due` equal to `date_created`). Omit to leave the due date unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_due: Option<i64>,
    /// Unix timestamp in seconds for when a snoozed to-do resurfaces. Required when `status` is `snoozed`. On its own, without a `status`, it re-snoozes an already snoozed to-do to a new time. Ignored when `status` is `pending` (which wakes the to-do) or `completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_snoozed_until: Option<i64>,
}

impl TodosUpdateRequest {
    pub fn new(todo_id: impl Into<String>) -> Self {
        Self {
            todo_id: todo_id.into(),
            status: None,
            title: None,
            date_due: None,
            date_snoozed_until: None,
        }
    }

    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn date_due(mut self, date_due: i64) -> Self {
        self.date_due = Some(date_due);
        self
    }

    pub fn date_snoozed_until(mut self, date_snoozed_until: i64) -> Self {
        self.date_snoozed_until = Some(date_snoozed_until);
        self
    }
}

impl SlackApiMethod for TodosUpdateRequest {
    const METHOD: &'static str = "todos.update";
    type Response = TodosUpdateResponse;
}

/// Successful response of the Slack Web API method [`todos.update`](https://docs.slack.dev/reference/methods/todos.update).
#[doc(alias = "todos.update")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TodosUpdateResponse {
    #[serde(
        default,
        deserialize_with = "crate::de::opt_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub todo: Option<TodosUpdateResponseTodo>,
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
pub struct TodosUpdateResponseTodo {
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
    pub title: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub status: Option<String>,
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
    pub date_due: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_i64",
        skip_serializing_if = "Option::is_none"
    )]
    pub date_completed: Option<i64>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_type: Option<String>,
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
    pub message_ts: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::de::opt_string",
        skip_serializing_if = "Option::is_none"
    )]
    pub permalink: Option<String>,
}

impl SlackClient {
    /// Calls the Slack Web API method [`todos.create`](https://docs.slack.dev/reference/methods/todos.create): Creates a to-do for the calling user, either a free-text to-do or one sourced from a Slack message.
    ///
    /// Required scopes:
    ///
    /// - user token: `todos:write`
    ///
    /// Rate limit: Tier 2 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "todos.create")]
    pub async fn todos_create(
        &self,
        request: &TodosCreateRequest,
    ) -> Result<TodosCreateResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`todos.list`](https://docs.slack.dev/reference/methods/todos.list): Returns the user's to-dos: saved messages and files, manually created to-dos, and Salesforce task to-dos.
    ///
    /// Required scopes:
    ///
    /// - user token: `todos:read`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "todos.list")]
    pub async fn todos_list(
        &self,
        request: &TodosListRequest,
    ) -> Result<TodosListResponse, SlackError> {
        self.call(request).await
    }

    /// Calls the Slack Web API method [`todos.update`](https://docs.slack.dev/reference/methods/todos.update): Updates one of the user's to-dos: mark it complete, reschedule it, snooze it, or retitle a manual to-do.
    ///
    /// Required scopes:
    ///
    /// - user token: `todos:write`
    ///
    /// Rate limit: Tier 3 (<https://docs.slack.dev/apis/web-api/rate-limits>).
    ///
    /// # Errors
    ///
    /// Returns [`SlackError::Api`] when Slack answers `"ok": false`; see [`SlackClient::call`] for the other cases.
    #[doc(alias = "todos.update")]
    pub async fn todos_update(
        &self,
        request: &TodosUpdateRequest,
    ) -> Result<TodosUpdateResponse, SlackError> {
        self.call(request).await
    }
}
