// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ArithmeticOverflow.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ArithmeticOverflow.hpp

use crate::experimental::redline::fast::scope::New;
use crate::src::handles::maybe_handles;

pub type CapiArithmeticOverflow = u32;
pub const ARITHMETIC_OVERFLOW_CONSTRAIN: CapiArithmeticOverflow = 0;
pub const ARITHMETIC_OVERFLOW_REJECT: CapiArithmeticOverflow = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArithmeticOverflowOption {
    pub ok: CapiArithmeticOverflow,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArithmeticOverflow {
    pub value: ArithmeticOverflowValue,
}

pub type ArithmeticOverflowValue = u32;
impl ArithmeticOverflow {
    pub const CONSTRAIN: ArithmeticOverflowValue = 0;
    pub const REJECT: ArithmeticOverflowValue = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::CONSTRAIN } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_arithmetic_overflow_value(v: ArithmeticOverflowValue) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_arithmetic_overflow_value(self) -> ArithmeticOverflowValue { self.value }
}

impl New for ArithmeticOverflow {
    #[inline(always)]
    unsafe fn new() -> Self { ArithmeticOverflow::new() }
}

impl maybe_handles::New<ArithmeticOverflowValue> for ArithmeticOverflow {
    #[inline(always)]
    unsafe fn new(v: ArithmeticOverflowValue) -> Self { ArithmeticOverflow::from_arithmetic_overflow_value(v) }
}

impl ArithmeticOverflow {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiArithmeticOverflow { self.value }
}
