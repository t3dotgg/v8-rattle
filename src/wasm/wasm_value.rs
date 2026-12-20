// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-value.h

use crate::lib::algorithm::{count, reverse};
use crate::lib::ios::{dec, hex};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_string, string};
use crate::lib::vector::vector;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::base::memory::{
    read_unaligned_value, read_unaligned_value_2, write_unaligned_value, write_unaligned_value_2,
};
use crate::src::common::simd128::Simd128;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle};
use crate::src::objects::objects::Object;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::{
    CanonicalValueType, ValueKind, ValueType, WASM_F32, WASM_F64, WASM_I16, WASM_I32, WASM_I64, WASM_I8, WASM_S128,
    WASM_VOID,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::Construct;
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use crate::third_party::libc__::src::src::string::{
    to_string, to_string_f32, to_string_f64, to_string_isize, to_string_usize,
};
use rt::offset_of;

/// A wasm value with type information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValue {
    pub type_: CanonicalValueType,
    pub bit_pattern: [u8; 16],
}

impl WasmValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: WASM_VOID.base.to_canonical_value_type(), bit_pattern: [0; 16] } }

    #[inline]
    pub unsafe fn construct_from_float32(this: *mut Self, v: Float32) {
        (*this).type_ = WASM_F32.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        const { assert!(size_of::<Float32>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_float64(this: *mut Self, v: Float64) {
        (*this).type_ = WASM_F64.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        const { assert!(size_of::<Float64>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_simd128(this: *mut Self, v: Simd128) {
        (*this).type_ = WASM_S128.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        const { assert!(size_of::<Simd128>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_f32(this: *mut Self, v: f32) {
        (*this).type_ = WASM_F32.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_f64(this: *mut Self, v: f64) {
        (*this).type_ = WASM_F64.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_i16(this: *mut Self, v: i16) {
        (*this).type_ = WASM_I16.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_i32(this: *mut Self, v: i32) {
        (*this).type_ = WASM_I32.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, v: i8) {
        (*this).type_ = WASM_I8.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_isize(this: *mut Self, v: isize) {
        (*this).type_ = WASM_I64.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_u32(this: *mut Self, v: u32) {
        (*this).type_ = WASM_I32.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, v: usize) {
        (*this).type_ = WASM_I64.to_canonical_value_type();
        (*this).bit_pattern = [0; 16];
        write_unaligned_value(&raw mut (*this).bit_pattern as *mut u8 as usize, v);
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f16(this: *const Self) -> u16 { Self::to_f16_unchecked(this) }

    #[inline]
    pub unsafe fn to_f16_unchecked(this: *const Self) -> u16 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f32(this: *const Self) -> f32 { Self::to_f32_unchecked(this) }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f32_boxed(this: *const Self) -> Float32 { Self::to_f32_boxed_unchecked(this) }

    #[inline]
    pub unsafe fn to_f32_boxed_unchecked(this: *const Self) -> Float32 {
        read_unaligned_value_2(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f32_unchecked(this: *const Self) -> f32 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f64(this: *const Self) -> f64 { Self::to_f64_unchecked(this) }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f64_boxed(this: *const Self) -> Float64 { Self::to_f64_boxed_unchecked(this) }

    #[inline]
    pub unsafe fn to_f64_boxed_unchecked(this: *const Self) -> Float64 {
        read_unaligned_value_2(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn to_f64_unchecked(this: *const Self) -> f64 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i16(this: *const Self) -> i16 { Self::to_i16_unchecked(this) }

    #[inline]
    pub unsafe fn to_i16_unchecked(this: *const Self) -> i16 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i32(this: *const Self) -> i32 { Self::to_i32_unchecked(this) }

    #[inline]
    pub unsafe fn to_i32_unchecked(this: *const Self) -> i32 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i64(this: *const Self) -> isize { Self::to_i64_unchecked(this) }

    #[inline]
    pub unsafe fn to_i64_unchecked(this: *const Self) -> isize {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i8(this: *const Self) -> i8 { Self::to_i8_unchecked(this) }

    #[inline]
    pub unsafe fn to_i8_unchecked(this: *const Self) -> i8 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_s128(this: *const Self) -> Simd128 { Self::to_s128_unchecked(this) }

    #[inline]
    pub unsafe fn to_s128_unchecked(this: *const Self) -> Simd128 {
        read_unaligned_value_2(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_u32(this: *const Self) -> u32 { Self::to_u32_unchecked(this) }

    #[inline]
    pub unsafe fn to_u32_unchecked(this: *const Self) -> u32 {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_u64(this: *const Self) -> usize { Self::to_u64_unchecked(this) }

    #[inline]
    pub unsafe fn to_u64_unchecked(this: *const Self) -> usize {
        read_unaligned_value(&raw const (*this).bit_pattern as *const u8 as usize)
    }

    #[inline]
    pub unsafe fn with_raw_bytes(raw_bytes: *const u8, type_: CanonicalValueType) -> Self {
        let mut this = Self { type_, bit_pattern: [0; 16] };
        rt::dcheck!(this.type_.base.is_numeric());
        rt::memcpy(
            &raw mut this.bit_pattern as *mut rt::c_void,
            raw_bytes as *const rt::c_void,
            type_.base.value_kind_size() as usize,
        );
        this
    }

    #[inline]
    pub unsafe fn construct_with_ref(this: *mut Self, ref_: DirectHandle<Object>, type_: CanonicalValueType) {
        (*this).type_ = type_;
        (*this).bit_pattern = [0; 16];
        rt::dcheck!(type_.base.is_ref());
        write_unaligned_value_2(&raw mut (*this).bit_pattern as *mut u8 as usize, indirect_handle(ref_));
    }

    #[inline]
    // DCHECK(type_.is_ref());
    pub unsafe fn to_ref(this: *const Self) -> DirectHandle<Object> {
        DirectHandle::from_handle(read_unaligned_value_2::<Handle<Object>>(
            &raw const (*this).bit_pattern as *const u8 as usize,
        ))
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> CanonicalValueType { (*this).type_ }

    /// Checks equality of type and bit pattern (also for float and double values).
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).type_.eq((*other).type_)
            && rt::memcmp(
                &raw const (*this).bit_pattern as *const rt::c_void,
                &raw const (*other).bit_pattern as *const rt::c_void,
                if (*this).type_.base.is_ref() {
                    size_of::<Handle<Object>>()
                } else {
                    (*this).type_.base.value_kind_size() as usize
                },
            ) == 0
    }

    #[inline]
    pub unsafe fn copy_to(this: *const Self, to: *mut u8) {
        const { assert!(size_of::<f32>() == size_of::<Float32>()) };
        const { assert!(size_of::<f64>() == size_of::<Float64>()) };
        rt::dcheck!((*this).type_.base.is_numeric());
        rt::memcpy(
            to as *mut rt::c_void,
            &raw const (*this).bit_pattern as *const rt::c_void,
            (*this).type_.base.value_kind_size() as usize,
        );
    }

    /// If {packed_type.is_packed()}, create a new value of {packed_type}.
    /// Otherwise, return this object.
    #[inline]
    pub unsafe fn packed(this: *const Self, packed_type: ValueType) -> Self {
        if WASM_I8.eq(packed_type) {
            rt::dcheck!(WASM_I32.eq_canonical_value_type((*this).type_));
            return {
                rt::local!(v = Self::construct(Self::to_i32(this) as i8));
                *v
            };
        }
        if WASM_I16.eq(packed_type) {
            rt::dcheck!(WASM_I32.eq_canonical_value_type((*this).type_));
            return {
                rt::local!(v = Self::construct_from_i16(Self::to_i32(this) as i16));
                *v
            };
        }
        *this
    }

    #[inline]
    pub unsafe fn for_uint_ptr(value: usize) -> Self {
        rt::local!(v = Self::construct_from_usize(value));
        *v
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        match (*this).type_.base.kind() {
            ValueKind::I8 => {
                to_string(ret, Self::to_i8(this) as i32);
            }
            ValueKind::I16 => {
                to_string(ret, Self::to_i16(this) as i32);
            }
            ValueKind::I32 => {
                to_string(ret, Self::to_i32(this));
            }
            ValueKind::I64 => {
                to_string_isize(ret, Self::to_i64(this));
            }
            ValueKind::F16 => {
                to_string_f32(ret, fp16_ieee_to_fp32_value(Self::to_f16(this)));
            }
            ValueKind::F32 => {
                to_string_f32(ret, Self::to_f32(this));
            }
            ValueKind::F64 => {
                to_string_f64(ret, Self::to_f64(this));
            }
            ValueKind::S128 => {
                rt::object!(stream = stringstream::construct());
                ostream::shl_2(
                    print_str(
                        (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"0x".as_ptr(),
                    ),
                    Some(hex),
                );
                rt::scoped!(vector<u8, allocator<u8>>, native_pattern = vector::<u8, allocator<u8>>::with_first_first(&raw const (*this).bit_pattern as *const u8, (&raw const (*this).bit_pattern as *const u8).add(arraysize!((*this).bit_pattern))));
                reverse(vector::begin_mut(&raw mut native_pattern), vector::end_mut(&raw mut native_pattern));
                {
                    for byte in rt::values(
                        vector::begin_mut(&raw mut native_pattern).__i,
                        vector::end_mut(&raw mut native_pattern).__i,
                    ) {
                        if (byte & 0xf0) == 0 {
                            print_i8(
                                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                b'0' as i8,
                            );
                        }
                        ostream::shl_u32(
                            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            byte as u32,
                        );
                    }
                }
                ostream::shl_2((stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, Some(dec));
                stringstream::str(ret, stream);
            }
            ValueKind::RefNull | ValueKind::Ref => {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str(t_2.p(), c"DirectHandle [".as_ptr(), {
                    to_string_usize(t.p(), Self::to_ref(this).address());
                    t.live()
                });
                add_string(ret, t_2.live(), c"]".as_ptr());
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn zero_byte_representation(this: *mut Self) -> bool {
        rt::dcheck!(Self::type_(this).base.is_numeric());
        let byte_count = Self::type_(this).base.value_kind_size() as u32;
        count::<_, *const i32>(
            &raw mut (*this).bit_pattern as *mut u8,
            (&raw mut (*this).bit_pattern as *mut u8).offset(byte_count as isize),
            &0,
        ) as u32
            == byte_count
    }
}

rt::forward!(WasmValue as Construct<f32>: construct(this: *mut Self, v: f32) = Self::construct_from_f32);
rt::forward!(WasmValue as Construct<f64>: construct(this: *mut Self, v: f64) = Self::construct_from_f64);
rt::forward!(WasmValue as Construct<i32>: construct(this: *mut Self, v: i32) = Self::construct_from_i32);

impl WasmValue {
    #[inline]
    pub unsafe fn to(this: *const Self) -> f64 { Self::to_f64(this) }

    #[inline]
    pub unsafe fn to_f32_(this: *const Self) -> f32 { Self::to_f32(this) }

    #[inline]
    pub unsafe fn to_i32_(this: *const Self) -> i32 { Self::to_i32(this) }

    #[inline]
    pub unsafe fn to_isize(this: *const Self) -> isize { Self::to_i64(this) }

    #[inline]
    pub unsafe fn to_simd128(this: *const Self) -> Simd128 { Self::to_s128(this) }
}
