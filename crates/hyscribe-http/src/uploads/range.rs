// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `Range` header of a request for an upload kept in a bucket (RFC
//! 9110, 14.2): one range of bytes, from the object's start, to its end, or
//! its last bytes. A header with several ranges, a unit other than bytes or
//! a range that reads wrong is ignored and the whole object sent.

/// What a `Range` header asks of an object.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Range {
    /// The whole object.
    Whole,
    /// The bytes from the first to the last, both included.
    Part(u64, u64),
    /// A range the object cannot give: 416.
    Unsatisfiable,
}

/// A number of digits only, `None` for anything else, a sign included.
fn number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

/// The range `header` asks of an object of `size` bytes.
pub(crate) fn parse(header: Option<&str>, size: u64) -> Range {
    let Some(spec) = header.and_then(|header| header.trim().strip_prefix("bytes=")) else {
        return Range::Whole;
    };
    let Some((first, last)) = spec.trim().split_once('-') else {
        return Range::Whole;
    };
    let (first, last) = (first.trim(), last.trim());
    match (number(first), number(last)) {
        // The last `n` bytes.
        (None, Some(n)) if first.is_empty() => match (n, size) {
            (0, _) | (_, 0) => Range::Unsatisfiable,
            _ => Range::Part(size.saturating_sub(n), size - 1),
        },
        (Some(start), _) if start >= size && (last.is_empty() || number(last).is_some()) => {
            Range::Unsatisfiable
        }
        (Some(start), None) if last.is_empty() => Range::Part(start, size - 1),
        (Some(start), Some(end)) if start <= end => Range::Part(start, end.min(size - 1)),
        _ => Range::Whole,
    }
}

#[cfg(test)]
mod tests;
