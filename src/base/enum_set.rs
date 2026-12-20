// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::CodeFlushMode;
use crate::src::compiler::backend::gap_resolver::MoveOperandKind;
use crate::src::compiler::machine_operator::MachineOperatorBuilder_Flag;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_ConfigFlags;
use crate::src::copies::base::bits::CountTrailingZerosNonZero_i8_8;
use crate::src::copies::lib::initializer_list::{initializer_list_Flag, initializer_list_UseRepresentation};
use crate::src::debug::debug_interface::BreakReason;
use crate::src::heap::heap::SkipRoot;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrFromMaglevStrategy;
use crate::src::maglev::maglev_ir::{
    UseRepresentation, ValueRepresentation, op_shl_UseRepresentation, op_shl_ValueRepresentation_ref,
};
use crate::src::objects::backing_store::BackingStore_Flag;
use crate::src::wasm::compilation_environment::CompilationEvent;
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_features::{CompileTimeImport, WasmDetectedFeature, WasmEnabledFeature};

// A poor man's version of STL's bitset: A bit set of enums E (without explicit
// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakReasons {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_Flag_u16 {
    pub bits_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_CodeFlushMode {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuFeatureSet {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_MachineRepresentation {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OszcFlags {
    pub bits_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadAsserts {
    pub bits_: u32,
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.bits_ == p1.bits_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_SkipRoot {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_MoveOperandKind_u8 {
    pub bits_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_Flag_usize {
    pub bits_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_ConfigFlags_i8 {
    pub bits_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_OsrFromMaglevStrategy {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseRepresentationSet {
    pub bits_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueRepresentationSet {
    pub bits_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_CompilationEvent {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileTimeImportFlags {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_ValueKind {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_WasmDetectedFeature_usize {
    pub bits_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_WasmEnabledFeature {
    pub bits_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_WasmModuleGenerationOption {
    pub bits_: i32,
}

impl BreakReasons {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_CodeFlushMode {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_MachineRepresentation {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_SkipRoot {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_ConfigFlags_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn new_initializer_list_Flag(init: initializer_list_Flag) -> Self {
        let mut bits: usize = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::Mask(e);
        }
        Self { bits_: bits }
    }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn new_initializer_list_UseRepresentation(init: initializer_list_UseRepresentation) -> Self {
        let mut bits: i8 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::Mask(e);
        }
        Self { bits_: bits }
    }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl EnumSet_CodeFlushMode {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits_ == 0 }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn contains(self, element: BreakReason) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn contains(self, element: BackingStore_Flag) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_CodeFlushMode {
    #[inline]
    pub unsafe fn contains(self, element: CodeFlushMode) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn contains(self, element: CpuFeature) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_MachineRepresentation {
    #[inline]
    pub unsafe fn contains(self, element: MachineRepresentation) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_SkipRoot {
    #[inline]
    pub unsafe fn contains(self, element: SkipRoot) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn contains(self, element: MachineOperatorBuilder_Flag) -> bool {
        (self.bits_ & Self::Mask(element)) != 0
    }
}

impl EnumSet_ConfigFlags_i8 {
    #[inline]
    pub unsafe fn contains(self, element: LoopFinder_ConfigFlags) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_OsrFromMaglevStrategy {
    #[inline]
    pub unsafe fn contains(self, element: MaglevGraphBuilder_OsrFromMaglevStrategy) -> bool {
        (self.bits_ & Self::Mask(element)) != 0
    }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn contains(self, element: UseRepresentation) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn contains(self, element: ValueRepresentation) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn contains(self, element: CompilationEvent) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn contains(self, element: CompileTimeImport) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_ValueKind {
    #[inline]
    pub unsafe fn contains(self, element: ValueKind) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn contains(self, element: WasmDetectedFeature) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn contains(self, element: WasmEnabledFeature) -> bool { (self.bits_ & Self::Mask(element)) != 0 }
}

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn contains(self, element: WasmModuleGenerationOption) -> bool {
        (self.bits_ & Self::Mask(element)) != 0
    }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn contains_all(self, set: Self) -> bool { (self.bits_ & set.bits_) == set.bits_ }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits_ & set.bits_) != 0 }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn contains_only(self, element: UseRepresentation) -> bool { self.bits_ == Self::Mask(element) }

    #[inline]
    pub unsafe fn is_subset_of(self, set: Self) -> bool { (self.bits_ & set.bits_) == self.bits_ }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: BreakReason) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: BackingStore_Flag) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_CodeFlushMode {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: CodeFlushMode) { (*this).bits_ |= Self::Mask(element); }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: CpuFeature) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: MoveOperandKind) { (*this).bits_ |= Self::Mask(element); }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: ValueRepresentation) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: CompilationEvent) { (*this).bits_ |= Self::Mask(element); }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: CompileTimeImport) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_ValueKind {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: ValueKind) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: WasmDetectedFeature) { (*this).bits_ |= Self::Mask(element); }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn Add(this: *mut Self, element: WasmEnabledFeature) { (*this).bits_ |= Self::Mask(element); }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn Add_BreakReasons(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl EnumSet_SkipRoot {
    #[inline]
    pub unsafe fn Add(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn Add(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn Add_EnumSet_WasmDetectedFeature_usize(this: *mut Self, set: Self) { (*this).bits_ |= set.bits_; }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: CpuFeature) { (*this).bits_ &= !Self::Mask(element); }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: UseRepresentation) { (*this).bits_ &= !Self::Mask(element); }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: ValueRepresentation) { (*this).bits_ &= !Self::Mask(element); }

    #[inline]
    pub unsafe fn RemoveAll(this: *mut Self) { (*this).bits_ = 0; }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn ToIntegral(self) -> u32 { self.bits_ }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn ToIntegral(self) -> u32 { self.bits_ }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn ToIntegral(self) -> i8 { self.bits_ }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn ToIntegral(self) -> i8 { self.bits_ }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn ToIntegral(self) -> i32 { self.bits_ }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn ToIntegral(self) -> usize { self.bits_ }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn ToIntegral(self) -> i32 { self.bits_ }
}

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn ToIntegral(self) -> i32 { self.bits_ }
}

impl CompileTimeImportFlags {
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
}

impl EnumSet_WasmEnabledFeature {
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
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn op_or(self, set: Self) -> Self { Self::new_u32(self.bits_ | set.bits_) }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn op_or(self, set: Self) -> Self { Self::new(self.bits_ | set.bits_) }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn op_or_EnumSet_Flag_usize(self, set: Self) -> Self { Self::new(self.bits_ | set.bits_) }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn op_or(self, set: Self) -> Self { Self::new_i32(self.bits_ | set.bits_) }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn op_or(self, set: Self) -> Self { Self::new_usize(self.bits_ | set.bits_) }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn op_and(self, set: Self) -> Self { Self::new_u8(self.bits_ & set.bits_) }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn op_and(self, set: Self) -> Self { Self::new_i8(self.bits_ & set.bits_) }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn op_sub(self, set: Self) -> Self { Self::new(self.bits_ & !set.bits_) }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn op_sub_EnumSet_CompilationEvent(self, set: Self) -> Self { Self::new_i32(self.bits_ & !set.bits_) }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn op_sub(self, set: Self) -> Self { Self::new_usize(self.bits_ & !set.bits_) }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_or(set);
        this
    }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn op_or_assign_EnumSet_Flag_usize(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_or_EnumSet_Flag_usize(set);
        this
    }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_or(set);
        this
    }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_or(set);
        this
    }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).op_sub_EnumSet_CompilationEvent(set);
        this
    }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn op_or(self, element: BackingStore_Flag) -> Self { Self::new_u16(self.bits_ | Self::Mask(element)) }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn op_or(self, element: MachineOperatorBuilder_Flag) -> Self {
        Self::new(self.bits_ | Self::Mask(element))
    }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn op_sub(self, element: BackingStore_Flag) -> Self { Self::new_u16(self.bits_ & !Self::Mask(element)) }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn op_sub(self, element: CompilationEvent) -> Self { Self::new_i32(self.bits_ & !Self::Mask(element)) }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, element: MachineOperatorBuilder_Flag) -> *mut Self {
        *this = (*this).op_or(element);
        this
    }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn FromIntegral(bits: u32) -> Self { Self::new(bits) }
}

impl EnumSet_OsrFromMaglevStrategy {
    #[inline]
    pub unsafe fn FromIntegral(bits: i32) -> Self { Self::new(bits) }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn FromIntegral(bits: usize) -> Self { Self::new_usize(bits) }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn new_u16(bits: u16) -> Self { Self { bits_: bits } }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn new_u32(bits: u32) -> Self { Self { bits_: bits } }
}

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn new(bits: u32) -> Self { Self { bits_: bits } }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn new_u8(bits: u8) -> Self { Self { bits_: bits } }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn new(bits: usize) -> Self { Self { bits_: bits } }
}

impl EnumSet_OsrFromMaglevStrategy {
    #[inline]
    pub unsafe fn new(bits: i32) -> Self { Self { bits_: bits } }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn new_i8(bits: i8) -> Self { Self { bits_: bits } }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn new_i32(bits: i32) -> Self { Self { bits_: bits } }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn new_usize(bits: usize) -> Self { Self { bits_: bits } }
}

impl BreakReasons {
    #[inline]
    pub unsafe fn Mask(element: BreakReason) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_Flag_u16 {
    #[inline]
    pub unsafe fn Mask(element: BackingStore_Flag) -> u16 { 1i32.wrapping_shl(element) as u16 }
}

impl EnumSet_CodeFlushMode {
    #[inline]
    pub unsafe fn Mask(element: CodeFlushMode) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn Mask(element: CpuFeature) -> u32 { 1u32.wrapping_shl(element) }
}

impl EnumSet_MachineRepresentation {
    #[inline]
    pub unsafe fn Mask(element: MachineRepresentation) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_SkipRoot {
    #[inline]
    pub unsafe fn Mask(element: SkipRoot) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_MoveOperandKind_u8 {
    #[inline]
    pub unsafe fn Mask(element: MoveOperandKind) -> u8 { 1i32.wrapping_shl(element as u32) as u8 }
}

impl EnumSet_Flag_usize {
    #[inline]
    pub unsafe fn Mask(element: MachineOperatorBuilder_Flag) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl EnumSet_ConfigFlags_i8 {
    #[inline]
    pub unsafe fn Mask(element: LoopFinder_ConfigFlags) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet_OsrFromMaglevStrategy {
    #[inline]
    pub unsafe fn Mask(element: MaglevGraphBuilder_OsrFromMaglevStrategy) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn Mask(element: UseRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn Mask(element: ValueRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet_CompilationEvent {
    #[inline]
    pub unsafe fn Mask(element: CompilationEvent) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl CompileTimeImportFlags {
    #[inline]
    pub unsafe fn Mask(element: CompileTimeImport) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_ValueKind {
    #[inline]
    pub unsafe fn Mask(element: ValueKind) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_WasmDetectedFeature_usize {
    #[inline]
    pub unsafe fn Mask(element: WasmDetectedFeature) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl EnumSet_WasmEnabledFeature {
    #[inline]
    pub unsafe fn Mask(element: WasmEnabledFeature) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet_WasmModuleGenerationOption {
    #[inline]
    pub unsafe fn Mask(element: WasmModuleGenerationOption) -> i32 { 1i32.wrapping_shl(element) }
}

pub unsafe fn op_shl_UseRepresentation_i8(os: *mut ostream, mut set: UseRepresentationSet) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first: bool = true;
    while !set.empty() {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        let bits: i8 = set.ToIntegral();
        let element = CountTrailingZerosNonZero_i8_8(bits) as UseRepresentation;
        op_shl_UseRepresentation(os, element);
        UseRepresentationSet::Remove(&raw mut set, element);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn op_shl_ValueRepresentation_i8(os: *mut ostream, mut set: ValueRepresentationSet) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut first: bool = true;
    while !set.empty() {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        let bits: i8 = set.ToIntegral();
        let element = CountTrailingZerosNonZero_i8_8(bits) as ValueRepresentation;
        op_shl_ValueRepresentation_ref(os, element);
        ValueRepresentationSet::Remove(&raw mut set, element);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}
