// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::src::base::hashing::HashValueWithFlags;
use crate::src::common::globals::{
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, IsolateExecutionModeFlag, IsolateMarkingFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Ne;
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::ApiCheckerResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag, StructFlag};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::FieldSectionType;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::ClassificationFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::JSBuiltinStateFlag;
#[cfg(feature = "v8")]
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptorDataFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::js_call_reducer::JSCallReducerFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecializationFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLoweringFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptorFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::OperatorProperty;
#[cfg(feature = "v8")]
use crate::src::compiler::scheduler::SchedulerFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::CheckMapsFlag;
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_typer::TyperFlag;
#[cfg(feature = "v8")]
use crate::src::copies::base::flags;
#[cfg(feature = "v8")]
use crate::src::copies::base::flags::bitand_memory_chunk_flag;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::NativeAccessorType;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_js::cpp_heap::GarbageCollectionFlagValues;
#[cfg(feature = "v8")]
use crate::src::heap::heap::GCFlag;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::MemoryChunkFlag;
#[cfg(feature = "v8")]
use crate::src::objects::js_regexp::JSRegExpFlag;
#[cfg(feature = "v8")]
use crate::src::objects::string::Utf8EncodingFlag;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::ParseFunctionFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::torque::declarable::BuiltinFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::AllocationFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_matchers::AddressOption;

/// The Flags class provides a type-safe way of storing OR-combinations of enum
/// values.
///
/// The traditional C++ approach for storing OR-combinations of enum values is to
/// use an int or unsigned int variable. The inconvenience with this approach is
/// that there's no type checking at all; any enum value can be OR'd with any
/// other enum value and passed on to a function that takes an int or unsigned
/// int.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags<EnumT, BitfieldT = EnumT, BitfieldStorageT = BitfieldT> {
    pub mask: BitfieldStorageT,
    pub _of: PhantomData<(EnumT, BitfieldT)>,
}

#[cfg(feature = "cctest")]
pub type ApiCheckerResultFlags = Flags<ApiCheckerResult, u8>;

#[cfg(feature = "unittests")]
pub type Flags1 = Flags<Flag1, u32>;

#[cfg(feature = "unittests")]
pub type Options = Flags<Option_, u32>;

pub type DefineKeyedOwnPropertyFlags = Flags<DefineKeyedOwnPropertyFlag, i32>;

pub type DefineKeyedOwnPropertyInLiteralFlags = Flags<DefineKeyedOwnPropertyInLiteralFlag, i32>;

#[cfg(feature = "v8")]
pub type GCFlags = Flags<GCFlag, u8>;

pub type FlagsIsolateExecutionModeFlag = Flags<IsolateExecutionModeFlag, u8, atomic<u8, AtomicBaseTrue<u8>>>;

pub type IsolateMarkingFlags = Flags<IsolateMarkingFlag, u8>;

#[cfg(feature = "v8")]
pub type ParseFunctionFlags = Flags<ParseFunctionFlag, u8>;

#[cfg(feature = "unittests")]
pub type AddressOptions = Flags<AddressOption, u8>;

pub type BytecodeGraphBuilderFlags = Flags<u8, u8, u8>;

#[cfg(feature = "v8")]
pub type CheckMapsFlags = Flags<CheckMapsFlag, u8>;

#[cfg(feature = "torque_base")]
pub type FieldSections = Flags<FieldSectionType, u32>;

#[cfg(feature = "torque_base")]
pub type AbstractTypeFlags = Flags<AbstractTypeFlag, i32>;

#[cfg(feature = "torque_base")]
pub type ClassFlags = Flags<ClassFlag, i32>;

#[cfg(feature = "torque_base")]
pub type StructFlags = Flags<StructFlag, i32>;

impl<EnumT: Copy> Flags<EnumT, u32, u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn bitand_assign_flags(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitor_assign_2(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitxor_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask ^= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitxor_assign_2(this: *mut Self, flag: EnumT) -> *mut Self
    where
        Self: New<EnumT>,
    {
        Self::bitxor_assign(this, <Self as New<EnumT>>::new(flag))
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self { Self::with_mask(!self.mask) }
}

impl<EnumT: Copy> Flags<EnumT, i32, i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn bitand_assign_flags(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitor_assign_2(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self { Self::with_mask(!self.mask) }

    #[inline]
    pub unsafe fn not(self) -> bool { self.mask == 0 }
}

impl<EnumT: Copy> Flags<EnumT, u8, u8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn bitor_assign_2(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitnot(self) -> Self { Self::with_mask(!self.mask) }

    #[inline]
    pub unsafe fn not(self) -> bool { self.mask == 0 }
}

impl<EnumT: Copy> Flags<EnumT, EnumT, EnumT> {
    #[inline]
    pub unsafe fn from_flag(flag: EnumT) -> Self { Self { mask: flag, _of: PhantomData } }
}

impl<EnumT: Copy, BitfieldT: Copy> Flags<EnumT, BitfieldT, BitfieldT> {
    #[inline]
    pub unsafe fn with_mask(mask: BitfieldT) -> Self { Self { mask, _of: PhantomData } }

    #[inline]
    pub unsafe fn ne(self, flags: Self) -> bool
    where
        Self: Eq<Self>,
    {
        !<Self as Eq<Self>>::eq(self, flags)
    }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set(this: *mut Self, flag: EnumT, value: bool) -> *mut Self
    where
        Self: BitorAssign + BitandAssign + Bitnot + New<EnumT>,
    {
        Self::set_2(this, &<Self as New<EnumT>>::new(flag), value)
    }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_2(this: *mut Self, flags: *const Self, value: bool) -> *mut Self
    where
        Self: BitorAssign + BitandAssign + Bitnot,
    {
        if value {
            return <Self as BitorAssign>::bitor_assign(this, *flags);
        }
        <Self as BitandAssign>::bitand_assign(this, <Self as Bitnot>::bitnot(*flags))
    }

    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self
    where
        Self: Bitand + Bitnot,
    {
        <Self as Bitand>::bitand(*this, <Self as Bitnot>::bitnot(flags))
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, flag: EnumT) -> *mut Self
    where
        Self: BitorAssign + New<EnumT>,
    {
        <Self as BitorAssign>::bitor_assign(this, <Self as New<EnumT>>::new(flag))
    }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_mask_type(self) -> BitfieldT { self.mask }
}

#[inline]
pub unsafe fn hash_value<EnumT: Copy>(flags: Flags<EnumT, u8, u8>) -> usize { flags.mask as usize }

impl<EnumT: Copy> Flags<EnumT, u8> {
    #[inline]
    pub unsafe fn bitand_assign_flags(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }
}

#[inline]
pub unsafe fn bitand<EnumT: Copy>(
    flags1: Flags<EnumT, i32, i32>,
    flags2: Flags<EnumT, i32, i32>,
) -> Flags<EnumT, i32, i32> {
    Flags::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitand_4<EnumT: Copy, BitfieldT: Copy>(
    flags: Flags<EnumT, BitfieldT, BitfieldT>,
    flag: EnumT,
) -> Flags<EnumT, BitfieldT, BitfieldT>
where
    Flags<EnumT, BitfieldT, BitfieldT>: Bitand + New<EnumT>,
{
    <Flags<EnumT, BitfieldT, BitfieldT> as Bitand>::bitand(
        flags,
        <Flags<EnumT, BitfieldT, BitfieldT> as New<EnumT>>::new(flag),
    )
}

#[inline]
pub unsafe fn bitand_2<EnumT: Copy>(
    flags1: Flags<EnumT, u32, u32>,
    flags2: Flags<EnumT, u32, u32>,
) -> Flags<EnumT, u32, u32> {
    Flags::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitand_3<EnumT: Copy>(
    flags1: Flags<EnumT, u8, u8>,
    flags2: Flags<EnumT, u8, u8>,
) -> Flags<EnumT, u8, u8> {
    Flags::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitor<EnumT: Copy, BitfieldT: Copy>(
    flags: Flags<EnumT, BitfieldT, BitfieldT>,
    flag: EnumT,
) -> Flags<EnumT, BitfieldT, BitfieldT>
where
    Flags<EnumT, BitfieldT, BitfieldT>: Bitor + New<EnumT>,
{
    <Flags<EnumT, BitfieldT, BitfieldT> as Bitor>::bitor(
        flags,
        <Flags<EnumT, BitfieldT, BitfieldT> as New<EnumT>>::new(flag),
    )
}

#[inline]
pub unsafe fn bitor_3<EnumT: Copy>(flags1: Flags<EnumT, u8, u8>, flags2: Flags<EnumT, u8, u8>) -> Flags<EnumT, u8, u8> {
    Flags::with_mask(flags1.mask | flags2.mask)
}

#[inline]
pub unsafe fn bitor_2<EnumT: Copy>(
    flags1: Flags<EnumT, u32, u32>,
    flags2: Flags<EnumT, u32, u32>,
) -> Flags<EnumT, u32, u32> {
    Flags::with_mask(flags1.mask | flags2.mask)
}

impl<EnumT: Copy> Flags<EnumT, u32> {
    #[inline]
    pub unsafe fn not(self) -> bool { self.mask == 0 }
}

#[cfg(feature = "cctest")]
rt::forward!(ApiCheckerResultFlags as New<ApiCheckerResult>: new(flag: ApiCheckerResult) -> Self = Self::from_flag_api_checker_result);

impl New<i32> for Flags<i32, i32, i32> {
    #[inline(always)]
    unsafe fn new(flag: i32) -> Self { Flags::<i32, i32, i32>::from_flag(flag) }
}

impl New<u32> for Flags<u32, u32, u32> {
    #[inline(always)]
    unsafe fn new(flag: u32) -> Self { Flags::<u32, u32, u32>::from_flag(flag) }
}

impl New<u8> for BytecodeGraphBuilderFlags {
    #[inline(always)]
    unsafe fn new(flag: u8) -> Self { BytecodeGraphBuilderFlags::from_flag(flag) }
}

#[cfg(feature = "unittests")]
rt::forward!(Flags1 as New<Flag1>: new(flag: Flag1) -> Self = Self::from_flag_flag1);
#[cfg(feature = "unittests")]
rt::forward!(Options as New<Option_>: new(flag: Option_) -> Self = Self::from_flag_option);
#[cfg(feature = "v8")]
rt::forward!(Flags<NativeAccessorType, i32> as New<NativeAccessorType>: new(flag: NativeAccessorType) -> Self = Self::from_flag_native_accessor_type);
#[cfg(feature = "v8")]
rt::forward!(Flags<JSBuiltinStateFlag, i32> as New<JSBuiltinStateFlag>: new(flag: JSBuiltinStateFlag) -> Self = Self::from_flag_js_builtin_state_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<CallInterfaceDescriptorDataFlag, u32> as New<CallInterfaceDescriptorDataFlag>: new(flag: CallInterfaceDescriptorDataFlag) -> Self = Self::from_flag_call_interface_descriptor_data_flag);
#[cfg(feature = "builtins")]
rt::forward!(Flags<AllocationFlag, u8> as New<AllocationFlag>: new(flag: AllocationFlag) -> Self = Self::from_flag_allocation_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<GarbageCollectionFlagValues, u8> as New<GarbageCollectionFlagValues>: new(flag: GarbageCollectionFlagValues) -> Self = Self::from_flag_garbage_collection_flag_values);
#[cfg(feature = "v8")]
rt::forward!(DefineKeyedOwnPropertyFlags as New<DefineKeyedOwnPropertyFlag>: new(flag: DefineKeyedOwnPropertyFlag) -> Self = Self::from_flag_define_keyed_own_property_flag);
#[cfg(feature = "v8")]
rt::forward!(DefineKeyedOwnPropertyInLiteralFlags as New<DefineKeyedOwnPropertyInLiteralFlag>: new(flag: DefineKeyedOwnPropertyInLiteralFlag) -> Self = Self::from_flag_define_keyed_own_property_in_literal_flag);
#[cfg(feature = "v8")]
rt::forward!(GCFlags as New<GCFlag>: new(flag: GCFlag) -> Self = Self::from_flag_gc_flag);
#[cfg(feature = "v8")]
rt::forward!(IsolateMarkingFlags as New<IsolateMarkingFlag>: new(flag: IsolateMarkingFlag) -> Self = Self::from_flag_isolate_marking_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<JSRegExpFlag, u32> as New<JSRegExpFlag>: new(flag: JSRegExpFlag) -> Self = Self::from_flag_js_regexp_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as New<MemoryChunkFlag>: new(flag: MemoryChunkFlag) -> Self = Self::from_flag_memory_chunk_flag);
#[cfg(feature = "v8")]
rt::forward!(ParseFunctionFlags as New<ParseFunctionFlag>: new(flag: ParseFunctionFlag) -> Self = Self::from_flag_parse_function_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<Utf8EncodingFlag, i32> as New<Utf8EncodingFlag>: new(flag: Utf8EncodingFlag) -> Self = Self::from_flag_utf8_encoding_flag);
#[cfg(feature = "unittests")]
rt::forward!(AddressOptions as New<AddressOption>: new(flag: AddressOption) -> Self = Self::from_flag_address_option);
#[cfg(feature = "v8")]
rt::forward!(Flags<CallDescriptorFlag, u32> as New<CallDescriptorFlag>: new(flag: CallDescriptorFlag) -> Self = Self::from_flag_call_descriptor_flag);
#[cfg(feature = "v8")]
rt::forward!(CheckMapsFlags as New<CheckMapsFlag>: new(flag: CheckMapsFlag) -> Self = Self::from_flag_check_maps_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<JSCallReducerFlag, u32> as New<JSCallReducerFlag>: new(flag: JSCallReducerFlag) -> Self = Self::from_flag_js_call_reducer_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<JSNativeContextSpecializationFlag, u32> as New<JSNativeContextSpecializationFlag>: new(flag: JSNativeContextSpecializationFlag) -> Self = Self::from_flag_js_native_context_specialization_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<JSTypeHintLoweringFlag, u32> as New<JSTypeHintLoweringFlag>: new(flag: JSTypeHintLoweringFlag) -> Self = Self::from_flag_js_type_hint_lowering_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<OperatorProperty, u8> as New<OperatorProperty>: new(flag: OperatorProperty) -> Self = Self::from_flag_operator_property);
#[cfg(feature = "v8")]
rt::forward!(Flags<SchedulerFlag, u32> as New<SchedulerFlag>: new(flag: SchedulerFlag) -> Self = Self::from_flag_scheduler_flag);
#[cfg(feature = "v8")]
rt::forward!(Flags<TyperFlag, u8> as New<TyperFlag>: new(flag: TyperFlag) -> Self = Self::from_flag_typer_flag);
#[cfg(feature = "torque_base")]
rt::forward!(FieldSections as New<FieldSectionType>: new(flag: FieldSectionType) -> Self = Self::from_flag_field_section_type);
#[cfg(feature = "torque_base")]
rt::forward!(AbstractTypeFlags as New<AbstractTypeFlag>: new(flag: AbstractTypeFlag) -> Self = Self::from_flag_abstract_type_flag);
#[cfg(feature = "torque_base")]
rt::forward!(Flags<BuiltinFlag, i32> as New<BuiltinFlag>: new(flag: BuiltinFlag) -> Self = Self::from_flag_builtin_flag);
#[cfg(feature = "torque_base")]
rt::forward!(ClassFlags as New<ClassFlag>: new(flag: ClassFlag) -> Self = Self::from_flag_class_flag);
#[cfg(feature = "torque_base")]
rt::forward!(StructFlags as New<StructFlag>: new(flag: StructFlag) -> Self = Self::from_flag_struct_flag);
#[cfg(feature = "torque_base")]
rt::forward!(Flags<ClassificationFlag, i32> as New<ClassificationFlag>: new(flag: ClassificationFlag) -> Self = Self::from_flag_classification_flag);

impl<EnumT: Copy> Eq<Flags<EnumT, u32, u32>> for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn eq(this: Self, flags: Self) -> bool { Flags::<EnumT, u32, u32>::eq(this, flags) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as Eq<Flags<MemoryChunkFlag, usize>>: eq(this: Self, flags: Self) -> bool = Self::eq);

impl<EnumT: Copy> Eq<Flags<EnumT, u8, u8>> for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn eq(this: Self, flags: Self) -> bool { Flags::<EnumT, u8, u8>::eq(this, flags) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<i32, i32, i32> as Eq<Flags<i32, i32, i32>>: eq(this: Self, flags: Self) -> bool = Self::eq);

pub trait Eq<T>: Sized {
    unsafe fn eq(this: Self, other: T) -> bool;
}

impl<EnumT: Copy, BitfieldT: Copy> Ne for Flags<EnumT, BitfieldT, BitfieldT>
where
    Self: Eq<Self>,
{
    #[inline(always)]
    unsafe fn ne(this: Self, flags: Self) -> bool { Flags::<EnumT, BitfieldT, BitfieldT>::ne(this, flags) }
}

pub trait New<EnumT>: Sized {
    unsafe fn new(flag: EnumT) -> Self;
}

pub trait BitandAssign: Sized {
    unsafe fn bitand_assign(this: *mut Self, flags: Self) -> *mut Self;
}

pub trait BitorAssign: Sized {
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self;
}

pub trait Bitnot: Sized {
    unsafe fn bitnot(this: Self) -> Self;
}

pub trait Bitand: Sized {
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self;
}

impl<EnumT: Copy> HashValueWithFlags for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn hash_value(flags: Self) -> usize { hash_value::<EnumT>(flags) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<CallDescriptorFlag, u32> as HashValueWithFlags: hash_value(flags: Self) -> usize = flags::hash_value);

impl<EnumT: Copy> BitandAssign for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitand_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, u32, u32>::bitand_assign_flags(this, flags)
    }
}

impl<EnumT: Copy> BitandAssign for Flags<EnumT, u8> {
    #[inline(always)]
    unsafe fn bitand_assign(this: *mut Self, flags: Self) -> *mut Self {
        <Flags<EnumT, u8>>::bitand_assign_flags(this, flags)
    }
}

impl<EnumT: Copy> BitandAssign for Flags<EnumT, i32, i32> {
    #[inline(always)]
    unsafe fn bitand_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, i32, i32>::bitand_assign_flags(this, flags)
    }
}

impl<EnumT: Copy> Bitand for Flags<EnumT, i32, i32> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitand for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand_2::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitand for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand_3::<EnumT>(flags1, flags2) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as Bitand: bitand(flags1: Self, flags2: Self) -> Self = bitand_memory_chunk_flag);

pub trait Bitor: Sized {
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self;
}

impl<EnumT: Copy> BitorAssign for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, u8, u8>::bitor_assign_2(this, flags)
    }
}

impl<EnumT: Copy> BitorAssign for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, u32, u32>::bitor_assign_2(this, flags)
    }
}

impl<EnumT: Copy> BitorAssign for Flags<EnumT, i32, i32> {
    #[inline(always)]
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, i32, i32>::bitor_assign_2(this, flags)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as BitorAssign: bitor_assign(this: *mut Self, flags: Self) -> *mut Self = Self::bitor_assign_2);
#[cfg(feature = "torque_base")]
rt::forward!(AbstractTypeFlags as Bitor: bitor(flags1: Self, flags2: Self) -> Self = crate::src::torque::copies::src::base::flags::bitor);

impl<EnumT: Copy> Bitor for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self { bitor_3::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitor for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self { bitor_2::<EnumT>(flags1, flags2) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as Bitor: bitor(flags1: Self, flags2: Self) -> Self = flags::bitor);

impl<EnumT: Copy> Bitnot for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitnot(this: Self) -> Self { Flags::<EnumT, u32, u32>::bitnot(this) }
}

impl<EnumT: Copy> Bitnot for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitnot(this: Self) -> Self { Flags::<EnumT, u8, u8>::bitnot(this) }
}

#[cfg(feature = "v8")]
rt::forward!(Flags<MemoryChunkFlag, usize> as Bitnot: bitnot(this: Self) -> Self = Self::bitnot);

impl<EnumT: Copy> Bitnot for Flags<EnumT, i32, i32> {
    #[inline(always)]
    unsafe fn bitnot(this: Self) -> Self { Flags::<EnumT, i32, i32>::bitnot(this) }
}
