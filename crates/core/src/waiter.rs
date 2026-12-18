//! `Waiter`: polls an operation until its state is final.
//!
//! Upstream: async-aws/core src/Waiter.php

use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use crate::exception::{Error, HttpException, Result};
use crate::response::{Response, ResponseInfo};

/// `Waiter::STATE_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaiterState {
    /// `STATE_SUCCESS`.
    Success,
    /// `STATE_FAILURE`.
    Failure,
    /// `STATE_PENDING`.
    Pending,
}

impl WaiterState {
    /// The state's string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Pending => "pending",
        }
    }
}

/// What a service waiter adds: how to read the state, and how to ask
/// again.
pub trait WaiterDefinition: Send + Sync {
    /// `WAIT_TIMEOUT`, in seconds.
    fn wait_timeout(&self) -> f64 {
        30.0
    }

    /// `WAIT_DELAY`, in seconds.
    fn wait_delay(&self) -> f64 {
        5.0
    }

    /// `extractState($response, $exception)`.
    fn extract_state(
        &self,
        response: &Response,
        exception: Option<&HttpException>,
    ) -> Result<WaiterState>;

    /// `refreshState()`: the response of the same request sent again.
    fn refresh_state(&self) -> Result<Response>;
}

#[expect(clippy::struct_excessive_bools, reason = "the flags of the PHP class")]
struct State {
    response: Response,
    need_refresh: bool,
    settled: Option<WaiterState>,
    resolved: bool,
}

/// `Waiter`.
pub struct Waiter {
    state: Mutex<State>,
    definition: Option<Box<dyn WaiterDefinition>>,
}

impl Waiter {
    /// `new Waiter($response, $awsClient, $request)`, with the service's
    /// definition.
    #[must_use]
    pub fn new(response: Response, definition: Box<dyn WaiterDefinition>) -> Self {
        Self::build(response, Some(definition), None)
    }

    /// A waiter already in `settled` (`ResultMockFactory::waiter()`).
    #[must_use]
    pub fn with_final_state(response: Response, settled: WaiterState) -> Self {
        Self::build(response, None, Some(settled))
    }

    fn build(
        response: Response,
        definition: Option<Box<dyn WaiterDefinition>>,
        settled: Option<WaiterState>,
    ) -> Self {
        Self {
            state: Mutex::new(State {
                response,
                need_refresh: false,
                settled,
                resolved: false,
            }),
            definition,
        }
    }

    fn state(&self) -> Result<MutexGuard<'_, State>> {
        self.state
            .lock()
            .map_err(|_| Error::logic("The waiter is in use by a thread that panicked."))
    }

    /// `isSuccess()`.
    pub fn is_success(&self) -> Result<bool> {
        Ok(self.get_state()? == WaiterState::Success)
    }

    /// `isFailure()`.
    pub fn is_failure(&self) -> Result<bool> {
        Ok(self.get_state()? == WaiterState::Failure)
    }

    /// `isPending()`.
    pub fn is_pending(&self) -> Result<bool> {
        Ok(self.get_state()? == WaiterState::Pending)
    }

    fn refresh(&self, state: &mut State) -> Result<()> {
        if state.need_refresh
            && let Some(definition) = &self.definition
        {
            state.response = definition.refresh_state()?;
            state.resolved = false;
            state.need_refresh = false;
        }
        Ok(())
    }

    /// `getState()`.
    pub fn get_state(&self) -> Result<WaiterState> {
        let mut state = self.state()?;
        if let Some(settled) = state.settled {
            return Ok(settled);
        }
        self.refresh(&mut state)?;
        let resolved = state.response.resolve(None);
        state.resolved = true;
        state.need_refresh = true;
        let exception = match resolved {
            Ok(_) => None,
            Err(Error::Http(exception)) => Some(exception),
            Err(error) => return Err(error),
        };
        let Some(definition) = &self.definition else {
            return Ok(WaiterState::Pending);
        };
        let new_state = definition.extract_state(&state.response, exception.as_deref())?;
        if new_state != WaiterState::Pending {
            state.settled = Some(new_state);
        }
        drop(state);
        Ok(new_state)
    }

    /// `resolve($timeout)`: `true` once the response arrived (an HTTP
    /// error counts).
    pub fn resolve(&self, timeout: Option<f64>) -> Result<bool> {
        let mut state = self.state()?;
        let resolved = state.response.resolve(timeout);
        state.resolved = true;
        drop(state);
        match resolved {
            Ok(done) => Ok(done),
            Err(Error::Http(_)) => Ok(true),
            Err(error) => Err(error),
        }
    }

    /// `info()`.
    pub fn info(&self) -> Result<ResponseInfo> {
        self.state()?.response.info()
    }

    /// `cancel()`.
    pub fn cancel(&self) -> Result<()> {
        let mut state = self.state()?;
        state.response.cancel()?;
        state.need_refresh = true;
        state.resolved = true;
        drop(state);
        Ok(())
    }

    /// `wait($timeout, $delay)`: polls until the state is final (`true`)
    /// or the time is up (`false`).
    pub fn wait(&self, timeout: Option<f64>, delay: Option<f64>) -> Result<bool> {
        if self.state()?.settled.is_some() {
            return Ok(true);
        }
        let timeout =
            timeout.unwrap_or_else(|| self.definition.as_ref().map_or(30.0, |d| d.wait_timeout()));
        let delay =
            delay.unwrap_or_else(|| self.definition.as_ref().map_or(5.0, |d| d.wait_delay()));
        let start = Instant::now();
        loop {
            {
                let mut state = self.state()?;
                self.refresh(&mut state)?;
            }
            if !self.resolve(Some(timeout - start.elapsed().as_secs_f64()))? {
                break;
            }
            self.get_state()?;
            if self.state()?.settled.is_some() {
                return Ok(true);
            }
            if delay > timeout - start.elapsed().as_secs_f64() {
                break;
            }
            thread::sleep(Duration::from_secs_f64(delay.max(0.0)));
        }
        Ok(false)
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        let resolved = self.state.get_mut().map_or(true, |state| state.resolved);
        if !resolved {
            let _logged = self.resolve(None);
        }
    }
}
