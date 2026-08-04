use std::collections::HashMap;

use num_traits::FromPrimitive;
use rust_decimal::Decimal;

use crate::units::core::{UnitRepo, UnitType};

macro_rules! si_units {
    ( $unitType:expr, $unitName:literal, $unitSymbol:literal, $unitExponent: literal) => {
        [
            si_unit!(
                $unitType,
                concat!("kilo", $unitName),
                concat!("k", $unitSymbol),
                Option::None,
                Option::Some((concat!("hecto", $unitName), Rational::ONE.clone())),
                num_traits::pow(Rational::from_u8(10).unwrap(), 3 * $unitExponent),
                Rational::ONE.clone()
            ),
            si_unit!(
                $unitType,
                concat!("hecto", $unitName),
                concat!("h", $unitSymbol),
                Option::Some((concat!("kilo", $unitName), Rational::from_u8(10).unwrap())),
                Option::Some((concat!("deca", $unitName), Rational::ONE.clone())),
                num_traits::pow(Rational::from_u8(10).unwrap(), 2 * $unitExponent),
                Rational::ONE.clone()
            ),
            si_unit!(
                $unitType,
                concat!("deca", $unitName),
                concat!("da", $unitSymbol),
                Option::Some((concat!("hecto", $unitName), Rational::from_u8(10).unwrap())),
                Option::Some(($unitName, Rational::ONE.clone())),
                num_traits::pow(Rational::from_u8(10).unwrap(), 1 * $unitExponent),
                Rational::ONE.clone()
            ),
            si_unit!(
                $unitType,
                $unitName,
                $unitSymbol,
                Option::Some((concat!("deca", $unitName), Rational::from_u8(10).unwrap())),
                Option::Some((concat!("deci", $unitName), Rational::ONE.clone())),
                Rational::ONE.clone(),
                Rational::ONE.clone()
            ),
            si_unit!(
                $unitType,
                concat!("deci", $unitName),
                concat!("d", $unitSymbol),
                Option::Some(($unitName, Rational::from_u8(10).unwrap())),
                Option::Some((concat!("centi", $unitName), Rational::ONE.clone())),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 1 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("centi", $unitName),
                concat!("c", $unitSymbol),
                Option::Some((concat!("deci", $unitName), Rational::from_u8(10).unwrap())),
                Option::Some((concat!("milli", $unitName), Rational::ONE.clone())),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 2 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("milli", $unitName),
                concat!("m", $unitSymbol),
                Option::Some((concat!("centi", $unitName), Rational::from_u8(10).unwrap())),
                Option::Some((concat!("micro", $unitName), Rational::ONE.clone())),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 3 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("micro", $unitName),
                concat!("μ", $unitSymbol),
                Option::Some((
                    concat!("milli", $unitName),
                    Rational::from_u8(1000).unwrap()
                )),
                Option::Some((concat!("nano", $unitName), Rational::ONE)),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 6 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("nano", $unitName),
                concat!("n", $unitSymbol),
                Option::Some((
                    concat!("micro", $unitName),
                    Rational::from_u8(1000).unwrap()
                )),
                Option::Some((concat!("pico", $unitName), Rational::ONE)),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 9 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("pico", $unitName),
                concat!("p", $unitSymbol),
                Option::Some((concat!("nano", $unitName), Rational::from_u8(1000).unwrap())),
                Option::Some((concat!("femto", $unitName), Rational::ONE)),
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 12 * $unitExponent)
            ),
            si_unit!(
                $unitType,
                concat!("femto", $unitName),
                concat!("f", $unitSymbol),
                Option::Some((concat!("pico", $unitName), Rational::from_u8(1000).unwrap())),
                Option::None,
                Rational::ONE.clone(),
                num_traits::pow(Rational::from_u8(10).unwrap(), 15 * $unitExponent)
            ),
        ]
    };
}
macro_rules! si_unit {
    ($unitType:expr, $unitName:expr, $unitSymbol:expr, $unitNext:expr, $unitPrior:expr, $mul: expr, $div: expr) => {
        (
            $unitName.into(),
            crate::units::core::UnitDef {
                name: $unitName.into(),
                canonical_symbol: $unitSymbol.into(),
                alternate_symbols: vec![],
                types: std::collections::HashMap::from([(
                    $unitType,
                    crate::units::core::UnitRelation {
                        multiplier: $mul,
                        divisor: $div,
                        offset: Rational::ZERO.clone(),
                    },
                )]),
                next_inclusive: $unitNext.map(|(s, d): (&'static str, rug::Rational)| {
                    crate::units::core::UnitBreakpoint {
                        name: s.into(),
                        at: d,
                    }
                }),
                prev: $unitPrior.map(|(s, d): (&'static str, rug::Rational)| {
                    crate::units::core::UnitBreakpoint {
                        name: s.into(),
                        at: d,
                    }
                }),
            },
        )
    };
}

#[cfg(test)]
mod tests {
    use std::ops::Mul;

    use num_traits::{CheckedMul, Pow};
    use rug::{Rational, ops::PowAssign};
    use rust_decimal::{Decimal, MathematicalOps};
    use rust_decimal_macros::dec;

    use crate::units::core::{UnitDef, UnitRelation};

    use super::*;

    #[test]
    fn test() {
        // let a = rust_decimal_macros::dec!(1).mul(Rational::from_u8(10).unwrap().pow(dec!(29)));
        // println!("{}", a);
        let mut units = HashMap::new();
        units.extend(si_units!(UnitType::Length, "metre", "m", 1));
        units.extend(si_units!(UnitType::Length, "metre squared", "m²", 2));
        let x = UnitRepo { units: units };

        let metres = x
            .value_of(Rational::from_usize(100).unwrap(), &"metre".into())
            .unwrap();
        let fm = x.convert(&metres, &"femtometre".into()).unwrap();
        let pm = x.convert(&fm, &"picometre".into()).unwrap();
        let nm = x.convert(&pm, &"nanometre".into()).unwrap();
        // let pm2 = x.convert(&fm, &"picoometre".into()).unwrap();
        let normal = x.try_normalize(&fm).unwrap().unwrap();
        println!("{}, {}, {}, {}, {}", metres, fm, pm, nm, normal);

        let b = num_traits::pow(Rational::from_u8(10).unwrap(), 30);
        let repo_run = UnitRepo {
            units: HashMap::from([(
                "metre".into(),
                UnitDef {
                    name: "metre".into(),
                    canonical_symbol: "m".into(),
                    alternate_symbols: vec![],
                    types: HashMap::from([(
                        UnitType::Length,
                        UnitRelation {
                            multiplier: Rational::ONE,
                            divisor: Rational::ONE,
                            offset: Rational::ZERO,
                        },
                    )]),
                    prev: Option::None,
                    next_inclusive: Option::None,
                },
            )]),
        };
        println!("{}", b);
    }
}
