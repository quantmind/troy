//! [`poem_openapi`] types for [`Dec`]
//!
//! A [`Dec`] is published in an OpenAPI document as a string with the
//! `decimal` format, the way poem-openapi publishes `rust_decimal::Decimal`, so
//! no precision is lost in JSON. It is written as a decimal string, and read
//! from a decimal string or a JSON number, as the `serde` feature does.
use super::core::Dec;
use poem_openapi::registry::{MetaSchema, MetaSchemaRef};
use poem_openapi::types::{
    ParseError, ParseFromJSON, ParseFromParameter, ParseResult, ToJSON, Type,
};
use serde_json::Value;
use std::borrow::Cow;
use std::str::FromStr;

impl Type for Dec {
    const IS_REQUIRED: bool = true;

    type RawValueType = Self;

    type RawElementValueType = Self;

    fn name() -> Cow<'static, str> {
        "string_decimal".into()
    }

    fn schema_ref() -> MetaSchemaRef {
        MetaSchemaRef::Inline(Box::new(MetaSchema::new_with_format("string", "decimal")))
    }

    fn as_raw_value(&self) -> Option<&Self::RawValueType> {
        Some(self)
    }

    fn raw_element_iter<'a>(
        &'a self,
    ) -> Box<dyn Iterator<Item = &'a Self::RawElementValueType> + 'a> {
        Box::new(self.as_raw_value().into_iter())
    }
}

impl ParseFromJSON for Dec {
    fn parse_from_json(value: Option<Value>) -> ParseResult<Self> {
        match value.unwrap_or_default() {
            Value::String(value) => Ok(Dec::from_str(&value)?),
            Value::Number(num) => {
                if let Some(value) = num.as_i64() {
                    Ok(Dec::from_int(value))
                } else if let Some(value) = num.as_u64() {
                    Ok(Dec::from_u64(value))
                } else {
                    num.as_f64()
                        .and_then(Dec::from_f64)
                        .ok_or_else(|| ParseError::custom("number out of range"))
                }
            }
            value => Err(ParseError::expected_type(value)),
        }
    }
}

impl ParseFromParameter for Dec {
    fn parse_from_parameter(value: &str) -> ParseResult<Self> {
        Ok(Dec::from_str(value)?)
    }
}

impl ToJSON for Dec {
    fn to_json(&self) -> Option<Value> {
        Some(Value::String(self.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_json_is_a_string() {
        assert_eq!(
            Dec::from_int(12).to_json(),
            Some(Value::String("12".into()))
        );
    }

    #[test]
    fn parse_from_json() {
        let parse = |value: Value| Dec::parse_from_json(Some(value)).ok();
        assert_eq!(parse(Value::from("1.5")), Dec::from_str("1.5").ok());
        assert_eq!(parse(Value::from(-3)), Some(Dec::from_int(-3)));
        assert_eq!(parse(Value::from(0.25)), Dec::from_str("0.25").ok());
        assert_eq!(parse(Value::from("x")), None);
        assert_eq!(parse(Value::Bool(true)), None);
    }

    #[test]
    fn parse_from_parameter() {
        assert_eq!(
            Dec::parse_from_parameter("2.5").ok(),
            Dec::from_str("2.5").ok()
        );
        assert!(Dec::parse_from_parameter("x").is_err());
    }
}
