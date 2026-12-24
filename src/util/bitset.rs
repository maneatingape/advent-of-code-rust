//! Adds a `biterator` method that treats an integer as a set, iterating over each element where
//! the respective bit is set. For example, `1101` would return 0, 2 and 3.
use std::iter::from_fn;

use crate::util::integer::*;

pub trait BiteratorExt {
    #[must_use = "Iterators are lazy and do nothing unless consumed"]
    fn biterator(self) -> impl Iterator<Item = usize>;
}

impl<T: Integer> BiteratorExt for T {
    #[inline]
    fn biterator(mut self) -> impl Iterator<Item = usize> {
        from_fn(move || {
            let low = self.lowest_one()?;
            self = self ^ (T::ONE << low);
            Some(low as usize)
        })
    }
}
