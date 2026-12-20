// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::include::v8_template::PropertyHandlerFlags;
use crate::lib::__atomic::atomic::{__atomic_base_u8_0, __atomic_base_u8_1, atomic_u8};
use crate::src::builtins::builtins::Builtins_JSBuiltinStateFlag;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptorData_Flag;
use crate::src::common::globals::{
    DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, IsolateExecutionModeFlag, IsolateMarkingFlag,
};
use crate::src::compiler::backend::code_generator::CodeGenerator_PushTypeFlag;
use crate::src::compiler::backend::instruction_selector::InstructionSelector_CallBufferFlag;
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderFlag;
use crate::src::compiler::heap_refs::{HeapObjectType_Flag, JSFunctionData_UsedField};
use crate::src::compiler::js_call_reducer::JSCallReducer_Flag;
use crate::src::compiler::js_heap_broker::GetOrCreateDataFlag;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization_Flag;
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLowering_Flag;
use crate::src::compiler::linkage::CallDescriptor_Flag;
use crate::src::compiler::operation_typer::OperationTyper_ComparisonOutcomeFlags;
use crate::src::compiler::operator::Operator_Property;
use crate::src::compiler::scheduler::Scheduler_Flag;
use crate::src::compiler::simplified_operator::{CheckBoundsFlag, CheckMapsFlag};
use crate::src::compiler::turbofan_typer::{Typer_Flag, Typer_Visitor_ComparisonOutcomeFlags};
use crate::src::copies::lib::initializer_list::initializer_list_IsolateExecutionModeFlag;
use crate::src::debug::debug_interface::NativeAccessorType;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap_GarbageCollectionFlagValues;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::heap_write_barrier::RangeWriteBarrierMode;
use crate::src::heap::memory_chunk::MemoryChunk_Flag;
use crate::src::objects::code_kind::CodeKindFlag;
use crate::src::objects::dependent_code::DependentCode_DependencyGroup;
use crate::src::objects::js_regexp::JSRegExp_Flag;
use crate::src::objects::js_temporal_objects::CalendarFieldsFlag;
use crate::src::objects::string::String__Utf8EncodingFlag;
use crate::src::parsing::parser_base::ParseFunctionFlag;
use crate::src::regexp::regexp_ast::ClassRanges_Flag;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::snapshot::snapshot::Snapshot_SerializerFlag;

// The Flags class provides a type-safe way of storing OR-combinations of enum
// values.
//
// The traditional C++ approach for storing OR-combinations of enum values is to
// use an int or unsigned int variable. The inconvenience with this approach is
// that there's no type checking at all; any enum value can be OR'd with any
// other enum value and passed on to a function that takes an int or unsigned
// int.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_PropertyHandlerFlags_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_NativeAccessorType_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_RangeWriteBarrierMode_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_JSBuiltinStateFlag_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_62f53 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeKinds {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_GarbageCollectionFlagValues_u8 {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyFlags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyInLiteralFlags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_DependencyGroup_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_63e2 {
    pub mask_: atomic_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateMarkingFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_bca5a {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_Flag_usize {
    pub mask_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseFunctionFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_SerializerFlag_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_Utf8EncodingFlag_i32 {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilderFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_e813d {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckBoundsFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMapsFlags {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_PushTypeFlag_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOrCreateDataFlags {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u8_4d7a8 {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_CallBufferFlag_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_6ef9c {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_UsedField_u32 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_50ada {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_1dcdd {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags_Property_u8 {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_5cdde {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u8_f41f5 {
    pub mask_: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Flags_Flag_u32_2f761 {
    pub mask_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags {
    pub mask_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CalendarFieldsFlags {
    pub mask_: u8,
}

impl Flags_NativeAccessorType_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_RangeWriteBarrierMode_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl CodeKinds {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: atomic_u8::new_u8(0) } }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_Utf8EncodingFlag_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl GetOrCreateDataFlags {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_UsedField_u32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags {
    #[inline]
    pub unsafe fn new() -> Self { Self { mask_: 0 } }
}

impl Flags_PropertyHandlerFlags_i32 {
    #[inline]
    pub unsafe fn new_PropertyHandlerFlags(flag: PropertyHandlerFlags) -> Self { Self { mask_: flag } }
}

impl Flags_NativeAccessorType_i32 {
    #[inline]
    pub unsafe fn new_NativeAccessorType(flag: NativeAccessorType) -> Self { Self { mask_: flag } }
}

impl Flags_RangeWriteBarrierMode_u32 {
    #[inline]
    pub unsafe fn new_RangeWriteBarrierMode(flag: RangeWriteBarrierMode) -> Self { Self { mask_: flag } }
}

impl Flags_JSBuiltinStateFlag_i32 {
    #[inline]
    pub unsafe fn new_JSBuiltinStateFlag(flag: Builtins_JSBuiltinStateFlag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_62f53 {
    #[inline]
    pub unsafe fn new_Flag(flag: CallInterfaceDescriptorData_Flag) -> Self { Self { mask_: flag } }
}

impl CodeKinds {
    #[inline]
    pub unsafe fn new_CodeKindFlag(flag: CodeKindFlag) -> Self { Self { mask_: flag } }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn new_GarbageCollectionFlagValues(flag: CppHeap_GarbageCollectionFlagValues) -> Self {
        Self { mask_: flag }
    }
}

impl DefineKeyedOwnPropertyFlags {
    #[inline]
    pub unsafe fn new(flag: DefineKeyedOwnPropertyFlag) -> Self { Self { mask_: flag } }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn new_DefineKeyedOwnPropertyInLiteralFlag(flag: DefineKeyedOwnPropertyInLiteralFlag) -> Self {
        Self { mask_: flag }
    }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn new_DependencyGroup(flag: DependentCode_DependencyGroup) -> Self { Self { mask_: flag } }
}

impl GCFlags {
    #[inline]
    pub unsafe fn new_GCFlag(flag: GCFlag) -> Self { Self { mask_: flag } }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn new_IsolateExecutionModeFlag(flag: IsolateExecutionModeFlag) -> Self {
        Self { mask_: atomic_u8::new_u8(flag) }
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn new_IsolateMarkingFlag(flag: IsolateMarkingFlag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn new_Flag(flag: JSRegExp_Flag) -> Self { Self { mask_: flag } }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn new_Flag(flag: MemoryChunk_Flag) -> Self { Self { mask_: flag } }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn new_ParseFunctionFlag(flag: ParseFunctionFlag) -> Self { Self { mask_: flag } }
}

impl Flags_SerializerFlag_u32 {
    #[inline]
    pub unsafe fn new_SerializerFlag(flag: Snapshot_SerializerFlag) -> Self { Self { mask_: flag } }
}

impl Flags_Utf8EncodingFlag_i32 {
    #[inline]
    pub unsafe fn new_Utf8EncodingFlag(flag: String__Utf8EncodingFlag) -> Self { Self { mask_: flag } }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn new_BytecodeGraphBuilderFlag(flag: BytecodeGraphBuilderFlag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn new_Flag(flag: CallDescriptor_Flag) -> Self { Self { mask_: flag } }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn new_CheckBoundsFlag(flag: CheckBoundsFlag) -> Self { Self { mask_: flag } }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn new_CheckMapsFlag(flag: CheckMapsFlag) -> Self { Self { mask_: flag } }
}

impl Flags_PushTypeFlag_u32 {
    #[inline]
    pub unsafe fn new_PushTypeFlag(flag: CodeGenerator_PushTypeFlag) -> Self { Self { mask_: flag } }
}

impl GetOrCreateDataFlags {
    #[inline]
    pub unsafe fn new_GetOrCreateDataFlag(flag: GetOrCreateDataFlag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u8_4d7a8 {
    #[inline]
    pub unsafe fn new_Flag(flag: HeapObjectType_Flag) -> Self { Self { mask_: flag } }
}

impl Flags_CallBufferFlag_u32 {
    #[inline]
    pub unsafe fn new_CallBufferFlag(flag: InstructionSelector_CallBufferFlag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_6ef9c {
    #[inline]
    pub unsafe fn new_Flag(flag: JSCallReducer_Flag) -> Self { Self { mask_: flag } }
}

impl Flags_UsedField_u32 {
    #[inline]
    pub unsafe fn new_UsedField(flag: JSFunctionData_UsedField) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_50ada {
    #[inline]
    pub unsafe fn new_Flag(flag: JSNativeContextSpecialization_Flag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_1dcdd {
    #[inline]
    pub unsafe fn new_Flag(flag: JSTypeHintLowering_Flag) -> Self { Self { mask_: flag } }
}

impl base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    #[inline]
    pub unsafe fn new_ComparisonOutcomeFlags(flag: OperationTyper_ComparisonOutcomeFlags) -> Self {
        Self { mask_: flag }
    }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn new_Property(flag: Operator_Property) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u32_5cdde {
    #[inline]
    pub unsafe fn new_Flag(flag: Scheduler_Flag) -> Self { Self { mask_: flag } }
}

impl base_Flags_Flag_u8_f41f5 {
    #[inline]
    pub unsafe fn new_Flag(flag: Typer_Flag) -> Self { Self { mask_: flag } }
}

impl base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    #[inline]
    pub unsafe fn new_ComparisonOutcomeFlags(flag: Typer_Visitor_ComparisonOutcomeFlags) -> Self {
        Self { mask_: flag }
    }
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn new_Flag(flag: ClassRanges_Flag) -> Self { Self { mask_: flag } }
}

impl Flags {
    #[inline]
    pub unsafe fn new_Flag(flag: Flag) -> Self { Self { mask_: flag } }
}

impl CalendarFieldsFlags {
    #[inline]
    pub unsafe fn new_CalendarFieldsFlag(flag: CalendarFieldsFlag) -> Self { Self { mask_: flag } }
}

impl Flags_63e2 {
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn ctor(this: *mut Self, flags: initializer_list_IsolateExecutionModeFlag) {
        *this = Self::new();
        for flag in rt::values(flags.begin(), flags.end()) {
            __atomic_base_u8_1::op_or_assign(&raw mut (*this).mask_.base, flag);
        }
    }
}

impl Flags_PropertyHandlerFlags_i32 {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_JSBuiltinStateFlag_i32 {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_62f53 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl CodeKinds {
    #[inline]
    pub unsafe fn new_i32(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self { Self { mask_: mask } }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn new(mask: i32) -> Self { Self { mask_: mask } }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl GCFlags {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self { Self { mask_: atomic_u8::new_u8(mask) } }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn new_usize(mask: usize) -> Self { Self { mask_: mask } }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags_SerializerFlag_u32 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_Utf8EncodingFlag_i32 {
    #[inline]
    pub unsafe fn new_i32(mask: i32) -> Self { Self { mask_: mask } }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self { Self { mask_: mask } }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags_PushTypeFlag_u32 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl GetOrCreateDataFlags {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u8_4d7a8 {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl Flags_CallBufferFlag_u32 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_6ef9c {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_UsedField_u32 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_50ada {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_1dcdd {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn new_u8(mask: u8) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_5cdde {
    #[inline]
    pub unsafe fn new(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u8_f41f5 {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn new_u32(mask: u32) -> Self { Self { mask_: mask } }
}

impl Flags {
    #[inline]
    pub unsafe fn new_i32(mask: i32) -> Self { Self { mask_: mask } }
}

impl CalendarFieldsFlags {
    #[inline]
    pub unsafe fn new(mask: u8) -> Self { Self { mask_: mask } }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }
}

impl Flags {
    #[inline]
    pub unsafe fn op_eq(self, flags: Self) -> bool { self.mask_ == flags.mask_ }

    #[inline]
    pub unsafe fn op_ne(self, flags: Self) -> bool { !self.op_eq(flags) }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn op_eq(self, flag: CppHeap_GarbageCollectionFlagValues) -> bool { self.mask_ == flag }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn op_eq(self, flag: IsolateMarkingFlag) -> bool { self.mask_ == flag }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn op_eq(self, flag: ParseFunctionFlag) -> bool { self.mask_ == flag }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn op_eq(self, flag: Operator_Property) -> bool { self.mask_ == flag }
}

impl Flags_63e2 {
    // Sets or clears given flag.
    #[inline]
    pub unsafe fn set_IsolateExecutionModeFlag(
        this: *mut Self,
        flag: IsolateExecutionModeFlag,
        value: bool,
    ) -> *mut Self {
        Self::set(this, &mut Self::new_IsolateExecutionModeFlag(flag), value)
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn set(this: *mut Self, flag: IsolateMarkingFlag, value: bool) -> *mut Self {
        Self::set_IsolateMarkingFlags_ref(this, &Self::new_IsolateMarkingFlag(flag), value)
    }
}

impl Flags {
    #[inline]
    pub unsafe fn set(this: *mut Self, flag: Flag, value: bool) -> *mut Self {
        Self::set_Flags_ref(this, &Self::new_Flag(flag), value)
    }
}

impl Flags_63e2 {
    // Sets or clears given flags.
    #[inline]
    pub unsafe fn set(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::op_or_assign(this, flags);
        }
        {
            let mut t_1 = rt::room!(Self);
            Self::op_not(&raw mut t_1, flags);
            Self::op_and_assign(this, &raw mut t_1)
        }
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn set_IsolateMarkingFlags_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::op_or_assign(this, *flags);
        }
        Self::op_and_assign(this, (*flags).op_not())
    }
}

impl Flags {
    #[inline]
    pub unsafe fn set_Flags_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::op_or_assign_Flags_ref(this, *flags);
        }
        Self::op_and_assign(this, (*flags).op_not())
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn contains(self, flags: Self) -> bool { (self.mask_ & flags.mask_) == flags.mask_ }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self {
        op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref(*this, flags.op_not())
    }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn without(this: *const Self, flags: Self) -> Self {
        op_and_CheckBoundsFlags_ref_CheckBoundsFlags_ref(*this, flags.op_not())
    }
}

#[inline]
pub unsafe fn hash_value_CheckBoundsFlags(flags: CheckBoundsFlags) -> usize { flags.mask_ as usize }

#[inline]
pub unsafe fn hash_value(flags: CheckMapsFlags) -> usize { flags.mask_ as usize }

#[inline]
pub unsafe fn hash_value_Flags_Flag_u32(flags: base_Flags_Flag_u32_e813d) -> usize { flags.mask_ as usize }

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl GCFlags {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: *const Self) -> *mut Self {
        __atomic_base_u8_1::op_and_assign(
            &raw mut (*this).mask_.base,
            __atomic_base_u8_0::to_u8(&raw const (*flags).mask_.base.base),
        );
        this
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

impl Flags {
    #[inline]
    pub unsafe fn op_and_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ &= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_and_Flags_JSBuiltinStateFlag_i32_ref_Flags_JSBuilti(
    flags1: Flags_JSBuiltinStateFlag_i32,
    flags2: Flags_JSBuiltinStateFlag_i32,
) -> Flags_JSBuiltinStateFlag_i32 {
    Flags_JSBuiltinStateFlag_i32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_CallBufferFlag_u32_ref_Flags_CallBufferFl(
    flags1: Flags_CallBufferFlag_u32,
    flags2: Flags_CallBufferFlag_u32,
) -> Flags_CallBufferFlag_u32 {
    Flags_CallBufferFlag_u32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_GCFlags_ref_GCFlags_ref(flags1: GCFlags, flags2: GCFlags) -> GCFlags {
    GCFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_dd290(
    flags1: base_Flags_Flag_u32_1dcdd,
    flags2: base_Flags_Flag_u32_1dcdd,
) -> base_Flags_Flag_u32_1dcdd {
    base_Flags_Flag_u32_1dcdd::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u8_ref_Flags_Flag_u8_ref_877c8(
    flags1: base_Flags_Flag_u8_f41f5,
    flags2: base_Flags_Flag_u8_f41f5,
) -> base_Flags_Flag_u8_f41f5 {
    base_Flags_Flag_u8_f41f5::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Flags_Comp_27587(
    flags1: base_Flags_ComparisonOutcomeFlags_u32_7b7e4,
    flags2: base_Flags_ComparisonOutcomeFlags_u32_7b7e4,
) -> base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    base_Flags_ComparisonOutcomeFlags_u32_7b7e4::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_Property_u8_ref_Flags_Property_u8_ref(
    flags1: Flags_Property_u8,
    flags2: Flags_Property_u8,
) -> Flags_Property_u8 {
    Flags_Property_u8::new_u8(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_c1a6d(
    flags1: base_Flags_Flag_u32_2f761,
    flags2: base_Flags_Flag_u32_2f761,
) -> base_Flags_Flag_u32_2f761 {
    base_Flags_Flag_u32_2f761::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_DependencyGroup_u32_ref(
    flags1: Flags_DependencyGroup_u32,
    flags2: Flags_DependencyGroup_u32,
) -> Flags_DependencyGroup_u32 {
    Flags_DependencyGroup_u32::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlags_r(
    flags1: GetOrCreateDataFlags,
    flags2: GetOrCreateDataFlags,
) -> GetOrCreateDataFlags {
    GetOrCreateDataFlags::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_05e17(
    flags1: base_Flags_Flag_u32_62f53,
    flags2: base_Flags_Flag_u32_62f53,
) -> base_Flags_Flag_u32_62f53 {
    base_Flags_Flag_u32_62f53::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_DefineKeyedOwnPropertyInLiteralFlags_ref_Define_9d529(
    flags1: DefineKeyedOwnPropertyInLiteralFlags,
    flags2: DefineKeyedOwnPropertyInLiteralFlags,
) -> DefineKeyedOwnPropertyInLiteralFlags {
    DefineKeyedOwnPropertyInLiteralFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_fcc22(
    flags1: base_Flags_Flag_u32_5cdde,
    flags2: base_Flags_Flag_u32_5cdde,
) -> base_Flags_Flag_u32_5cdde {
    base_Flags_Flag_u32_5cdde::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_CheckBoundsFlags_ref_CheckBoundsFlags_ref(
    flags1: CheckBoundsFlags,
    flags2: CheckBoundsFlags,
) -> CheckBoundsFlags {
    CheckBoundsFlags::new_u8(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_SerializerFlag_u32_ref_Flags_SerializerFl(
    flags1: Flags_SerializerFlag_u32,
    flags2: Flags_SerializerFlag_u32,
) -> Flags_SerializerFlag_u32 {
    Flags_SerializerFlag_u32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_ref(flags1: Flags, flags2: Flags) -> Flags { Flags::new_i32(flags1.mask_ & flags2.mask_) }

#[inline]
pub unsafe fn op_and_Flags_UsedField_u32_ref_Flags_UsedField_u32_ref(
    flags1: Flags_UsedField_u32,
    flags2: Flags_UsedField_u32,
) -> Flags_UsedField_u32 {
    Flags_UsedField_u32::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_PropertyHandlerFlags_i32_ref_Flags_Proper(
    flags1: Flags_PropertyHandlerFlags_i32,
    flags2: Flags_PropertyHandlerFlags_i32,
) -> Flags_PropertyHandlerFlags_i32 {
    Flags_PropertyHandlerFlags_i32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_CodeKinds_ref_CodeKinds_ref(flags1: CodeKinds, flags2: CodeKinds) -> CodeKinds {
    CodeKinds::new_i32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_GarbageCollectionFlagValues_u8_ref_Flags_(
    flags1: Flags_GarbageCollectionFlagValues_u8,
    flags2: Flags_GarbageCollectionFlagValues_u8,
) -> Flags_GarbageCollectionFlagValues_u8 {
    Flags_GarbageCollectionFlagValues_u8::new_u8(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_ParseFunctionFlags_ref_ParseFunctionFlags_ref(
    flags1: ParseFunctionFlags,
    flags2: ParseFunctionFlags,
) -> ParseFunctionFlags {
    ParseFunctionFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_CheckMapsFlags_ref_CheckMapsFlags_ref(
    flags1: CheckMapsFlags,
    flags2: CheckMapsFlags,
) -> CheckMapsFlags {
    CheckMapsFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Flags_Comp_70910(
    flags1: base_Flags_ComparisonOutcomeFlags_u32_40f5b,
    flags2: base_Flags_ComparisonOutcomeFlags_u32_40f5b,
) -> base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    base_Flags_ComparisonOutcomeFlags_u32_40f5b::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref(
    flags1: Flags_Flag_usize,
    flags2: Flags_Flag_usize,
) -> Flags_Flag_usize {
    Flags_Flag_usize::new_usize(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_d9d9e(
    flags1: base_Flags_Flag_u32_e813d,
    flags2: base_Flags_Flag_u32_e813d,
) -> base_Flags_Flag_u32_e813d {
    base_Flags_Flag_u32_e813d::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_4bca2(
    flags1: base_Flags_Flag_u32_6ef9c,
    flags2: base_Flags_Flag_u32_6ef9c,
) -> base_Flags_Flag_u32_6ef9c {
    base_Flags_Flag_u32_6ef9c::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u8_ref_Flags_Flag_u8_ref_b7654(
    flags1: base_Flags_Flag_u8_4d7a8,
    flags2: base_Flags_Flag_u8_4d7a8,
) -> base_Flags_Flag_u8_4d7a8 {
    base_Flags_Flag_u8_4d7a8::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_BytecodeGraphBuilderFlags_ref_BytecodeGraphBuil_0fbce(
    flags1: BytecodeGraphBuilderFlags,
    flags2: BytecodeGraphBuilderFlags,
) -> BytecodeGraphBuilderFlags {
    BytecodeGraphBuilderFlags::new_u8(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_IsolateMarkingFlags_ref(
    flags1: IsolateMarkingFlags,
    flags2: IsolateMarkingFlags,
) -> IsolateMarkingFlags {
    IsolateMarkingFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_50e5e(
    flags1: base_Flags_Flag_u32_50ada,
    flags2: base_Flags_Flag_u32_50ada,
) -> base_Flags_Flag_u32_50ada {
    base_Flags_Flag_u32_50ada::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b9f6c(
    flags1: base_Flags_Flag_u32_bca5a,
    flags2: base_Flags_Flag_u32_bca5a,
) -> base_Flags_Flag_u32_bca5a {
    base_Flags_Flag_u32_bca5a::new_u32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_CalendarFieldsFlags_ref_CalendarFieldsFlags_ref(
    flags1: CalendarFieldsFlags,
    flags2: CalendarFieldsFlags,
) -> CalendarFieldsFlags {
    CalendarFieldsFlags::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_Utf8EncodingFlag_i32_ref_Flags_Utf8Encodi(
    flags1: Flags_Utf8EncodingFlag_i32,
    flags2: Flags_Utf8EncodingFlag_i32,
) -> Flags_Utf8EncodingFlag_i32 {
    Flags_Utf8EncodingFlag_i32::new_i32(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_PushTypeFlag_u32_ref_Flags_PushTypeFlag_u(
    flags1: Flags_PushTypeFlag_u32,
    flags2: Flags_PushTypeFlag_u32,
) -> Flags_PushTypeFlag_u32 {
    Flags_PushTypeFlag_u32::new(flags1.mask_ & flags2.mask_)
}

#[inline]
pub unsafe fn op_and_Flags_JSBuiltinStateFlag_i32_ref_JSBuiltinState(
    flags: Flags_JSBuiltinStateFlag_i32,
    flag: Builtins_JSBuiltinStateFlag,
) -> Flags_JSBuiltinStateFlag_i32 {
    op_and_Flags_JSBuiltinStateFlag_i32_ref_Flags_JSBuilti(
        flags,
        Flags_JSBuiltinStateFlag_i32::new_JSBuiltinStateFlag(flag),
    )
}

#[inline]
pub unsafe fn op_and_Flags_CallBufferFlag_u32_ref_CallBufferFlag(
    flags: Flags_CallBufferFlag_u32,
    flag: InstructionSelector_CallBufferFlag,
) -> Flags_CallBufferFlag_u32 {
    op_and_Flags_CallBufferFlag_u32_ref_Flags_CallBufferFl(flags, Flags_CallBufferFlag_u32::new_CallBufferFlag(flag))
}

#[inline]
pub unsafe fn op_and_GCFlags_ref_GCFlag(flags: GCFlags, flag: GCFlag) -> GCFlags {
    op_and_GCFlags_ref_GCFlags_ref(flags, GCFlags::new_GCFlag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_de0a5(
    flags: base_Flags_Flag_u32_1dcdd,
    flag: JSTypeHintLowering_Flag,
) -> base_Flags_Flag_u32_1dcdd {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_dd290(flags, base_Flags_Flag_u32_1dcdd::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u8_ref_Flag_f58b9(
    flags: base_Flags_Flag_u8_f41f5,
    flag: Typer_Flag,
) -> base_Flags_Flag_u8_f41f5 {
    base_op_and_Flags_Flag_u8_ref_Flags_Flag_u8_ref_877c8(flags, base_Flags_Flag_u8_f41f5::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Comparison_673cc(
    flags: base_Flags_ComparisonOutcomeFlags_u32_7b7e4,
    flag: OperationTyper_ComparisonOutcomeFlags,
) -> base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Flags_Comp_27587(
        flags,
        base_Flags_ComparisonOutcomeFlags_u32_7b7e4::new_ComparisonOutcomeFlags(flag),
    )
}

#[inline]
pub unsafe fn op_and_Flags_Property_u8_ref_Property(
    flags: Flags_Property_u8,
    flag: Operator_Property,
) -> Flags_Property_u8 {
    op_and_Flags_Property_u8_ref_Flags_Property_u8_ref(flags, Flags_Property_u8::new_Property(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_4c8d7(
    flags: base_Flags_Flag_u32_2f761,
    flag: ClassRanges_Flag,
) -> base_Flags_Flag_u32_2f761 {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_c1a6d(flags, base_Flags_Flag_u32_2f761::new_Flag(flag))
}

#[inline]
pub unsafe fn op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(
    flags: GetOrCreateDataFlags,
    flag: GetOrCreateDataFlag,
) -> GetOrCreateDataFlags {
    op_and_GetOrCreateDataFlags_ref_GetOrCreateDataFlags_r(flags, GetOrCreateDataFlags::new_GetOrCreateDataFlag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_4b859(
    flags: base_Flags_Flag_u32_62f53,
    flag: CallInterfaceDescriptorData_Flag,
) -> base_Flags_Flag_u32_62f53 {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_05e17(flags, base_Flags_Flag_u32_62f53::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_DefineKeyedOwnPropertyInLiteralFlags_ref_Define_c341b(
    flags: DefineKeyedOwnPropertyInLiteralFlags,
    flag: DefineKeyedOwnPropertyInLiteralFlag,
) -> DefineKeyedOwnPropertyInLiteralFlags {
    base_op_and_DefineKeyedOwnPropertyInLiteralFlags_ref_Define_9d529(
        flags,
        DefineKeyedOwnPropertyInLiteralFlags::new_DefineKeyedOwnPropertyInLiteralFlag(flag),
    )
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_9df99(
    flags: base_Flags_Flag_u32_5cdde,
    flag: Scheduler_Flag,
) -> base_Flags_Flag_u32_5cdde {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_fcc22(flags, base_Flags_Flag_u32_5cdde::new_Flag(flag))
}

#[inline]
pub unsafe fn op_and_CheckBoundsFlags_ref_CheckBoundsFlag(
    flags: CheckBoundsFlags,
    flag: CheckBoundsFlag,
) -> CheckBoundsFlags {
    op_and_CheckBoundsFlags_ref_CheckBoundsFlags_ref(flags, CheckBoundsFlags::new_CheckBoundsFlag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_SerializerFlag_u32_ref_SerializerFlag(
    flags: Flags_SerializerFlag_u32,
    flag: Snapshot_SerializerFlag,
) -> Flags_SerializerFlag_u32 {
    op_and_Flags_SerializerFlag_u32_ref_Flags_SerializerFl(flags, Flags_SerializerFlag_u32::new_SerializerFlag(flag))
}

#[inline]
pub unsafe fn op_and(flags: Flags, flag: Flag) -> Flags { op_and_Flags_ref(flags, Flags::new_Flag(flag)) }

#[inline]
pub unsafe fn op_and_Flags_UsedField_u32_ref_UsedField(
    flags: Flags_UsedField_u32,
    flag: JSFunctionData_UsedField,
) -> Flags_UsedField_u32 {
    op_and_Flags_UsedField_u32_ref_Flags_UsedField_u32_ref(flags, Flags_UsedField_u32::new_UsedField(flag))
}

#[inline]
pub unsafe fn op_and_Flags_PropertyHandlerFlags_i32_ref_PropertyHand(
    flags: Flags_PropertyHandlerFlags_i32,
    flag: PropertyHandlerFlags,
) -> Flags_PropertyHandlerFlags_i32 {
    op_and_Flags_PropertyHandlerFlags_i32_ref_Flags_Proper(
        flags,
        Flags_PropertyHandlerFlags_i32::new_PropertyHandlerFlags(flag),
    )
}

#[inline]
pub unsafe fn op_and_CodeKinds_ref_CodeKindFlag(flags: CodeKinds, flag: CodeKindFlag) -> CodeKinds {
    op_and_CodeKinds_ref_CodeKinds_ref(flags, CodeKinds::new_CodeKindFlag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_GarbageCollectionFlagValues_u8_ref_Garbag(
    flags: Flags_GarbageCollectionFlagValues_u8,
    flag: CppHeap_GarbageCollectionFlagValues,
) -> Flags_GarbageCollectionFlagValues_u8 {
    op_and_Flags_GarbageCollectionFlagValues_u8_ref_Flags_(
        flags,
        Flags_GarbageCollectionFlagValues_u8::new_GarbageCollectionFlagValues(flag),
    )
}

#[inline]
pub unsafe fn op_and_ParseFunctionFlags_ref_ParseFunctionFlag(
    flags: ParseFunctionFlags,
    flag: ParseFunctionFlag,
) -> ParseFunctionFlags {
    op_and_ParseFunctionFlags_ref_ParseFunctionFlags_ref(flags, ParseFunctionFlags::new_ParseFunctionFlag(flag))
}

#[inline]
pub unsafe fn op_and_CheckMapsFlags_ref_CheckMapsFlag(flags: CheckMapsFlags, flag: CheckMapsFlag) -> CheckMapsFlags {
    op_and_CheckMapsFlags_ref_CheckMapsFlags_ref(flags, CheckMapsFlags::new_CheckMapsFlag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Comparison_15165(
    flags: base_Flags_ComparisonOutcomeFlags_u32_40f5b,
    flag: Typer_Visitor_ComparisonOutcomeFlags,
) -> base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    base_op_and_Flags_ComparisonOutcomeFlags_u32_ref_Flags_Comp_70910(
        flags,
        base_Flags_ComparisonOutcomeFlags_u32_40f5b::new_ComparisonOutcomeFlags(flag),
    )
}

#[inline]
pub unsafe fn op_and_Flags_Flag_usize_ref_Flag(flags: Flags_Flag_usize, flag: MemoryChunk_Flag) -> Flags_Flag_usize {
    op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref(flags, Flags_Flag_usize::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(
    flags: base_Flags_Flag_u32_e813d,
    flag: CallDescriptor_Flag,
) -> base_Flags_Flag_u32_e813d {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_d9d9e(flags, base_Flags_Flag_u32_e813d::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_d103b(
    flags: base_Flags_Flag_u32_6ef9c,
    flag: JSCallReducer_Flag,
) -> base_Flags_Flag_u32_6ef9c {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_4bca2(flags, base_Flags_Flag_u32_6ef9c::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u8_ref_Flag_d2636(
    flags: base_Flags_Flag_u8_4d7a8,
    flag: HeapObjectType_Flag,
) -> base_Flags_Flag_u8_4d7a8 {
    base_op_and_Flags_Flag_u8_ref_Flags_Flag_u8_ref_b7654(flags, base_Flags_Flag_u8_4d7a8::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_BytecodeGraphBuilderFlags_ref_BytecodeGraphBuil_665eb(
    flags: BytecodeGraphBuilderFlags,
    flag: BytecodeGraphBuilderFlag,
) -> BytecodeGraphBuilderFlags {
    base_op_and_BytecodeGraphBuilderFlags_ref_BytecodeGraphBuil_0fbce(
        flags,
        BytecodeGraphBuilderFlags::new_BytecodeGraphBuilderFlag(flag),
    )
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_52f7e(
    flags: base_Flags_Flag_u32_50ada,
    flag: JSNativeContextSpecialization_Flag,
) -> base_Flags_Flag_u32_50ada {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_50e5e(flags, base_Flags_Flag_u32_50ada::new_Flag(flag))
}

#[inline]
pub unsafe fn base_op_and_Flags_Flag_u32_ref_Flag_013a6(
    flags: base_Flags_Flag_u32_bca5a,
    flag: JSRegExp_Flag,
) -> base_Flags_Flag_u32_bca5a {
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_b9f6c(flags, base_Flags_Flag_u32_bca5a::new_Flag(flag))
}

#[inline]
pub unsafe fn op_and_CalendarFieldsFlags_ref_CalendarFieldsFlag(
    flags: CalendarFieldsFlags,
    flag: CalendarFieldsFlag,
) -> CalendarFieldsFlags {
    op_and_CalendarFieldsFlags_ref_CalendarFieldsFlags_ref(flags, CalendarFieldsFlags::new_CalendarFieldsFlag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_Utf8EncodingFlag_i32_ref_Utf8EncodingFlag(
    flags: Flags_Utf8EncodingFlag_i32,
    flag: String__Utf8EncodingFlag,
) -> Flags_Utf8EncodingFlag_i32 {
    op_and_Flags_Utf8EncodingFlag_i32_ref_Flags_Utf8Encodi(
        flags,
        Flags_Utf8EncodingFlag_i32::new_Utf8EncodingFlag(flag),
    )
}

#[inline]
pub unsafe fn op_and_Flags_PushTypeFlag_u32_ref_PushTypeFlag(
    flags: Flags_PushTypeFlag_u32,
    flag: CodeGenerator_PushTypeFlag,
) -> Flags_PushTypeFlag_u32 {
    op_and_Flags_PushTypeFlag_u32_ref_Flags_PushTypeFlag_u(flags, Flags_PushTypeFlag_u32::new_PushTypeFlag(flag))
}

#[inline]
pub unsafe fn op_and_Flags_63e2_ref_Flags_63e2_ref(
    ret: *mut Flags_63e2,
    flags1: *const Flags_63e2,
    flags2: *const Flags_63e2,
) {
    *ret = Flags_63e2::new_u8(
        __atomic_base_u8_0::to_u8(&raw const (*flags1).mask_.base.base)
            & __atomic_base_u8_0::to_u8(&raw const (*flags2).mask_.base.base),
    );
}

#[inline]
pub unsafe fn op_and_Flags_63e2_ref_IsolateExecutionModeFlag(
    ret: *mut Flags_63e2,
    flags: *const Flags_63e2,
    flag: IsolateExecutionModeFlag,
) {
    op_and_Flags_63e2_ref_Flags_63e2_ref(ret, flags, &mut Flags_63e2::new_IsolateExecutionModeFlag(flag));
}

impl Flags_NativeAccessorType_i32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: NativeAccessorType) -> *mut Self {
        Self::op_or_assign_Flags_NativeAccessorType_i32_ref(this, Self::new_NativeAccessorType(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_NativeAccessorType_i32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_RangeWriteBarrierMode_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: RangeWriteBarrierMode) -> *mut Self {
        Self::op_or_assign_Flags_RangeWriteBarrierMode_u32_ref(this, Self::new_RangeWriteBarrierMode(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_RangeWriteBarrierMode_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl CodeKinds {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CodeKindFlag) -> *mut Self {
        Self::op_or_assign_CodeKinds_ref(this, Self::new_CodeKindFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_CodeKinds_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CppHeap_GarbageCollectionFlagValues) -> *mut Self {
        Self::op_or_assign_Flags_GarbageCollectionFlagValues_u8_ref(this, Self::new_GarbageCollectionFlagValues(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_GarbageCollectionFlagValues_u8_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl DefineKeyedOwnPropertyFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: DefineKeyedOwnPropertyFlag) -> *mut Self {
        Self::op_or_assign_DefineKeyedOwnPropertyFlags_ref(this, Self::new(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_DefineKeyedOwnPropertyFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: DefineKeyedOwnPropertyInLiteralFlag) -> *mut Self {
        Self::op_or_assign_DefineKeyedOwnPropertyInLiteralFlags_ref(
            this,
            Self::new_DefineKeyedOwnPropertyInLiteralFlag(flag),
        )
    }

    #[inline]
    pub unsafe fn op_or_assign_DefineKeyedOwnPropertyInLiteralFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: DependentCode_DependencyGroup) -> *mut Self {
        Self::op_or_assign_Flags_DependencyGroup_u32_ref(this, Self::new_DependencyGroup(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_DependencyGroup_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl GCFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: GCFlag) -> *mut Self {
        Self::op_or_assign_GCFlags_ref(this, Self::new_GCFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_GCFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flags: *const Self) -> *mut Self {
        __atomic_base_u8_1::op_or_assign(
            &raw mut (*this).mask_.base,
            __atomic_base_u8_0::to_u8(&raw const (*flags).mask_.base.base),
        );
        this
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: MemoryChunk_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_usize_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_usize_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: ParseFunctionFlag) -> *mut Self {
        Self::op_or_assign_ParseFunctionFlags_ref(this, Self::new_ParseFunctionFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_ParseFunctionFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_SerializerFlag_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Snapshot_SerializerFlag) -> *mut Self {
        Self::op_or_assign_Flags_SerializerFlag_u32_ref(this, Self::new_SerializerFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_SerializerFlag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_Utf8EncodingFlag_i32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: String__Utf8EncodingFlag) -> *mut Self {
        Self::op_or_assign_Flags_Utf8EncodingFlag_i32_ref(this, Self::new_Utf8EncodingFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Utf8EncodingFlag_i32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: BytecodeGraphBuilderFlag) -> *mut Self {
        Self::op_or_assign_BytecodeGraphBuilderFlags_ref(this, Self::new_BytecodeGraphBuilderFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_BytecodeGraphBuilderFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CallDescriptor_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: CheckBoundsFlag) -> *mut Self {
        Self::op_or_assign_CheckBoundsFlags_ref(this, Self::new_CheckBoundsFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_CheckBoundsFlags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u8_4d7a8 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: HeapObjectType_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u8_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u8_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_CallBufferFlag_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: InstructionSelector_CallBufferFlag) -> *mut Self {
        Self::op_or_assign_Flags_CallBufferFlag_u32_ref(this, Self::new_CallBufferFlag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_CallBufferFlag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u32_6ef9c {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: JSCallReducer_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_UsedField_u32 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: JSFunctionData_UsedField) -> *mut Self {
        Self::op_or_assign_Flags_UsedField_u32_ref(this, Self::new_UsedField(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_UsedField_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u32_50ada {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: JSNativeContextSpecialization_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: OperationTyper_ComparisonOutcomeFlags) -> *mut Self {
        Self::op_or_assign_Flags_ComparisonOutcomeFlags_u32_ref(this, Self::new_ComparisonOutcomeFlags(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_ComparisonOutcomeFlags_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Operator_Property) -> *mut Self {
        Self::op_or_assign_Flags_Property_u8_ref(this, Self::new_Property(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Property_u8_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u8_f41f5 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Typer_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u8_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u8_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Typer_Visitor_ComparisonOutcomeFlags) -> *mut Self {
        Self::op_or_assign_Flags_ComparisonOutcomeFlags_u32_ref(this, Self::new_ComparisonOutcomeFlags(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_ComparisonOutcomeFlags_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: ClassRanges_Flag) -> *mut Self {
        Self::op_or_assign_Flags_Flag_u32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_Flag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

impl Flags {
    #[inline]
    pub unsafe fn op_or_assign(this: *mut Self, flag: Flag) -> *mut Self {
        Self::op_or_assign_Flags_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_or_assign_Flags_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ |= flags.mask_;
        this
    }
}

#[inline]
pub unsafe fn op_or_Flags_Property_u8_ref_Flags_Property_u8_ref(
    flags1: Flags_Property_u8,
    flags2: Flags_Property_u8,
) -> Flags_Property_u8 {
    Flags_Property_u8::new_u8(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlags_r(
    flags1: GetOrCreateDataFlags,
    flags2: GetOrCreateDataFlags,
) -> GetOrCreateDataFlags {
    GetOrCreateDataFlags::new_u32(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_CheckBoundsFlags_ref_CheckBoundsFlags_ref(
    flags1: CheckBoundsFlags,
    flags2: CheckBoundsFlags,
) -> CheckBoundsFlags {
    CheckBoundsFlags::new_u8(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_CheckMapsFlags_ref_CheckMapsFlags_ref(
    flags1: CheckMapsFlags,
    flags2: CheckMapsFlags,
) -> CheckMapsFlags {
    CheckMapsFlags::new(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Flags_ComparisonOutcomeFlags_u32_ref(
    flags1: base_Flags_ComparisonOutcomeFlags_u32_40f5b,
    flags2: base_Flags_ComparisonOutcomeFlags_u32_40f5b,
) -> base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    base_Flags_ComparisonOutcomeFlags_u32_40f5b::new_u32(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref(
    flags1: Flags_Flag_usize,
    flags2: Flags_Flag_usize,
) -> Flags_Flag_usize {
    Flags_Flag_usize::new_usize(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_IsolateMarkingFlags_ref_IsolateMarkingFlags_ref(
    flags1: IsolateMarkingFlags,
    flags2: IsolateMarkingFlags,
) -> IsolateMarkingFlags {
    IsolateMarkingFlags::new(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Flags_Flag_u32_ref(
    flags1: base_Flags_Flag_u32_bca5a,
    flags2: base_Flags_Flag_u32_bca5a,
) -> base_Flags_Flag_u32_bca5a {
    base_Flags_Flag_u32_bca5a::new_u32(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_CalendarFieldsFlags_ref_CalendarFieldsFlags_ref(
    flags1: CalendarFieldsFlags,
    flags2: CalendarFieldsFlags,
) -> CalendarFieldsFlags {
    CalendarFieldsFlags::new(flags1.mask_ | flags2.mask_)
}

#[inline]
pub unsafe fn op_or_Flags_Property_u8_ref_Property(
    flags: Flags_Property_u8,
    flag: Operator_Property,
) -> Flags_Property_u8 {
    op_or_Flags_Property_u8_ref_Flags_Property_u8_ref(flags, Flags_Property_u8::new_Property(flag))
}

#[inline]
pub unsafe fn op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlag(
    flags: GetOrCreateDataFlags,
    flag: GetOrCreateDataFlag,
) -> GetOrCreateDataFlags {
    op_or_GetOrCreateDataFlags_ref_GetOrCreateDataFlags_r(flags, GetOrCreateDataFlags::new_GetOrCreateDataFlag(flag))
}

#[inline]
pub unsafe fn op_or_CheckBoundsFlags_ref_CheckBoundsFlag(
    flags: CheckBoundsFlags,
    flag: CheckBoundsFlag,
) -> CheckBoundsFlags {
    op_or_CheckBoundsFlags_ref_CheckBoundsFlags_ref(flags, CheckBoundsFlags::new_CheckBoundsFlag(flag))
}

#[inline]
pub unsafe fn op_or_CheckMapsFlags_ref_CheckMapsFlag(flags: CheckMapsFlags, flag: CheckMapsFlag) -> CheckMapsFlags {
    op_or_CheckMapsFlags_ref_CheckMapsFlags_ref(flags, CheckMapsFlags::new_CheckMapsFlag(flag))
}

#[inline]
pub unsafe fn op_or_Flags_Flag_usize_ref_Flag(flags: Flags_Flag_usize, flag: MemoryChunk_Flag) -> Flags_Flag_usize {
    op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref(flags, Flags_Flag_usize::new_Flag(flag))
}

#[inline]
pub unsafe fn op_or_IsolateMarkingFlags_ref_IsolateMarkingFlag(
    flags: IsolateMarkingFlags,
    flag: IsolateMarkingFlag,
) -> IsolateMarkingFlags {
    op_or_IsolateMarkingFlags_ref_IsolateMarkingFlags_ref(flags, IsolateMarkingFlags::new_IsolateMarkingFlag(flag))
}

#[inline]
pub unsafe fn op_or(flags: base_Flags_Flag_u32_bca5a, flag: JSRegExp_Flag) -> base_Flags_Flag_u32_bca5a {
    op_or_Flags_Flag_u32_ref(flags, base_Flags_Flag_u32_bca5a::new_Flag(flag))
}

#[inline]
pub unsafe fn op_or_CalendarFieldsFlags_ref_CalendarFieldsFlag(
    flags: CalendarFieldsFlags,
    flag: CalendarFieldsFlag,
) -> CalendarFieldsFlags {
    op_or_CalendarFieldsFlags_ref_CalendarFieldsFlags_ref(flags, CalendarFieldsFlags::new_CalendarFieldsFlag(flag))
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn op_xor_assign(this: *mut Self, flag: ClassRanges_Flag) -> *mut Self {
        Self::op_xor_assign_Flags_Flag_u32_ref(this, Self::new_Flag(flag))
    }

    #[inline]
    pub unsafe fn op_xor_assign_Flags_Flag_u32_ref(this: *mut Self, flags: Self) -> *mut Self {
        (*this).mask_ ^= flags.mask_;
        this
    }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_u32(!self.mask_) }
}

impl GCFlags {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn op_not(ret: *mut Self, this: *const Self) {
        *ret = Self::new_u8(!__atomic_base_u8_0::to_u8(&raw const (*this).mask_.base.base));
    }
}

impl IsolateMarkingFlags {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_usize(!self.mask_) }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new(!self.mask_) }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_u8(!self.mask_) }
}

impl Flags {
    #[inline]
    pub unsafe fn op_not(self) -> Self { Self::new_i32(!self.mask_) }
}

impl Flags_PropertyHandlerFlags_i32 {
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_NativeAccessorType_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_RangeWriteBarrierMode_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_JSBuiltinStateFlag_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl base_Flags_Flag_u32_62f53 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl CodeKinds {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_GarbageCollectionFlagValues_u8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl DefineKeyedOwnPropertyFlags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl DefineKeyedOwnPropertyInLiteralFlags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl Flags_DependencyGroup_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl GCFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_63e2 {
    #[inline]
    pub unsafe fn to_u8(this: *const Self) -> u8 { __atomic_base_u8_0::to_u8(&raw const (*this).mask_.base.base) }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_Flag_usize {
    #[inline]
    pub unsafe fn to_usize(self) -> usize { self.mask_ }
}

impl ParseFunctionFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_SerializerFlag_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_Utf8EncodingFlag_i32 {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl BytecodeGraphBuilderFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl base_Flags_Flag_u32_e813d {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_PushTypeFlag_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl GetOrCreateDataFlags {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_Flag_u8_4d7a8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_CallBufferFlag_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_Flag_u32_6ef9c {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_UsedField_u32 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_ComparisonOutcomeFlags_u32_7b7e4 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl base_Flags_Flag_u32_5cdde {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_Flag_u8_f41f5 {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl base_Flags_ComparisonOutcomeFlags_u32_40f5b {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl base_Flags_Flag_u32_2f761 {
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.mask_ }
}

impl Flags {
    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.mask_ }
}

impl CalendarFieldsFlags {
    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.mask_ }
}

impl Flags_PropertyHandlerFlags_i32 {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl Flags_JSBuiltinStateFlag_i32 {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl base_Flags_Flag_u32_62f53 {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl base_Flags_Flag_u32_bca5a {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl CheckBoundsFlags {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl CheckMapsFlags {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl base_Flags_Flag_u32_6ef9c {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl base_Flags_Flag_u32_50ada {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl base_Flags_Flag_u32_1dcdd {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}

impl Flags_Property_u8 {
    #[inline]
    pub unsafe fn op_lnot(self) -> bool { self.mask_ == 0 }
}
