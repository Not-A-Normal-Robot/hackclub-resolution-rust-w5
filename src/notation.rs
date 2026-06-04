use std::{borrow::Cow, fmt::Write as _};

pub fn display_number(mut num: f64) -> Cow<'static, str> {
    /// Above this magnitude, scientific notation is used
    const SCI_NOTATION_CUTOFF: f64 = 1e3;

    if num.is_infinite() {
        return "Infinite".into();
    } else if num.is_nan() {
        return "NaN".into();
    }

    let mut string = String::with_capacity(16);
    if num.is_sign_negative() {
        string.push('-');
        num = num.abs();
    }

    if num < SCI_NOTATION_CUTOFF {
        write!(&mut string, "{num:.3}").unwrap();
    } else {
        write!(&mut string, "{num:.2e}").unwrap();
    }

    Cow::Owned(string)
}
