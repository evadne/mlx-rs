#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::all)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));


impl Default for _MLX_Float16 {
    fn default() -> Self {
        Self { bits_: 0 }
    }
}

impl Default for _MLX_BFloat16 {
    fn default() -> Self {
        Self { bits_: 0 }
    }
}
