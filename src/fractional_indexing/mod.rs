// License: CC0 (no rights reserved).
// Port of https://github.com/rocicorp/fractional-indexing

mod decrement_integer;
mod digits;
mod error;
mod generate_key_between;
mod generate_key_between_unchecked;
mod generate_n_keys_between;
mod get_integer_len;
mod get_integer_part;
mod increment_integer;
mod midpoint;
mod validate;
mod validate_integer;

pub use digits::BASE_62_DIGITS;
pub use error::Error;
pub use generate_key_between::generate_key_between;
pub use generate_key_between_unchecked::generate_key_between_unchecked;
pub use generate_n_keys_between::generate_n_keys_between;
pub use validate::validate_order_key;
