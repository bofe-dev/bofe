use async_graphql::{InputValueError, InputValueResult, Number, Scalar, ScalarType, Value};
use bytesize::ByteSize;

#[cfg_attr(test, derive(Debug))]
pub(crate) struct ByteSizeScalar(ByteSize);

impl From<ByteSize> for ByteSizeScalar {
    fn from(value: ByteSize) -> Self {
        Self(value)
    }
}

#[Scalar(name = "ByteSize")]
impl ScalarType for ByteSizeScalar {
    fn parse(value: Value) -> InputValueResult<Self> {
        let Value::Number(number) = value else {
            return Err(InputValueError::expected_type(value));
        };

        number
            .as_u64()
            .map(|bytes| Self(ByteSize(bytes)))
            .ok_or_else(|| InputValueError::custom("ByteSize must be a nonnegative integer"))
    }

    fn is_valid(value: &Value) -> bool {
        matches!(value, Value::Number(number) if number.as_u64().is_some())
    }

    fn to_value(&self) -> Value {
        Value::Number(Number::from(self.0.as_u64()))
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
