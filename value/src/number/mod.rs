mod add;
use crate::conversions::CreationError;

use super::Value;
use std::iter;
/// An M number.
///
/// The value is internally stored as using scientific notation and 9's complement.
/// This means that `.1` is represented precisely but `2/3` is not.
///
///
/// Numbers consist of the following in order
/// - zero or more signs
/// - zero or more digits
/// - a decimal point
/// - zero or more digits
///
/// When parsing an `Value` into a `Number` we start at the left and parse as much as we can.
/// ```
/// use value::Number;
/// use std::str::FromStr;
/// assert_eq!("20abcdef".parse::<Number>().unwrap(),"20".parse().unwrap());
/// assert_eq!("20 0abcdef".parse::<Number>().unwrap(),"20".parse().unwrap());
/// assert_eq!("20.0.40".parse::<Number>().unwrap(),"20".parse().unwrap());
/// ```
/// If we can't parse anything we return 0.
/// ```
/// use value::Number;
/// use std::str::FromStr;
/// assert_eq!("abcdef".parse::<Number>().unwrap(),"0".parse().unwrap());
/// ```
///
/// Numbers are nominalized removing uneasily signs and leading/trailing zeros.
/// ```
/// use value::Number;
/// use std::str::FromStr;
/// assert_eq!("+1".parse::<Number>().unwrap(),"1".parse().unwrap());
/// assert_eq!("-+--+1".parse::<Number>().unwrap(),"-1".parse().unwrap());
/// assert_eq!("00001.00000".parse::<Number>().unwrap(),"1".parse().unwrap());
/// ```
/// A number that is converted back into a value is always in its normalized form.
/// ```
/// use value::Value;
/// use value::Number;
/// use std::str::FromStr;
/// let orignal : Value = "+00001.00000".parse().unwrap();
/// let number : Number = orignal.clone().into();
/// assert_ne!(orignal,number.clone().into());
/// assert_eq!("1".parse::<Value>().unwrap(),number.into());
/// ```

#[derive(Debug, Clone, Eq)]
pub struct Number {
    exponent: usize,
    ///Note due to 9's complement
    /// positive numbers start with a leading 0
    /// negative numbers start with a leading 9
    mantissa: Vec<i8>,
}
fn extract_normalized_representation(number: &Number) -> (&[i8], usize) {
    let sign_char = number.mantissa[0];
    let start = number
        .mantissa
        .iter()
        .position(|x| *x != sign_char)
        // Include the leading sign bit
        .map(|x| x - 1);
    let end = number
        .mantissa
        .iter()
        .rev()
        .position(|x| *x != sign_char)
        .map(|x| number.mantissa.len() - x);

    //If normal case (not 0 or -1)
    if let (Some(start), Some(end)) = (start, end) {
        let mantissa = &number.mantissa[start..end];
        let order_of_magnituide = number.exponent - start;
        (mantissa, order_of_magnituide)
    } else {
        // NOTE: So long as the order of magnitude is 0 they will not collide
        // with any other number representation.
        // I have chosen 0 and 9 respectively since they follow the pattern of 10's complement
        // encoding. But this was largely an arbitrary chose,
        // however I am asserting this encoding in the unit tests satisfy the mutation tester.
        if sign_char == 0 {
            //zero
            (&[0], 0)
        } else {
            //-1
            (&[9], 0)
        }
    }
}

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        extract_normalized_representation(self) == extract_normalized_representation(other)
    }
}

// Handles propagating the carry bit.
// This should be called after any operation that could result in a carry.
// Note this is specifically NOT a method on Number since it is invalid
// to have a "number" that contains digits other than 0-9
fn carry_logic(mut mantissa: Vec<i8>, mut exponent: usize) -> Number {
    for i in (1..mantissa.len()).rev() {
        if mantissa[i] > 9 {
            mantissa[i] -= 10;
            mantissa[i - 1] += 1;
        }
    }
    mantissa[0] %= 10;
    match mantissa[0] {
        8 => {
            /*Negative add digit*/
            mantissa.insert(0, 9);
            exponent += 1;
        }
        9 => { /* Negative */ }
        0 => { /*Positive*/ }
        1 => {
            /*Positive add digit*/
            mantissa.insert(0, 0);
            exponent += 1;
        }
        _ => unreachable!(),
    }
    Number { exponent, mantissa }
}

impl Number {
    /// Adds padding leading and trailing zeros until all numbers are the same level of precision
    /// and order of magnitude
    fn match_padding(numbers: &mut [&mut Number]) {
        let get_padding_digit = |x: &Number| if x.is_negative() { 9 } else { 0 };
        if !numbers.is_empty() {
            //Match order of magnitude
            let new_exponent = numbers
                .iter()
                .map(|x| x.exponent)
                .max()
                .expect("non-empty slice");
            for number in &mut *numbers {
                let padding_digit = get_padding_digit(number);
                for _ in number.exponent..new_exponent {
                    number.mantissa.insert(0, padding_digit);
                    number.exponent += 1;
                }
            }
            // Match precision
            let new_mantica_len = numbers
                .iter()
                .map(|x| x.mantissa.len())
                .max()
                .expect("non-empty slice");
            for number in &mut *numbers {
                let padding_digit = get_padding_digit(number);
                for _ in number.mantissa.len()..new_mantica_len {
                    number.mantissa.push(padding_digit);
                }
            }
        }
    }

    pub fn is_negative(&self) -> bool {
        self.mantissa[0] == 9
    }

    pub fn negate(&mut self) {
        self.mantissa = self.mantissa.iter().map(|x| 9 - x).collect();
        *self
            .mantissa
            .last_mut()
            .expect("mantica is always non Empty") += 1;
        *self = carry_logic(std::mem::take(&mut self.mantissa), self.exponent);
    }
}

impl From<Value> for Number {
    fn from(value: Value) -> Self {
        let (is_negative, integer, decimal, exponent) = extract_components(&value);

        let digits = integer.iter().chain(decimal).map(|x| (x - b'0') as i8);

        let mut num = Number {
            mantissa: iter::once(0).chain(digits).collect(),
            exponent,
        };

        if is_negative {
            num.negate();
        };
        num
    }
}

pub fn extract_components(value: &Value) -> (bool, &[u8], &[u8], usize) {
    //can I create a helper to extract what I need?
    let is_sign_character = |x: &u8| *x == b'-' || *x == b'+';
    let mut tail = &value.0[..];
    let mut split_off = |predicate: &dyn Fn(&u8) -> bool| {
        let splitting_point = tail
            .iter()
            .position(|x| !predicate(x))
            .unwrap_or(tail.len());
        let (next, rest) = tail.split_at(splitting_point);
        tail = rest;
        next
    };

    //Pulling of sign part
    let sign = split_off(&is_sign_character);

    //Pulling of integer part
    let integer = split_off(&|x: &u8| x.is_ascii_digit());
    let exponent = integer.len();

    //Pulling out decimal part.
    let decimal_points = split_off(&|x| *x == b'.');
    let decimal = if decimal_points.len() == 1 {
        split_off(&|x| x.is_ascii_digit())
    } else {
        &[]
    };

    let is_negative = sign.iter().filter(|x| **x == b'-').count() % 2 == 1;
    (is_negative, integer, decimal, exponent)
}

impl From<Number> for Value {
    fn from(mut value: Number) -> Self {
        let is_negative = value.is_negative();
        if is_negative {
            value.negate();
        }

        let Number {
            mut mantissa,
            mut exponent,
        } = value;

        //Removing the sign bit
        mantissa.remove(0);

        //Strip trailing zeros
        while mantissa.len() > exponent && mantissa.last() == Some(&0) {
            mantissa.pop();
        }
        //Strip leading zeros
        while exponent > 0 && mantissa.first() == Some(&0) {
            mantissa.remove(0);
            exponent -= 1;
        }
        let mut digits: Vec<_> = mantissa.iter().map(|x| (x + b'0' as i8) as u8).collect();

        if digits.len() > exponent {
            digits.insert(exponent, b'.');
        }
        if digits.is_empty() {
            digits.push(b'0');
        }
        if is_negative {
            digits.insert(0, b'-');
        }
        Value(digits)
    }
}
impl std::str::FromStr for Number {
    type Err = CreationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = Value::from_str(s)?;
        Ok(Self::from(value))
    }
}

impl Ord for Number {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let diff = self.clone() - other.clone();
        if diff == "0".parse().unwrap() {
            std::cmp::Ordering::Equal
        } else if diff.is_negative() {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    }
}
// Implementation recommended by clippy
impl PartialOrd for Number {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod test {
    use std::{cmp::Ordering, str::FromStr};

    use crate::{
        Value,
        number::{Number, extract_normalized_representation},
    };
    use rstest::rstest;

    #[rstest]
    #[case("")]
    #[case("-.")]
    #[case("+.")]
    #[case("+.")] //this is throwing an error `w +"+."`
    #[case("0.")]
    #[case("0.0")]
    #[case(".0")]
    #[case("-0.")]
    #[case::bar("-0.0")]
    #[case("-.0")]
    #[case("+0.")]
    #[case("+0.0")]
    #[case("+.0")]
    #[case("+a")]
    #[case("a")]
    #[case(".a")]
    fn edge_cases(#[case] given: Number) {
        use std::str::FromStr;
        assert_eq!(Value::from_str("0").unwrap(), given.into())
    }

    #[rstest]
    #[case("12345")]
    #[case(".9")]
    #[case("-10")]
    fn no_transformation_needed(#[case] value: Value) {
        assert_eq!(value, Number::from(value.clone()).into())
    }

    #[rstest]
    #[case("--9", "9")]
    #[case("---9", "-9")]
    #[case("----9", "9")]
    #[case("+9", "9")]
    #[case("-+-9", "9")]
    #[case("-+-+-9", "-9")]
    fn handling_signs(#[case] given: Number, #[case] cononical: Value) {
        assert_eq!(cononical, given.into())
    }

    #[rstest]
    #[case::leading("09", "9")]
    #[case::negative("-09", "-9")]
    #[case::positive("+09", "9")]
    #[case::multiple("009", "9")]
    #[case::multiple_neg("-009", "-9")]
    #[case::multiple_pos("+009", "9")]
    #[case::dont_strip_dec_leading("0.001", ".001")]
    #[case::strip_trailing_dot("9.", "9")]
    #[case::zero_int("0.9", ".9")]
    #[case::trailing(".90", ".9")]
    #[case::trailing_multiple(".9000", ".9")]
    #[case::trailing(".900090", ".90009")]
    #[case::everything("0.000010000", ".00001")]
    fn strip_zeros(#[case] given: Number, #[case] cononical: Value) {
        assert_eq!(cononical, given.into())
    }

    #[rstest]
    #[case("9a0", "9")]
    #[case("-+-99OO", "99")]
    fn stop_at_non_numaric(#[case] given: Number, #[case] cononical: Value) {
        assert_eq!(cononical, given.into())
    }

    #[rstest]
    #[case("0")]
    #[case("1")]
    #[case("9")]
    #[case("10")]
    fn negate(#[case] value: &str) {
        use std::str::FromStr;
        {
            let mut negated = Number::from_str(value).unwrap();
            negated.negate();
            let original = Number::from_str(&format!("-{value}")).unwrap();
            assert_eq!(negated, original);
            assert_eq!(negated, original);
        }
        {
            let mut negated = Number::from_str(&format!("-{value}")).unwrap();
            negated.negate();
            let original = Number::from_str(value).unwrap();
            assert_eq!(negated, original);
            assert_eq!(negated, original);
        }
    }

    //This is mostly here to satisfy mutation testing
    #[test]
    fn expect_neq() {
        let number = Number::from_str("1").unwrap();
        let mut negitive = number.clone();
        negitive.negate();
        assert_ne!(number, negitive)
    }

    #[rstest]
    #[case("5", Ordering::Equal, "5")]
    #[case("5", Ordering::Less, "6")]
    #[case("6", Ordering::Greater, "5")]
    fn ordering(#[case] first: Number, #[case] expected: Ordering, #[case] second: Number) {
        assert_eq!(first.cmp(&second), expected);
    }
    #[test]
    fn equal() {
        let five = "5".parse::<Number>().unwrap();
        let six = "6".parse::<Number>().unwrap();
        assert_eq!(five, five);
        assert_ne!(six, five);
        assert_ne!(five, six);
    }
    #[test]
    fn equal_edge_cases() {
        let neg_one = "-1".parse::<Number>().unwrap();
        let zero = "0".parse::<Number>().unwrap();
        assert_ne!(neg_one, zero);
        assert_ne!(zero, neg_one);
        assert_eq!(zero, zero);
        assert_eq!(neg_one, neg_one);

        assert_eq!(extract_normalized_representation(&zero), (&[0][..], 0));
        assert_eq!(extract_normalized_representation(&neg_one), (&[9][..], 0));
    }
}
