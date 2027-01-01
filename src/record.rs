//! Context properties in their one binary form, where a Xmip Message's and a
//! Xmip Journey's record keep them: how many, then each by its name and its
//! value. A value is its kind's number and the value: a boolean as a byte, an
//! integer as 8 bytes big-endian, a decimal as its IEEE 754 bits, text and
//! bytes counted.

use codec::CodecError;
use codec::cursor::Cursor;
use codec::field::{counted, read_counted, text};
use codec::writer::ByteWriter;
use xcore::ScalarValue;

use crate::Context;
use crate::property::word;

/// Every property of `context`, in the order of the names.
pub fn write(out: &mut Vec<u8>, context: &Context) {
    let properties = context.iter();
    out.varint(properties.len() as u64);
    for (name, value) in properties {
        text(out, name);
        scalar(out, value);
    }
}

/// The properties [`write`] wrote.
///
/// # Errors
/// A property is cut short, its text is not UTF-8, or its value is of no kind
/// there is.
pub fn read(cursor: &mut Cursor<'_>) -> codec::Result<Context> {
    let count = cursor.varint()?;
    // Room for what the bytes can hold, whatever the count says.
    let room = usize::try_from(count).unwrap_or(usize::MAX);
    let mut context = Context::with_room(room.min(cursor.remaining().len() / 2));
    for _ in 0..count {
        let name = word(borrowed_text(cursor)?);
        context = context.with_value(name, read_scalar(cursor)?);
    }
    Ok(context)
}

/// Counted text, read where it lies.
///
/// # Errors
/// It is cut short, or not UTF-8.
pub fn borrowed_text<'a>(cursor: &mut Cursor<'a>) -> codec::Result<&'a str> {
    std::str::from_utf8(read_counted(cursor)?)
        .map_err(|_utf8| CodecError::new("text that is not UTF-8"))
}

/// A value: its kind's number, then the value.
pub fn scalar(out: &mut Vec<u8>, value: &ScalarValue) {
    match value {
        ScalarValue::Null => {
            out.byte(0);
        }
        ScalarValue::Bool(yes) => {
            out.byte(1).byte(u8::from(*yes));
        }
        ScalarValue::Integer(integer) => {
            out.byte(2).i64_be(*integer);
        }
        ScalarValue::Decimal(decimal) => {
            out.byte(3).u64_be(decimal.to_bits());
        }
        ScalarValue::Text(value) => {
            out.byte(4);
            text(out, value);
        }
        ScalarValue::Binary(bytes) => {
            counted(out.byte(5), bytes);
        }
    }
}

/// The value [`scalar`] wrote.
///
/// # Errors
/// It is cut short, its text is not UTF-8, or it is of no kind there is.
pub fn read_scalar(cursor: &mut Cursor<'_>) -> codec::Result<ScalarValue> {
    Ok(match cursor.byte()? {
        0 => ScalarValue::Null,
        1 => ScalarValue::Bool(cursor.byte()? != 0),
        2 => ScalarValue::Integer(cursor.i64_be()?),
        3 => ScalarValue::Decimal(f64::from_bits(cursor.u64_be()?)),
        4 => ScalarValue::Text(word(borrowed_text(cursor)?)),
        5 => ScalarValue::Binary(read_counted(cursor)?.to_vec()),
        other => {
            return Err(CodecError::new(format!(
                "no Context value kind is numbered {other}"
            )));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_comes_back_as_it_was_and_one_there_is_none_of_is_refused() {
        let context = Context::new()
            .with_value("Amount", ScalarValue::Decimal(2.5))
            .with_value("Paid", ScalarValue::Bool(true))
            .with_value("Priority", ScalarValue::Integer(-1))
            .with_value("Region", ScalarValue::Text("EU".into()))
            .with_value("Seal", ScalarValue::Binary(vec![0, 255]))
            .with_value("Void", ScalarValue::Null);
        let mut bytes = Vec::new();
        write(&mut bytes, &context);
        let mut cursor = Cursor::new(&bytes);
        assert_eq!(read(&mut cursor).expect("read"), context);
        assert!(cursor.is_empty());
        assert!(read(&mut Cursor::new(&bytes[..bytes.len() - 1])).is_err());
        read(&mut Cursor::new(&[1, 1, b'a', 6])).expect_err("no such kind");
    }
}
