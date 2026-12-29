//! The results of the access portal.
//!
//! Upstream: async-aws/sso src/Result/GetRoleCredentialsResponse.php src/Result/ListAccountRolesResponse.php src/Result/ListAccountsResponse.php

use super::SsoClient;
use super::input::{ListAccountRolesRequest, ListAccountsRequest};
use super::value_object::{AccountInfo, RoleCredentials, RoleInfo};
use crate::exception::Result;
use crate::pagination::{Items, PagedResult, Paginated};
use crate::response::Response;
use crate::result::{LazyResult, MockableResult, ResultBase};
use crate::{json, result_type};

/// The fields of `GetRoleCredentialsResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetRoleCredentialsData {
    /// `roleCredentials`.
    pub role_credentials: Option<RoleCredentials>,
}

/// `GetRoleCredentialsResponse`.
#[derive(Debug)]
pub struct GetRoleCredentialsResponse(LazyResult<GetRoleCredentialsData>);

result_type!(
    GetRoleCredentialsResponse,
    GetRoleCredentialsData,
    "AsyncAws\\Sso\\Result\\GetRoleCredentialsResponse"
);

impl GetRoleCredentialsResponse {
    /// `new GetRoleCredentialsResponse($response)`.
    #[must_use]
    pub const fn new(response: Response) -> Self {
        Self(LazyResult::new(response))
    }

    fn data(&self) -> Result<&GetRoleCredentialsData> {
        self.0.data(|response| {
            let data = response.to_array()?;
            Ok(GetRoleCredentialsData {
                role_credentials: json::filled(&data, "roleCredentials")
                    .map(RoleCredentials::from_json),
            })
        })
    }

    /// `getRoleCredentials()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_role_credentials(&self) -> Result<Option<RoleCredentials>> {
        Ok(self.data()?.role_credentials.clone())
    }
}

/// The fields of `ListAccountRolesResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAccountRolesData {
    /// `nextToken`.
    pub next_token: Option<String>,
    /// `roleList`.
    pub role_list: Vec<RoleInfo>,
}

/// `ListAccountRolesResponse`.
#[derive(Debug)]
pub struct ListAccountRolesResponse(
    PagedResult<ListAccountRolesData, SsoClient, ListAccountRolesRequest>,
);

impl ListAccountRolesResponse {
    /// `new ListAccountRolesResponse($response, $client, $input)`.
    #[must_use]
    pub const fn new(
        response: Response,
        client: SsoClient,
        input: ListAccountRolesRequest,
    ) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListAccountRolesData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(ListAccountRolesData {
                next_token: json::string(&data, "nextToken"),
                role_list: json::filled(&data, "roleList")
                    .map_or_default(|list| json::items(list, RoleInfo::from_json)),
            })
        })
    }

    /// `getRoleList($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_role_list(&self, current_page_only: bool) -> Items<'_, Self, RoleInfo> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.role_list.clone())
        })
    }

    /// `getNextToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_next_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.next_token.clone())
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, RoleInfo> {
        self.get_role_list(false)
    }
}

impl MockableResult for ListAccountRolesResponse {
    type Data = ListAccountRolesData;

    const CLASS: &'static str = "AsyncAws\\Sso\\Result\\ListAccountRolesResponse";

    fn from_lazy(lazy: LazyResult<ListAccountRolesData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListAccountRolesResponse {
    type Client = SsoClient;
    type Input = ListAccountRolesRequest;

    const MOCKED_INPUT: bool = true;

    fn result(&self) -> &ResultBase {
        self.base()
    }

    fn source(&self) -> Option<(&Self::Client, &Self::Input)> {
        self.0.source()
    }

    fn is_mocked(&self) -> bool {
        self.0.lazy().is_mocked()
    }

    fn next_input(&self, input: &Self::Input) -> Result<Option<Self::Input>> {
        Ok(self.get_next_token()?.map(|token| Self::Input {
            next_token: Some(token),
            ..input.clone()
        }))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.list_account_roles(input)
    }
}

/// The fields of `ListAccountsResponse`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListAccountsData {
    /// `nextToken`.
    pub next_token: Option<String>,
    /// `accountList`.
    pub account_list: Vec<AccountInfo>,
}

/// `ListAccountsResponse`.
#[derive(Debug)]
pub struct ListAccountsResponse(PagedResult<ListAccountsData, SsoClient, ListAccountsRequest>);

impl ListAccountsResponse {
    /// `new ListAccountsResponse($response, $client, $input)`.
    #[must_use]
    pub const fn new(response: Response, client: SsoClient, input: ListAccountsRequest) -> Self {
        Self(PagedResult::new(response, client, input))
    }

    /// The `Result` part.
    #[must_use]
    pub const fn base(&self) -> &ResultBase {
        self.0.lazy().base()
    }

    fn data(&self) -> Result<&ListAccountsData> {
        self.0.lazy().data(|response| {
            let data = response.to_array()?;
            Ok(ListAccountsData {
                next_token: json::string(&data, "nextToken"),
                account_list: json::filled(&data, "accountList")
                    .map_or_default(|list| json::items(list, AccountInfo::from_json)),
            })
        })
    }

    /// `getAccountList($currentPageOnly)`: the items of this page and of the next
    /// ones, which are requested one page ahead.
    pub fn get_account_list(&self, current_page_only: bool) -> Items<'_, Self, AccountInfo> {
        Items::new(self, current_page_only, |page| {
            Ok(page.data()?.account_list.clone())
        })
    }

    /// `getNextToken()`.
    ///
    /// # Errors
    ///
    /// What resolving the response throws.
    pub fn get_next_token(&self) -> Result<Option<String>> {
        Ok(self.data()?.next_token.clone())
    }

    /// `getIterator()`.
    pub fn get_iterator(&self) -> Items<'_, Self, AccountInfo> {
        self.get_account_list(false)
    }
}

impl MockableResult for ListAccountsResponse {
    type Data = ListAccountsData;

    const CLASS: &'static str = "AsyncAws\\Sso\\Result\\ListAccountsResponse";

    fn from_lazy(lazy: LazyResult<ListAccountsData>) -> Self {
        Self(PagedResult::without_source(lazy))
    }
}

impl Paginated for ListAccountsResponse {
    type Client = SsoClient;
    type Input = ListAccountsRequest;

    const MOCKED_INPUT: bool = true;

    fn result(&self) -> &ResultBase {
        self.base()
    }

    fn source(&self) -> Option<(&Self::Client, &Self::Input)> {
        self.0.source()
    }

    fn is_mocked(&self) -> bool {
        self.0.lazy().is_mocked()
    }

    fn next_input(&self, input: &Self::Input) -> Result<Option<Self::Input>> {
        Ok(self.get_next_token()?.map(|token| Self::Input {
            next_token: Some(token),
            ..input.clone()
        }))
    }

    fn request(client: &Self::Client, input: &Self::Input) -> Result<Self> {
        client.list_accounts(input)
    }
}
