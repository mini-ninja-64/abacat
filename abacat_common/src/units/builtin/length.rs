use std::{borrow::Cow, collections::HashMap, str::FromStr};

use rust_decimal::Decimal;

use crate::units::core::{UnitBreakpoint, UnitDef, UnitRelation, UnitType};

// pub fn add_si_units(
//     map: &mut HashMap<Cow<'_, str>, UnitDef<'_, Decimal>>,
//     name: &'_ str,
//     ty: UnitType,
//     canonical_symbol: &'static str,
// ) {
// map.insert(
// "Decametre".into(),
// UnitDef {
//     name: "Decametre".into(),
//     canonical_symbol: "dam".into(),
//     alternate_symbols: vec![],
//     types: HashMap::from([(
//         ty,
//         UnitRelation {
//             multiplier: Decimal::TEN,
//             divisor: Decimal::ONE,
//             offset: Decimal::ZERO,
//         },
//     )]),
//     next: Option::None,
//     prev: Option::Some(UnitBreakpoint {
//         name: "Metre".into(),
//         at: Decimal::from_str("0.1").unwrap(),
//     }),
// },
// }

pub fn add_default_length_units(map: &mut HashMap<Cow<'_, str>, UnitDef<'_, Decimal>>) {}
