#![allow(dead_code)]

use crate::error::AppError;

#[derive(Default)]
pub(super) struct ServerState {
    total_accepted_client: u64,
    total_request_processed: u64,
    active_client: usize,
}

impl ServerState {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn add_accepted_client(&mut self) -> Result<(), AppError> {
        self.total_accepted_client = self
            .total_accepted_client
            .checked_add(1)
            .ok_or(AppError::AddingAcceptedClients)?;
        Ok(())
    }
    pub(super) fn add_request_processed(&mut self) -> Result<(), AppError> {
        self.total_request_processed = self
            .total_request_processed
            .checked_add(1)
            .ok_or(AppError::AddingProcessedRequest)?;
        Ok(())
    }
    pub(super) fn add_active_client(&mut self) -> Result<(), AppError> {
        self.active_client = self
            .active_client
            .checked_add(1)
            .ok_or(AppError::AddingActiveClients)?;
        Ok(())
    }

    pub(super) fn get_accepted_clients(&self) -> u64 {
        self.total_accepted_client
    }
    pub(super) fn get_request_processed(&self) -> u64 {
        self.total_request_processed
    }
    pub(super) fn get_active_clients(&self) -> usize {
        self.active_client
    }
}
