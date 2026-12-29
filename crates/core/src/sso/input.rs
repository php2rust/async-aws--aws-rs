//! The inputs of the access portal.
//!
//! Upstream: async-aws/sso src/Input/GetRoleCredentialsRequest.php src/Input/ListAccountRolesRequest.php src/Input/ListAccountsRequest.php

use crate::exception::Result;
use crate::input::Input;
use crate::request::{Query, Request};
use crate::{payload, stream};

/// A request of the access portal: the token of the user is a header.
fn portal_request(uri: &str, query: Query, access_token: &str) -> Request {
    let header = |name: &str, value: &str| (name.to_owned(), value.to_owned());
    let headers = vec![
        header("Content-Type", "application/json"),
        header("Accept", "application/json"),
        header("x-amz-sso_bearer_token", access_token),
    ];
    Request::new("GET", uri, query, headers, stream::create(Some(b"")), "")
}

/// `GetRoleCredentialsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetRoleCredentialsRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `roleName` (required).
    pub role_name: Option<String>,
    /// `accountId` (required).
    pub account_id: Option<String>,
    /// `accessToken` (required).
    pub access_token: Option<String>,
}

impl Input for GetRoleCredentialsRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\Sso\\Input\\GetRoleCredentialsRequest";
        let token = payload::required(self.access_token.as_deref(), "accessToken", CLASS)?;
        let mut query = Query::new();
        let role_name = payload::required(self.role_name.as_deref(), "roleName", CLASS)?;
        query.push(("role_name".to_owned(), role_name.into()));
        let account_id = payload::required(self.account_id.as_deref(), "accountId", CLASS)?;
        query.push(("account_id".to_owned(), account_id.into()));
        Ok(portal_request("/federation/credentials", query, token))
    }
}

/// `ListAccountRolesRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAccountRolesRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `nextToken`.
    pub next_token: Option<String>,
    /// `maxResults`.
    pub max_results: Option<i64>,
    /// `accountId` (required).
    pub account_id: Option<String>,
    /// `accessToken` (required).
    pub access_token: Option<String>,
}

impl Input for ListAccountRolesRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\Sso\\Input\\ListAccountRolesRequest";
        let token = payload::required(self.access_token.as_deref(), "accessToken", CLASS)?;
        let mut query = Query::new();
        if let Some(value) = self.next_token.as_deref() {
            query.push(("next_token".to_owned(), value.into()));
        }
        if let Some(value) = self.max_results {
            query.push(("max_result".to_owned(), value.to_string().into()));
        }
        let account_id = payload::required(self.account_id.as_deref(), "accountId", CLASS)?;
        query.push(("account_id".to_owned(), account_id.into()));
        Ok(portal_request("/assignment/roles", query, token))
    }
}

/// `ListAccountsRequest`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAccountsRequest {
    /// `@region`.
    pub region: Option<String>,
    /// `nextToken`.
    pub next_token: Option<String>,
    /// `maxResults`.
    pub max_results: Option<i64>,
    /// `accessToken` (required).
    pub access_token: Option<String>,
}

impl Input for ListAccountsRequest {
    fn get_region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    fn request(&self) -> Result<Request> {
        const CLASS: &str = "AsyncAws\\Sso\\Input\\ListAccountsRequest";
        let token = payload::required(self.access_token.as_deref(), "accessToken", CLASS)?;
        let mut query = Query::new();
        if let Some(value) = self.next_token.as_deref() {
            query.push(("next_token".to_owned(), value.into()));
        }
        if let Some(value) = self.max_results {
            query.push(("max_result".to_owned(), value.to_string().into()));
        }
        Ok(portal_request("/assignment/accounts", query, token))
    }
}
