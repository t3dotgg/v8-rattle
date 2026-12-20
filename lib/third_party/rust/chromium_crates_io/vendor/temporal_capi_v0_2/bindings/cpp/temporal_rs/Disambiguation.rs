// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Disambiguation.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Disambiguation.hpp

use crate::experimental::redline::fast::scope::New;
use crate::src::handles::maybe_handles;

pub type CapiDisambiguation = u32;
pub const DISAMBIGUATION_COMPATIBLE: CapiDisambiguation = 0;
pub const DISAMBIGUATION_EARLIER: CapiDisambiguation = 1;
pub const DISAMBIGUATION_LATER: CapiDisambiguation = 2;
pub const DISAMBIGUATION_REJECT: CapiDisambiguation = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisambiguationOption {
    pub ok: CapiDisambiguation,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disambiguation {
    pub value: DisambiguationValue,
}

pub type DisambiguationValue = u32;
impl Disambiguation {
    pub const COMPATIBLE: DisambiguationValue = 0;
    pub const EARLIER: DisambiguationValue = 1;
    pub const LATER: DisambiguationValue = 2;
    pub const REJECT: DisambiguationValue = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::COMPATIBLE } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_disambiguation_value(v: DisambiguationValue) -> Self { Self { value: v } }
}

impl New for Disambiguation {
    #[inline(always)]
    unsafe fn new() -> Self { Disambiguation::new() }
}

impl maybe_handles::New<DisambiguationValue> for Disambiguation {
    #[inline(always)]
    unsafe fn new(v: DisambiguationValue) -> Self { Disambiguation::from_disambiguation_value(v) }
}

impl Disambiguation {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiDisambiguation { self.value }
}
