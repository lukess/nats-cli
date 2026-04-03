use anyhow::{Context, Result};
use reqwest::Client;

use crate::types::*;

/// Monitor client for NATS HTTP monitoring endpoints
pub struct Monitor {
    client: Client,
    base_url: String,
}

impl Monitor {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
        }
    }

    /// Get server general information (varz)
    pub async fn get_varz(&self) -> Result<Varz> {
        let url = format!("{}/varz", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get varz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Varz>()
            .await
            .context("Failed to parse varz response")
    }

    /// Get connection information (connz)
    pub async fn get_connz(&self, sort: &str, limit: usize, subs: bool) -> Result<Connz> {
        let subs_param = if subs { "detail" } else { "false" };
        let url = format!(
            "{}/connz?sort={}&limit={}&subs={}",
            self.base_url, sort, limit, subs_param
        );

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get connz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Connz>()
            .await
            .context("Failed to parse connz response")
    }

    /// Get route information (routez)
    pub async fn get_routez(&self) -> Result<Routez> {
        let url = format!("{}/routez", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get routez: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Routez>()
            .await
            .context("Failed to parse routez response")
    }

    /// Get gateway information (gatewayz)
    pub async fn get_gatewayz(&self) -> Result<Gatewayz> {
        let url = format!("{}/gatewayz", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get gatewayz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Gatewayz>()
            .await
            .context("Failed to parse gatewayz response")
    }

    /// Get leaf node information (leafz)
    pub async fn get_leafz(&self, subs: bool) -> Result<Leafz> {
        let url = format!("{}/leafz?subs={}", self.base_url, subs);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get leafz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Leafz>()
            .await
            .context("Failed to parse leafz response")
    }

    /// Get subscription information (subsz)
    pub async fn get_subsz(&self, limit: usize, test: Option<&str>) -> Result<Subsz> {
        let mut url = format!("{}/subsz?limit={}", self.base_url, limit);
        if let Some(test_subject) = test {
            url.push_str(&format!("&test={}", test_subject));
        }

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get subsz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Subsz>()
            .await
            .context("Failed to parse subsz response")
    }

    /// Get account information (accountz)
    pub async fn get_accountz(&self, account: Option<&str>) -> Result<Accountz> {
        let mut url = format!("{}/accountz", self.base_url);
        if let Some(acc) = account {
            url.push_str(&format!("?acc={}", acc));
        }

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get accountz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Accountz>()
            .await
            .context("Failed to parse accountz response")
    }

    /// Get JetStream information (jsz)
    pub async fn get_jsz(&self, streams: bool, consumers: bool, config: bool) -> Result<Jsz> {
        let mut params = Vec::new();
        if streams {
            params.push("streams=true");
        }
        if consumers {
            params.push("consumers=true");
        }
        if config {
            params.push("config=true");
        }

        let url = if params.is_empty() {
            format!("{}/jsz", self.base_url)
        } else {
            format!("{}/jsz?{}", self.base_url, params.join("&"))
        };

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        if !response.status().is_success() {
            anyhow::bail!(
                "Failed to get jsz: HTTP {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            );
        }

        response
            .json::<Jsz>()
            .await
            .context("Failed to parse jsz response")
    }

    /// Check server health
    pub async fn check_health(&self) -> Result<Health> {
        let url = format!("{}/healthz", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to connect to NATS monitoring endpoint")?;

        // Health endpoint returns 200 for OK, non-200 for unhealthy
        let status_code = response.status();
        let body = response.text().await.unwrap_or_default();

        if status_code.is_success() {
            // Try to parse as JSON, fall back to status string
            if let Ok(health) = serde_json::from_str::<Health>(&body) {
                Ok(health)
            } else {
                Ok(Health {
                    status: "ok".to_string(),
                    error: None,
                })
            }
        } else {
            Ok(Health {
                status: "error".to_string(),
                error: Some(body),
            })
        }
    }
}
