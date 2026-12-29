//! Sums: a formula to its exact value.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::number::{decimal, float, int, Number};

/// Why a sum has no answer to give.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refused {
    DividedByZero,
    ZeroToNegative,
    PowerOfNegative,
    RootOfNegative,
    TooBig,
}

#[derive(Debug, PartialEq)]
pub enum CalcError {
    /// Something the user should be told.
    Bad(Refused),
    /// Not a sum after all.
    NotASum,
}
use CalcError::{Bad, NotASum};

/// A small recursive evaluator for + - * / ** () and sqrt.
struct Parser {
    tokens: Vec<String>,
    at: usize,
}

pub type Calc = Result<Number, CalcError>;

impl Parser {
    fn peek(&self) -> &str {
        self.tokens.get(self.at).map_or("", String::as_str)
    }

    fn take(&mut self, token: &str) -> bool {
        let found = self.peek() == token;
        self.at += usize::from(found);
        found
    }

    fn sum(&mut self) -> Calc {
        let mut value = self.product()?;
        loop {
            if self.take("+") {
                value += self.product()?;
            } else if self.take("-") {
                value -= self.product()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn product(&mut self) -> Calc {
        let mut value = self.signed()?;
        loop {
            if self.take("*") {
                value *= self.signed()?;
            } else if self.take("/") {
                let below = self.signed()?;
                if below.is_zero() {
                    return Err(Bad(Refused::DividedByZero));
                }
                value /= below;
            } else {
                return Ok(value);
            }
        }
    }

    fn signed(&mut self) -> Calc {
        if self.take("+") {
            self.signed()
        } else if self.take("-") {
            Ok(-self.signed()?)
        } else {
            self.power()
        }
    }

    fn power(&mut self) -> Calc {
        let base = self.atom()?;
        if !self.take("**") {
            return Ok(base);
        }
        let up = self.signed()?;
        if base.is_zero() && up.is_negative() {
            return Err(Bad(Refused::ZeroToNegative));
        }
        if !up.is_integer() {
            if base.is_negative() {
                return Err(Bad(Refused::PowerOfNegative));
            }
            return Number::from_float(float(&base).powf(float(&up))).ok_or(NotASum);
        }
        let digits = |n: &BigInt| n.magnitude().to_string().len();
        let size = digits(base.numer()).max(digits(base.denom()));
        if up.abs() * int(size as i64) > int(400) {
            return Err(Bad(Refused::TooBig));
        }
        Ok(base.pow(up.to_integer().to_i32().ok_or(NotASum)?))
    }

    fn atom(&mut self) -> Calc {
        if self.take("(") {
            let value = self.sum()?;
            return if self.take(")") { Ok(value) } else { Err(NotASum) };
        }
        if self.take("sqrt") {
            let value = self.atom()?;
            if value.is_negative() {
                return Err(Bad(Refused::RootOfNegative));
            }
            let (top, below) = (value.numer().sqrt(), value.denom().sqrt());
            if &(&top * &top) == value.numer() && &(&below * &below) == value.denom() {
                return Ok(Number::new(top, below));
            }
            return Number::from_float(float(&value).sqrt()).ok_or(NotASum);
        }
        let value = decimal(self.peek()).filter(|_| !self.peek().is_empty()).ok_or(NotASum)?;
        self.at += 1;
        Ok(value)
    }
}

/// The value of a formula such as `(1+2)*sqrt(2)**3`.
pub fn calculate(text: &str) -> Calc {
    let tokens: Vec<String> = re!(r"\d+\.?\d*|\*\*|sqrt|[+\-*/()]").find_all(text).iter().map(|m| m.text().to_string()).collect();
    if tokens.concat() != text {
        return Err(NotASum);
    }
    let mut parser = Parser { tokens, at: 0 };
    let value = parser.sum()?;
    if parser.peek().is_empty() {
        Ok(value)
    } else {
        Err(NotASum)
    }
}

/// The prime factors, the smallest first.
pub fn factors(mut n: u64) -> Vec<String> {
    let (mut out, mut d) = (Vec::new(), 2);
    while d * d <= n {
        while n.is_multiple_of(d) {
            out.push(d.to_string());
            n /= d;
        }
        d += 1;
    }
    if n > 1 {
        out.push(n.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::ratio;

    #[test]
    fn sums_that_would_never_end_are_refused() {
        for formula in ["9**9**9", "10**100000", "(2**300)**300"] {
            assert_eq!(calculate(formula), Err(Bad(Refused::TooBig)));
        }
    }

    #[test]
    fn sums_are_exact() {
        for (formula, value) in [
            ("0.1+0.2", ratio(3, 10)),
            ("(1+2)*3", int(9)),
            ("2**-2", ratio(1, 4)),
            ("sqrt(9/4)", ratio(3, 2)),
            ("-2**2", int(-4)),
        ] {
            assert_eq!(calculate(formula), Ok(value));
        }
        assert_eq!(calculate("(1+2"), Err(NotASum));
    }
}
