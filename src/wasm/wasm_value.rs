// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-value.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__algorithm::count::count_u8_ptr_i32;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_97efd;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{
    ReadUnalignedValue_Float32, ReadUnalignedValue_Float64, ReadUnalignedValue_Handle_Object,
    ReadUnalignedValue_Simd128, base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_78337,
    base_WriteUnalignedValue_usize_T_53_e5471,
};
use crate::src::common::simd128::Simd128;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle};
use crate::src::objects::objects::Object;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::{
    CanonicalValueType, ValueType, kBottom, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop,
    kVoid, kWasmF32, kWasmF64, kWasmI16, kWasmI32, kWasmI64, kWasmI8, kWasmS128, kWasmVoid,
};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use crate::third_party::libc__::src::src::string::{
    to_string, to_string_f64, to_string_i32, to_string_isize, to_string_usize,
};
use rt::offset_of;

/// A wasm value with type information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValue {
    pub type_: CanonicalValueType,
    pub bit_pattern_: [u8; 16],
}

impl WasmValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: kWasmVoid.base.to_CanonicalValueType(), bit_pattern_: [0; 16] } }

    #[inline]
    pub unsafe fn ctor_Float32(this: *mut Self, v: Float32) {
        (*this).type_ = kWasmF32.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        const { assert!(size_of::<Float32>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        base_WriteUnalignedValue_usize_T_53_78337::<Float32>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_Float64(this: *mut Self, v: Float64) {
        (*this).type_ = kWasmF64.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        const { assert!(size_of::<Float64>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        base_WriteUnalignedValue_usize_T_53_78337::<Float64>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_Simd128(this: *mut Self, v: Simd128) {
        (*this).type_ = kWasmS128.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        const { assert!(size_of::<Simd128>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        base_WriteUnalignedValue_usize_T_53_78337::<Simd128>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_f32(this: *mut Self, v: f32) {
        (*this).type_ = kWasmF32.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_f64(this: *mut Self, v: f64) {
        (*this).type_ = kWasmF64.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_i16(this: *mut Self, v: i16) {
        (*this).type_ = kWasmI16.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<i16>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, v: i32) {
        (*this).type_ = kWasmI32.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<i32>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, v: i8) {
        (*this).type_ = kWasmI8.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<i8>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_isize(this: *mut Self, v: isize) {
        (*this).type_ = kWasmI64.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, v: u32) {
        (*this).type_ = kWasmI32.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<u32>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, v: usize) {
        (*this).type_ = kWasmI64.to_CanonicalValueType();
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(&raw mut (*this).bit_pattern_ as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn to_f16(this: *const Self) -> u16 { Self::to_f16_unchecked(this) }

    #[inline]
    pub unsafe fn to_f16_unchecked(this: *const Self) -> u16 {
        base_ReadUnalignedValue_usize_28_77a81::<u16>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f32(this: *const Self) -> f32 { Self::to_f32_unchecked(this) }

    #[inline]
    pub unsafe fn to_f32_boxed(this: *const Self) -> Float32 { Self::to_f32_boxed_unchecked(this) }

    #[inline]
    pub unsafe fn to_f32_boxed_unchecked(this: *const Self) -> Float32 {
        ReadUnalignedValue_Float32(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f32_unchecked(this: *const Self) -> f32 {
        base_ReadUnalignedValue_usize_28_77a81::<f32>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f64(this: *const Self) -> f64 { Self::to_f64_unchecked(this) }

    #[inline]
    pub unsafe fn to_f64_boxed(this: *const Self) -> Float64 { Self::to_f64_boxed_unchecked(this) }

    #[inline]
    pub unsafe fn to_f64_boxed_unchecked(this: *const Self) -> Float64 {
        ReadUnalignedValue_Float64(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f64_unchecked(this: *const Self) -> f64 {
        base_ReadUnalignedValue_usize_28_77a81::<f64>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_i16(this: *const Self) -> i16 { Self::to_i16_unchecked(this) }

    #[inline]
    pub unsafe fn to_i16_unchecked(this: *const Self) -> i16 {
        base_ReadUnalignedValue_usize_28_77a81::<i16>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 { Self::to_i32_unchecked(this) }

    #[inline]
    pub unsafe fn to_i32_unchecked(this: *const Self) -> i32 {
        base_ReadUnalignedValue_usize_28_77a81::<i32>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_i64(this: *const Self) -> isize { Self::to_i64_unchecked(this) }

    #[inline]
    pub unsafe fn to_i64_unchecked(this: *const Self) -> isize {
        base_ReadUnalignedValue_usize_28_77a81::<isize>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_i8(this: *const Self) -> i8 { Self::to_i8_unchecked(this) }

    #[inline]
    pub unsafe fn to_i8_unchecked(this: *const Self) -> i8 {
        base_ReadUnalignedValue_usize_28_77a81::<i8>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_s128(this: *const Self) -> Simd128 { Self::to_s128_unchecked(this) }

    #[inline]
    pub unsafe fn to_s128_unchecked(this: *const Self) -> Simd128 {
        ReadUnalignedValue_Simd128(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_u32(this: *const Self) -> u32 { Self::to_u32_unchecked(this) }

    #[inline]
    pub unsafe fn to_u32_unchecked(this: *const Self) -> u32 {
        base_ReadUnalignedValue_usize_28_77a81::<u32>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_u64(this: *const Self) -> usize { Self::to_u64_unchecked(this) }

    #[inline]
    pub unsafe fn to_u64_unchecked(this: *const Self) -> usize {
        base_ReadUnalignedValue_usize_28_77a81::<usize>(&raw const (*this).bit_pattern_ as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn new_u8_ptr(raw_bytes: *const u8, type_: CanonicalValueType) -> Self {
        let mut this = Self { type_, bit_pattern_: [0; 16] };
        rt::memcpy(
            &raw mut this.bit_pattern_ as *mut rt::c_void,
            raw_bytes as *const rt::c_void,
            type_.base.value_kind_size() as usize,
        );
        this
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle_Object(this: *mut Self, ref_: DirectHandle<Object>, type_: CanonicalValueType) {
        (*this).type_ = type_;
        (*this).bit_pattern_ = [0; 16];
        base_WriteUnalignedValue_usize_T_53_78337::<Handle<Object>>(
            &raw mut (*this).bit_pattern_ as *mut u8 as usize,
            indirect_handle::<Object>(ref_),
        );
    }

    #[inline]
    pub unsafe fn to_ref(this: *const Self) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_f08ef(ReadUnalignedValue_Handle_Object(
            &raw const (*this).bit_pattern_ as *const u8 as usize,
        ))
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> CanonicalValueType { (*this).type_ }

    /// Checks equality of type and bit pattern (also for float and double values).
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).type_.op_eq((*other).type_)
            && rt::memcmp(
                &raw const (*this).bit_pattern_ as *const rt::c_void,
                &raw const (*other).bit_pattern_ as *const rt::c_void,
                if (*this).type_.base.is_ref() {
                    size_of::<Handle<Object>>()
                } else {
                    (*this).type_.base.value_kind_size() as usize
                },
            ) == 0
    }

    #[inline]
    pub unsafe fn CopyTo(this: *const Self, to: *mut u8) {
        const { assert!(size_of::<f32>() == size_of::<Float32>()) };
        const { assert!(size_of::<f64>() == size_of::<Float64>()) };
        rt::memcpy(
            to as *mut rt::c_void,
            &raw const (*this).bit_pattern_ as *const rt::c_void,
            (*this).type_.base.value_kind_size() as usize,
        );
    }

    /// If {packed_type.is_packed()}, create a new value of {packed_type}.
    /// Otherwise, return this object.
    #[inline]
    pub unsafe fn Packed(this: *const Self, packed_type: ValueType) -> Self {
        if kWasmI8.op_eq(packed_type) {
            return {
                rt::local!(v_1, Self);
                Self::ctor(v_1, Self::to_i32(this) as i8);
                *v_1
            };
        }
        if kWasmI16.op_eq(packed_type) {
            return {
                rt::local!(v_2, Self);
                Self::ctor_i16(v_2, Self::to_i32(this) as i16);
                *v_2
            };
        }
        *this
    }

    #[inline]
    pub unsafe fn ForUintPtr(value: usize) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_usize(v_1, value);
        *v_1
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).type_.base.kind() {
            kI8 => {
                to_string_i32(ret, Self::to_i8(this) as i32);
                return;
            }
            kI16 => {
                to_string_i32(ret, Self::to_i16(this) as i32);
                return;
            }
            kI32 => {
                to_string_i32(ret, Self::to_i32(this));
                return;
            }
            kI64 => {
                to_string_isize(ret, Self::to_i64(this));
                return;
            }
            kF16 => {
                to_string(ret, fp16_ieee_to_fp32_value(Self::to_f16(this)));
                return;
            }
            kF32 => {
                to_string(ret, Self::to_f32(this));
                return;
            }
            kF64 => {
                to_string_f64(ret, Self::to_f64(this));
                return;
            }
            kS128 => {
                rt::local!(stream, stringstream);
                stringstream::ctor(stream);
                let _stream = rt::guard(stream);
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"0x".as_ptr(),
                    ),
                    Some(hex),
                );
                rt::local!(native_pattern, vector_JsType);
                vector_JsType::__Cr_ctor_T_T_211_f6147(
                    native_pattern,
                    &raw const (*this).bit_pattern_ as *const u8,
                    (&raw const (*this).bit_pattern_ as *const u8).add(rt::len(&raw const (*this).bit_pattern_)),
                );
                let _native_pattern = rt::guard(native_pattern);
                __Cr_reverse_T_T_54_97efd::<u8>(
                    vector_JsType::begin(native_pattern),
                    vector_JsType::end(native_pattern),
                );
                {
                    for byte in
                        rt::values(vector_JsType::begin(native_pattern).__i_, vector_JsType::end(native_pattern).__i_)
                    {
                        if (byte & 0xf0) == 0 {
                            op_shl_char_traits_i8(
                                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                b'0' as i8,
                            );
                        }
                        ostream::op_shl_u32(
                            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            byte as u32,
                        );
                    }
                }
                ostream::__Cr_op_shl_fn_912af(
                    (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Some(dec),
                );
                stringstream::str__const(ret, stream);
                return;
            }
            kRefNull | kRef => {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"DirectHandle [".as_ptr(), {
                        to_string_usize(t_2.p(), Self::to_ref(this).address());
                        t_2.live()
                    });
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"]".as_ptr());
                }
                return;
            }
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn zero_byte_representation(this: *mut Self) -> bool {
        let byte_count = Self::type_(this).base.value_kind_size() as u32;
        count_u8_ptr_i32(
            &raw mut (*this).bit_pattern_ as *mut u8,
            (&raw mut (*this).bit_pattern_ as *mut u8).offset(byte_count as isize),
            &0,
        ) as u32
            == byte_count
    }

    #[inline]
    pub unsafe fn to_f64_203(this: *const Self) -> f64 { Self::to_f64(this) }

    #[inline]
    pub unsafe fn to_f32_203(this: *const Self) -> f32 { Self::to_f32(this) }

    #[inline]
    pub unsafe fn to_i32_203(this: *const Self) -> i32 { Self::to_i32(this) }

    #[inline]
    pub unsafe fn to_isize(this: *const Self) -> isize { Self::to_i64(this) }

    #[inline]
    pub unsafe fn to_Simd128(this: *const Self) -> Simd128 { Self::to_s128(this) }
}
