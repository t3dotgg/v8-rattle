// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OffsetDisambiguation.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OffsetDisambiguation.hpp

use crate::experimental::redline::fast::scope::New;
use crate::src::handles::maybe_handles;

pub type CapiOffsetDisambiguation = u32;
pub const OFFSET_DISAMBIGUATION_USE: CapiOffsetDisambiguation = 0;
pub const OFFSET_DISAMBIGUATION_PREFER: CapiOffsetDisambiguation = 1;
pub const OFFSET_DISAMBIGUATION_IGNORE: CapiOffsetDisambiguation = 2;
pub const OFFSET_DISAMBIGUATION_REJECT: CapiOffsetDisambiguation = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetDisambiguationOption {
    pub ok: CapiOffsetDisambiguation,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetDisambiguation {
    pub value: OffsetDisambiguationValue,
}

pub type OffsetDisambiguationValue = u32;
impl OffsetDisambiguation {
    pub const USE: OffsetDisambiguationValue = 0;
    pub const PREFER: OffsetDisambiguationValue = 1;
    pub const IGNORE: OffsetDisambiguationValue = 2;
    pub const REJECT: OffsetDisambiguationValue = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::USE } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_offset_disambiguation_value(v: OffsetDisambiguationValue) -> Self { Self { value: v } }
}

impl New for OffsetDisambiguation {
    #[inline(always)]
    unsafe fn new() -> Self { OffsetDisambiguation::new() }
}

impl maybe_handles::New<OffsetDisambiguationValue> for OffsetDisambiguation {
    #[inline(always)]
    unsafe fn new(v: OffsetDisambiguationValue) -> Self { OffsetDisambiguation::from_offset_disambiguation_value(v) }
}

impl OffsetDisambiguation {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiOffsetDisambiguation { self.value }
}
