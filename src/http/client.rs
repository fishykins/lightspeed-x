use serde::de::DeserializeOwned;
use std::{path::Path, sync::Arc};

use crate::{
    LsResult,
    api::{Customers, Fulfillments, Groups, Products, Sales},
    auth::{Config, Tokens},
    http::Authenticator,
};

#[derive(Clone)]
pub struct LightspeedClient {
    pub(crate) inner: Arc<LightspeedClientInner>,
}

#[derive(Clone)]
pub(crate) struct LightspeedClientInner {
    http: reqwest::Client,
    auth: Arc<Authenticator>,
}

impl LightspeedClient {
    pub async fn from_path<P: AsRef<Path> + Into<String> + std::fmt::Debug>(
        config: Config,
        token_path: P,
    ) -> LsResult<Self> {
        let auth = Authenticator::load(token_path, &config, reqwest::Client::new()).await?;

        Ok(Self::from_authenticator(auth))
    }

    pub async fn from_config(config: &Config) -> LsResult<Self> {
        let auth = Authenticator::load(
            Tokens::path_from_domain(&config.domain_prefix),
            config,
            reqwest::Client::new(),
        )
        .await?;

        Ok(Self::from_authenticator(auth))
    }

    pub fn from_authenticator(auth: Authenticator) -> Self {
        Self {
            inner: Arc::new(LightspeedClientInner {
                http: auth.http.clone(),
                auth: Arc::new(auth),
            }),
        }
    }

    pub fn products(&self) -> Products {
        Products {
            client: self.inner.clone(),
        }
    }

    pub fn sales(&self) -> Sales {
        Sales {
            client: self.inner.clone(),
        }
    }

    pub fn groups(&self) -> Groups {
        Groups {
            client: self.inner.clone(),
        }
    }

    pub fn customers(&self) -> Customers {
        Customers {
            client: self.inner.clone(),
        }
    }

    pub fn fulfillments(&self) -> Fulfillments {
        Fulfillments {
            client: self.inner.clone(),
        }
    }
}

impl LightspeedClientInner {
    pub async fn request<T>(&self, request: super::Request) -> LsResult<T>
    where
        T: DeserializeOwned,
    {
        let token = self.auth.bearer_token().await?;

        let url = format!("{}{}", self.auth.base_url(), request.endpoint);

        let call = self
            .http
            .request(request.method.clone(), url)
            .query(&request.query)
            .bearer_auth(token)
            .header("accept", "application/json");

        let response = call.send().await?;
        let status = response.status();

        let body = response.text().await?;

        // Print the API payload as formatted JSON before decoding it into our
        // response structs. This makes it easier to spot fields that are
        // missing or shaped differently than expected.
        //let json: serde_json::Value = serde_json::from_str(&body)?;
        //println!("{}", serde_json::to_string_pretty(&json)?);

        let mut deserializer = serde_json::Deserializer::from_str(&body);
        let value: T = serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
            let path = error.path().to_string();
            let path = if path.is_empty() {
                "$".to_string()
            } else {
                path
            };
            crate::LsError::JsonResponse {
                method: request.method.to_string(),
                endpoint: request.endpoint,
                status,
                path,
                source: error.into_inner(),
            }
        })?;

        Ok(value)
    }
}
