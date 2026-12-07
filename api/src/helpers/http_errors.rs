use std::backtrace::Backtrace;

use axum::response::Result;

use crate::constants::*;

pub trait OrHttpError<T> {
    #[allow(clippy::result_large_err)]
    fn or_bad_request(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_forbidden(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_internal_server_error(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_not_found(self) -> Result<T>;

    #[allow(clippy::result_large_err)]
    fn or_unauthorized(self) -> Result<T>;
}

impl<T> OrHttpError<T> for Option<T> {
    fn or_bad_request(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_BAD_REQUEST.clone().into())
    }

    fn or_forbidden(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_FORBIDDEN.clone().into())
    }

    fn or_internal_server_error(self) -> Result<T> {
        self.ok_or_else(|| {
            let type_name = std::any::type_name::<T>();

            bofe_core::tracing::record_exception(
                type_name,
                &format!("The value in Option<{type_name}> is None"),
                &Backtrace::force_capture(),
            );

            RESPONSE_ERROR_INTERNAL_SERVER_ERROR.clone().into()
        })
    }

    fn or_not_found(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_NOT_FOUND.clone().into())
    }

    fn or_unauthorized(self) -> Result<T> {
        self.ok_or_else(|| RESPONSE_ERROR_UNAUTHORIZED.clone().into())
    }
}

impl<T, E: std::fmt::Display> OrHttpError<T> for Result<T, E> {
    fn or_bad_request(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_BAD_REQUEST.clone().into()),
        }
    }

    fn or_forbidden(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_FORBIDDEN.clone().into()),
        }
    }

    fn or_internal_server_error(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(error) => {
                bofe_core::tracing::record_exception(
                    std::any::type_name::<E>(),
                    &error.to_string(),
                    &Backtrace::force_capture(),
                );

                Err(RESPONSE_ERROR_INTERNAL_SERVER_ERROR.clone().into())
            }
        }
    }

    fn or_not_found(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_NOT_FOUND.clone().into()),
        }
    }

    fn or_unauthorized(self) -> Result<T> {
        match self {
            Ok(value) => Ok(value),
            Err(_) => Err(RESPONSE_ERROR_UNAUTHORIZED.clone().into()),
        }
    }
}
