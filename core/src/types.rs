use std::fmt::Display;
use std::ops::Mul;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::constants::REGEX_COLOR_CODE;
use crate::enums::CurrencyCode;

#[derive(Deserialize, Serialize, sqlx::Type, Clone)]
#[sqlx(transparent, type_name = "color_code")]
pub(crate) struct ColorCode(pub String);

impl From<String> for ColorCode {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl TryFrom<&str> for ColorCode {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if REGEX_COLOR_CODE.is_match(value) {
            Ok(Self(value.to_owned()))
        } else {
            Err("Color code is invalid")
        }
    }
}

#[derive(Clone)]
pub struct Money(f64, CurrencyCode);

impl Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.0, self.1)
    }
}

impl Mul<f64> for Money {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Money(self.0 * rhs, self.1)
    }
}

impl From<f64> for Money {
    fn from(amount: f64) -> Self {
        Money(amount, CurrencyCode::USD)
    }
}

impl FromStr for Money {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut value_parts = value.splitn(2, ' ');

        let amount = value_parts
            .next()
            .ok_or("Invalid amount")?
            .parse::<f64>()
            .map_err(|_| "Invalid amount")?;

        let currency = if let Some(value) = value_parts.next() {
            CurrencyCode::from_str(value)?
        } else {
            CurrencyCode::USD
        };

        Ok(Money(amount, currency))
    }
}

impl Money {
    pub fn amount(&self) -> f64 {
        self.0
    }
}
