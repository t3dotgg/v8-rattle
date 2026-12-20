// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::compiler::backend::gap_resolver::MoveOperandKind;
use crate::src::compiler::machine_operator::MachineOperatorBuilder_Flag;
use crate::src::copies::base::bits::CountTrailingZerosNonZero_i8_8;
use crate::src::maglev::maglev_ir::{
    UseRepresentation, ValueRepresentation, op_shl_UseRepresentation, op_shl_ValueRepresentation_ref,
};
use crate::src::objects::backing_store::BackingStore_Flag;
use crate::src::wasm::compilation_environment::CompilationEvent;
use crate::src::wasm::wasm_features::WasmDetectedFeature;

/// A poor man's version of STL's bitset: A bit set of enums E (without explicit
/// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet<E, T> {
    pub bits_: T,
    pub _of: std::marker::PhantomData<E>,
}

impl EnumSet<u32, u32> {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.bits_ == p1.bits_ }

    #[inline]
    pub unsafe fn base_new_8ecf6() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn contains_CpuFeature(self, element: CpuFeature) -> bool {
        (self.bits_ & Self::Mask_CpuFeature(element)) != 0
    }

    #[inline]
    pub unsafe fn Add_CpuFeature(this: *mut Self, element: CpuFeature) {
        (*this).bits_ |= Self::Mask_CpuFeature(element);
    }

    #[inline]
    pub unsafe fn Remove_CpuFeature(this: *mut Self, element: CpuFeature) {
        (*this).bits_ &= !Self::Mask_CpuFeature(element);
    }

    #[inline]
    pub unsafe fn op_sub_PerThreadAsserts(self, set: Self) -> Self { Self::new_T(self.bits_ & !set.bits_) }

    #[inline]
    pub unsafe fn op_or_assign_CpuFeatureSet(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).base_op_or_T_const_f84f7(set);
        this
    }

    #[inline]
    pub unsafe fn Mask_CpuFeature(element: CpuFeature) -> u32 { 1u32.wrapping_shl(element) }
}

impl<E: Copy> EnumSet<E, i32> {
    #[inline]
    pub unsafe fn base_new_a428f() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_empty_const_4c3c9(self) -> bool { self.bits_ == 0 }

    #[inline]
    pub unsafe fn base_contains_any_T_const_f032b(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }

    #[inline]
    pub unsafe fn base_Add_T_ffeb1(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl EnumSet<BackingStore_Flag, u16> {
    #[inline]
    pub unsafe fn base_new_6b22a() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_contains_Flag_const_df8b4(self, element: BackingStore_Flag) -> bool {
        (self.bits_ & Self::base_Mask_Flag_c6ab5(element)) != 0
    }

    #[inline]
    pub unsafe fn Add_Flag(this: *mut Self, element: BackingStore_Flag) {
        (*this).bits_ |= Self::base_Mask_Flag_c6ab5(element);
    }

    #[inline]
    pub unsafe fn base_op_or_Flag_const_1aac5(self, element: BackingStore_Flag) -> Self {
        Self::new_T(self.bits_ | Self::base_Mask_Flag_c6ab5(element))
    }

    #[inline]
    pub unsafe fn op_sub(self, element: BackingStore_Flag) -> Self {
        Self::new_T(self.bits_ & !Self::base_Mask_Flag_c6ab5(element))
    }

    #[inline]
    pub unsafe fn base_Mask_Flag_c6ab5(element: BackingStore_Flag) -> u16 { 1i32.wrapping_shl(element) as u16 }
}

impl EnumSet<u8, u8> {
    #[inline]
    pub unsafe fn base_new_eaa76() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_empty_const_c795a(self) -> bool { self.bits_ == 0 }

    #[inline]
    pub unsafe fn Add_MoveOperandKind(this: *mut Self, element: MoveOperandKind) {
        (*this).bits_ |= Self::Mask_MoveOperandKind(element);
    }

    #[inline]
    pub unsafe fn op_and_EnumSet_MoveOperandKind_u8(self, set: Self) -> Self { Self::new_T(self.bits_ & set.bits_) }

    #[inline]
    pub unsafe fn Mask_MoveOperandKind(element: MoveOperandKind) -> u8 { 1i32.wrapping_shl(element as u32) as u8 }
}

impl EnumSet<u8, i8> {
    #[inline]
    pub unsafe fn base_new_cc213() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_empty_const_d2af7(self) -> bool { self.bits_ == 0 }

    #[inline]
    pub unsafe fn base_contains_T_const_8b8d1(self, element: u8) -> bool {
        (self.bits_ & Self::base_Mask_T_20f55(element)) != 0
    }

    #[inline]
    pub unsafe fn base_contains_any_T_const_87d5d(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: u8) { (*this).bits_ &= !Self::base_Mask_T_20f55(element); }

    #[inline]
    pub unsafe fn base_Mask_T_20f55(element: u8) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn base_new_07643() -> Self { Self { bits_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base_empty_const_daccd(self) -> bool { self.bits_ == 0 }

    #[inline]
    pub unsafe fn contains_WasmDetectedFeature(self, element: WasmDetectedFeature) -> bool {
        (self.bits_ & Self::Mask_WasmDetectedFeature(element)) != 0
    }

    #[inline]
    pub unsafe fn Add_WasmDetectedFeature(this: *mut Self, element: WasmDetectedFeature) {
        (*this).bits_ |= Self::Mask_WasmDetectedFeature(element);
    }

    #[inline]
    pub unsafe fn Add_EnumSet_WasmDetectedFeature_usize(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }

    #[inline]
    pub unsafe fn op_sub_EnumSet_WasmDetectedFeature_usize(self, set: Self) -> Self {
        Self::new_T(self.bits_ & !set.bits_)
    }

    #[inline]
    pub unsafe fn Mask_WasmDetectedFeature(element: WasmDetectedFeature) -> usize {
        1usize.wrapping_shl(element as u32)
    }
}

impl EnumSet<MachineOperatorBuilder_Flag, usize> {
    #[inline]
    pub unsafe fn new_initializer_list_Flag(init: initializer_list<u8>) -> Self {
        let mut bits: usize = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::base_Mask_Flag_85956(e);
        }
        Self { bits_: bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn base_contains_Flag_const_a795c(self, element: MachineOperatorBuilder_Flag) -> bool {
        (self.bits_ & Self::base_Mask_Flag_85956(element)) != 0
    }

    #[inline]
    pub unsafe fn base_op_or_Flag_const_01223(self, element: MachineOperatorBuilder_Flag) -> Self {
        Self::new_T(self.bits_ | Self::base_Mask_Flag_85956(element))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flag(this: *mut Self, element: MachineOperatorBuilder_Flag) -> *mut Self {
        *this = (*this).base_op_or_Flag_const_01223(element);
        this
    }

    #[inline]
    pub unsafe fn base_Mask_Flag_85956(element: MachineOperatorBuilder_Flag) -> usize {
        1usize.wrapping_shl(element as u32)
    }
}

impl EnumSet<u8, i8> {
    #[inline]
    pub unsafe fn new_initializer_list_UseRepresentation(init: initializer_list<u8>) -> Self {
        let mut bits: i8 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::base_Mask_T_20f55(e);
        }
        Self { bits_: bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn contains_only(self, element: UseRepresentation) -> bool {
        self.bits_ == Self::base_Mask_T_20f55(element)
    }

    #[inline]
    pub unsafe fn is_subset_of(self, set: Self) -> bool { (self.bits_ & set.bits_) == self.bits_ }

    #[inline]
    pub unsafe fn Add_ValueRepresentation(this: *mut Self, element: ValueRepresentation) {
        (*this).bits_ |= Self::base_Mask_T_20f55(element);
    }

    #[inline]
    pub unsafe fn Add_UseRepresentationSet(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }

    #[inline]
    pub unsafe fn RemoveAll(this: *mut Self) { (*this).bits_ = 0; }

    #[inline]
    pub unsafe fn op_and(self, set: Self) -> Self { Self::new_T(self.bits_ & set.bits_) }
}

impl EnumSet<u32, i32> {
    #[inline]
    pub unsafe fn base_contains_T_const_38387(self, element: u32) -> bool {
        (self.bits_ & Self::base_Mask_T_358d5(element)) != 0
    }

    #[inline]
    pub unsafe fn base_Mask_T_358d5(element: u32) -> i32 { 1i32.wrapping_shl(element) }
}

impl EnumSet<u8, i32> {
    #[inline]
    pub unsafe fn base_contains_T_const_4261d(self, element: u8) -> bool {
        (self.bits_ & Self::base_Mask_T_4d681(element)) != 0
    }

    #[inline]
    pub unsafe fn base_Add_T_7c411(this: *mut Self, element: u8) { (*this).bits_ |= Self::base_Mask_T_4d681(element); }

    #[inline]
    pub unsafe fn base_Mask_T_4d681(element: u8) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<i32, i32> {
    #[inline]
    pub unsafe fn base_contains_T_const_d2321(self, element: i32) -> bool {
        (self.bits_ & Self::base_Mask_T_34991(element)) != 0
    }

    #[inline]
    pub unsafe fn base_Add_T_6b3dd(this: *mut Self, element: i32) { (*this).bits_ |= Self::base_Mask_T_34991(element); }

    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering {
        let cmp: strong_ordering = if self.bits_ < p1.bits_ {
            strong_ordering::less
        } else if self.bits_ > p1.bits_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }

    #[inline]
    pub unsafe fn base_Mask_T_34991(element: i32) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl<E: Copy, T: Copy> EnumSet<E, T> {
    #[inline]
    pub unsafe fn ToIntegral(self) -> T { self.bits_ }

    #[inline]
    pub unsafe fn FromIntegral(bits: T) -> Self { Self::new_T(bits) }

    #[inline]
    pub unsafe fn new_T(bits: T) -> Self { Self { bits_: bits, _of: std::marker::PhantomData } }
}

impl EnumSet<u32, u32> {
    #[inline]
    pub unsafe fn base_op_or_T_const_f84f7(self, set: Self) -> Self { Self::new_T(self.bits_ | set.bits_) }
}

impl<E: Copy> EnumSet<E, usize> {
    #[inline]
    pub unsafe fn base_op_or_T_const_10227(self, set: Self) -> Self { Self::new_T(self.bits_ | set.bits_) }

    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).base_op_or_T_const_10227(set);
        this
    }
}

impl EnumSet<u8, i32> {
    #[inline]
    pub unsafe fn op_or_EnumSet_CompilationEvent(self, set: Self) -> Self { Self::new_T(self.bits_ | set.bits_) }

    #[inline]
    pub unsafe fn op_sub_EnumSet_CompilationEvent(self, set: Self) -> Self { Self::new_T(self.bits_ & !set.bits_) }

    #[inline]
    pub unsafe fn op_or_assign_EnumSet_CompilationEvent(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_or_EnumSet_CompilationEvent(set);
        this
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_sub_EnumSet_CompilationEvent(set);
        this
    }

    #[inline]
    pub unsafe fn op_sub_CompilationEvent(self, element: CompilationEvent) -> Self {
        Self::new_T(self.bits_ & !Self::base_Mask_T_4d681(element))
    }
}

pub unsafe fn op_shl_UseRepresentation_i8(os: *mut ostream, mut set: EnumSet<u8, i8>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first = true;
    while !set.base_empty_const_d2af7() {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.ToIntegral();
        let element = CountTrailingZerosNonZero_i8_8(bits) as UseRepresentation;
        op_shl_UseRepresentation(os, element);
        EnumSet::<u8, i8>::Remove(&raw mut set, element);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn op_shl_ValueRepresentation_i8(os: *mut ostream, mut set: EnumSet<u8, i8>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first = true;
    while !set.base_empty_const_d2af7() {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.ToIntegral();
        let element = CountTrailingZerosNonZero_i8_8(bits) as ValueRepresentation;
        op_shl_ValueRepresentation_ref(os, element);
        EnumSet::<u8, i8>::Remove(&raw mut set, element);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}
