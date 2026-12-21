// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-value.h

use crate::lib::algorithm::{count, reverse};
use crate::lib::ios::{dec_plain, hex_plain};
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
use rt::{Place as _, Ptr, Text as _};

/// A wasm value with type information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValue {
    pub type_: CanonicalValueType,
    pub bit_pattern: [u8; 16],
}

impl WasmValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { type_: WASM_VOID.to_canonical_value_type(), bit_pattern: [0; 16] } }

    #[inline]
    pub unsafe fn construct_from_float32(&self, v: Float32) {
        self.m().type_ = WASM_F32.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        const { assert!(size_of::<Float32>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_float64(&self, v: Float64) {
        self.m().type_ = WASM_F64.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        const { assert!(size_of::<Float64>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_simd128(&self, v: Simd128) {
        self.m().type_ = WASM_S128.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        const { assert!(size_of::<Simd128>() <= size_of::<[u8; 16]>(), "size too big for WasmValue") };
        write_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_f32(&self, v: f32) {
        self.m().type_ = WASM_F32.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_f64(&self, v: f64) {
        self.m().type_ = WASM_F64.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_i16(&self, v: i16) {
        self.m().type_ = WASM_I16.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_i32(&self, v: i32) {
        self.m().type_ = WASM_I32.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct(&self, v: i8) {
        self.m().type_ = WASM_I8.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_isize(&self, v: isize) {
        self.m().type_ = WASM_I64.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_u32(&self, v: u32) {
        self.m().type_ = WASM_I32.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    pub unsafe fn construct_from_usize(&self, v: usize) {
        self.m().type_ = WASM_I64.to_canonical_value_type();
        self.m().bit_pattern = [0; 16];
        write_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize, v);
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f16(&self) -> u16 { self.to_f16_unchecked() }

    #[inline]
    pub unsafe fn to_f16_unchecked(&self) -> u16 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f32(&self) -> f32 { self.to_f32_unchecked() }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f32_boxed(&self) -> Float32 { self.to_f32_boxed_unchecked() }

    #[inline]
    pub unsafe fn to_f32_boxed_unchecked(&self) -> Float32 {
        read_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    pub unsafe fn to_f32_unchecked(&self) -> f32 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f64(&self) -> f64 { self.to_f64_unchecked() }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_f64_boxed(&self) -> Float64 { self.to_f64_boxed_unchecked() }

    #[inline]
    pub unsafe fn to_f64_boxed_unchecked(&self) -> Float64 {
        read_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    pub unsafe fn to_f64_unchecked(&self) -> f64 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i16(&self) -> i16 { self.to_i16_unchecked() }

    #[inline]
    pub unsafe fn to_i16_unchecked(&self) -> i16 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i32(&self) -> i32 { self.to_i32_unchecked() }

    #[inline]
    pub unsafe fn to_i32_unchecked(&self) -> i32 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i64(&self) -> isize { self.to_i64_unchecked() }

    #[inline]
    pub unsafe fn to_i64_unchecked(&self) -> isize {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_i8(&self) -> i8 { self.to_i8_unchecked() }

    #[inline]
    pub unsafe fn to_i8_unchecked(&self) -> i8 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_s128(&self) -> Simd128 { self.to_s128_unchecked() }

    #[inline]
    pub unsafe fn to_s128_unchecked(&self) -> Simd128 {
        read_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_u32(&self) -> u32 { self.to_u32_unchecked() }

    #[inline]
    pub unsafe fn to_u32_unchecked(&self) -> u32 {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    // DCHECK_EQ(localtype, type_);
    pub unsafe fn to_u64(&self) -> usize { self.to_u64_unchecked() }

    #[inline]
    pub unsafe fn to_u64_unchecked(&self) -> usize {
        read_unaligned_value(self.bit_pattern.p().cast::<u8>().raw() as usize)
    }

    #[inline]
    pub unsafe fn with_raw_bytes(raw_bytes: Ptr<u8>, type_: CanonicalValueType) -> Self {
        let mut this = Self { type_, bit_pattern: [0; 16] };
        rt::dcheck!(this.type_.base.is_numeric());
        rt::memcpy(
            this.bit_pattern.p().cast::<rt::c_void>(),
            raw_bytes.cast::<rt::c_void>(),
            type_.value_kind_size() as usize,
        );
        this
    }

    #[inline]
    pub unsafe fn construct_with_ref(&self, ref_: DirectHandle<Object, Handle<Object>>, type_: CanonicalValueType) {
        self.m().type_ = type_;
        self.m().bit_pattern = [0; 16];
        rt::dcheck!(type_.base.is_ref());
        write_unaligned_value_2(self.bit_pattern.p().cast::<u8>().raw() as usize, indirect_handle(ref_));
    }

    #[inline]
    // DCHECK(type_.is_ref());
    pub unsafe fn to_ref(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(read_unaligned_value_2::<Handle<Object>>(
            self.bit_pattern.p().cast::<u8>().raw() as usize
        ))
    }

    #[inline]
    pub unsafe fn type_(&self) -> CanonicalValueType { self.type_ }

    /// Checks equality of type and bit pattern (also for float and double values).
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.type_.eq(other.type_)
            && rt::memcmp(
                self.bit_pattern.p().cast::<rt::c_void>(),
                other.bit_pattern.p().cast::<rt::c_void>(),
                if self.type_.is_ref() { size_of::<Handle<Object>>() } else { self.type_.value_kind_size() as usize },
            ) == 0
    }

    #[inline]
    pub unsafe fn copy_to(&self, to: Ptr<u8>) {
        const { assert!(size_of::<f32>() == size_of::<Float32>()) };
        const { assert!(size_of::<f64>() == size_of::<Float64>()) };
        rt::dcheck!(self.type_.base.is_numeric());
        rt::memcpy(
            to.cast::<rt::c_void>(),
            self.bit_pattern.p().cast::<rt::c_void>(),
            self.type_.value_kind_size() as usize,
        );
    }

    /// If {packed_type.is_packed()}, create a new value of {packed_type}.
    /// Otherwise, return this object.
    #[inline]
    pub unsafe fn packed(&self, packed_type: ValueType) -> Self {
        if WASM_I8.eq(packed_type) {
            rt::dcheck!(WASM_I32.eq_canonical_value_type(self.type_));
            rt::local!(v = Self::construct(self.to_i32() as i8));
            return *v;
        }
        if WASM_I16.eq(packed_type) {
            rt::dcheck!(WASM_I32.eq_canonical_value_type(self.type_));
            rt::local!(v = Self::construct_from_i16(self.to_i32() as i16));
            return *v;
        }
        *self
    }

    #[inline]
    pub unsafe fn for_uint_ptr(value: usize) -> Self {
        rt::local!(v = Self::construct_from_usize(value));
        *v
    }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        match self.type_.kind() {
            ValueKind::I8 => {
                to_string(ret.raw(), self.to_i8() as i32);
            }
            ValueKind::I16 => {
                to_string(ret.raw(), self.to_i16() as i32);
            }
            ValueKind::I32 => {
                to_string(ret.raw(), self.to_i32());
            }
            ValueKind::I64 => {
                to_string_isize(ret.raw(), self.to_i64());
            }
            ValueKind::F16 => {
                to_string_f32(ret.raw(), fp16_ieee_to_fp32_value(self.to_f16()));
            }
            ValueKind::F32 => {
                to_string_f32(ret.raw(), self.to_f32());
            }
            ValueKind::F64 => {
                to_string_f64(ret.raw(), self.to_f64());
            }
            ValueKind::S128 => {
                rt::object!(stream = stringstream::construct());
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"0x".p())
                    .shl_2(Some(hex_plain));
                rt::scoped!(vector<u8, allocator<u8>>, native_pattern = vector::with_first_first(self.bit_pattern.p().cast(), self.bit_pattern.p().cast::<u8>().add(arraysize!(self.bit_pattern))));
                reverse(native_pattern.begin_mut(), native_pattern.end_mut());
                {
                    for byte in rt::values(native_pattern.begin_mut().__i, native_pattern.end_mut().__i) {
                        if (byte & 0xf0) == 0 {
                            print_i8(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'0' as i8);
                        }
                        stream
                            .cast::<u8>()
                            .add(offset_of!(stringstream, vptr_16))
                            .cast::<ostream>()
                            .shl_u32(byte as u32);
                    }
                }
                stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_2(Some(dec_plain));
                stream.str(ret);
            }
            ValueKind::RefNull | ValueKind::Ref => {
                rt::temp!(t, string);
                to_string_usize(t.p().raw(), self.to_ref().address());
                rt::object!(string, t_2 = add_str(c"DirectHandle [".p(), t.live()));
                add_string(ret, t_2, c"]".p());
            }
            ValueKind::Void | ValueKind::Top | ValueKind::Bottom => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn zero_byte_representation(&self) -> bool {
        rt::dcheck!(self.type_().base.is_numeric());
        let byte_count = self.type_().value_kind_size() as u32;
        count::<Ptr<u8>, Ptr<i32>>(
            self.bit_pattern.p().cast(),
            self.bit_pattern.p().cast::<u8>().offset(byte_count as isize),
            Ptr::to(&mut 0),
        ) as u32
            == byte_count
    }
}

rt::forward!(WasmValue as Construct<f32>: construct(&self, v: f32) = Self::construct_from_f32);
rt::forward!(WasmValue as Construct<f64>: construct(&self, v: f64) = Self::construct_from_f64);
rt::forward!(WasmValue as Construct<i32>: construct(&self, v: i32) = Self::construct_from_i32);

impl WasmValue {
    #[inline]
    pub unsafe fn to(&self) -> f64 { self.to_f64() }

    #[inline]
    pub unsafe fn to_f32_(&self) -> f32 { self.to_f32() }

    #[inline]
    pub unsafe fn to_i32_(&self) -> i32 { self.to_i32() }

    #[inline]
    pub unsafe fn to_isize(&self) -> isize { self.to_i64() }

    #[inline]
    pub unsafe fn to_simd128(&self) -> Simd128 { self.to_s128() }
}
