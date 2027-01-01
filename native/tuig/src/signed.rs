//! The kept sign-in of a person for the work without a window (TUIG-RUNTIME-R032.2).
use crate::door::access::{address, client};
use crate::sign_in::Keeper;
use crate::{ArboraClient, AuthMode};
use reqwest::Client;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// Who renews the credential of a client, and the credential that it sends now.
pub(crate) struct Renewal {
    keeper: Keeper,
    provider: Client,
    sent: Mutex<String>,
}

impl ArboraClient {
    /// A client that sends what `keeper` holds.
    pub async fn signed_in(
        endpoint: &str,
        keeper: Keeper,
        operator_ca: Option<&Path>,
    ) -> Result<Self, String> {
        let provider = client(&address(endpoint)?, operator_ca)?;
        let token = keeper.bearer(&provider).await?;
        let mode = AuthMode::Bearer;
        let mut signed = Self::with_trust(endpoint, token.as_deref(), mode, operator_ca)?;
        signed.renewal = Some(Renewal {
            keeper,
            provider,
            sent: Mutex::new(token.unwrap_or_default()),
        });
        Ok(signed)
    }

    /// Before the next message: a sign-in that is close to its end is renewed.
    pub async fn stay_signed_in(&self) -> Result<(), String> {
        let Some(renewal) = &self.renewal else {
            return Ok(());
        };
        let Some(token) = renewal.keeper.bearer(&renewal.provider).await? else {
            return Ok(());
        };
        let mut sent = renewal.sent.lock().unwrap_or_else(PoisonError::into_inner);
        if *sent != token {
            let headers = Self::credential_headers(Some(&token))?;
            let http = Self::transport(headers, AuthMode::Bearer, self.operator_ca.as_deref())?;
            *self.http.write().unwrap_or_else(PoisonError::into_inner) = http;
            *sent = token;
        }
        Ok(())
    }
}
