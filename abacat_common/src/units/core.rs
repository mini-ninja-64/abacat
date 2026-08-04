use std::{borrow::Cow, collections::HashMap, fmt::Display};

use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub};
use rust_decimal::Decimal;

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum UnitType {
    Length,
    // todo: more
}

#[derive(Debug)]
pub struct UnitBreakpoint<'a, T> {
    pub(crate) name: Cow<'a, str>,
    pub(crate) at: T,
}

#[derive(Debug)]
pub struct UnitRelation<T> {
    pub(crate) multiplier: T, // m
    pub(crate) divisor: T,    // d
    pub(crate) offset: T,     // o
}

#[derive(Debug)]
pub struct UnitDef<'a, T> {
    pub(crate) name: Cow<'a, str>,
    pub(crate) canonical_symbol: Cow<'a, str>,       // ℃
    pub(crate) alternate_symbols: Vec<Cow<'a, str>>, // degc, ....
    pub(crate) types: HashMap<UnitType, UnitRelation<T>>,
    pub(crate) prev: Option<UnitBreakpoint<'a, T>>,
    pub(crate) next_inclusive: Option<UnitBreakpoint<'a, T>>,
    // pub(crate) prev: Option<Cow<'a, str>>,
    // pub(crate) next: Option<Cow<'a, str>>,
    // repo: &UnitRepo<'a, T>,
}

#[derive(Debug)]
pub struct UnitRepo<'a, T> {
    pub(crate) units: HashMap<Cow<'a, str>, UnitDef<'a, T>>,
    // translators: Vec<()>,
}

pub trait NormalizableNumber: Sized {
    fn normalize(&self) -> Self;
}
impl NormalizableNumber for Decimal {
    fn normalize(&self) -> Self {
        self.normalize()
    }
}

impl<'a, T> UnitRepo<'a, T>
where
    T: CheckedMul,
    T: CheckedDiv,
    T: CheckedSub,
    T: CheckedAdd,
    T: PartialOrd,
    T: NormalizableNumber,
{
    pub fn convert<'b>(
        &'b self,
        source: &UnitValue<'a, 'b, T>,
        target: &Cow<'a, str>,
    ) -> Result<UnitValue<'a, 'b, T>, ()> {
        let target_unit = self.units.get(target).ok_or(())?;
        let (common_type, source_relation, target_relation) = source
            .unit
            .types
            .iter()
            .find_map(|(key, source_relation)| {
                target_unit
                    .types
                    .get(key)
                    .map(|target_relation| (key, source_relation, target_relation))
            })
            .ok_or(())?;

        let m1 = &source_relation.multiplier;
        let d1 = &source_relation.divisor;
        let o1 = &source_relation.offset;

        let m2 = &target_relation.multiplier;
        let d2 = &target_relation.divisor;
        let o2 = &target_relation.offset;

        // L = m1x1/d1 + o1
        // L = m2x2/d2 + o2
        // solve for x2
        // x2 = d2m1x1/d1m2 + d2(o1-o2)/m2

        // mutliplier = d2 * m1
        // divisor = d1 * m2
        // offset = ((d2 * o1) - (d2 * o2))/m2

        let multiplier = d2.checked_mul(m1).ok_or(())?;
        let divisor = d1.checked_mul(m2).ok_or(())?;
        let scaled_o1 = d2.checked_mul(o1).ok_or(())?;
        let scaled_o2 = d2.checked_mul(o2).ok_or(())?;
        let offset = scaled_o1
            .checked_sub(&scaled_o2)
            .ok_or(())?
            .checked_div(&m2)
            .ok_or(())?;

        let multiplier = multiplier.checked_div(&divisor).ok_or(())?;
        let result = source.value.checked_mul(&multiplier).ok_or(())?;
        let result = result.checked_add(&offset).ok_or(())?;

        Ok(UnitValue {
            value: result.normalize(),
            unit: target_unit,
        })
    }

    pub fn value_of<'b>(
        &'b self,
        val: T,
        unit_name: &Cow<'a, str>,
    ) -> Result<UnitValue<'a, 'b, T>, ()> {
        let unit = self.units.get(unit_name).ok_or(())?;

        Ok(UnitValue {
            value: val,
            unit: unit,
        })
    }

    pub fn try_normalize<'b>(
        &'b self,
        current: &UnitValue<'a, 'b, T>,
    ) -> Result<Option<UnitValue<'a, 'b, T>>, ()> {
        if let Some(prev) = &current.unit.prev
            && current.value < prev.at
        {
            let converted = self.convert(&current, &prev.name)?;
            let renormalized = self.try_normalize(&converted)?;
            if renormalized.is_none() {
                return Ok(Some(converted));
            } else {
                return Ok(renormalized);
            }
        }

        if let Some(next) = &current.unit.next_inclusive
            && current.value >= next.at
        {
            let converted = self.convert(&current, &next.name)?;
            let renormalized = self.try_normalize(&converted)?;
            if renormalized.is_none() {
                return Ok(Some(converted));
            } else {
                return Ok(renormalized);
            }
        }
        return Ok(None);
    }
}

impl<'a, 'b, T> Display for UnitValue<'a, 'b, T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}{}", self.value, self.unit.canonical_symbol))
    }
}

pub struct UnitValue<'a: 'b, 'b, T> {
    value: T,
    unit: &'b UnitDef<'a, T>, // shpiouuld maybe be id
}
