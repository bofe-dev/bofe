use std::str::FromStr;

use async_graphql::{InputValueError, InputValueResult, Number, Scalar, ScalarType, Value};
use bytesize::ByteSize;

use crate::types::{ColorCode, Money};

#[cfg_attr(test, derive(Debug))]
pub struct ByteSizeScalar(pub ByteSize);

impl From<ByteSize> for ByteSizeScalar {
    fn from(value: ByteSize) -> Self {
        Self(value)
    }
}

#[Scalar(name = "ByteSize")]
impl ScalarType for ByteSizeScalar {
    fn parse(value: Value) -> InputValueResult<Self> {
        match value {
            Value::Number(number) => number
                .as_u64()
                .map(|value| Self(ByteSize(value)))
                .ok_or_else(|| InputValueError::expected_type(Value::Number(number))),
            Value::String(text) => Ok(Self(ByteSize::from_str(&text).map_err(InputValueError::custom)?)),
            _ => Err(InputValueError::expected_type(value)),
        }
    }

    fn is_valid(value: &Value) -> bool {
        match value {
            Value::Number(number) => number.as_u64().is_some(),
            Value::String(text) => ByteSize::from_str(text).is_ok(),
            _ => false,
        }
    }

    fn to_value(&self) -> Value {
        Value::Number(Number::from(self.0.as_u64()))
    }
}

#[Scalar]
impl ScalarType for ColorCode {
    fn parse(value: Value) -> InputValueResult<Self> {
        if let Value::String(value) = &value {
            Ok(ColorCode::try_from(value.as_str())?)
        } else {
            Err(InputValueError::expected_type(value))
        }
    }

    fn is_valid(value: &Value) -> bool {
        match value {
            Value::String(text) => ColorCode::try_from(text.as_str()).is_ok(),
            _ => false,
        }
    }

    fn to_value(&self) -> Value {
        Value::String(self.0.clone())
    }
}

#[Scalar]
impl ScalarType for Money {
    fn parse(value: Value) -> InputValueResult<Self> {
        match value {
            Value::Number(number) => number
                .as_f64()
                .map(|value| value.into())
                .ok_or_else(|| InputValueError::expected_type(Value::Number(number))),
            Value::String(text) => Money::from_str(&text).map_err(InputValueError::custom),
            _ => Err(InputValueError::expected_type(value)),
        }
    }

    fn is_valid(value: &Value) -> bool {
        match value {
            Value::Number(number) => number.as_f64().is_some(),
            Value::String(text) => Money::from_str(text).is_ok(),
            _ => false,
        }
    }

    fn to_value(&self) -> Value {
        Value::String(self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_size_scalar_round_trips_raw_bytes() {
        let value = Value::Number(Number::from(1_u64 << 40));

        let result = ByteSizeScalar::parse(value.clone());

        assert!(result.is_ok());

        let byte_size = result.unwrap();

        assert_eq!(byte_size.0, ByteSize(1_u64 << 40));
        assert_eq!(byte_size.to_value(), value);
    }

    #[test]
    fn byte_size_scalar_rejects_negative_values() {
        assert!(ByteSizeScalar::parse(Value::Number(Number::from(-1))).is_err());
    }
}
