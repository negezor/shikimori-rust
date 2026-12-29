use std::{fmt, time::Duration};

use reqwest::{
    Client as ReqwestClient, ClientBuilder as ReqwestClientBuilder, Method, Proxy, Request,
    RequestBuilder, Response, StatusCode,
};
use tower::{BoxError, ServiceExt, service_fn, util::BoxCloneSyncService};

use cynic::{GraphQlResponse, Operation};

use crate::error::Error;

const CRATE_USER_AGENT: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/negezor/shikimori-rust)",
);

const DEFAULT_API_URL: &str = "https://shiki-mori.com/api";

/// API key that is never printed by `Debug`
#[derive(Clone)]
struct ApiKey(String);

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Debug)]
pub struct ClientBuilder {
    api_key: Option<ApiKey>,
    api_url: String,
    reqwest_client_builder: ReqwestClientBuilder,
}

impl ClientBuilder {
    /// Constructs a new `ClientBuilder`
    pub fn new() -> ClientBuilder {
        ClientBuilder {
            api_key: None,
            api_url: DEFAULT_API_URL.into(),
            reqwest_client_builder: ReqwestClientBuilder::new().user_agent(CRATE_USER_AGENT),
        }
    }

    /// API key (token) for Shikimori API
    ///
    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// ClientBuilder::new()
    ///   .api_key("q8p5vnf9crt7xfyzke4iwc6r5rvsurv7");
    /// ```
    pub fn api_key(mut self, api_key: impl Into<String>) -> ClientBuilder {
        self.api_key = Some(ApiKey(api_key.into()));
        self
    }

    /// Base URL for Shikimori API
    ///
    /// Default: `https://shiki-mori.com/api`
    ///
    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// ClientBuilder::new()
    ///   .api_url("https://shikimori.rs/api");
    /// ```
    pub fn api_url(mut self, api_url: impl Into<String>) -> ClientBuilder {
        self.api_url = api_url.into();
        self
    }

    /// ```
    /// use shikimori::client::ClientBuilder;
    /// use std::time::Duration;
    ///
    /// ClientBuilder::new()
    ///   .timeout(Duration::from_secs(30));
    /// ```
    pub fn timeout(mut self, timeout: Duration) -> ClientBuilder {
        self.reqwest_client_builder = self.reqwest_client_builder.timeout(timeout);
        self
    }

    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// ClientBuilder::new()
    ///   .proxy(reqwest::Proxy::http("https://my.prox").unwrap());
    /// ```
    pub fn proxy(mut self, proxy: Proxy) -> ClientBuilder {
        self.reqwest_client_builder = self.reqwest_client_builder.proxy(proxy);
        self
    }

    /// Replaces the underlying `reqwest::ClientBuilder`
    ///
    /// This discards any previously set `timeout`, `proxy` and `user_agent`,
    /// including the default User-Agent of this crate.
    ///
    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// ClientBuilder::new()
    ///   .custom_reqwest_builder(reqwest::ClientBuilder::new());
    /// ```
    pub fn custom_reqwest_builder(mut self, builder: ReqwestClientBuilder) -> ClientBuilder {
        self.reqwest_client_builder = builder;
        self
    }

    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// ClientBuilder::new()
    ///   .user_agent("my-app/1.0");
    /// ```
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> ClientBuilder {
        self.reqwest_client_builder = self.reqwest_client_builder.user_agent(user_agent.into());
        self
    }

    /// Builds the [`Client`]
    ///
    /// # Errors
    ///
    /// Returns [`Error::HttpError`] if the HTTP client cannot be built.
    ///
    /// # Panics
    ///
    /// Panics if called outside of a Tokio runtime, because the request buffer
    /// spawns a background task.
    ///
    /// ```
    /// use shikimori::client::ClientBuilder;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), shikimori::error::Error> {
    ///     let client = ClientBuilder::new()
    ///         .api_key("q8p5vnf9crt7xfyzke4iwc6r5rvsurv7")
    ///         .build()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn build(self) -> Result<Client, Error> {
        let http_client = self
            .reqwest_client_builder
            .build()
            .map_err(Error::HttpError)?;

        let service = tower::ServiceBuilder::new()
            .buffer(10)
            // 90rpm, here are small compensation network costs
            .rate_limit(90, Duration::from_millis(92000))
            // 5rps, here are small compensation network costs
            .rate_limit(5, Duration::from_millis(1110))
            .service(service_fn({
                let client = http_client.clone();

                move |req| client.execute(req)
            }));

        Ok(Client {
            api_key: self.api_key,
            api_url: self.api_url,
            http_client: http_client.clone(),
            http_service: BoxCloneSyncService::new(service),
        })
    }
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// The top-level struct of the SDK, representing a client
#[derive(Debug, Clone)]
pub struct Client {
    api_key: Option<ApiKey>,
    api_url: String,
    http_client: ReqwestClient,
    http_service: BoxCloneSyncService<Request, Response, BoxError>,
}

impl Client {
    /// Create a client
    ///
    /// See [`ClientBuilder::build`] for errors and panics.
    ///
    /// # Example
    /// ```no_run
    /// use shikimori::client::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), shikimori::error::Error> {
    ///     let api_key = std::env::var("SHIKIMORI_API_KEY").expect("SHIKIMORI_API_KEY is not set");
    ///
    ///     let client = Client::new(api_key)?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn new(api_key: impl Into<String>) -> Result<Client, Error> {
        ClientBuilder::new().api_key(api_key).build()
    }

    pub(crate) fn init_request(&self, method: Method, path: &str) -> RequestBuilder {
        let mut request: RequestBuilder = self
            .http_client
            .request(method, format!("{}{}", self.api_url, path));

        if let Some(ApiKey(api_key)) = &self.api_key {
            request = request.bearer_auth(api_key);
        }

        request
    }

    pub(crate) async fn send(&self, request: Request) -> Result<Response, BoxError> {
        self.http_service.clone().oneshot(request).await
    }

    /// Executes a GraphQL operation
    ///
    /// Requests are rate limited to 5 per second and 90 per minute, so the call
    /// may wait before the request is sent. Clones of a client share the limits.
    ///
    /// GraphQL errors do not turn into [`Error`]: they are returned inside `Ok`,
    /// in [`GraphQlResponse::errors`], possibly together with partial data.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be built or sent, if the server
    /// answers with an unsuccessful status and the body is not a GraphQL
    /// response, or if the body cannot be parsed.
    pub async fn query<
        Vars: serde::Serialize,
        ResponseData: serde::de::DeserializeOwned + 'static,
    >(
        &self,
        operation: Operation<ResponseData, Vars>,
    ) -> Result<GraphQlResponse<ResponseData>, Error> {
        let request = self
            .init_request(Method::POST, "/graphql")
            .json(&operation)
            .build()
            .map_err(Error::HttpError)?;

        let response =
            self.send(request)
                .await
                .map_err(|err| match err.downcast::<reqwest::Error>() {
                    Ok(err) => Error::HttpError(*err),
                    Err(err) => Error::BoxError(err),
                })?;

        let status = response.status();
        let body = response.text().await.map_err(Error::HttpError)?;

        parse_response(status, body)
    }
}

fn parse_response<ResponseData: serde::de::DeserializeOwned>(
    status: StatusCode,
    body: String,
) -> Result<GraphQlResponse<ResponseData>, Error> {
    match serde_json::from_str(&body) {
        Ok(response) => Ok(response),
        Err(_) if !status.is_success() => Err(Error::HttpStatus { status, body }),
        Err(err) => Err(Error::Json(err, body)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, serde::Deserialize)]
    struct Data {
        id: u32,
    }

    fn parse(status: StatusCode, body: &str) -> Result<GraphQlResponse<Data>, Error> {
        parse_response(status, body.to_owned())
    }

    #[test]
    fn parses_successful_data() {
        let response = parse(StatusCode::OK, r#"{"data":{"id":1}}"#).unwrap();

        assert_eq!(response.data.unwrap().id, 1);
        assert!(response.errors.is_none());
    }

    #[test]
    fn keeps_graphql_errors_on_unsuccessful_status() {
        let response = parse(
            StatusCode::BAD_REQUEST,
            r#"{"errors":[{"message":"bad query"}]}"#,
        )
        .unwrap();

        assert_eq!(response.errors.unwrap()[0].message, "bad query");
    }

    #[test]
    fn returns_http_status_for_text_body() {
        let error = parse(StatusCode::TOO_MANY_REQUESTS, "Retry later").unwrap_err();

        assert!(matches!(
            error,
            Error::HttpStatus { status: StatusCode::TOO_MANY_REQUESTS, body } if body == "Retry later"
        ));
    }

    #[test]
    fn returns_json_error_for_invalid_successful_body() {
        let error = parse(StatusCode::OK, "{").unwrap_err();

        assert!(std::error::Error::source(&error).is_some());
        assert!(matches!(error, Error::Json(_, body) if body == "{"));
    }

    #[tokio::test]
    async fn debug_output_hides_api_key() {
        let builder = ClientBuilder::new().api_key("secret-token");
        assert!(!format!("{builder:?}").contains("secret-token"));

        let client = builder.build().unwrap();
        assert!(!format!("{client:?}").contains("secret-token"));
    }

    #[tokio::test]
    async fn invalid_api_url_returns_error() {
        use cynic::QueryBuilder;

        use crate::graphql::schema;

        #[derive(cynic::QueryFragment, Debug)]
        #[cynic(graphql_type = "Query")]
        struct GenresQuery {
            #[arguments(entryType: "Anime")]
            #[allow(dead_code)]
            genres: Vec<Genre>,
        }

        #[derive(cynic::QueryFragment, Debug)]
        struct Genre {
            #[allow(dead_code)]
            id: cynic::Id,
        }

        let client = ClientBuilder::new().api_url("not a url").build().unwrap();
        let result = client.query(GenresQuery::build(())).await;

        assert!(matches!(result, Err(Error::HttpError(_))));
    }
}
