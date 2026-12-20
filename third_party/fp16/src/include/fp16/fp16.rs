// From third_party/fp16/src/include/fp16/fp16.h

/// Convert a 16-bit floating-point number in IEEE half-precision format, in bit representation, to
/// a 32-bit floating-point number in IEEE single-precision format.
///
/// @note The implementation relies on IEEE-like (no assumption about rounding mode and no operations on denormals)
/// floating-point operations and bitcasts between integer and floating-point variables.
#[inline]
pub unsafe fn fp16_ieee_to_fp32_value(h: u16) -> f32 {
    let mut fp16 = fp16_ieee_to_fp32_value_Union { as_bits: h };
    rt::f16_to_f32(*fp16.as_value())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fp16_ieee_to_fp32_value_Union {
    pub as_bits: u16,
}

impl fp16_ieee_to_fp32_value_Union {
    #[inline(always)]
    pub unsafe fn as_value(&self) -> *mut rt::f16 { &raw const self.as_bits as *mut rt::f16 }
}

/// Convert a 32-bit floating-point number in IEEE single-precision format to a 16-bit floating-point number in
/// IEEE half-precision format, in bit representation.
///
/// @note The implementation relies on IEEE-like (no assumption about rounding mode and no operations on denormals)
/// floating-point operations and bitcasts between integer and floating-point variables.
#[inline]
pub unsafe fn fp16_ieee_from_fp32_value(f: f32) -> u16 {
    let mut fp16 = fp16_ieee_from_fp32_value_Union { as_value: rt::f16_from_f32(f) };
    *fp16.as_bits()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fp16_ieee_from_fp32_value_Union {
    pub as_value: rt::f16,
}

impl fp16_ieee_from_fp32_value_Union {
    #[inline(always)]
    pub unsafe fn as_bits(&self) -> *mut u16 { &raw const self.as_value as *mut u16 }
}
