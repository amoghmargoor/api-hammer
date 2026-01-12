use anyhow::{Context, Result};
use reqwest::{Client, Method, RequestBuilder};
use std::collections::HashMap;
use std::str::FromStr;
use std::time::Instant;
use crate::models::{Request, Response, Auth, ApiKeyLocation};
use crate::environment;

pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(HttpClient { client })
    }

    pub async fn execute(&self, request: &Request) -> Result<Response> {
        let method = Method::from_str(&request.method.to_uppercase())
            .context("Invalid HTTP method")?;

        // Substitute environment variables in URL
        let url = environment::substitute_variables(&request.url)?;

        let mut req_builder = self.client.request(method, &url);

        // Apply authentication
        if let Some(auth) = &request.auth {
            req_builder = self.apply_auth(req_builder, auth)?;
        }

        // Add headers
        if let Some(headers) = &request.headers {
            for (key, value) in headers {
                let substituted_value = environment::substitute_variables(value)?;
                req_builder = req_builder.header(key, substituted_value);
            }
        }

        // Add query parameters
        if let Some(params) = &request.query_params {
            for (key, value) in params {
                let substituted_value = environment::substitute_variables(value)?;
                req_builder = req_builder.query(&[(key, substituted_value)]);
            }
        }

        // Add body
        if let Some(body) = &request.body {
            let substituted_body = environment::substitute_variables(body)?;
            req_builder = req_builder.body(substituted_body);
        }

        let start = Instant::now();
        let response = req_builder.send().await.context("Failed to send request")?;
        let elapsed = start.elapsed();

        let status = response.status().as_u16();
        let headers: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_bytes = response.bytes().await.context("Failed to read response body")?;
        let body = String::from_utf8_lossy(&body_bytes).to_string();

        Ok(Response {
            status,
            headers,
            body,
            time_ms: elapsed.as_millis(),
            size_bytes: body_bytes.len(),
        })
    }

    pub async fn execute_raw(
        &self,
        method: &str,
        url: &str,
        headers: Vec<String>,
        body: Option<String>,
    ) -> Result<Response> {
        let method = Method::from_str(&method.to_uppercase())
            .context("Invalid HTTP method")?;

        let mut req_builder = self.client.request(method, url);

        // Parse and add headers
        for header in headers {
            if let Some((key, value)) = header.split_once(':') {
                req_builder = req_builder.header(key.trim(), value.trim());
            }
        }

        // Add body if present
        if let Some(body_content) = body {
            req_builder = req_builder.body(body_content);
        }

        let start = Instant::now();
        let response = req_builder.send().await.context("Failed to send request")?;
        let elapsed = start.elapsed();

        let status = response.status().as_u16();
        let resp_headers: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_bytes = response.bytes().await.context("Failed to read response body")?;
        let body = String::from_utf8_lossy(&body_bytes).to_string();

        Ok(Response {
            status,
            headers: resp_headers,
            body,
            time_ms: elapsed.as_millis(),
            size_bytes: body_bytes.len(),
        })
    }

    fn apply_auth(&self, mut req_builder: RequestBuilder, auth: &Auth) -> Result<RequestBuilder> {
        match auth {
            Auth::Bearer { token } => {
                let token = environment::substitute_variables(token)?;
                req_builder = req_builder.bearer_auth(token);
            }
            Auth::Basic { username, password } => {
                let username = environment::substitute_variables(username)?;
                let password = environment::substitute_variables(password)?;
                req_builder = req_builder.basic_auth(username, Some(password));
            }
            Auth::ApiKey { key, value, in_ } => {
                let key = environment::substitute_variables(key)?;
                let value = environment::substitute_variables(value)?;
                match in_ {
                    ApiKeyLocation::Header => {
                        req_builder = req_builder.header(key, value);
                    }
                    ApiKeyLocation::Query => {
                        req_builder = req_builder.query(&[(key, value)]);
                    }
                }
            }
        }
        Ok(req_builder)
    }
}