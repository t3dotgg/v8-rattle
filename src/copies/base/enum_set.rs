// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::enum_set::EnumSet;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::assert_scope::PerThreadAssertType;
use crate::src::common::globals::CodeFlushMode;
use crate::src::compiler::backend::gap_resolver::MoveOperandKind;
use crate::src::compiler::machine_operator::MachineOperatorBuilderFlag;
use crate::src::compiler::turboshaft::loop_finder::ConfigFlags;
use crate::src::copies::base::bits::count_trailing_zeros_non_zero_i8;
use crate::src::debug::debug_interface::BreakReason;
use crate::src::heap::heap::SkipRoot;
use crate::src::maglev::maglev_graph_builder::OsrFromMaglevStrategy;
use crate::src::maglev::maglev_ir::{
    UseRepresentation, ValueRepresentation, print_use_representation, print_value_representation,
};
use crate::src::objects::backing_store::BackingStoreFlag;
use crate::src::wasm::compilation_environment::CompilationEvent;
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_features::{CompileTimeImport, WasmDetectedFeature, WasmEnabledFeature};

impl EnumSet<PerThreadAssertType, u32> {
    #[inline]
    pub unsafe fn eq(self, p1: Self) -> bool { self.bits == p1.bits }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }
}

impl EnumSet<BackingStoreFlag, u16> {
    #[inline]
    pub unsafe fn new_backing_store_flag() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn contains_backing_store_flag(self, element: BackingStoreFlag) -> bool {
        (self.bits & Self::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn add_backing_store_flag(this: *mut Self, element: BackingStoreFlag) {
        (*this).bits |= Self::mask(element);
    }

    #[inline]
    pub unsafe fn bitor_2(self, element: BackingStoreFlag) -> Self { Self::with_bits(self.bits | Self::mask(element)) }

    #[inline]
    pub unsafe fn sub_backing_store_flag(self, element: BackingStoreFlag) -> Self {
        Self::with_bits(self.bits & !Self::mask(element))
    }

    #[inline]
    pub unsafe fn mask(element: BackingStoreFlag) -> u16 { 1i32.wrapping_shl(element as u32) as u16 }
}

impl EnumSet<CpuFeature, u32> {
    #[inline]
    pub unsafe fn new_cpu_feature() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn contains_cpu_feature(self, element: CpuFeature) -> bool { (self.bits & Self::mask(element)) != 0 }

    #[inline]
    pub unsafe fn add_cpu_feature(this: *mut Self, element: CpuFeature) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn remove_cpu_feature(this: *mut Self, element: CpuFeature) { (*this).bits &= !Self::mask(element); }

    #[inline]
    pub unsafe fn bitor_assign_cpu_feature(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).bitor(set);
        this
    }

    #[inline]
    pub unsafe fn mask(element: CpuFeature) -> u32 { 1u32.wrapping_shl(element as u32) }
}

impl EnumSet<MoveOperandKind, u8> {
    #[inline]
    pub unsafe fn new_move_operand_kind() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty_move_operand_kind(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn add_move_operand_kind(this: *mut Self, element: MoveOperandKind) {
        (*this).bits |= Self::mask(element);
    }

    #[inline]
    pub unsafe fn bitand(self, set: Self) -> Self { Self::with_bits(self.bits & set.bits) }

    #[inline]
    pub unsafe fn mask(element: MoveOperandKind) -> u8 { 1i32.wrapping_shl(element as u32) as u8 }
}

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn new_wasm_detected_feature() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty_wasm_detected_feature(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn add_wasm_detected_feature(this: *mut Self, element: WasmDetectedFeature) {
        (*this).bits |= Self::mask(element);
    }

    #[inline]
    pub unsafe fn add_wasm_detected_feature_2(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }

    #[inline]
    pub unsafe fn mask(element: WasmDetectedFeature) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl EnumSet<MachineOperatorBuilderFlag, usize> {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<MachineOperatorBuilderFlag>) -> Self {
        let mut bits: usize = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn bitor_2(self, element: MachineOperatorBuilderFlag) -> Self {
        Self::with_bits(self.bits | Self::mask(element))
    }

    #[inline]
    pub unsafe fn bitor_assign_machine_operator_builder_flag(
        this: *mut Self,
        element: MachineOperatorBuilderFlag,
    ) -> *mut Self {
        *this = (*this).bitor_2(element);
        this
    }

    #[inline]
    pub unsafe fn mask(element: MachineOperatorBuilderFlag) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl EnumSet<UseRepresentation, i8> {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<UseRepresentation>) -> Self {
        let mut bits: i8 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn contains_only(self, element: UseRepresentation) -> bool { self.bits == Self::mask(element) }

    #[inline]
    pub unsafe fn is_subset_of(self, set: Self) -> bool { (self.bits & set.bits) == self.bits }

    #[inline]
    pub unsafe fn add_use_representation(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    pub unsafe fn mask(element: UseRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet<ValueRepresentation, i8> {
    #[inline]
    pub unsafe fn add_value_representation(this: *mut Self, element: ValueRepresentation) {
        (*this).bits |= Self::mask(element);
    }

    #[inline]
    pub unsafe fn remove_all(this: *mut Self) { (*this).bits = 0; }

    #[inline]
    pub unsafe fn bitand(self, set: Self) -> Self { Self::with_bits(self.bits & set.bits) }

    #[inline]
    pub unsafe fn mask(element: ValueRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet<CompilationEvent> {
    #[inline]
    pub unsafe fn bitor_compilation_event(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }

    #[inline]
    pub unsafe fn bitor_assign_compilation_event(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).bitor_compilation_event(set);
        this
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).sub(set);
        this
    }

    #[inline]
    pub unsafe fn mask(element: CompilationEvent) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<BreakReason> {
    #[inline]
    pub unsafe fn mask(element: BreakReason) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<CodeFlushMode> {
    #[inline]
    pub unsafe fn mask(element: CodeFlushMode) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<MachineRepresentation> {
    #[inline]
    pub unsafe fn mask(element: MachineRepresentation) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<SkipRoot> {
    #[inline]
    pub unsafe fn mask(element: SkipRoot) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<ConfigFlags, i8> {
    #[inline]
    pub unsafe fn mask(element: ConfigFlags) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet<OsrFromMaglevStrategy> {
    #[inline]
    pub unsafe fn mask(element: OsrFromMaglevStrategy) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<CompileTimeImport> {
    #[inline]
    pub unsafe fn mask(element: CompileTimeImport) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<ValueKind> {
    #[inline]
    pub unsafe fn mask(element: ValueKind) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<WasmEnabledFeature> {
    #[inline]
    pub unsafe fn mask(element: WasmEnabledFeature) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<WasmModuleGenerationOption> {
    #[inline]
    pub unsafe fn mask(element: WasmModuleGenerationOption) -> i32 { 1i32.wrapping_shl(element as u32) }
}

pub unsafe fn print_use_representation_set(
    os: *mut basic_ostream,
    mut set: EnumSet<UseRepresentation, i8>,
) -> *mut basic_ostream {
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !set.empty() {
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.to_integral();
        let element = UseRepresentation::use_representation(count_trailing_zeros_non_zero_i8(bits) as u8);
        print_use_representation(os, element);
        EnumSet::<UseRepresentation, i8>::remove_2(&raw mut set, element);
    }
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_value_representation_set(
    os: *mut basic_ostream,
    mut set: EnumSet<ValueRepresentation, i8>,
) -> *mut basic_ostream {
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !set.empty() {
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.to_integral();
        let element = ValueRepresentation::value_representation(count_trailing_zeros_non_zero_i8(bits) as u8);
        print_value_representation(os, element);
        EnumSet::<ValueRepresentation, i8>::remove_2(&raw mut set, element);
    }
    print_str(os, c"}".as_ptr());
    os
}
