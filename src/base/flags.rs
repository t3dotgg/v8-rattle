// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::lib::atomic::AtomicU8;
use crate::src::builtins::builtins::JSBuiltinStateFlag;
use crate::src::common::globals::{
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, IsolateExecutionModeFlag, IsolateMarkingFlag,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::AllocationFlag;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::ApiCheckerResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag, StructFlag};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::BuiltinFlag;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::FieldSectionType;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::ClassificationFlag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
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
use crate::src::compiler::node_matchers::AddressOption;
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
    pub _of: std::marker::PhantomData<(EnumT, BitfieldT)>,
}

pub type FlagsPropertyHandlerFlags = Flags<i32, i32, i32>;

pub type FlagsFooEnum = Flags<u32, u32, u32>;

pub type FlagsIsolateExecutionModeFlag = Flags<IsolateExecutionModeFlag, u8, AtomicU8>;

pub type FlagsBytecodeGraphBuilderFlag = Flags<u8, u8, u8>;

impl<EnumT: Copy> Flags<EnumT, u32, u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn eq_2(self, flags: Self) -> bool { self.mask == flags.mask }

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

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask }
}

impl<EnumT: Copy> Flags<EnumT, i32, i32> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { mask: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn bitand_assign_flags_3(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitor_assign_4(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitnot_3(self) -> Self { Self::with_mask(!self.mask) }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask }

    #[inline]
    pub unsafe fn not_2(self) -> bool { self.mask == 0 }
}

impl<EnumT: Copy> Flags<EnumT, u8, u8> {
    #[inline]
    pub unsafe fn new_3() -> Self { Self { mask: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn eq(self, flags: Self) -> bool { self.mask == flags.mask }

    #[inline]
    pub unsafe fn bitor_assign_3(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask |= flags.mask;
        this
    }

    #[inline]
    pub unsafe fn bitnot_2(self) -> Self { Self::with_mask(!self.mask) }

    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask }

    #[inline]
    pub unsafe fn not(self) -> bool { self.mask == 0 }
}

impl<EnumT: Copy> Flags<EnumT, EnumT, EnumT> {
    #[inline]
    pub unsafe fn from_flag(flag: EnumT) -> Self { Self { mask: flag, _of: std::marker::PhantomData } }
}

impl<EnumT: Copy, BitfieldT: Copy> Flags<EnumT, BitfieldT, BitfieldT> {
    #[inline]
    pub unsafe fn with_mask(mask: BitfieldT) -> Self { Self { mask, _of: std::marker::PhantomData } }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set(this: *mut Self, flag: EnumT, value: bool) -> *mut Self
    where
        Self: Set + New<EnumT>,
    {
        <Self as Set>::set(this, &<Self as New<EnumT>>::new(flag), value)
    }

    #[inline]
    pub unsafe fn bitor_assign(this: *mut Self, flag: EnumT) -> *mut Self
    where
        Self: BitorAssign + New<EnumT>,
    {
        <Self as BitorAssign>::bitor_assign(this, <Self as New<EnumT>>::new(flag))
    }
}

#[inline]
pub unsafe fn hash_value<EnumT: Copy>(flags: Flags<EnumT, u8, u8>) -> usize { flags.mask as usize }

impl<EnumT: Copy> Flags<EnumT, u8> {
    #[inline]
    pub unsafe fn bitand_assign_flags_2(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask &= flags.mask;
        this
    }
}

#[inline]
pub unsafe fn bitand_2<EnumT: Copy>(
    flags1: Flags<EnumT, i32, i32>,
    flags2: Flags<EnumT, i32, i32>,
) -> Flags<EnumT, i32, i32> {
    Flags::<EnumT, i32, i32>::with_mask(flags1.mask & flags2.mask)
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
pub unsafe fn bitand_3<EnumT: Copy>(
    flags1: Flags<EnumT, u32, u32>,
    flags2: Flags<EnumT, u32, u32>,
) -> Flags<EnumT, u32, u32> {
    Flags::<EnumT, u32, u32>::with_mask(flags1.mask & flags2.mask)
}

#[inline]
pub unsafe fn bitand<EnumT: Copy>(flags1: Flags<EnumT, u8, u8>, flags2: Flags<EnumT, u8, u8>) -> Flags<EnumT, u8, u8> {
    Flags::<EnumT, u8, u8>::with_mask(flags1.mask & flags2.mask)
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
    Flags::<EnumT, u8, u8>::with_mask(flags1.mask | flags2.mask)
}

#[inline]
pub unsafe fn bitor_2<EnumT: Copy>(
    flags1: Flags<EnumT, u32, u32>,
    flags2: Flags<EnumT, u32, u32>,
) -> Flags<EnumT, u32, u32> {
    Flags::<EnumT, u32, u32>::with_mask(flags1.mask | flags2.mask)
}

impl<EnumT: Copy> Flags<EnumT, u32> {
    #[inline]
    pub unsafe fn not_3(self) -> bool { self.mask == 0 }
}

pub trait New<EnumT>: Sized {
    unsafe fn new(flag: EnumT) -> Self;
}

#[cfg(feature = "cctest")]
impl New<ApiCheckerResult> for Flags<ApiCheckerResult, u8> {
    #[inline(always)]
    unsafe fn new(flag: ApiCheckerResult) -> Self { <Flags<ApiCheckerResult, u8>>::from_flag_api_checker_result(flag) }
}

impl New<i32> for FlagsPropertyHandlerFlags {
    #[inline(always)]
    unsafe fn new(flag: i32) -> Self { FlagsPropertyHandlerFlags::from_flag(flag) }
}

impl New<u32> for FlagsFooEnum {
    #[inline(always)]
    unsafe fn new(flag: u32) -> Self { FlagsFooEnum::from_flag(flag) }
}

impl New<u8> for FlagsBytecodeGraphBuilderFlag {
    #[inline(always)]
    unsafe fn new(flag: u8) -> Self { FlagsBytecodeGraphBuilderFlag::from_flag(flag) }
}

#[cfg(feature = "unittests")]
impl New<Flag1> for Flags<Flag1, u32> {
    #[inline(always)]
    unsafe fn new(flag: Flag1) -> Self { <Flags<Flag1, u32>>::from_flag_flag1(flag) }
}

#[cfg(feature = "unittests")]
impl New<Option_> for Flags<Option_, u32> {
    #[inline(always)]
    unsafe fn new(flag: Option_) -> Self { <Flags<Option_, u32>>::from_flag_option(flag) }
}

#[cfg(feature = "v8")]
impl New<NativeAccessorType> for Flags<NativeAccessorType, i32> {
    #[inline(always)]
    unsafe fn new(flag: NativeAccessorType) -> Self {
        <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(flag)
    }
}

#[cfg(feature = "v8")]
impl New<JSBuiltinStateFlag> for Flags<JSBuiltinStateFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: JSBuiltinStateFlag) -> Self {
        <Flags<JSBuiltinStateFlag, i32>>::from_flag_js_builtin_state_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<CallInterfaceDescriptorDataFlag> for Flags<CallInterfaceDescriptorDataFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: CallInterfaceDescriptorDataFlag) -> Self {
        <Flags<CallInterfaceDescriptorDataFlag, u32>>::from_flag_call_interface_descriptor_data_flag(flag)
    }
}

#[cfg(feature = "builtins")]
impl New<AllocationFlag> for Flags<AllocationFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: AllocationFlag) -> Self { <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<GarbageCollectionFlagValues> for Flags<GarbageCollectionFlagValues, u8> {
    #[inline(always)]
    unsafe fn new(flag: GarbageCollectionFlagValues) -> Self {
        <Flags<GarbageCollectionFlagValues, u8>>::from_flag_garbage_collection_flag_values(flag)
    }
}

#[cfg(feature = "v8")]
impl New<DefineKeyedOwnPropertyFlag> for Flags<DefineKeyedOwnPropertyFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: DefineKeyedOwnPropertyFlag) -> Self {
        <Flags<DefineKeyedOwnPropertyFlag, i32>>::from_flag_define_keyed_own_property_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<DefineKeyedOwnPropertyInLiteralFlag> for Flags<DefineKeyedOwnPropertyInLiteralFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: DefineKeyedOwnPropertyInLiteralFlag) -> Self {
        <Flags<DefineKeyedOwnPropertyInLiteralFlag, i32>>::from_flag_define_keyed_own_property_in_literal_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<GCFlag> for Flags<GCFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: GCFlag) -> Self { <Flags<GCFlag, u8>>::from_flag_gc_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<IsolateMarkingFlag> for Flags<IsolateMarkingFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: IsolateMarkingFlag) -> Self {
        <Flags<IsolateMarkingFlag, u8>>::from_flag_isolate_marking_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<JSRegExpFlag> for Flags<JSRegExpFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: JSRegExpFlag) -> Self { <Flags<JSRegExpFlag, u32>>::from_flag_js_regexp_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<MemoryChunkFlag> for Flags<MemoryChunkFlag, usize> {
    #[inline(always)]
    unsafe fn new(flag: MemoryChunkFlag) -> Self { <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<ParseFunctionFlag> for Flags<ParseFunctionFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: ParseFunctionFlag) -> Self {
        <Flags<ParseFunctionFlag, u8>>::from_flag_parse_function_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<Utf8EncodingFlag> for Flags<Utf8EncodingFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: Utf8EncodingFlag) -> Self { <Flags<Utf8EncodingFlag, i32>>::from_flag_utf8_encoding_flag(flag) }
}

#[cfg(feature = "unittests")]
impl New<AddressOption> for Flags<AddressOption, u8> {
    #[inline(always)]
    unsafe fn new(flag: AddressOption) -> Self { <Flags<AddressOption, u8>>::from_flag_address_option(flag) }
}

#[cfg(feature = "v8")]
impl New<CallDescriptorFlag> for Flags<CallDescriptorFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: CallDescriptorFlag) -> Self {
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<CheckMapsFlag> for Flags<CheckMapsFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: CheckMapsFlag) -> Self { <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<JSCallReducerFlag> for Flags<JSCallReducerFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: JSCallReducerFlag) -> Self {
        <Flags<JSCallReducerFlag, u32>>::from_flag_js_call_reducer_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<JSNativeContextSpecializationFlag> for Flags<JSNativeContextSpecializationFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: JSNativeContextSpecializationFlag) -> Self {
        <Flags<JSNativeContextSpecializationFlag, u32>>::from_flag_js_native_context_specialization_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<JSTypeHintLoweringFlag> for Flags<JSTypeHintLoweringFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: JSTypeHintLoweringFlag) -> Self {
        <Flags<JSTypeHintLoweringFlag, u32>>::from_flag_js_type_hint_lowering_flag(flag)
    }
}

#[cfg(feature = "v8")]
impl New<OperatorProperty> for Flags<OperatorProperty, u8> {
    #[inline(always)]
    unsafe fn new(flag: OperatorProperty) -> Self { <Flags<OperatorProperty, u8>>::from_flag_operator_property(flag) }
}

#[cfg(feature = "v8")]
impl New<SchedulerFlag> for Flags<SchedulerFlag, u32> {
    #[inline(always)]
    unsafe fn new(flag: SchedulerFlag) -> Self { <Flags<SchedulerFlag, u32>>::from_flag_scheduler_flag(flag) }
}

#[cfg(feature = "v8")]
impl New<TyperFlag> for Flags<TyperFlag, u8> {
    #[inline(always)]
    unsafe fn new(flag: TyperFlag) -> Self { <Flags<TyperFlag, u8>>::from_flag_typer_flag(flag) }
}

#[cfg(feature = "torque_base")]
impl New<FieldSectionType> for Flags<FieldSectionType, u32> {
    #[inline(always)]
    unsafe fn new(flag: FieldSectionType) -> Self { <Flags<FieldSectionType, u32>>::from_flag_field_section_type(flag) }
}

#[cfg(feature = "torque_base")]
impl New<AbstractTypeFlag> for Flags<AbstractTypeFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: AbstractTypeFlag) -> Self { <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(flag) }
}

#[cfg(feature = "torque_base")]
impl New<BuiltinFlag> for Flags<BuiltinFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: BuiltinFlag) -> Self { <Flags<BuiltinFlag, i32>>::from_flag_builtin_flag(flag) }
}

#[cfg(feature = "torque_base")]
impl New<ClassFlag> for Flags<ClassFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: ClassFlag) -> Self { <Flags<ClassFlag, i32>>::from_flag_class_flag(flag) }
}

#[cfg(feature = "torque_base")]
impl New<StructFlag> for Flags<StructFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: StructFlag) -> Self { <Flags<StructFlag, i32>>::from_flag_struct_flag(flag) }
}

#[cfg(feature = "torque_base")]
impl New<ClassificationFlag> for Flags<ClassificationFlag, i32> {
    #[inline(always)]
    unsafe fn new(flag: ClassificationFlag) -> Self {
        <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(flag)
    }
}

pub trait Set: Sized {
    unsafe fn set(this: *mut Self, flags: *const Self, value: bool) -> *mut Self;
}

#[cfg(feature = "v8")]
impl Set for Flags<IsolateMarkingFlag, u8> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        <Flags<IsolateMarkingFlag, u8>>::set_2(this, flags, value)
    }
}

#[cfg(feature = "v8")]
impl Set for FlagsPropertyHandlerFlags {
    #[inline(always)]
    unsafe fn set(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        FlagsPropertyHandlerFlags::set_2(this, flags, value)
    }
}

#[cfg(feature = "torque_base")]
impl Set for FlagsFooEnum {
    #[inline(always)]
    unsafe fn set(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        FlagsFooEnum::set_2(this, flags, value)
    }
}

pub trait HashValue: Sized {
    unsafe fn hash_value(flags: Self) -> usize;
}

impl<EnumT: Copy> HashValue for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn hash_value(flags: Self) -> usize { hash_value::<EnumT>(flags) }
}

#[cfg(feature = "v8")]
impl HashValue for Flags<CallDescriptorFlag, u32> {
    #[inline(always)]
    unsafe fn hash_value(flags: Self) -> usize { flags::hash_value(flags) }
}

pub trait Bitand: Sized {
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self;
}

impl<EnumT: Copy> Bitand for Flags<EnumT, i32, i32> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand_2::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitand for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand_3::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitand for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand::<EnumT>(flags1, flags2) }
}

#[cfg(feature = "v8")]
impl Bitand for Flags<MemoryChunkFlag, usize> {
    #[inline(always)]
    unsafe fn bitand(flags1: Self, flags2: Self) -> Self { bitand_memory_chunk_flag(flags1, flags2) }
}

pub trait BitorAssign: Sized {
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self;
}

pub trait Bitor: Sized {
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self;
}

impl<EnumT: Copy> BitorAssign for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self {
        Flags::<EnumT, u8, u8>::bitor_assign_3(this, flags)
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
        Flags::<EnumT, i32, i32>::bitor_assign_4(this, flags)
    }
}

#[cfg(feature = "v8")]
impl BitorAssign for Flags<MemoryChunkFlag, usize> {
    #[inline(always)]
    unsafe fn bitor_assign(this: *mut Self, flags: Self) -> *mut Self {
        <Flags<MemoryChunkFlag, usize>>::bitor_assign_memory_chunk_flag(this, flags)
    }
}

#[cfg(feature = "torque_base")]
impl Bitor for Flags<AbstractTypeFlag, i32> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self {
        crate::src::torque::copies::src::base::flags::bitor(flags1, flags2)
    }
}

impl<EnumT: Copy> Bitor for Flags<EnumT, u8, u8> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self { bitor_3::<EnumT>(flags1, flags2) }
}

impl<EnumT: Copy> Bitor for Flags<EnumT, u32, u32> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self { bitor_2::<EnumT>(flags1, flags2) }
}

#[cfg(feature = "v8")]
impl Bitor for Flags<MemoryChunkFlag, usize> {
    #[inline(always)]
    unsafe fn bitor(flags1: Self, flags2: Self) -> Self { flags::bitor(flags1, flags2) }
}
