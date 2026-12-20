// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::ostream::basic_ostream;
use crate::src::common::globals::CodeFlushMode;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTestExtensionId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::parsing_unittest::ParserFlag;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::MachineOperatorBuilderFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::ConfigFlags;
#[cfg(feature = "v8")]
use crate::src::copies::base::enum_set::{print_use_representation_set, print_value_representation_set};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::BreakReason;
#[cfg(feature = "v8")]
use crate::src::heap::heap::SkipRoot;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::OsrFromMaglevStrategy;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{UseRepresentation, ValueRepresentation};
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStoreFlag;
#[cfg(feature = "v8")]
use crate::src::wasm::compilation_environment::CompilationEvent;
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::WasmModuleGenerationOption;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueKind;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_features::{CompileTimeImport, WasmDetectedFeature, WasmEnabledFeature};

/// A poor man's version of STL's bitset: A bit set of enums E (without explicit
/// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet<E, T = i32> {
    pub bits: T,
    pub _of: std::marker::PhantomData<E>,
}

impl<E: Copy> EnumSet<E> {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty_2(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn contains_2(self, element: E) -> bool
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
    pub unsafe fn cmp(self, p1: Self) -> strong_ordering {
        let cmp: strong_ordering = if self.bits < p1.bits {
            strong_ordering::LESS
        } else if self.bits > p1.bits {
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

impl<E: Copy> EnumSet<E, i8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { bits: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.bits == 0 }

    #[inline]
    pub unsafe fn contains_3(self, element: E) -> bool
    where
        Self: Mask_2<E>,
    {
        (self.bits & <Self as Mask_2<E>>::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn contains_any_2(self, set: Self) -> bool { (self.bits & set.bits) != 0 }

    #[inline]
    pub unsafe fn remove_2(this: *mut Self, element: E)
    where
        Self: Mask_2<E>,
    {
        (*this).bits &= !<Self as Mask_2<E>>::mask(element);
    }
}

impl<E: Copy> EnumSet<E, usize> {
    #[inline]
    pub unsafe fn contains(self, element: E) -> bool
    where
        Self: Mask_3<E>,
    {
        (self.bits & <Self as Mask_3<E>>::mask(element)) != 0
    }

    #[inline]
    pub unsafe fn bitor_enum_set(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, set: Self) -> *mut Self {
        *this = (*this).bitor_enum_set(set);
        this
    }
}

impl<E: Copy, T: Copy> EnumSet<E, T> {
    #[inline]
    pub unsafe fn to_integral(self) -> T { self.bits }

    #[inline]
    pub unsafe fn from_integral(bits: T) -> Self { Self::with_bits(bits) }

    #[inline]
    pub unsafe fn with_bits(bits: T) -> Self { Self { bits, _of: std::marker::PhantomData } }
}

impl<E: Copy> EnumSet<E, u32> {
    #[inline]
    pub unsafe fn bitor(self, set: Self) -> Self { Self::with_bits(self.bits | set.bits) }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "v8")]
impl New for EnumSet<BackingStoreFlag, u16> {
    #[inline(always)]
    unsafe fn new() -> Self { EnumSet::<BackingStoreFlag, u16>::new_backing_store_flag() }
}

pub trait Mask<E>: Sized {
    unsafe fn mask(element: E) -> i32;
}

pub trait Mask_3<E>: Sized {
    unsafe fn mask(element: E) -> usize;
}

pub trait Mask_2<E>: Sized {
    unsafe fn mask(element: E) -> i8;
}

#[cfg(feature = "cctest")]
impl Mask<CcTestExtensionId> for EnumSet<CcTestExtensionId> {
    #[inline(always)]
    unsafe fn mask(element: CcTestExtensionId) -> i32 { <EnumSet<CcTestExtensionId>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<BreakReason> for EnumSet<BreakReason> {
    #[inline(always)]
    unsafe fn mask(element: BreakReason) -> i32 { <EnumSet<BreakReason>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<CodeFlushMode> for EnumSet<CodeFlushMode> {
    #[inline(always)]
    unsafe fn mask(element: CodeFlushMode) -> i32 { <EnumSet<CodeFlushMode>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<MachineRepresentation> for EnumSet<MachineRepresentation> {
    #[inline(always)]
    unsafe fn mask(element: MachineRepresentation) -> i32 { <EnumSet<MachineRepresentation>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<SkipRoot> for EnumSet<SkipRoot> {
    #[inline(always)]
    unsafe fn mask(element: SkipRoot) -> i32 { <EnumSet<SkipRoot>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask_3<MachineOperatorBuilderFlag> for EnumSet<MachineOperatorBuilderFlag, usize> {
    #[inline(always)]
    unsafe fn mask(element: MachineOperatorBuilderFlag) -> usize {
        EnumSet::<MachineOperatorBuilderFlag, usize>::mask(element)
    }
}

#[cfg(feature = "v8")]
impl Mask_2<ConfigFlags> for EnumSet<ConfigFlags, i8> {
    #[inline(always)]
    unsafe fn mask(element: ConfigFlags) -> i8 { EnumSet::<ConfigFlags, i8>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<OsrFromMaglevStrategy> for EnumSet<OsrFromMaglevStrategy> {
    #[inline(always)]
    unsafe fn mask(element: OsrFromMaglevStrategy) -> i32 { <EnumSet<OsrFromMaglevStrategy>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask_2<UseRepresentation> for EnumSet<UseRepresentation, i8> {
    #[inline(always)]
    unsafe fn mask(element: UseRepresentation) -> i8 { EnumSet::<UseRepresentation, i8>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask_2<ValueRepresentation> for EnumSet<ValueRepresentation, i8> {
    #[inline(always)]
    unsafe fn mask(element: ValueRepresentation) -> i8 { EnumSet::<ValueRepresentation, i8>::mask(element) }
}

#[cfg(feature = "unittests")]
impl Mask<ParserFlag> for EnumSet<ParserFlag> {
    #[inline(always)]
    unsafe fn mask(element: ParserFlag) -> i32 { <EnumSet<ParserFlag>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<CompilationEvent> for EnumSet<CompilationEvent> {
    #[inline(always)]
    unsafe fn mask(element: CompilationEvent) -> i32 { <EnumSet<CompilationEvent>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<CompileTimeImport> for EnumSet<CompileTimeImport> {
    #[inline(always)]
    unsafe fn mask(element: CompileTimeImport) -> i32 { <EnumSet<CompileTimeImport>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<ValueKind> for EnumSet<ValueKind> {
    #[inline(always)]
    unsafe fn mask(element: ValueKind) -> i32 { <EnumSet<ValueKind>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask_3<WasmDetectedFeature> for EnumSet<WasmDetectedFeature, usize> {
    #[inline(always)]
    unsafe fn mask(element: WasmDetectedFeature) -> usize { EnumSet::<WasmDetectedFeature, usize>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<WasmEnabledFeature> for EnumSet<WasmEnabledFeature> {
    #[inline(always)]
    unsafe fn mask(element: WasmEnabledFeature) -> i32 { <EnumSet<WasmEnabledFeature>>::mask(element) }
}

#[cfg(feature = "v8")]
impl Mask<WasmModuleGenerationOption> for EnumSet<WasmModuleGenerationOption> {
    #[inline(always)]
    unsafe fn mask(element: WasmModuleGenerationOption) -> i32 { <EnumSet<WasmModuleGenerationOption>>::mask(element) }
}

pub trait PrintIomT5<T, _CharT, _Traits>: Sized {
    unsafe fn print___iom_t5(__os: *mut basic_ostream, __x: T) -> *mut basic_ostream;
}

#[cfg(feature = "v8")]
impl PrintIomT5<EnumSet<UseRepresentation, i8>, UseRepresentation, i8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print___iom_t5(os: Self, set: EnumSet<UseRepresentation, i8>) -> Self {
        print_use_representation_set(os, set)
    }
}

#[cfg(feature = "v8")]
impl PrintIomT5<EnumSet<ValueRepresentation, i8>, ValueRepresentation, i8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print___iom_t5(os: Self, set: EnumSet<ValueRepresentation, i8>) -> Self {
        print_value_representation_set(os, set)
    }
}
