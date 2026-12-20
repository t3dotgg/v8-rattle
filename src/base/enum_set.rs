// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use std::marker::PhantomData;
use crate::lib::atomic::New_2;
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{ostream, print_str};
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::x64::assembler_x64::OszcBit;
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
use crate::src::maglev::maglev_tracer::OpShl;
use crate::src::objects::backing_store::BackingStoreFlag;
use crate::src::wasm::compilation_environment::CompilationEvent;
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_features::{CompileTimeImport, WasmDetectedFeature, WasmEnabledFeature};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTestExtensionId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;

/// A poor man's version of STL's bitset: A bit set of enums E (without explicit
/// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet<E, T = i32> {
    pub bits: T,
    pub _of: PhantomData<E>,
}

#[cfg(feature = "cctest")]
pub type CcTestExtensionFlags = EnumSet<CcTestExtensionId>;

pub type BreakReasons = EnumSet<BreakReason>;

pub type CpuFeatureSet = EnumSet<CpuFeature, u32>;

pub type OszcFlags = EnumSet<OszcBit, u8>;

pub type PerThreadAsserts = EnumSet<PerThreadAssertType, u32>;

impl PerThreadAsserts {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.bits == other.bits }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }
}

pub type UseRepresentationSet = EnumSet<UseRepresentation, i8>;

pub type ValueRepresentationSet = EnumSet<ValueRepresentation, i8>;

pub type CompileTimeImportFlags = EnumSet<CompileTimeImport>;

impl<E: Copy> EnumSet<E> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn contains(self, element: E) -> bool
    where
        Self: Mask<E>,
    {
        (self.bits & <Self as Mask<E>>::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits & set.bits) != 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: E)
    where
        Self: Mask<E>,
    {
        (*this).bits |= <Self as Mask<E>>::mask(element);
    }

    #[inline]
    pub unsafe fn add_2(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    pub unsafe fn remove(this: *mut Self, element: E)
    where
        Self: Mask<E>,
    {
        (*this).bits &= !<Self as Mask<E>>::mask(element);
    }

    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering {
        let cmp: strong_ordering = if self.bits < other.bits {
            strong_ordering::LESS
        } else if self.bits > other.bits {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    #[inline]
    pub unsafe fn sub_2(self, element: E) -> Self
    where
        Self: Mask<E>,
    {
        Self::with_bits(self.bits & !<Self as Mask<E>>::mask(element))
    }
}

impl EnumSet<BackingStoreFlag, u16> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn contains(self, element: BackingStoreFlag) -> bool { (self.bits & Self::mask(element)) != 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: BackingStoreFlag) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn bitor(self, element: BackingStoreFlag) -> Self { Self::with_bits(self.bits | Self::mask(element)) }

    #[inline]
    pub unsafe fn sub(self, element: BackingStoreFlag) -> Self { Self::with_bits(self.bits & !Self::mask(element)) }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: BackingStoreFlag) -> u16 { 1i32.wrapping_shl(element as u32) as u16 }
}

impl CpuFeatureSet {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn contains(self, element: CpuFeature) -> bool { (self.bits & Self::mask(element)) != 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: CpuFeature) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn remove(this: *mut Self, element: CpuFeature) { (*this).bits &= !Self::mask(element); }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: CpuFeature) -> u32 { 1u32.wrapping_shl(element as u32) }
}

impl EnumSet<MoveOperandKind, u8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: MoveOperandKind) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn bitand(self, set: Self) -> Self { Self::with_bits(self.bits & set.bits) }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: MoveOperandKind) -> u8 { 1i32.wrapping_shl(element as u32) as u8 }
}

impl<E: Copy> EnumSet<E, i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn contains(self, element: E) -> bool
    where
        Self: MaskConfigFlags<E>,
    {
        (self.bits & <Self as MaskConfigFlags<E>>::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn contains_any(self, set: Self) -> bool { (self.bits & set.bits) != 0 }

    #[inline]
    pub unsafe fn remove(this: *mut Self, element: E)
    where
        Self: MaskConfigFlags<E>,
    {
        (*this).bits &= !<Self as MaskConfigFlags<E>>::mask(element);
    }
}

impl EnumSet<WasmDetectedFeature, usize> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: WasmDetectedFeature) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn add_2(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: WasmDetectedFeature) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl EnumSet<MachineOperatorBuilderFlag, usize> {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<MachineOperatorBuilderFlag>) -> Self {
        let mut bits: usize = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: PhantomData }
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
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: MachineOperatorBuilderFlag) -> usize { 1usize.wrapping_shl(element as u32) }
}

impl UseRepresentationSet {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<UseRepresentation>) -> Self {
        let mut bits: i8 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn contains_only(self, element: UseRepresentation) -> bool { self.bits == Self::mask(element) }

    #[inline]
    pub unsafe fn is_subset_of(self, set: Self) -> bool { (self.bits & set.bits) == self.bits }

    #[inline]
    pub unsafe fn add(this: *mut Self, set: Self) { (*this).bits |= set.bits; }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: UseRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl<E: Copy> EnumSet<E, usize> {
    #[inline]
    pub unsafe fn contains(self, element: E) -> bool
    where
        Self: MaskMachineOperatorBuilderFlag<E>,
    {
        (self.bits & <Self as MaskMachineOperatorBuilderFlag<E>>::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn bitor(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }
}

impl ValueRepresentationSet {
    #[inline]
    pub unsafe fn add(this: *mut Self, element: ValueRepresentation) { (*this).bits |= Self::mask(element); }

    #[inline]
    pub unsafe fn remove_all(this: *mut Self) { (*this).bits = 0; }

    #[inline]
    pub unsafe fn bitand(self, set: Self) -> Self { Self::with_bits(self.bits & set.bits) }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: ValueRepresentation) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl<E: Copy, T: Copy> EnumSet<E, T> {
    #[inline]
    pub unsafe fn to_integral(self) -> T { self.bits }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, set: Self) -> *mut Self
    where
        Self: Bitor,
    {
        *this = <Self as Bitor>::bitor(*this, set);
        this
    }

    #[inline]
    pub unsafe fn from_integral(bits: T) -> Self { Self::with_bits(bits) }

    #[inline]
    pub unsafe fn with_bits(bits: T) -> Self { Self { bits, _of: PhantomData } }
}

impl<E: Copy> EnumSet<E, u32> {
    #[inline]
    pub unsafe fn bitor(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }
}

impl EnumSet<CompilationEvent> {
    #[inline]
    pub unsafe fn bitor(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }

    #[inline]
    pub unsafe fn sub(self, set: Self) -> Self { Self::with_bits(self.bits & !set.bits) }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).sub(set);
        this
    }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: CompilationEvent) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl BreakReasons {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: BreakReason) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<CodeFlushMode> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: CodeFlushMode) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<MachineRepresentation> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: MachineRepresentation) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<SkipRoot> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: SkipRoot) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<ConfigFlags, i8> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: ConfigFlags) -> i8 { 1i32.wrapping_shl(element as u32) as i8 }
}

impl EnumSet<OsrFromMaglevStrategy> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: OsrFromMaglevStrategy) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl CompileTimeImportFlags {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: CompileTimeImport) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<ValueKind> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: ValueKind) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<WasmEnabledFeature> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: WasmEnabledFeature) -> i32 { 1i32.wrapping_shl(element as u32) }
}

impl EnumSet<WasmModuleGenerationOption> {
    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: WasmModuleGenerationOption) -> i32 { 1i32.wrapping_shl(element as u32) }
}

rt::forward!(EnumSet<BackingStoreFlag, u16> as New_2: new() -> Self = Self::new);

pub trait Mask<E>: Sized {
    unsafe fn mask(element: E) -> i32;
}

pub trait MaskMachineOperatorBuilderFlag<E>: Sized {
    unsafe fn mask(element: E) -> usize;
}

pub trait MaskConfigFlags<E>: Sized {
    unsafe fn mask(element: E) -> i8;
}

impl<E: Copy> Bitor for EnumSet<E, u32> {
    #[inline(always)]
    unsafe fn bitor(this: Self, set: Self) -> Self { EnumSet::<E, u32>::bitor(this, set) }
}

impl<E: Copy> Bitor for EnumSet<E, usize> {
    #[inline(always)]
    unsafe fn bitor(this: Self, set: Self) -> Self { EnumSet::<E, usize>::bitor(this, set) }
}

rt::forward!(EnumSet<CompilationEvent> as Bitor: bitor(this: Self, set: Self) -> Self = Self::bitor);

pub trait Bitor: Sized {
    unsafe fn bitor(this: Self, set: Self) -> Self;
}

#[cfg(feature = "cctest")]
rt::forward!(CcTestExtensionFlags as Mask<CcTestExtensionId>: mask(element: CcTestExtensionId) -> i32 = Self::mask);
rt::forward!(BreakReasons as Mask<BreakReason>: mask(element: BreakReason) -> i32 = Self::mask);
rt::forward!(EnumSet<CodeFlushMode> as Mask<CodeFlushMode>: mask(element: CodeFlushMode) -> i32 = Self::mask);
rt::forward!(EnumSet<MachineRepresentation> as Mask<MachineRepresentation>: mask(element: MachineRepresentation) -> i32 = Self::mask);
rt::forward!(EnumSet<SkipRoot> as Mask<SkipRoot>: mask(element: SkipRoot) -> i32 = Self::mask);
rt::forward!(EnumSet<MachineOperatorBuilderFlag, usize> as MaskMachineOperatorBuilderFlag<MachineOperatorBuilderFlag>: mask(element: MachineOperatorBuilderFlag) -> usize = Self::mask);
rt::forward!(EnumSet<ConfigFlags, i8> as MaskConfigFlags<ConfigFlags>: mask(element: ConfigFlags) -> i8 = Self::mask);
rt::forward!(EnumSet<OsrFromMaglevStrategy> as Mask<OsrFromMaglevStrategy>: mask(element: OsrFromMaglevStrategy) -> i32 = Self::mask);
rt::forward!(UseRepresentationSet as MaskConfigFlags<UseRepresentation>: mask(element: UseRepresentation) -> i8 = Self::mask);
rt::forward!(ValueRepresentationSet as MaskConfigFlags<ValueRepresentation>: mask(element: ValueRepresentation) -> i8 = Self::mask);
#[cfg(feature = "unittests")]
rt::forward!(EnumSet<ParserFlag> as Mask<ParserFlag>: mask(element: ParserFlag) -> i32 = Self::mask);
rt::forward!(EnumSet<CompilationEvent> as Mask<CompilationEvent>: mask(element: CompilationEvent) -> i32 = Self::mask);
rt::forward!(CompileTimeImportFlags as Mask<CompileTimeImport>: mask(element: CompileTimeImport) -> i32 = Self::mask);
rt::forward!(EnumSet<ValueKind> as Mask<ValueKind>: mask(element: ValueKind) -> i32 = Self::mask);
rt::forward!(EnumSet<WasmDetectedFeature, usize> as MaskMachineOperatorBuilderFlag<WasmDetectedFeature>: mask(element: WasmDetectedFeature) -> usize = Self::mask);
rt::forward!(EnumSet<WasmEnabledFeature> as Mask<WasmEnabledFeature>: mask(element: WasmEnabledFeature) -> i32 = Self::mask);
rt::forward!(EnumSet<WasmModuleGenerationOption> as Mask<WasmModuleGenerationOption>: mask(element: WasmModuleGenerationOption) -> i32 = Self::mask);

pub unsafe fn print_use_representation_set(os: *mut ostream, mut set: UseRepresentationSet) -> *mut ostream {
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !set.empty() {
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.to_integral();
        let element = UseRepresentation::from_raw(count_trailing_zeros_non_zero_i8(bits) as u8);
        print_use_representation(os, element);
        UseRepresentationSet::remove(&raw mut set, element);
    }
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_value_representation_set(os: *mut ostream, mut set: ValueRepresentationSet) -> *mut ostream {
    print_str(os, c"{".as_ptr());
    let mut first = true;
    while !set.empty() {
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        let bits = set.to_integral();
        let element = ValueRepresentation::from_raw(count_trailing_zeros_non_zero_i8(bits) as u8);
        print_value_representation(os, element);
        ValueRepresentationSet::remove(&raw mut set, element);
    }
    print_str(os, c"}".as_ptr());
    os
}

rt::forward!(*mut ostream as OpShl<UseRepresentationSet, UseRepresentation, i8>: op_shl(os: Self, set: UseRepresentationSet) -> Self = print_use_representation_set);
rt::forward!(*mut ostream as OpShl<ValueRepresentationSet, ValueRepresentation, i8>: op_shl(os: Self, set: ValueRepresentationSet) -> Self = print_value_representation_set);
