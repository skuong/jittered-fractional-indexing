// License: CC0 (no rights reserved).
// Port of https://github.com/rocicorp/fractional-indexing
//
// An order key has two parts:
//
// * an *integer part*: a head letter followed by a fixed number of digits.
//   The head says how many digits follow ("a" = 1, "b" = 2, … "z" = 26 for
//   positive integers; "Z" = 1, "Y" = 2, … "A" = 26 for negative ones).
// * a *fraction part*: any number of digits, never ending in the zero digit.
//
// Keys compare correctly as plain strings, so sorting by key sorts the items.

mod base_62_digits;
mod decrement_integer_part;
mod error;
mod generate_key_between;
mod generate_key_between_unchecked;
mod generate_n_keys_between;
mod increment_integer_part;
mod integer_part;
mod midpoint_between_fractions;
mod validate_integer_part;
mod validate_order_key;

pub use base_62_digits::BASE_62_DIGITS;
pub use error::Error;
pub use generate_key_between::generate_key_between;
pub use generate_key_between_unchecked::generate_key_between_unchecked;
pub use generate_n_keys_between::generate_n_keys_between;
pub use validate_order_key::validate_order_key;
