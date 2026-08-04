mod length;

use std::{collections::HashMap, str::FromStr};

use rust_decimal::Decimal;

use crate::units::{
    builtin::length::add_default_length_units,
    core::{UnitBreakpoint, UnitDef, UnitRelation, UnitRepo, UnitType},
};

pub fn default_unit_repo() -> UnitRepo<'static, Decimal> {
    let mut map = HashMap::new();
    add_default_length_units(&mut map);
    UnitRepo { units: map }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use rust_decimal::Decimal;

    use super::*;

    #[test]
    fn test() {
        let repo = default_unit_repo();

        let decametres = repo
            .value_of(Decimal::from_str("0.01").unwrap(), &"Decametre".into())
            .unwrap();
        assert_eq!(format!("{}", decametres), "0.01dam");

        let metres = repo.convert(&decametres, &"Metre".into()).unwrap();
        assert_eq!(format!("{}", metres), "0.10m");

        let normal = repo.try_normalize(&decametres).unwrap().unwrap();
        assert_eq!(format!("{}", normal), "1.00dm");
    }
}
