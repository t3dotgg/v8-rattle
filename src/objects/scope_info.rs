// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/scope-info-inl.h, src/objects/scope-info.cc, src/objects/scope-info.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::map;
use crate::lib::atomic::{AtomicBaseFalse, AtomicScopeInfoFlags, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::SetAstModuleRequest;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::utility::{make_pair, pair};
use crate::src::ast::modules::{Make, SourceTextModuleDescriptor};
use crate::src::ast::scopes::{Create, Scope};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15,
    BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24,
    BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29,
    BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_9,
    BIT_FIELD_SIZE_1, BitField,
};
use crate::src::base::hashing::hash_combine_i32;
use crate::src::base::logging::{check, unreachable};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, InitializationFlag, IsStaticFlag, LANGUAGE_MODE_SIZE, LanguageMode, MAX_INT,
    MaybeAssignedFlag, MinimumCapacity, NO_SOURCE_POSITION, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag,
    RelaxedStoreTag, SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE, ScopeType, TAGGED_SIZE, VariableAllocationInfo,
    VariableLocation, VariableMode, is_sloppy,
};
use crate::src::compiler::operator::OpShl;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleString, Handle_2, indirect_handle_with_isolate,
    indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::heap_object;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::function_kind::{FunctionKind, is_default_constructor};
use crate::src::objects::hash_table::{HashTable, MAX_CAPACITY, NameToIndexHashTable, NameToIndexShape};
use crate::src::objects::heap_object::{
    HeapObject, is_dependent_code, is_name_to_index_hash_table, is_oddball, is_scope_info, is_string,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_source_text_module_info};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_internalized_string, src::objects::heap_object::is_internalized_string_heap_object,
    src::objects::heap_object::is_string_heap_object,
};

#[inline]
pub unsafe fn print_scope_type(os: Ptr<ostream>, type_: ScopeType) -> Ptr<ostream> { print_str(os, to_string(type_)) }

rt::forward!(Ptr<ostream> as OpShl<ScopeType>: op_shl(os: Self, type_: ScopeType) -> Self = print_scope_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableLookupResult {
    pub context_index: u32,
    pub slot_index: i32,
    /// repl_mode flag is needed to disable inlining of 'const' variables in REPL
    /// mode.
    pub is_repl_mode: bool,
    pub is_static_flag: IsStaticFlag,
    pub mode: VariableMode,
    pub init_flag: InitializationFlag,
    pub maybe_assigned_flag: MaybeAssignedFlag,
    pub initializer_position: i32,
}

/// Layout of the function_variable_info / module_variables sections of the
/// ScopeInfo tail (see the layout comment at the end of the class).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionVariableInfo {
    pub name: TaggedMember<Object>,
    pub context_or_stack_slot_index: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleVariableInfo {
    pub name: TaggedMember<String>,
    pub index: TaggedMember<Smi>,
    pub properties: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo {
    pub base: HeapObject,
    pub flags: AtomicScopeInfoFlags,
    /// TODO(jgruber): Consider plain uint32_t (or similar) for these.
    pub parameter_count: TaggedMember<Smi>,
    pub context_local_count: TaggedMember<Smi>,
    pub position_info: ScopeInfoPositionInfo,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(ScopeInfo, base: HeapObject);
const _: () = assert!(LANGUAGE_MODE_SIZE == (1i32 << BIT_FIELD_SIZE_1) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoFlags {
    pub base: BitFieldGroup<ScopeInfoFlags, u32>,
}

rt::derives!(ScopeInfoFlags, base: BitFieldGroup<ScopeInfoFlags, u32>);

impl ScopeInfoFlags {
    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { self.get::<ScopeType, 0, 4, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_scope_type(self, value: ScopeType) -> Self {
        self.with::<ScopeType, 0, 4, { <BitField<ScopeType, 0, 4>>::MASK_SCOPE_TYPE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(self) -> bool {
        self.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_sloppy_eval_can_extend_vars(self, value: bool) -> Self {
        self.with::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_4 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn language_mode(self) -> LanguageMode {
        self.get::<LanguageMode, 5, 1, { <BitField<LanguageMode, 5, 1>>::MASK_LANGUAGE_MODE }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_language_mode(self, value: LanguageMode) -> Self {
        self.with::<LanguageMode, 5, 1, { <BitField<LanguageMode, 5, 1>>::MASK_LANGUAGE_MODE }, 0, { BIT_FIELD_SHIFT_5 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn declaration_scope(self) -> bool {
        self.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_declaration_scope(self, value: bool) -> Self {
        self.with::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn receiver_variable(self) -> VariableAllocationInfo {
        self.get::<VariableAllocationInfo, 7, 2, { <BitField<VariableAllocationInfo, 7, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_7 }, 0>()
    }

    #[inline]
    pub unsafe fn with_receiver_variable(self, value: VariableAllocationInfo) -> Self {
        self.with::<VariableAllocationInfo, 7, 2, { <BitField<VariableAllocationInfo, 7, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, 0, { BIT_FIELD_SHIFT_7 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool {
        self.get::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_class_scope_has_private_brand(self, value: bool) -> Self {
        self.with::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_saved_class_variable(self) -> bool {
        self.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_saved_class_variable(self, value: bool) -> Self {
        self.with::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn allocates_arguments(self) -> bool {
        self.get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_allocates_arguments(self, value: bool) -> Self {
        self.with::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_variable(self) -> VariableAllocationInfo {
        self.get::<VariableAllocationInfo, 12, 2, { <BitField<VariableAllocationInfo, 12, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_12 }, 0>()
    }

    #[inline]
    pub unsafe fn with_function_variable(self, value: VariableAllocationInfo) -> Self {
        self.with::<VariableAllocationInfo, 12, 2, { <BitField<VariableAllocationInfo, 12, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, 0, { BIT_FIELD_SHIFT_12 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_inferred_function_name(self) -> bool {
        self.get::<bool, 14, 1, { <BitField<bool, 14, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_inferred_function_name(self, value: bool) -> Self {
        self.with::<bool, 14, 1, { <BitField<bool, 14, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_14 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_simple_parameters(self) -> bool {
        self.get::<bool, 15, 1, { <BitField<bool, 15, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_simple_parameters(self, value: bool) -> Self {
        self.with::<bool, 15, 1, { <BitField<bool, 15, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_15 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.get::<FunctionKind, 16, 5, { <BitField<FunctionKind, 16, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_16 }, 0>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.with::<FunctionKind, 16, 5, { <BitField<FunctionKind, 16, 5>>::MASK_FUNCTION_KIND }, 0, { BIT_FIELD_SHIFT_16 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_outer_scope_info(self) -> bool {
        self.get::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_outer_scope_info(self, value: bool) -> Self {
        self.with::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_21 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_debug_evaluate_scope(self) -> bool {
        self.get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_debug_evaluate_scope(self, value: bool) -> Self {
        self.with::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn force_context_allocation(self) -> bool {
        self.get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_force_context_allocation(self, value: bool) -> Self {
        self.with::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool {
        self.get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_private_name_lookup_skips_outer_class(self, value: bool) -> Self {
        self.with::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_24 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool {
        self.get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_context_extension_slot(self, value: bool) -> Self {
        self.with::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_25 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn some_context_has_extension(self) -> bool {
        self.get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_some_context_has_extension(self, value: bool) -> Self {
        self.with::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_hidden(self, value: bool) -> Self {
        self.with::<bool, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_27 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_wrapped_function(self) -> bool {
        self.get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_wrapped_function(self, value: bool) -> Self {
        self.with::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_28 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_context_cells(self) -> bool {
        self.get::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_context_cells(self, value: bool) -> Self {
        self.with::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_29 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool {
        self.get::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_hoisted_in_context(self, value: bool) -> Self {
        self.with::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_30 }, 0, 0>(value)
    }
}

/// Pre-port flat-index field identifiers, preserved for the crash-dump
/// `out_last_checked_field` encoding in Equals(). Indices 0..4 identify
/// fixed-header fields; values >= VariablePartStart encode
/// (VariablePartStart + tail_index).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeInfoFields {
    Flags,
    ParameterCount,
    ContextLocalCount,
    PositionInfoStart,
    PositionInfoEnd,
    VariablePartStart,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BootstrappingType {
    Script,
    Function,
    Native,
    ShadowRealm,
}

/// Match the Torque PositionInfo struct as one struct-typed field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoPositionInfo {
    pub start: TaggedMember<Smi>,
    pub end: TaggedMember<Smi>,
}

impl ScopeInfoFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl ScopeInfo {
    /// The maximum distance from the start position that can be stored for a
    /// variable's initializer position. High distance results in MAX_INT.
    pub const MAX_VARIABLE_POSITION_DISTANCE: i32 = 0xFFFF;

    pub const FUNCTION_NAME_ENTRIES: i32 = (size_of::<FunctionVariableInfo>() / TAGGED_SIZE as usize) as i32;

    pub const MODULE_VARIABLE_ENTRY_LENGTH: i32 = (size_of::<ModuleVariableInfo>() / TAGGED_SIZE as usize) as i32;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(ScopeInfoFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

impl ScopeInfo {
    /// module_variable_count is the first slot of the variable tail (data[0]).
    pub const MODULE_VARIABLE_COUNT_OFFSET: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    /// Derived from the C++ layout so adding/removing a TaggedMember<Smi>
    /// header field keeps this in sync automatically.
    pub const FIXED_TAGGED_HEADER_SLOT_COUNT: i32 = ((offset_of!(Self, flexible_array_member_data) as i32 as usize
        - offset_of!(Self, parameter_count))
        / TAGGED_SIZE as usize) as i32;

    /// Returns the size in bytes for a ScopeInfo with |length| variable-part
    /// (tail) slots. |length| is the count returned by length(). Defined
    /// out-of-line because it depends on OFFSET_OF_DATA_START(ScopeInfo).
    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { Self::offset_of_element_at(length) }

    /// Conversions between offset (bytes from the beginning of the object)
    /// and index (0-based position in the variable-part tail). Defined
    /// out-of-line below the class because they depend on
    /// OFFSET_OF_DATA_START(ScopeInfo).
    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(index.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn convert_offset_to_index(offset: i32) -> i32 {
        let index = offset.wrapping_sub(Self::offset_of_data_start()) / TAGGED_SIZE;
        rt::dcheck!(Self::offset_of_element_at(index) == offset);
        index
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn has_simple_parameters(&self) -> bool { self.flags().has_simple_parameters() }

    #[inline]
    pub unsafe fn has_context_cells(&self) -> bool { self.flags().has_context_cells() }

    #[inline]
    pub unsafe fn is_hoisted_in_context(&self) -> bool { self.flags().is_hoisted_in_context() }

    #[inline]
    pub unsafe fn flags(&self) -> ScopeInfoFlags { self.flags_with_relaxed_load_tag(RELAXED_LOAD) }

    #[inline]
    pub unsafe fn parameter_count(&self) -> i32 { self.parameter_count_2() }

    #[inline]
    pub unsafe fn context_local_count(&self) -> i32 { self.context_local_count_2() }

    // -----------------------------------------------------------------------
    // Named field accessors.

    /// Named field accessors.
    #[inline]
    pub unsafe fn flags_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> ScopeInfoFlags {
        AtomicBaseFalse::<ScopeInfoFlags, __cxx_atomic_base_impl<ScopeInfoFlags>>::load(
            &self.flags,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_flags(&self, value: ScopeInfoFlags, p2: RelaxedStoreTag) {
        AtomicBaseFalse::<ScopeInfoFlags, __cxx_atomic_base_impl<ScopeInfoFlags>>::store(
            &self.flags,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn parameter_count_2(&self) -> i32 { self.parameter_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_parameter_count(&self, value: i32) {
        self.parameter_count.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn context_local_count_2(&self) -> i32 { self.context_local_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_context_local_count(&self, value: i32) {
        self.context_local_count.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_start(&self) -> i32 { self.position_info.start.load_smi().value() }

    #[inline]
    pub unsafe fn set_position_info_start(&self, value: i32) {
        self.position_info.start.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_end(&self) -> i32 { self.position_info.end.load_smi().value() }

    #[inline]
    pub unsafe fn set_position_info_end(&self, value: i32) {
        self.position_info.end.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    // -----------------------------------------------------------------------
    // Variable-length conditional field offsets. Each offset chains off of
    // the preceding one based on flags (scope type, has-* bits) and counts
    // (context_local_count, module_variable_count). Each returned offset is
    // the byte offset from the start of the object.

    /// Conditional-slice offset accessors. Each returns the byte offset of
    /// the corresponding variable-length field. Offsets chain off of each
    /// other based on flags and preceding array lengths.
    /// LINT.IfChange(ContextLocalOffsets)
    #[inline]
    pub unsafe fn module_variable_count_offset(&self) -> i32 {
        // module_variable_count is the first slot of the variable tail. It's
        // always at OFFSET_OF_DATA_START(ScopeInfo) regardless of whether the
        // field is actually present (length 0 when not a module scope).
        Self::offset_of_data_start()
    }

    #[inline]
    pub unsafe fn context_local_names_offset(&self) -> i32 {
        let is_module = matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE);
        self.module_variable_count_offset().wrapping_add(if is_module { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable_offset(&self) -> i32 {
        let local_count = self.context_local_count_2();
        let inlined_count: i32 = if local_count < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE { local_count } else { 0 };
        self.context_local_names_offset().wrapping_add(inlined_count.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn context_local_infos_offset(&self) -> i32 {
        let local_count = self.context_local_count_2();
        let has_hashtable = local_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        self.context_local_names_hashtable_offset().wrapping_add(if has_hashtable { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn saved_class_variable_info_offset(&self) -> i32 {
        self.context_local_infos_offset().wrapping_add(self.context_local_count_2().wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn function_variable_info_offset(&self) -> i32 {
        let has_saved_class_variable = self.flags().has_saved_class_variable();
        self.saved_class_variable_info_offset().wrapping_add(if has_saved_class_variable { TAGGED_SIZE } else { 0 })
    }

    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:ScopeInfoContextLocalOffsets)

    #[inline]
    pub unsafe fn inferred_function_name_offset(&self) -> i32 {
        let has_function_variable = !matches!(self.flags().function_variable(), VariableAllocationInfo::NONE);
        self.function_variable_info_offset().wrapping_add(if has_function_variable {
            size_of::<FunctionVariableInfo>()
        } else {
            0usize
        } as i32)
    }

    #[inline]
    pub unsafe fn outer_scope_info_offset(&self) -> i32 {
        let has_inferred_name = self.flags().has_inferred_function_name();
        self.inferred_function_name_offset().wrapping_add(if has_inferred_name { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_info_offset(&self) -> i32 {
        let has_outer = self.flags().has_outer_scope_info();
        self.outer_scope_info_offset().wrapping_add(if has_outer { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_variables_offset(&self) -> i32 {
        let is_module = matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE);
        self.module_info_offset().wrapping_add(if is_module { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_variables_hashtable_offset(&self) -> i32 {
        let is_module = matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE);
        let mod_var_count: i32 = if is_module { self.module_variable_count() } else { 0 };
        self.module_variables_offset().wrapping_add(mod_var_count.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
    }

    #[inline]
    pub unsafe fn dependent_code_offset(&self) -> i32 {
        self.module_variables_hashtable_offset().wrapping_add(if self.has_module_variables_hashtable() {
            TAGGED_SIZE
        } else {
            0
        })
    }

    #[inline]
    pub unsafe fn unused_parameter_bits_offset(&self) -> i32 {
        let has_dependent_code = self.flags().sloppy_eval_can_extend_vars();
        self.dependent_code_offset().wrapping_add(if has_dependent_code { TAGGED_SIZE } else { 0 })
    }

    /// Total byte size of this object (depends on flags and local counts).
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        let is_function = matches!(self.flags().scope_type(), ScopeType::FUNCTION_SCOPE);
        self.unused_parameter_bits_offset().wrapping_add(if is_function { TAGGED_SIZE } else { 0 })
    }
}

// -----------------------------------------------------------------------
// Raw slot accessors for variable-length fields. Given a byte offset
// in the variable tail, compute the corresponding index into `data()`.

#[inline]
// DCHECK_EQ(0, (byte_offset - OFFSET_OF_DATA_START(ScopeInfo)) % TAGGED_SIZE);
pub unsafe fn data_slot_index(byte_offset: i32) -> i32 {
    byte_offset.wrapping_sub(ScopeInfo::offset_of_data_start()) / TAGGED_SIZE
}

impl ScopeInfo {
    #[inline]
    pub unsafe fn module_variable_count(&self) -> i32 {
        // Only valid when scope_type == MODULE_SCOPE.
        rt::dcheck!(matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE));
        cast::<Smi, Object, _, TaggedSmi>(self.data().cast::<TaggedMember<Object>>().add(0).load_object()).value()
    }

    #[inline]
    pub unsafe fn set_module_variable_count(&self, value: i32) {
        rt::dcheck!(matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE));
        self.data_mut().cast::<TaggedMember<Object>>().add(0).store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(Smi::from_int(value).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Variable-length array accessors. Indices are bounds-checked in debug
    /// builds against the corresponding slice length.
    #[inline]
    pub unsafe fn context_local_names(&self, i: i32) -> Tagged<String> {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.context_local_count_2());
        rt::dcheck!(self.context_local_count_2() < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(self.context_local_names_offset().wrapping_add(i.wrapping_mul(TAGGED_SIZE)));
        cast::<String, Object, _, _>(self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object())
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable(&self) -> Tagged<NameToIndexHashTable> {
        rt::dcheck!(self.context_local_count_2() >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(self.context_local_names_hashtable_offset());
        cast::<NameToIndexHashTable, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_context_local_names_hashtable(
        &self,
        value: Tagged<NameToIndexHashTable>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.context_local_count_2() >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(self.context_local_names_hashtable_offset());
        self.data_mut().cast::<TaggedMember<Object>>().offset(slot as isize).store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn context_local_infos(&self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.context_local_count_2());
        let slot = data_slot_index(self.context_local_infos_offset().wrapping_add(i.wrapping_mul(TAGGED_SIZE)));
        cast::<Smi, Object, _, TaggedSmi>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn saved_class_variable_info(&self) -> TaggedUnion<Union<Name, Smi>, TaggedObject> {
        rt::dcheck!(self.flags().has_saved_class_variable());
        let slot = data_slot_index(self.saved_class_variable_info_offset());
        cast::<Union<Name, Smi>, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn function_variable_info_name(&self) -> TaggedUnion<Union<Smi, String>, TaggedObject> {
        rt::dcheck!(!matches!(self.flags().function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            self.function_variable_info_offset().wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        cast::<Union<Smi, String>, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_function_variable_info_name(
        &self,
        value: TaggedUnion<Union<Smi, String>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(!matches!(self.flags().function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            self.function_variable_info_offset().wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        self.data_mut().cast::<TaggedMember<Object>>().offset(slot as isize).store_object(
            self.p().cast(),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_variable_info_context_or_stack_slot_index(&self) -> i32 {
        rt::dcheck!(!matches!(self.flags().function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            self.function_variable_info_offset()
                .wrapping_add(offset_of!(FunctionVariableInfo, context_or_stack_slot_index) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn inferred_function_name(&self) -> TaggedUnion<Union<String, Undefined>> {
        rt::dcheck!(self.flags().has_inferred_function_name());
        let slot = data_slot_index(self.inferred_function_name_offset());
        cast::<Union<String, Undefined>, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_inferred_function_name_union(
        &self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(self.flags().has_inferred_function_name());
        let slot = data_slot_index(self.inferred_function_name_offset());
        self.data_mut().cast::<TaggedMember<Object>>().offset(slot as isize).store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn outer_scope_info(&self) -> Tagged<Self> {
        rt::dcheck!(self.flags().has_outer_scope_info());
        let slot = data_slot_index(self.outer_scope_info_offset());
        cast::<Self, Object, _, _>(self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object())
    }

    #[inline]
    pub unsafe fn set_outer_scope_info(&self, value: Tagged<Self>, mode: WriteBarrierMode) {
        rt::dcheck!(self.flags().has_outer_scope_info());
        let slot = data_slot_index(self.outer_scope_info_offset());
        self.data_mut().cast::<TaggedMember<Object>>().offset(slot as isize).store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn module_info(&self) -> Tagged<FixedArray> {
        rt::dcheck!(matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE));
        let slot = data_slot_index(self.module_info_offset());
        cast::<FixedArray, Object, _, _>(self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object())
    }

    #[inline]
    pub unsafe fn module_variables_name(&self, i: i32) -> Tagged<String> {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.module_variable_count());
        let slot = data_slot_index(
            self.module_variables_offset()
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, name) as i32),
        );
        cast::<String, Object, _, _>(self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object())
    }

    #[inline]
    pub unsafe fn module_variables_index_with_i32(&self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.module_variable_count());
        let slot = data_slot_index(
            self.module_variables_offset()
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, index) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn module_variables_properties(&self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.module_variable_count());
        let slot = data_slot_index(
            self.module_variables_offset()
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, properties) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
        .value()
    }

    /// Present only for module scopes with at least
    /// SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE module variables: maps a module
    /// variable's name to its entry index in module_variables, so module_index()
    /// does not have to scan the entries linearly. (Bundlers routinely emit
    /// modules with hundreds of imported/exported bindings, and every free
    /// variable of every lazily compiled function inside them is resolved
    /// through module_index().)
    #[inline]
    pub unsafe fn has_module_variables_hashtable(&self) -> bool {
        matches!(self.flags().scope_type(), ScopeType::MODULE_SCOPE)
            && self.module_variable_count() >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE
    }

    #[inline]
    pub unsafe fn module_variables_hashtable(&self) -> Tagged<NameToIndexHashTable> {
        rt::dcheck!(self.has_module_variables_hashtable());
        let slot = data_slot_index(self.module_variables_hashtable_offset());
        cast::<NameToIndexHashTable, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn dependent_code(&self) -> Tagged<DependentCode> {
        rt::dcheck!(self.flags().sloppy_eval_can_extend_vars());
        let slot = data_slot_index(self.dependent_code_offset());
        cast::<DependentCode, Object, _, _>(
            self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_dependent_code(&self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        rt::dcheck!(self.flags().sloppy_eval_can_extend_vars());
        let slot = data_slot_index(self.dependent_code_offset());
        self.data_mut().cast::<TaggedMember<Object>>().offset(slot as isize).store_object(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(&self) -> u32 {
        rt::dcheck!(matches!(self.flags().scope_type(), ScopeType::FUNCTION_SCOPE));
        let slot = data_slot_index(self.unused_parameter_bits_offset());
        Smi::to31_bit_pattern(self.data().cast::<TaggedMember<Object>>().offset(slot as isize).load_object())
    }

    /// Zero-initializes all GC-visible tagged slots (4 fixed Smi header fields
    /// plus |tail_length| variable-part slots) with `value`. Safe to call only
    /// immediately after allocation, before GC or any reader observes the
    /// object; callers pass `tail_length` explicitly because the flags-derived
    /// accessors (including length()) are not yet valid at this point.
    #[inline]
    pub unsafe fn initialize_tagged_members(&self, value: TaggedObject, tail_length: i32) {
        // Covers the fixed TaggedMember<Smi> header slots
        // (parameter_count..position_info_end) plus the |tail_length| tail
        // slots. Matches the GC-visible range of ScopeInfo::BodyDescriptor.
        memset_tagged_slot_base(
            CompressedObjectSlot::new((self.p().raw() as usize).wrapping_add(offset_of!(Self, parameter_count))).base,
            TaggedUnion::from_tagged_object(value),
            Self::FIXED_TAGGED_HEADER_SLOT_COUNT.wrapping_add(tail_length) as usize,
        );
    }

    /// Return true if the local names are inlined in the scope info object.
    #[inline]
    pub unsafe fn has_inlined_local_names(&self) -> bool {
        self.context_local_count() < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalNamesRange<ScopeInfoPtr> {
    pub scope_info: ScopeInfoPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalNamesRangeIterator<ScopeInfoPtr> {
    pub range: Ptr<LocalNamesRange<ScopeInfoPtr>>,
    pub index: InternalIndex,
}

impl<ScopeInfoPtr: Copy> LocalNamesRangeIterator<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn construct(&self, range: Ptr<LocalNamesRange<ScopeInfoPtr>>, index: InternalIndex)
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined + MaxIndex,
        Self: Table,
    {
        self.m().range = range;
        self.m().index = index;
        // DCHECK_NOT_NULL(range);
        if !<LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(&self.range) {
            self.advance_hashtable_index();
        }
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined + MaxIndex,
        Self: Table,
    {
        // DCHECK_LT(index, range->max_index());
        self.index.inc();
        if <LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(&self.range) {
            return self.p();
        }
        self.advance_hashtable_index();
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn index(&self) -> i32
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined,
        Self: Table,
    {
        if <LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(&self.range) {
            return self.index.as_int();
        }
        <Self as Table>::table(self).index_at(self.index)
    }

    #[inline]
    pub unsafe fn scope_info(self) -> ScopeInfoPtr { self.range.scope_info }

    #[inline]
    pub unsafe fn advance_hashtable_index(&self)
    where
        LocalNamesRange<ScopeInfoPtr>: MaxIndex,
        Self: Table,
    {
        let roots = get_read_only_roots();
        let max = <LocalNamesRange<ScopeInfoPtr> as MaxIndex>::max_index(&self.range);
        // Increment until iterator points to a valid key or max.
        while self.index.lt(max) {
            let key = <Self as Table>::table(self).key_at::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }>(self.index);
            <Self as Table>::table(self).arrow();
            if HashTable::<NameToIndexHashTable, NameToIndexShape>::is_key(roots, key) {
                break;
            }
            self.index.inc();
        }
    }
}

#[inline]
pub unsafe fn eq<ScopeInfoPtr: Copy>(
    a: LocalNamesRangeIterator<ScopeInfoPtr>,
    b: LocalNamesRangeIterator<ScopeInfoPtr>,
) -> bool {
    a.range == b.range && a.index.eq(b.index)
}

#[inline]
pub unsafe fn ne<ScopeInfoPtr: Copy>(
    a: LocalNamesRangeIterator<ScopeInfoPtr>,
    b: LocalNamesRangeIterator<ScopeInfoPtr>,
) -> bool {
    !eq(a, b)
}

impl LocalNamesRangeIterator<DirectHandle<ScopeInfo>> {
    #[inline]
    pub unsafe fn name(&self) -> Tagged<String> {
        // DCHECK_LT(index, range->max_index());
        if self.range.inlined() {
            return self.scope_info().context_inlined_local_name(self.index.as_int());
        }
        cast::<String, Object, _, _>(self.table().key_at::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }>(self.index))
    }

    #[inline]
    pub unsafe fn table(self) -> Tagged<NameToIndexHashTable> { self.scope_info().context_local_names_hashtable() }
}

impl LocalNamesRangeIterator<Tagged<ScopeInfo>> {
    #[inline]
    pub unsafe fn name(&self) -> Tagged<String> {
        // DCHECK_LT(index, range->max_index());
        if self.range.inlined() {
            return self.scope_info().context_inlined_local_name(self.index.as_int());
        }
        cast::<String, Object, _, _>(self.table().key_at::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }>(self.index))
    }

    #[inline]
    pub unsafe fn table(self) -> Tagged<NameToIndexHashTable> { self.scope_info().context_local_names_hashtable() }
}

impl LocalNamesRange<DirectHandle<ScopeInfo>> {
    #[inline]
    pub unsafe fn inlined(self) -> bool { self.scope_info.has_inlined_local_names() }

    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            self.scope_info.context_local_count() as u32
        } else {
            self.scope_info.context_local_names_hashtable().capacity()
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl LocalNamesRange<Tagged<ScopeInfo>> {
    #[inline]
    pub unsafe fn inlined(self) -> bool { self.scope_info.has_inlined_local_names() }

    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            self.scope_info.context_local_count() as u32
        } else {
            self.scope_info.context_local_names_hashtable().capacity()
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl<ScopeInfoPtr: Copy> LocalNamesRange<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoPtr) -> Self { Self { scope_info } }

    #[inline]
    pub unsafe fn begin(&self) -> LocalNamesRangeIterator<ScopeInfoPtr>
    where
        Self: Inlined + MaxIndex,
        LocalNamesRangeIterator<ScopeInfoPtr>: Table,
    {
        rt::local!(v = LocalNamesRangeIterator::<ScopeInfoPtr>::construct(self.p(), InternalIndex::new(0)));
        *v
    }

    #[inline]
    pub unsafe fn end(&self) -> LocalNamesRangeIterator<ScopeInfoPtr>
    where
        Self: Inlined + MaxIndex,
        LocalNamesRangeIterator<ScopeInfoPtr>: Table,
    {
        rt::local!(
            v = LocalNamesRangeIterator::<ScopeInfoPtr>::construct(self.p(), <Self as MaxIndex>::max_index(self))
        );
        *v
    }
}

pub trait Inlined: Sized {
    unsafe fn inlined(&self) -> bool;
}

pub trait Table: Sized {
    unsafe fn table(&self) -> Tagged<NameToIndexHashTable>;
}

rt::forward!(LocalNamesRangeIterator<DirectHandle<ScopeInfo>> as Table: table(self) -> Tagged<NameToIndexHashTable> = Self::table);
rt::forward!(LocalNamesRangeIterator<Tagged<ScopeInfo>> as Table: table(self) -> Tagged<NameToIndexHashTable> = Self::table);

pub trait MaxIndex: Sized {
    unsafe fn max_index(&self) -> InternalIndex;
}

rt::forward!(LocalNamesRange<DirectHandle<ScopeInfo>> as Inlined: inlined(self) -> bool = Self::inlined);
rt::forward!(LocalNamesRange<Tagged<ScopeInfo>> as Inlined: inlined(self) -> bool = Self::inlined);
rt::forward!(LocalNamesRange<DirectHandle<ScopeInfo>> as MaxIndex: max_index(self) -> InternalIndex = Self::max_index);
rt::forward!(LocalNamesRange<Tagged<ScopeInfo>> as MaxIndex: max_index(self) -> InternalIndex = Self::max_index);

impl ScopeInfo {
    #[inline]
    pub unsafe fn iterate_local_names(scope_info: DirectHandle<Self>) -> LocalNamesRange<DirectHandle<Self>> {
        LocalNamesRange::new(scope_info)
    }

    #[inline]
    pub unsafe fn iterate_local_names_tagged(
        scope_info: Tagged<Self>,
        no_gc: DisallowGarbageCollection,
    ) -> LocalNamesRange<Tagged<Self>> {
        LocalNamesRange::new(scope_info)
    }
}

// Has to be the last include (doesn't have include guards):

pub unsafe fn name_to_index_hash_table_equals(
    a: Tagged<NameToIndexHashTable>,
    b: Tagged<NameToIndexHashTable>,
) -> bool {
    if a.capacity() != b.capacity() {
        return false;
    }
    if a.number_of_elements() != b.number_of_elements() {
        return false;
    }
    let max = InternalIndex::new(a.capacity() as usize);
    let entry = InternalIndex::new(0);
    while entry.lt(max) {
        let key_a = a.key_at::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }>(entry);
        let key_b = b.key_at::<{ HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE }, { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX }>(entry);
        if key_a.ne(key_b.base) {
            return false;
        }
        let value_a = a.value_at(entry);
        let value_b = b.value_at(entry);
        if value_a.ne(value_b.base) {
            return false;
        }
    }
    true
}

impl ScopeInfo {
    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    pub unsafe fn equals(&self, other: Tagged<Self>, out_last_checked_field: Ptr<i32>) -> bool {
        if self.length() != other.length() {
            return false;
        }
        // Fixed header fields.
        if self.flags().to_value() != other.flags().to_value() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field.m() = ScopeInfoFields::Flags as i32;
        }
        if self.parameter_count_2() != other.parameter_count_2() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field.m() = ScopeInfoFields::ParameterCount as i32;
        }
        if self.context_local_count_2() != other.context_local_count_2() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field.m() = ScopeInfoFields::ContextLocalCount as i32;
        }
        if self.position_info_start() != other.position_info_start() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field.m() = ScopeInfoFields::PositionInfoStart as i32;
        }
        if self.position_info_end() != other.position_info_end() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field.m() = ScopeInfoFields::PositionInfoEnd as i32;
        }
        // Variable-part tail.
        let mut index: i32 = 0;
        while index < self.length() {
            if !out_last_checked_field.is_null() {
                *out_last_checked_field.m() = (ScopeInfoFields::VariablePartStart as i32).wrapping_add(index);
            }
            let entry = self.get(index);
            let other_entry = other.get(index);
            if HeapObject::is_smi_object(entry) {
                if entry.ne(other_entry.base) {
                    return false;
                }
            } else {
                if cast::<HeapObject, Object, _, TaggedHeapObject>(entry).map().instance_type()
                    != cast::<HeapObject, Object, _, TaggedHeapObject>(other_entry).map().instance_type()
                {
                    return false;
                }
                if is_string(entry) {
                    if !cast::<String, Object, _, Tagged<String>>(entry)
                        .equals(cast::<String, Object, _, _>(other_entry))
                    {
                        return false;
                    }
                } else if is_scope_info(entry) {
                    if !cast::<Self, Object, _, Tagged<Self>>(entry)
                        .equals(cast::<Self, Object, _, _>(other_entry), Ptr::null())
                    {
                        return false;
                    }
                } else if is_source_text_module_info(entry) {
                    if !cast::<SourceTextModuleInfo, Object, _, Tagged<SourceTextModuleInfo>>(entry).equals(cast::<
                        SourceTextModuleInfo,
                        Object,
                        _,
                        _,
                    >(
                        other_entry,
                    )) {
                        return false;
                    }
                } else if is_oddball(entry) {
                    if cast::<Oddball, Object, _, Tagged<Oddball>>(entry).kind()
                        != cast::<Oddball, Object, _, Tagged<Oddball>>(other_entry).kind()
                    {
                        return false;
                    }
                } else if !is_dependent_code(entry) {
                    if is_name_to_index_hash_table(entry) {
                        if !name_to_index_hash_table_equals(
                            cast::<NameToIndexHashTable, Object, _, _>(entry),
                            cast::<NameToIndexHashTable, Object, _, _>(other_entry),
                        ) {
                            return false;
                        }
                    } else {
                        unreachable!();
                    }
                }
            }
            index += 1;
        }
        true
    }

    pub unsafe fn create_isolate(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        scope: Ptr<Scope>,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> Handle_2<Self> {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let var = *begin.deref();
            match var.location() {
                VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                VariableLocation::MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            begin.inc();
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info = VariableAllocationInfo::NONE;
        if scope.is_declaration_scope() && scope.as_declaration_scope_mut().has_this_declaration() {
            let var = scope.as_declaration_scope_mut().receiver();
            if !var.is_used() {
                receiver_info = VariableAllocationInfo::UNUSED;
            } else if var.is_context_slot() {
                receiver_info = VariableAllocationInfo::CONTEXT;
            } else {
                // DCHECK(var->is_parameter());
                receiver_info = VariableAllocationInfo::STACK;
            }
        } else {
            receiver_info = VariableAllocationInfo::NONE;
        }
        // DCHECK(module_vars_count == 0 || scope->is_module_scope());
        // Make sure we allocate the correct amount.
        // DCHECK_EQ(scope->context_local_count(), context_local_count);
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names = context_local_count < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let allocates_arguments = scope.is_function_scope() && !scope.as_declaration_scope_mut().arguments().is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = scope.is_function_scope();
        // Determine use and location of the function variable if it is present.
        let mut function_name_info = VariableAllocationInfo::NONE;
        if scope.is_function_scope() {
            if !scope.as_declaration_scope_mut().function_var().is_null() {
                let var = scope.as_declaration_scope_mut().function_var();
                if !var.is_used() {
                    function_name_info = VariableAllocationInfo::UNUSED;
                } else if var.is_context_slot() {
                    function_name_info = VariableAllocationInfo::CONTEXT;
                } else {
                    // DCHECK(var->is_stack_local());
                    function_name_info = VariableAllocationInfo::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = VariableAllocationInfo::UNUSED;
            }
        } else if scope.is_module_scope() || scope.is_script_scope() || scope.is_eval_scope() {
            // Always reserve space for the debug name in the scope info.
            function_name_info = VariableAllocationInfo::UNUSED;
        } else {
            function_name_info = VariableAllocationInfo::NONE;
        }
        let has_brand: bool = if scope.is_class_scope() {
            !scope.as_class_scope_mut().brand().is_null()
        } else {
            scope.is_constructor_scope() && scope.as_declaration_scope_mut().class_scope_has_private_brand()
        };
        let should_save_class_variable: bool =
            if scope.is_class_scope() { scope.as_class_scope_mut().should_save_class_variable() } else { false };
        let has_function_name = !matches!(function_name_info, VariableAllocationInfo::NONE);
        let parameter_count: i32 =
            if scope.is_declaration_scope() { scope.as_declaration_scope_mut().num_parameters() } else { 0 };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = <DirectHandle<SourceTextModuleInfo>>::new();
        if scope.is_module_scope() {
            module_info = SourceTextModuleInfo::make_isolate(isolate, zone, scope.as_module_scope_mut().module());
        }
        let mut function_kind = FunctionKind::NormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
        if scope.is_declaration_scope() {
            function_kind = scope.as_declaration_scope_mut().function_kind();
            sloppy_eval_can_extend_vars = scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars();
        }
        // DCHECK_IMPLIES(sloppy_eval_can_extend_vars, scope->has_context_extension_slot());
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so module_index() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable =
            scope.is_module_scope() && module_vars_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let length = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::FUNCTION_NAME_ENTRIES } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if scope.is_module_scope() {
                2i32.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if scope.is_function_scope() { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle_2::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make(
                isolate,
                context_local_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut module_vars_hashtable = Handle_2::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make(
                isolate,
                module_vars_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let scope_info_handle = isolate.factory().new_scope_info::<Isolate>(length, AllocationType::Old);
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info = scope_info_handle.deref();
            rt::object!(WriteBarrierModeScope, mut mode = scope_info.get_write_barrier_mode(no_gc));
            let mut has_simple_parameters = false;
            if scope.is_function_scope() {
                let function_scope = scope.as_declaration_scope_mut();
                has_simple_parameters = function_scope.has_simple_parameters();
            }
            // Encode the flags.
            let flags = ScopeInfoFlags::new()
                .with_scope_type(scope.scope_type())
                .with_sloppy_eval_can_extend_vars(sloppy_eval_can_extend_vars)
                .with_language_mode(scope.language_mode())
                .with_declaration_scope(scope.is_declaration_scope())
                .with_receiver_variable(receiver_info)
                .with_class_scope_has_private_brand(has_brand)
                .with_has_saved_class_variable(should_save_class_variable)
                .with_allocates_arguments(allocates_arguments)
                .with_function_variable(function_name_info)
                .with_has_inferred_function_name(has_inferred_function_name)
                .with_has_simple_parameters(has_simple_parameters)
                .with_function_kind(function_kind)
                .with_has_outer_scope_info(has_outer_scope_info)
                .with_is_debug_evaluate_scope(false)
                .with_force_context_allocation(scope.force_context_for_language_mode())
                .with_private_name_lookup_skips_outer_class(scope.private_name_lookup_skips_outer_class())
                .with_has_context_extension_slot(scope.has_context_extension_slot())
                .with_is_hidden(scope.is_hidden())
                .with_is_wrapped_function(scope.is_wrapped_function())
                .with_has_context_cells(scope.has_context_cells())
                .with_is_hoisted_in_context(scope.is_hoisted_in_context());
            scope_info.set_flags(flags, RELAXED_STORE);
            scope_info.set_parameter_count(parameter_count);
            scope_info.set_context_local_count(context_local_count);
            scope_info.set_position_info_start(scope.start_position());
            scope_info.set_position_info_end(scope.end_position());
            if scope.is_module_scope() {
                scope_info.set_module_variable_count(module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                scope_info.set_context_local_names_hashtable(
                    local_names_hashtable.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = scope_info.module_variables_index();
            let mut module_var_number: i32 = 0;
            let range_2 = scope.locals();
            let begin_2 = range_2.begin_mut();
            let end_2 = range_2.end_mut();
            while !begin_2.eq(end_2) {
                let var = *begin_2.deref();
                match var.location() {
                    VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = var.index().wrapping_sub(scope.context_header_length());
                        // DCHECK_LE(0, local_index);
                        // DCHECK_LT(local_index, context_local_count);
                        let mut info = <BitField<VariableMode, 0, 4>>::encode(var.mode())
                            | <BitField<InitializationFlag, 4, 1>>::encode(var.initialization_flag())
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(var.maybe_assigned())
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(var.is_static_flag());
                        let position = var.initializer_position();
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(scope.start_position()).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            info = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        if has_inlined_local_names {
                            scope_info.set_object(
                                context_local_base.wrapping_add(local_index),
                                TaggedObject::from_tagged_impl(var.name().deref().base.base),
                                mode.deref(),
                            );
                        } else {
                            NameToIndexHashTable::add::<_, 0>(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::from_handle_internalized_string(var.name()),
                                local_index,
                            );
                            // DCHECK_EQ(*new_table, *local_names_hashtable);
                        }
                        scope_info.set(context_local_info_base.wrapping_add(local_index), Smi::from_int(info as i32));
                    }
                    VariableLocation::MODULE => {
                        scope_info.set_object(
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / TAGGED_SIZE as usize) as i32),
                            TaggedObject::from_tagged_impl(var.name().deref().base.base),
                            mode.deref(),
                        );
                        scope_info.set(
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / TAGGED_SIZE as usize) as i32),
                            Smi::from_int(var.index()),
                        );
                        let mut properties = <BitField<VariableMode, 0, 4>>::encode(var.mode())
                            | <BitField<InitializationFlag, 4, 1>>::encode(var.initialization_flag())
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(var.maybe_assigned())
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(var.is_static_flag());
                        let position = var.initializer_position();
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(scope.start_position()).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            properties = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        scope_info.set(
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / TAGGED_SIZE as usize) as i32,
                            ),
                            Smi::from_int(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            NameToIndexHashTable::add::<_, 0>(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::from_handle_internalized_string(var.name()),
                                module_var_number,
                            );
                            // DCHECK_EQ(*new_table, *module_vars_hashtable);
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                begin_2.inc();
            }
            if scope.is_declaration_scope() {
                // Mark contexts slots with the parameter number they represent. We walk
                // the list of parameters. That can include duplicate entries if a
                // parameter name is repeated. By walking upwards, we'll automatically
                // mark the context slot with the highest parameter number that uses this
                // variable. That will be the parameter number that is represented by the
                // context slot. All lower parameters will only be available on the stack
                // through the arguments object.
                for i in 0..parameter_count {
                    let parameter = scope.as_declaration_scope_mut().parameter(i);
                    if !matches!(parameter.location(), VariableLocation::CONTEXT) {
                        continue;
                    }
                    let param_index = parameter.index().wrapping_sub(scope.context_header_length());
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::to_int(scope_info.get(info_index));
                    info = <BitField<bool, 6, 1>>::update::<
                        { <BitField<bool, 6, 1>>::MASK_BOOL },
                        0,
                        { BIT_FIELD_SHIFT_6 },
                    >(info as u32, true) as i32;
                    info = BitField::<u32, 7, 16, u32>::update::<
                        { BitField::<u32, 7, 16, u32>::MASK_U32 },
                        { BitField::<u32, 7, 16, u32>::MAX },
                        { BIT_FIELD_SHIFT_7 },
                    >(info as u32, i as u32) as i32;
                    scope_info.set(info_index, Smi::from_int(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // DCHECK_EQ(index, scope_info->saved_class_variable_info_index());
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = scope.as_class_scope_mut().class_variable();
                // DCHECK_EQ(class_variable->location(), VariableLocation::CONTEXT);
                if has_inlined_local_names {
                    scope_info.set(index, Smi::from_int(class_variable.index()));
                    index = index.wrapping_add(1);
                } else {
                    scope_info.set_object(
                        index,
                        TaggedObject::from_tagged_impl(class_variable.name().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            // DCHECK_EQ(index, scope_info->function_variable_info_index());
            if has_function_name {
                let var = scope.as_declaration_scope_mut().function_var();
                let mut var_index: i32 = -1;
                let name = TaggedObject::from_tagged_impl(Smi::zero().base);
                if !var.is_null() {
                    var_index = var.index();
                    name.assign(var.name().deref().base.base);
                }
                scope_info.set_object(index, name, mode.deref());
                index = index.wrapping_add(1);
                scope_info.set(index, Smi::from_int(var_index));
                index = index.wrapping_add(1);
                // DCHECK(function_name_info != VariableAllocationInfo::CONTEXT || var_index == scope_info->context_length() -
                //     1);
            }
            // DCHECK_EQ(index, scope_info->inferred_function_name_index());
            if has_inferred_function_name {
                // The inferred function name is taken from the SFI.
                index = index.wrapping_add(1);
            }
            // If present, add the outer scope info.
            // DCHECK_EQ(index, scope_info->outer_scope_info_index());
            if has_outer_scope_info {
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(outer_scope.to_handle_checked().deref().base.base),
                    mode.deref(),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if scope.is_module_scope() {
                // DCHECK_EQ(index, scope_info->module_info_index());
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(module_info.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // DCHECK_EQ(index, scope_info->module_variables_index());
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count));
                // DCHECK_EQ(index, scope_info->module_variables_hashtable_index());
                // DCHECK_EQ(has_module_vars_hashtable, scope_info->has_module_variables_hashtable());
                if has_module_vars_hashtable {
                    // DCHECK_EQ(module_var_number, module_vars_count);
                    scope_info.set_object(
                        index,
                        TaggedObject::from_tagged_impl(module_vars_hashtable.deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // DCHECK_EQ(index, scope_info->dependent_code_index());
            if has_dependent_code != 0 {
                let roots = ReadOnlyRoots::from_isolate(isolate);
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(DependentCode::empty_dependent_code(roots.p()).base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
            if scope.is_function_scope() {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = scope.as_declaration_scope_mut();
                let count = func_scope.num_parameters().min(31);
                for i in 0..count {
                    let unused = !func_scope.parameter(i).is_used();
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                scope_info.set(index, Smi::from31_bit_pattern(unused_parameter_bits as i32));
                index = index.wrapping_add(1);
            }
        }
        // DCHECK_EQ(index, scope_info_handle->length());
        // DCHECK_EQ(length, scope_info_handle->length());
        // DCHECK_EQ(parameter_count, scope_info_handle->parameter_count());
        // DCHECK_EQ(scope->num_heap_slots(), scope_info_handle->context_length());
        scope_info_handle
    }

    pub unsafe fn create_local_isolate(
        isolate: Ptr<LocalIsolate>,
        zone: Ptr<Zone>,
        scope: Ptr<Scope>,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> Handle_2<Self> {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range = scope.locals();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let var = *begin.deref();
            match var.location() {
                VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                VariableLocation::MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            begin.inc();
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info = VariableAllocationInfo::NONE;
        if scope.is_declaration_scope() && scope.as_declaration_scope_mut().has_this_declaration() {
            let var = scope.as_declaration_scope_mut().receiver();
            if !var.is_used() {
                receiver_info = VariableAllocationInfo::UNUSED;
            } else if var.is_context_slot() {
                receiver_info = VariableAllocationInfo::CONTEXT;
            } else {
                // DCHECK(var->is_parameter());
                receiver_info = VariableAllocationInfo::STACK;
            }
        } else {
            receiver_info = VariableAllocationInfo::NONE;
        }
        // DCHECK(module_vars_count == 0 || scope->is_module_scope());
        // Make sure we allocate the correct amount.
        // DCHECK_EQ(scope->context_local_count(), context_local_count);
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names = context_local_count < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let allocates_arguments = scope.is_function_scope() && !scope.as_declaration_scope_mut().arguments().is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = scope.is_function_scope();
        // Determine use and location of the function variable if it is present.
        let mut function_name_info = VariableAllocationInfo::NONE;
        if scope.is_function_scope() {
            if !scope.as_declaration_scope_mut().function_var().is_null() {
                let var = scope.as_declaration_scope_mut().function_var();
                if !var.is_used() {
                    function_name_info = VariableAllocationInfo::UNUSED;
                } else if var.is_context_slot() {
                    function_name_info = VariableAllocationInfo::CONTEXT;
                } else {
                    // DCHECK(var->is_stack_local());
                    function_name_info = VariableAllocationInfo::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = VariableAllocationInfo::UNUSED;
            }
        } else if scope.is_module_scope() || scope.is_script_scope() || scope.is_eval_scope() {
            // Always reserve space for the debug name in the scope info.
            function_name_info = VariableAllocationInfo::UNUSED;
        } else {
            function_name_info = VariableAllocationInfo::NONE;
        }
        let has_brand: bool = if scope.is_class_scope() {
            !scope.as_class_scope_mut().brand().is_null()
        } else {
            scope.is_constructor_scope() && scope.as_declaration_scope_mut().class_scope_has_private_brand()
        };
        let should_save_class_variable: bool =
            if scope.is_class_scope() { scope.as_class_scope_mut().should_save_class_variable() } else { false };
        let has_function_name = !matches!(function_name_info, VariableAllocationInfo::NONE);
        let parameter_count: i32 =
            if scope.is_declaration_scope() { scope.as_declaration_scope_mut().num_parameters() } else { 0 };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = <DirectHandle<SourceTextModuleInfo>>::new();
        if scope.is_module_scope() {
            module_info = SourceTextModuleInfo::make_local_isolate(isolate, zone, scope.as_module_scope_mut().module());
        }
        let mut function_kind = FunctionKind::NormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
        if scope.is_declaration_scope() {
            function_kind = scope.as_declaration_scope_mut().function_kind();
            sloppy_eval_can_extend_vars = scope.as_declaration_scope_mut().sloppy_eval_can_extend_vars();
        }
        // DCHECK_IMPLIES(sloppy_eval_can_extend_vars, scope->has_context_extension_slot());
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so module_index() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable =
            scope.is_module_scope() && module_vars_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let length = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::FUNCTION_NAME_ENTRIES } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if scope.is_module_scope() {
                2i32.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if scope.is_function_scope() { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle_2::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable =
                HashTable::<NameToIndexHashTable, NameToIndexShape>::make_local_isolate::<{ MAX_CAPACITY }>(
                    isolate,
                    context_local_count as u32,
                    AllocationType::Old,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                );
        }
        let mut module_vars_hashtable = Handle_2::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable =
                HashTable::<NameToIndexHashTable, NameToIndexShape>::make_local_isolate::<{ MAX_CAPACITY }>(
                    isolate,
                    module_vars_count as u32,
                    AllocationType::Old,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                );
        }
        let scope_info_handle = isolate.factory().new_scope_info::<LocalIsolate>(length, AllocationType::Old);
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info = scope_info_handle.deref();
            rt::object!(WriteBarrierModeScope, mut mode = scope_info.get_write_barrier_mode(no_gc));
            let mut has_simple_parameters = false;
            if scope.is_function_scope() {
                let function_scope = scope.as_declaration_scope_mut();
                has_simple_parameters = function_scope.has_simple_parameters();
            }
            // Encode the flags.
            let flags = ScopeInfoFlags::new()
                .with_scope_type(scope.scope_type())
                .with_sloppy_eval_can_extend_vars(sloppy_eval_can_extend_vars)
                .with_language_mode(scope.language_mode())
                .with_declaration_scope(scope.is_declaration_scope())
                .with_receiver_variable(receiver_info)
                .with_class_scope_has_private_brand(has_brand)
                .with_has_saved_class_variable(should_save_class_variable)
                .with_allocates_arguments(allocates_arguments)
                .with_function_variable(function_name_info)
                .with_has_inferred_function_name(has_inferred_function_name)
                .with_has_simple_parameters(has_simple_parameters)
                .with_function_kind(function_kind)
                .with_has_outer_scope_info(has_outer_scope_info)
                .with_is_debug_evaluate_scope(false)
                .with_force_context_allocation(scope.force_context_for_language_mode())
                .with_private_name_lookup_skips_outer_class(scope.private_name_lookup_skips_outer_class())
                .with_has_context_extension_slot(scope.has_context_extension_slot())
                .with_is_hidden(scope.is_hidden())
                .with_is_wrapped_function(scope.is_wrapped_function())
                .with_has_context_cells(scope.has_context_cells())
                .with_is_hoisted_in_context(scope.is_hoisted_in_context());
            scope_info.set_flags(flags, RELAXED_STORE);
            scope_info.set_parameter_count(parameter_count);
            scope_info.set_context_local_count(context_local_count);
            scope_info.set_position_info_start(scope.start_position());
            scope_info.set_position_info_end(scope.end_position());
            if scope.is_module_scope() {
                scope_info.set_module_variable_count(module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                scope_info.set_context_local_names_hashtable(
                    local_names_hashtable.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = scope_info.module_variables_index();
            let mut module_var_number: i32 = 0;
            let range_2 = scope.locals();
            let begin_2 = range_2.begin_mut();
            let end_2 = range_2.end_mut();
            while !begin_2.eq(end_2) {
                let var = *begin_2.deref();
                match var.location() {
                    VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = var.index().wrapping_sub(scope.context_header_length());
                        // DCHECK_LE(0, local_index);
                        // DCHECK_LT(local_index, context_local_count);
                        let mut info = <BitField<VariableMode, 0, 4>>::encode(var.mode())
                            | <BitField<InitializationFlag, 4, 1>>::encode(var.initialization_flag())
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(var.maybe_assigned())
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(var.is_static_flag());
                        let position = var.initializer_position();
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(scope.start_position()).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            info = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        if has_inlined_local_names {
                            scope_info.set_object(
                                context_local_base.wrapping_add(local_index),
                                TaggedObject::from_tagged_impl(var.name().deref().base.base),
                                mode.deref(),
                            );
                        } else {
                            NameToIndexHashTable::add::<_, { MAX_CAPACITY }>(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::from_handle_internalized_string(var.name()),
                                local_index,
                            );
                            // DCHECK_EQ(*new_table, *local_names_hashtable);
                        }
                        scope_info.set(context_local_info_base.wrapping_add(local_index), Smi::from_int(info as i32));
                    }
                    VariableLocation::MODULE => {
                        scope_info.set_object(
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / TAGGED_SIZE as usize) as i32),
                            TaggedObject::from_tagged_impl(var.name().deref().base.base),
                            mode.deref(),
                        );
                        scope_info.set(
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / TAGGED_SIZE as usize) as i32),
                            Smi::from_int(var.index()),
                        );
                        let mut properties = <BitField<VariableMode, 0, 4>>::encode(var.mode())
                            | <BitField<InitializationFlag, 4, 1>>::encode(var.initialization_flag())
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(var.maybe_assigned())
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(var.is_static_flag());
                        let position = var.initializer_position();
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(scope.start_position()).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            properties = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField::<u32, 7, 16, u32>::update::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        scope_info.set(
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / TAGGED_SIZE as usize) as i32,
                            ),
                            Smi::from_int(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            NameToIndexHashTable::add::<_, { MAX_CAPACITY }>(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::from_handle_internalized_string(var.name()),
                                module_var_number,
                            );
                            // DCHECK_EQ(*new_table, *module_vars_hashtable);
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                begin_2.inc();
            }
            if scope.is_declaration_scope() {
                // Mark contexts slots with the parameter number they represent. We walk
                // the list of parameters. That can include duplicate entries if a
                // parameter name is repeated. By walking upwards, we'll automatically
                // mark the context slot with the highest parameter number that uses this
                // variable. That will be the parameter number that is represented by the
                // context slot. All lower parameters will only be available on the stack
                // through the arguments object.
                for i in 0..parameter_count {
                    let parameter = scope.as_declaration_scope_mut().parameter(i);
                    if !matches!(parameter.location(), VariableLocation::CONTEXT) {
                        continue;
                    }
                    let param_index = parameter.index().wrapping_sub(scope.context_header_length());
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::to_int(scope_info.get(info_index));
                    info = <BitField<bool, 6, 1>>::update::<
                        { <BitField<bool, 6, 1>>::MASK_BOOL },
                        0,
                        { BIT_FIELD_SHIFT_6 },
                    >(info as u32, true) as i32;
                    info = BitField::<u32, 7, 16, u32>::update::<
                        { BitField::<u32, 7, 16, u32>::MASK_U32 },
                        { BitField::<u32, 7, 16, u32>::MAX },
                        { BIT_FIELD_SHIFT_7 },
                    >(info as u32, i as u32) as i32;
                    scope_info.set(info_index, Smi::from_int(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // DCHECK_EQ(index, scope_info->saved_class_variable_info_index());
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = scope.as_class_scope_mut().class_variable();
                // DCHECK_EQ(class_variable->location(), VariableLocation::CONTEXT);
                if has_inlined_local_names {
                    scope_info.set(index, Smi::from_int(class_variable.index()));
                    index = index.wrapping_add(1);
                } else {
                    scope_info.set_object(
                        index,
                        TaggedObject::from_tagged_impl(class_variable.name().deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            // DCHECK_EQ(index, scope_info->function_variable_info_index());
            if has_function_name {
                let var = scope.as_declaration_scope_mut().function_var();
                let mut var_index: i32 = -1;
                let name = TaggedObject::from_tagged_impl(Smi::zero().base);
                if !var.is_null() {
                    var_index = var.index();
                    name.assign(var.name().deref().base.base);
                }
                scope_info.set_object(index, name, mode.deref());
                index = index.wrapping_add(1);
                scope_info.set(index, Smi::from_int(var_index));
                index = index.wrapping_add(1);
                // DCHECK(function_name_info != VariableAllocationInfo::CONTEXT || var_index == scope_info->context_length() -
                //     1);
            }
            // DCHECK_EQ(index, scope_info->inferred_function_name_index());
            if has_inferred_function_name {
                // The inferred function name is taken from the SFI.
                index = index.wrapping_add(1);
            }
            // If present, add the outer scope info.
            // DCHECK_EQ(index, scope_info->outer_scope_info_index());
            if has_outer_scope_info {
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(outer_scope.to_handle_checked().deref().base.base),
                    mode.deref(),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if scope.is_module_scope() {
                // DCHECK_EQ(index, scope_info->module_info_index());
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(module_info.deref().base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // DCHECK_EQ(index, scope_info->module_variables_index());
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count));
                // DCHECK_EQ(index, scope_info->module_variables_hashtable_index());
                // DCHECK_EQ(has_module_vars_hashtable, scope_info->has_module_variables_hashtable());
                if has_module_vars_hashtable {
                    // DCHECK_EQ(module_var_number, module_vars_count);
                    scope_info.set_object(
                        index,
                        TaggedObject::from_tagged_impl(module_vars_hashtable.deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // DCHECK_EQ(index, scope_info->dependent_code_index());
            if has_dependent_code != 0 {
                let roots = ReadOnlyRoots::from_local_isolate(isolate);
                scope_info.set_object(
                    index,
                    TaggedObject::from_tagged_impl(DependentCode::empty_dependent_code(roots.p()).base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
            if scope.is_function_scope() {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = scope.as_declaration_scope_mut();
                let count = func_scope.num_parameters().min(31);
                for i in 0..count {
                    let unused = !func_scope.parameter(i).is_used();
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                scope_info.set(index, Smi::from31_bit_pattern(unused_parameter_bits as i32));
                index = index.wrapping_add(1);
            }
        }
        // DCHECK_EQ(index, scope_info_handle->length());
        // DCHECK_EQ(length, scope_info_handle->length());
        // DCHECK_EQ(parameter_count, scope_info_handle->parameter_count());
        // DCHECK_EQ(scope->num_heap_slots(), scope_info_handle->context_length());
        scope_info_handle
    }
}

rt::forward!(ScopeInfo as Create<Isolate>: create(isolate: Ptr<Isolate>, zone: Ptr<Zone>, scope: Ptr<Scope>, outer_scope: MaybeDirectHandle<ScopeInfo>) -> Handle_2<ScopeInfo> = Self::create_isolate);
rt::forward!(ScopeInfo as Create<LocalIsolate>: create(isolate: Ptr<LocalIsolate>, zone: Ptr<Zone>, scope: Ptr<Scope>, outer_scope: MaybeDirectHandle<ScopeInfo>) -> Handle_2<ScopeInfo> = Self::create_local_isolate);

impl ScopeInfo {
    pub unsafe fn create_for_with_scope(
        isolate: Ptr<Isolate>,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let has_outer_scope_info = !outer_scope.is_null();
        let length: i32 = if has_outer_scope_info { 1 } else { 0 };
        let factory = isolate.factory();
        let scope_info =
            <DirectHandle<Self>>::from_handle(factory.new_scope_info::<Isolate>(length, AllocationType::Old));
        // Encode the flags.
        let flags = ScopeInfoFlags::new()
            .with_scope_type(ScopeType::WITH_SCOPE)
            .with_sloppy_eval_can_extend_vars(false)
            .with_language_mode(LanguageMode::Sloppy)
            .with_declaration_scope(false)
            .with_receiver_variable(VariableAllocationInfo::NONE)
            .with_class_scope_has_private_brand(false)
            .with_has_saved_class_variable(false)
            .with_allocates_arguments(false)
            .with_function_variable(VariableAllocationInfo::NONE)
            .with_has_simple_parameters(true)
            .with_function_kind(FunctionKind::NormalFunction)
            .with_has_outer_scope_info(has_outer_scope_info)
            .with_is_debug_evaluate_scope(false)
            .with_force_context_allocation(false)
            .with_private_name_lookup_skips_outer_class(false)
            .with_has_context_extension_slot(true)
            .with_is_hidden(false)
            .with_is_wrapped_function(false)
            .with_is_hoisted_in_context(false);
        scope_info.set_flags(flags, RELAXED_STORE);
        scope_info.set_parameter_count(0);
        scope_info.set_context_local_count(0);
        scope_info.set_position_info_start(0);
        scope_info.set_position_info_end(0);
        let mut index: i32 = 0;
        // DCHECK_EQ(index, scope_info->function_variable_info_index());
        // DCHECK_EQ(index, scope_info->inferred_function_name_index());
        // DCHECK_EQ(index, scope_info->outer_scope_info_index());
        if has_outer_scope_info {
            let outer = outer_scope.to_handle_checked().deref();
            scope_info.set_object(
                index,
                TaggedObject::from_tagged_impl(outer.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, scope_info->dependent_code_index());
        // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
        // DCHECK_EQ(index, scope_info->length());
        // DCHECK_EQ(length, scope_info->length());
        // DCHECK_EQ(0, scope_info->parameter_count());
        // DCHECK_EQ(scope_info->context_header_length(), scope_info->context_length());
        scope_info
    }

    pub unsafe fn create_global_this_binding(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::Script)
    }

    pub unsafe fn create_for_empty_function(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        let scope_info = Self::create_for_bootstrapping(isolate, BootstrappingType::Function);
        if V8_FLAGS.function_context_cells.to_value() {
            // An empty function scope will set the has_context_cells flag, since it is
            // set to true for all function scopes with the number of context locals (in
            // this case zero) below the threshold
            // v8_flags.function_context_cells_max_size.
            scope_info.set_flags(scope_info.flags().with_has_context_cells(true), RELAXED_STORE);
        }
        scope_info
    }

    pub unsafe fn create_for_native_context(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::Native)
    }

    pub unsafe fn create_for_shadow_realm_native_context(isolate: Ptr<Isolate>) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::ShadowRealm)
    }

    pub unsafe fn create_for_bootstrapping(isolate: Ptr<Isolate>, type_: BootstrappingType) -> DirectHandle<Self> {
        let parameter_count: i32 = 0;
        let is_empty_function = matches!(type_, BootstrappingType::Function);
        let is_native_context = matches!(type_, BootstrappingType::Native | BootstrappingType::ShadowRealm);
        let is_script = matches!(type_, BootstrappingType::Script);
        let is_shadow_realm = matches!(type_, BootstrappingType::ShadowRealm);
        let context_local_count: i32 = if is_empty_function || is_native_context { 0 } else { 1 };
        let has_inferred_function_name = is_empty_function;
        // NOTE: Local names are always inlined here, since context_local_count < 2.
        rt::dcheck!(context_local_count < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let length: i32 = 2 * context_local_count
            + if is_empty_function { Self::FUNCTION_NAME_ENTRIES } else { 0 }
            + if has_inferred_function_name { 1 } else { 0 }
            + if is_empty_function { 1 } else { 0 };
        let factory = isolate.factory();
        let scope_info =
            <DirectHandle<Self>>::from_handle(factory.new_scope_info::<Isolate>(length, AllocationType::ReadOnly));
        // Encode the flags.
        rt::dcheck!(!(is_shadow_realm || is_script) || !is_empty_function);
        // We don't know the value of this flag, so set defensively.
        let flags = ScopeInfoFlags::new()
            .with_scope_type(if is_empty_function {
                ScopeType::FUNCTION_SCOPE
            } else if is_shadow_realm {
                ScopeType::SHADOW_REALM_SCOPE
            } else {
                ScopeType::SCRIPT_SCOPE
            })
            .with_sloppy_eval_can_extend_vars(false)
            .with_language_mode(LanguageMode::Sloppy)
            .with_declaration_scope(true)
            .with_receiver_variable(if is_script {
                VariableAllocationInfo::CONTEXT
            } else {
                VariableAllocationInfo::UNUSED
            })
            .with_class_scope_has_private_brand(false)
            .with_has_saved_class_variable(false)
            .with_allocates_arguments(matches!(type_, BootstrappingType::Function) && !is_empty_function)
            .with_function_variable(if is_empty_function {
                VariableAllocationInfo::UNUSED
            } else {
                VariableAllocationInfo::NONE
            })
            .with_has_inferred_function_name(has_inferred_function_name)
            .with_has_simple_parameters(true)
            .with_function_kind(FunctionKind::NormalFunction)
            .with_has_outer_scope_info(false)
            .with_is_debug_evaluate_scope(false)
            .with_force_context_allocation(false)
            .with_private_name_lookup_skips_outer_class(false)
            .with_has_context_extension_slot(is_native_context)
            .with_is_hidden(false)
            .with_is_wrapped_function(false)
            .with_has_context_cells(false)
            .with_is_hoisted_in_context(false);
        let raw_scope_info = scope_info.deref();
        raw_scope_info.set_flags(flags, RELAXED_STORE);
        raw_scope_info.set_parameter_count(parameter_count);
        raw_scope_info.set_context_local_count(context_local_count);
        raw_scope_info.set_position_info_start(0);
        raw_scope_info.set_position_info_end(0);
        let mut index: i32 = 0;
        // Here we add info for context-allocated "this".
        // DCHECK_EQ(index, raw_scope_info->context_local_names_index());
        let roots = ReadOnlyRoots::from_isolate(isolate);
        if context_local_count != 0 {
            raw_scope_info.set_object(
                index,
                TaggedObject::from_tagged_impl(roots.this_string().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->context_local_infos_index());
        if context_local_count > 0 {
            let value: u32 = 8388497;
            raw_scope_info.set(index, Smi::from_int(value as i32));
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->function_variable_info_index());
        if is_empty_function {
            raw_scope_info.set_object(
                index,
                TaggedObject::from_tagged_impl(roots.empty_string().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
            raw_scope_info.set(index, Smi::zero());
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->inferred_function_name_index());
        if has_inferred_function_name {
            raw_scope_info.set_object(
                index,
                TaggedObject::from_tagged_impl(roots.empty_string().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->outer_scope_info_index());
        // DCHECK_EQ(index, raw_scope_info->dependent_code_index());
        // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
        if is_empty_function {
            // unused parameters
            raw_scope_info.set(index, Smi::zero());
            index = index.wrapping_add(1);
        }
        scope_info
    }

    // DCHECK_LT(static_cast<unsigned>(index), static_cast<unsigned>(length()));
    pub unsafe fn get(&self, index: i32) -> TaggedObject {
        self.data().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_load::<TaggedObject>()
    }

    /// Setter that doesn't need write barrier.
    pub unsafe fn set(&self, index: i32, value: TaggedSmi) {
        rt::dcheck!((index as u32) < self.length() as u32);
        rt::dcheck!(HeapObject::is_smi_object(TaggedObject::from_tagged_impl(value.base)));
        self.data_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.p().cast(),
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Setter with explicit barrier mode.
    pub unsafe fn set_object(&self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        rt::dcheck!((index as u32) < self.length() as u32);
        self.data_mut().cast::<TaggedMember<Object>>().offset(index as isize).relaxed_store(
            self.p().cast(),
            value,
            mode,
        );
    }

    pub unsafe fn copy_elements(
        &self,
        isolate: Ptr<Isolate>,
        dst_index: i32,
        src: Tagged<Self>,
        src_index: i32,
        len: i32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        // DCHECK_LE(src_index + len, src->length());
        let dst_slot = self.raw_field_of_element_at(dst_index);
        let src_slot = src.raw_field_of_element_at(src_index);
        isolate.heap_mut().copy_range_compressed_object_slot(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            dst_slot,
            src_slot,
            len as u32,
            mode,
        );
    }

    pub unsafe fn raw_field_of_element_at(&self, index: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new((self.p().raw() as usize).wrapping_add(Self::offset_of_element_at(index) as usize))
    }

    pub unsafe fn length(&self) -> i32 {
        // allocated_size() represents the total size in bytes of the object, as
        // computed from flags, context_local_count, and possibly
        // module_variable_count. Subtract the fixed header and convert the
        // remaining bytes into variable-part slots.
        self.allocated_size().wrapping_sub(Self::offset_of_data_start()) / TAGGED_SIZE
    }

    pub unsafe fn empty(isolate: Ptr<Isolate>) -> Tagged<Self> {
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_scope_info())
    }

    pub unsafe fn is_empty(&self) -> bool {
        heap_object::eq(
            self.p().cast(),
            ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(self.p().cast()))
                .empty_scope_info()
                .base
                .base
                .base,
        )
    }

    /// Return the type of this scope.
    // DCHECK(!this->is_empty());
    pub unsafe fn scope_type(&self) -> ScopeType { self.flags().scope_type() }

    pub unsafe fn is_script_scope(&self) -> bool {
        matches!(self.scope_type(), ScopeType::SCRIPT_SCOPE) || matches!(self.scope_type(), ScopeType::REPL_MODE_SCOPE)
    }

    /// Does this scope make a sloppy eval call?
    pub unsafe fn sloppy_eval_can_extend_vars(&self) -> bool {
        let sloppy_eval_can_extend_vars = self.flags().sloppy_eval_can_extend_vars();
        rt::dcheck!(!sloppy_eval_can_extend_vars || is_sloppy(self.language_mode()));
        rt::dcheck!(!sloppy_eval_can_extend_vars || self.is_declaration_scope());
        sloppy_eval_can_extend_vars
    }

    /// Return the language mode of this scope.
    pub unsafe fn language_mode(&self) -> LanguageMode { self.flags().language_mode() }

    /// True if this scope is a (var) declaration scope.
    pub unsafe fn is_declaration_scope(&self) -> bool { self.flags().declaration_scope() }

    /// Return the number of context slots for code if a context is allocated. This
    /// number consists of three parts:
    ///  1. Size of header for every context.
    ///  2. One context slot per context allocated local.
    ///  3. One context slot for the function name if it is context allocated.
    /// Parameters allocated in the context count as context allocated locals. If
    /// no contexts are allocated for this scope context_length returns 0.
    pub unsafe fn context_length(&self) -> i32 {
        let context_locals = self.context_local_count();
        let function_name_context_slot = self.has_context_allocated_function_name();
        let force_context = self.flags().force_context_allocation();
        let has_context = context_locals > 0
            || force_context
            || function_name_context_slot
            || matches!(self.scope_type(), ScopeType::WITH_SCOPE)
            || matches!(self.scope_type(), ScopeType::CLASS_SCOPE)
            || (matches!(self.scope_type(), ScopeType::BLOCK_SCOPE)
                && self.sloppy_eval_can_extend_vars()
                && self.is_declaration_scope())
            || (matches!(self.scope_type(), ScopeType::FUNCTION_SCOPE) && self.sloppy_eval_can_extend_vars())
            || matches!(self.scope_type(), ScopeType::MODULE_SCOPE);
        if !has_context {
            return 0;
        }
        self.context_header_length().wrapping_add(context_locals).wrapping_add(if function_name_context_slot {
            1
        } else {
            0
        })
    }

    /// Needs to be kept in sync with Scope::unique_id_in_script and
    /// SharedFunctionInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(&self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if self.is_script_scope()
            || matches!(self.scope_type(), ScopeType::EVAL_SCOPE)
            || matches!(self.scope_type(), ScopeType::MODULE_SCOPE)
        {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if self.is_wrapped_function_scope() {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        self.start_position().wrapping_add(is_default_constructor(self.function_kind()) as i32)
    }

    pub unsafe fn has_context_extension_slot(&self) -> bool { self.flags().has_context_extension_slot() }

    /// Returns true if there is a context with created context extension
    /// (meaningful only for contexts that call sloppy eval, see
    /// sloppy_eval_can_extend_vars()).
    pub unsafe fn some_context_has_extension(&self) -> bool { self.flags().some_context_has_extension() }

    pub unsafe fn mark_some_context_has_extension(&self) {
        self.set_flags(self.flags().with_some_context_has_extension(true), RELAXED_STORE);
    }

    pub unsafe fn context_header_length(&self) -> i32 {
        (if self.has_context_extension_slot() {
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            ContextField::MIN_CONTEXT_SLOTS
        }) as i32
    }

    /// Does this scope declare a "this" binding?
    pub unsafe fn has_receiver(&self) -> bool {
        !matches!(self.flags().receiver_variable(), VariableAllocationInfo::NONE)
    }

    /// Does this scope declare a "this" binding, and the "this" binding is stack-
    /// or context-allocated?
    pub unsafe fn has_allocated_receiver(&self) -> bool {
        // The receiver is allocated and needs to be deserialized during reparsing
        // when:
        // 1. During the initial parsing, it's been observed that the inner
        //    scopes are accessing this, so the receiver should be allocated
        //    again. This can be inferred when the receiver variable is
        //    recorded as being allocated on the stack or context.
        // 2. The scope is created as a debug evaluate scope, so this is not
        //    an actual reparse, we are not sure if the inner scope will access
        //    this, but the receiver should be allocated just in case.
        let allocation = self.flags().receiver_variable();
        matches!(allocation, VariableAllocationInfo::STACK | VariableAllocationInfo::CONTEXT)
            || self.is_debug_evaluate_scope()
    }

    /// Does this scope has class brand (for private methods)? If it's a class
    /// scope, this indicates whether the class has a private brand. If it's a
    /// constructor scope, this indicates whether it needs to initialize the
    /// brand.
    pub unsafe fn class_scope_has_private_brand(&self) -> bool { self.flags().class_scope_has_private_brand() }

    /// Does this scope contain a saved class variable for checking receivers of
    /// static private methods?
    pub unsafe fn has_saved_class_variable(&self) -> bool { self.flags().has_saved_class_variable() }

    pub unsafe fn is_sloppy_normal_js_function(&self) -> bool {
        matches!(self.function_kind(), FunctionKind::NormalFunction) && is_sloppy(self.language_mode())
    }

    pub unsafe fn can_only_access_fixed_formal_parameters(&self) -> bool {
        rt::dcheck!(!self.is_empty());
        let function_kind = self.function_kind();
        // Can't be a SloppyNormalJSFunction.
        // TODO(dcarney): Make this function kind filter exact. It's currently
        //                fine if it's not as this results in conservation
        //                optimizations.
        // Can't have arguments allocated in the frame for any reason since this
        // indicates potential reachability.
        // Can't have rest parameters.
        !self.is_sloppy_normal_js_function()
            && matches!(function_kind, FunctionKind::NormalFunction | FunctionKind::ArrowFunction)
            && !self.flags().allocates_arguments()
            && self.has_simple_parameters()
    }

    pub unsafe fn has_function_name(&self) -> bool {
        !matches!(self.flags().function_variable(), VariableAllocationInfo::NONE)
    }

    pub unsafe fn has_context_allocated_function_name(&self) -> bool {
        matches!(self.flags().function_variable(), VariableAllocationInfo::CONTEXT)
    }

    pub unsafe fn has_inferred_function_name(&self) -> bool { self.flags().has_inferred_function_name() }

    pub unsafe fn has_shared_function_name(&self) -> bool {
        self.function_name().ne(SharedFunctionInfo::NO_SHARED_NAME_SENTINEL.base)
    }

    pub unsafe fn set_function_name(&self, name: TaggedUnion<Union<Smi, String>, TaggedObject>) {
        rt::dcheck!(self.has_function_name());
        // DCHECK(IsString(name) || name == SharedFunctionInfo::NO_SHARED_NAME_SENTINEL);
        rt::dcheck!(!self.has_context_allocated_function_name() || is_internalized_string(name.base));
        self.set_function_variable_info_name(name, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn set_inferred_function_name(&self, name: Tagged<String>) {
        rt::dcheck!(self.has_inferred_function_name());
        self.set_inferred_function_name_union(TaggedUnion::from_tagged(name), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Returns true if this ScopeInfo is linked to an outer ScopeInfo.
    pub unsafe fn has_outer_scope_info(&self) -> bool { self.flags().has_outer_scope_info() }

    /// Returns true if this ScopeInfo was created for a debug-evaluate scope.
    pub unsafe fn is_debug_evaluate_scope(&self) -> bool { self.flags().is_debug_evaluate_scope() }

    /// Can be used to mark a ScopeInfo that looks like a with-scope as actually
    /// being a debug-evaluate scope.
    pub unsafe fn set_is_debug_evaluate_scope(&self) {
        check!(!self.is_empty(), c"!this->IsEmpty()");
        rt::dcheck!(matches!(self.scope_type(), ScopeType::WITH_SCOPE));
        self.set_flags(self.flags().with_is_debug_evaluate_scope(true), RELAXED_STORE);
    }

    /// Returns true if this ScopeInfo was created for a scope that skips the
    /// closest outer class when resolving private names.
    pub unsafe fn private_name_lookup_skips_outer_class(&self) -> bool {
        self.flags().private_name_lookup_skips_outer_class()
    }

    /// REPL mode scopes allow re-declaraction of let and const variables. They
    /// come from debug evaluate but are different to is_debug_evaluate_scope().
    pub unsafe fn is_repl_mode_scope(&self) -> bool { matches!(self.scope_type(), ScopeType::REPL_MODE_SCOPE) }

    // DCHECK_IMPLIES(flags().is_wrapped_function(), scope_type() == FUNCTION_SCOPE);
    pub unsafe fn is_wrapped_function_scope(&self) -> bool { self.flags().is_wrapped_function() }

    /// Return if contexts are allocated for this scope.
    pub unsafe fn has_context(&self) -> bool { self.context_length() > 0 }

    // DCHECK(has_function_name());
    pub unsafe fn function_name(&self) -> TaggedUnion<Union<Smi, String>, TaggedObject> {
        self.function_variable_info_name()
    }

    // DCHECK(has_inferred_function_name());
    pub unsafe fn inferred_function_name_2(&self) -> TaggedObject {
        TaggedObject::from_tagged_impl(self.inferred_function_name().base.base)
    }

    /// The function's name if it is non-empty, otherwise the inferred name or an
    /// empty string.
    pub unsafe fn function_debug_name(&self) -> Tagged<String> {
        if !self.has_function_name() {
            return Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        let mut name = self.function_name().base;
        if is_string(name) && cast::<String, Object, _, Tagged<String>>(name).length() > 0 {
            return cast::<String, Object, _, _>(name);
        }
        if self.has_inferred_function_name() {
            name = self.inferred_function_name_2();
            if is_string(name) {
                return cast::<String, Object, _, _>(name);
            }
        }
        Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string())
    }

    /// Position information accessors.
    // DCHECK(!this->is_empty());
    pub unsafe fn start_position(&self) -> i32 { self.position_info_start() }

    // DCHECK(!this->is_empty());
    pub unsafe fn end_position(&self) -> i32 { self.position_info_end() }

    pub unsafe fn set_position_info(&self, start: i32, end: i32) {
        rt::dcheck!(!self.is_empty());
        rt::dcheck!(start <= end);
        self.set_position_info_start(start);
        self.set_position_info_end(end);
    }

    // DCHECK(has_outer_scope_info());
    pub unsafe fn outer_scope_info_2(&self) -> Tagged<Self> { cast::<Self, Self, _, _>(self.outer_scope_info()) }

    // DCHECK(scope_type() == MODULE_SCOPE);
    pub unsafe fn module_descriptor_info(&self) -> Tagged<SourceTextModuleInfo> {
        cast::<SourceTextModuleInfo, FixedArray, _, _>(self.module_info())
    }

    // DCHECK(has_inlined_local_names());
    pub unsafe fn context_inlined_local_name(&self, var: i32) -> Tagged<String> { self.context_local_names(var) }

    /// Return the mode of the given context local.
    pub unsafe fn context_local_mode(&self, var: i32) -> VariableMode {
        let value = self.context_local_infos(var);
        <BitField<VariableMode, 0, 4>>::decode(value as u32)
    }

    /// Return whether the given context local variable is static.
    pub unsafe fn context_local_is_static_flag(&self, var: i32) -> IsStaticFlag {
        let value = self.context_local_infos(var);
        <BitField<IsStaticFlag, 23, 1>>::decode(value as u32)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn context_local_init_flag(&self, var: i32) -> InitializationFlag {
        let value = self.context_local_infos(var);
        <BitField<InitializationFlag, 4, 1>>::decode(value as u32)
    }

    pub unsafe fn context_local_is_parameter(&self, var: i32) -> bool {
        let value = self.context_local_infos(var);
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(value as u32)
    }

    pub unsafe fn context_local_parameter_number(&self, var: i32) -> u32 {
        rt::dcheck!(self.context_local_is_parameter(var));
        let value = self.context_local_infos(var);
        BitField::<u32, 7, 16, u32>::decode::<{ BitField::<u32, 7, 16, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_7 }>(
            value as u32,
        )
    }

    pub unsafe fn context_local_initializer_position(&self, var: i32) -> i32 {
        rt::dcheck!(!self.context_local_is_parameter(var));
        let value = self.context_local_infos(var);
        let position = BitField::<u32, 7, 16, u32>::decode::<
            { BitField::<u32, 7, 16, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_7 },
        >(value as u32) as i32;
        if position == BitField::<u32, 7, 16, u32>::MAX as i32 {
            return MAX_INT;
        }
        self.start_position().wrapping_add(position)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn context_local_maybe_assigned_flag(&self, var: i32) -> MaybeAssignedFlag {
        let value = self.context_local_infos(var);
        <BitField<MaybeAssignedFlag, 5, 1>>::decode(value as u32)
    }

    /// Return true if this local was introduced by the compiler, and should not be
    /// exposed to the user in a debugger.
    /// LINT.IfChange(variable_is_synthetic)
    pub unsafe fn variable_is_synthetic(name: Tagged<String>) -> bool {
        // There's currently no flag stored on the ScopeInfo to indicate that a
        // variable is a compiler-introduced temporary. However, to avoid conflict
        // with user declarations, the current temporaries like .generator_object and
        // .result start with a dot, so we can use that as a flag. It's a hack!
        name.length() == 0
            || name.get(0) == b'.' as u16
            || name.get(0) == b'#' as u16
            || name.equals(Tagged::from_tagged_internalized_string(get_read_only_roots().this_string()))
    }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:variable_is_synthetic)

    // DCHECK_EQ(scope_type(), MODULE_SCOPE);
    pub unsafe fn module_variable_count_2(&self) -> i32 { self.module_variable_count() }

    /// Lookup metadata of a MODULE-allocated variable.  Return 0 if there is no
    /// module variable with the given name (the index value of a MODULE variable
    /// is never 0).
    pub unsafe fn module_index(
        &self,
        name: Tagged<String>,
        mode: Ptr<VariableMode>,
        init_flag: Ptr<InitializationFlag>,
        maybe_assigned_flag: Ptr<MaybeAssignedFlag>,
        initializer_position: Ptr<i32>,
    ) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        rt::dcheck!(matches!(self.scope_type(), ScopeType::MODULE_SCOPE));
        rt::dcheck!(!mode.is_null());
        rt::dcheck!(!init_flag.is_null());
        rt::dcheck!(!maybe_assigned_flag.is_null());
        if self.has_module_variables_hashtable() {
            let i = self.module_variables_hashtable().lookup(Tagged::from_tagged(name));
            if i == -1 {
                return 0;
            }
            rt::dcheck!(i < self.module_variable_count());
            // DCHECK(name->Equals(module_variables_name(i)));
            let mut index: i32 = 0;
            self.module_variable(i, Ptr::null(), index.p(), mode, init_flag, maybe_assigned_flag, initializer_position);
            return index;
        }
        let module_vars_count = self.module_variable_count();
        for i in 0..module_vars_count {
            let var_name = self.module_variables_name(i);
            if name.equals(var_name) {
                let mut index: i32 = 0;
                self.module_variable(
                    i,
                    Ptr::null(),
                    index.p(),
                    mode,
                    init_flag,
                    maybe_assigned_flag,
                    initializer_position,
                );
                return index;
            }
        }
        0
    }

    pub unsafe fn inlined_local_names_lookup(&self, name: Tagged<String>) -> i32 {
        let local_count = self.context_local_count_2();
        for i in 0..local_count {
            if name.base.base.eq(self.context_inlined_local_name(i).base.base) {
                return i;
            }
        }
        -1
    }

    pub unsafe fn context_slot_index_with_lookup_result(
        &self,
        name: Tagged<String>,
        lookup_result: Ptr<VariableLookupResult>,
    ) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        rt::dcheck!(!lookup_result.is_null());
        rt::dcheck!(!self.is_empty() || self.context_local_count() == 0);
        let index: i32 = if self.has_inlined_local_names() {
            self.inlined_local_names_lookup(name)
        } else {
            self.context_local_names_hashtable().lookup(Tagged::from_tagged(name))
        };
        if index != -1 {
            lookup_result.m().mode = self.context_local_mode(index);
            lookup_result.m().is_static_flag = self.context_local_is_static_flag(index);
            lookup_result.m().init_flag = self.context_local_init_flag(index);
            lookup_result.m().maybe_assigned_flag = self.context_local_maybe_assigned_flag(index);
            lookup_result.m().is_repl_mode = self.is_repl_mode_scope();
            lookup_result.m().initializer_position = if self.context_local_is_parameter(index) {
                NO_SOURCE_POSITION
            } else {
                self.context_local_initializer_position(index)
            };
            let context_slot = self.context_header_length().wrapping_add(index);
            rt::dcheck!(context_slot < self.context_length());
            return context_slot;
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the local context slot
    /// index for a given slot name if the slot is present; otherwise
    /// returns a value < 0. The name must be an internalized string.
    /// If the slot is present and mode != nullptr, sets *mode to the corresponding
    /// mode for that variable.
    pub unsafe fn context_slot_index(&self, name: Tagged<String>) -> i32 {
        let mut lookup_result = rt::room!(VariableLookupResult);
        self.context_slot_index_with_lookup_result(name, lookup_result.p())
    }

    /// Lookup support for serialized scope info.  Returns the name and index of
    /// the saved class variable in context local slots if scope is a class scope
    /// and it contains static private methods that may be accessed.
    pub unsafe fn saved_class_variable(&self) -> pair<Tagged<String>, i32> {
        rt::dcheck!(self.flags().has_saved_class_variable());
        let class_variable_info = self.saved_class_variable_info();
        if self.has_inlined_local_names() {
            // The saved class variable info corresponds to the context slot index.
            // DCHECK(class_variable_info.is_smi());
            let index = class_variable_info.to_smi().value().wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32);
            rt::dcheck!(index >= 0);
            rt::dcheck!(index < self.context_local_count());
            let name = self.context_inlined_local_name(index);
            make_pair::<Ptr<Tagged<String>>, Ptr<i32>, _, _, Tagged<String>, i32>(name, index)
        } else {
            // The saved class variable info corresponds to the name.
            let name = cast::<Name, Union<Name, Smi>, _, Tagged<Name>>(class_variable_info);
            let table = self.context_local_names_hashtable();
            let index = table.lookup(name);
            rt::dcheck!(index >= 0);
            rt::dcheck!(is_string_heap_object(name.base));
            make_pair::<Tagged<String>, Ptr<i32>, _, _, Tagged<String>, i32>(
                cast::<String, Name, _, Tagged<String>>(name),
                index,
            )
        }
    }

    /// Lookup support for serialized scope info.  Returns the receiver context
    /// slot index if scope has a "this" binding, and the binding is
    /// context-allocated.  Otherwise returns a value < 0.
    pub unsafe fn receiver_context_slot_index(&self) -> i32 {
        if matches!(self.flags().receiver_variable(), VariableAllocationInfo::CONTEXT) {
            return self.context_header_length();
        }
        -1
    }

    /// Returns the first parameter context slot index.
    pub unsafe fn parameters_start_index(&self) -> i32 {
        if matches!(self.flags().receiver_variable(), VariableAllocationInfo::CONTEXT) {
            return self.context_header_length().wrapping_add(1);
        }
        self.context_header_length()
    }

    /// Same as above but works without knowing the name.
    pub unsafe fn function_context_slot_index(&self) -> i32 {
        if self.has_context_allocated_function_name() {
            return self.function_variable_info_context_or_stack_slot_index();
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the function context
    /// slot index if the function name is present and context-allocated (named
    /// function expressions, only), otherwise returns a value < 0. The name
    /// must be an internalized string.
    pub unsafe fn function_context_slot_index_with_name(&self, name: Tagged<String>) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        if self.has_context_allocated_function_name() {
            rt::dcheck!(!self.has_function_name() || is_internalized_string(self.function_name().base));
            if self.function_name().eq(name.base.base) {
                return self.function_variable_info_context_or_stack_slot_index();
            }
        }
        -1
    }

    pub unsafe fn function_kind(&self) -> FunctionKind { self.flags().function_kind() }

    pub unsafe fn context_local_names_index(&self) -> i32 {
        Self::convert_offset_to_index(self.context_local_names_offset())
    }

    pub unsafe fn context_local_infos_index(&self) -> i32 {
        Self::convert_offset_to_index(self.context_local_infos_offset())
    }

    pub unsafe fn saved_class_variable_info_index(&self) -> i32 {
        Self::convert_offset_to_index(self.saved_class_variable_info_offset())
    }

    pub unsafe fn function_variable_info_index(&self) -> i32 {
        Self::convert_offset_to_index(self.function_variable_info_offset())
    }

    pub unsafe fn inferred_function_name_index(&self) -> i32 {
        Self::convert_offset_to_index(self.inferred_function_name_offset())
    }

    pub unsafe fn outer_scope_info_index(&self) -> i32 { Self::convert_offset_to_index(self.outer_scope_info_offset()) }

    pub unsafe fn module_info_index(&self) -> i32 { Self::convert_offset_to_index(self.module_info_offset()) }

    pub unsafe fn module_variable_count_index(&self) -> i32 {
        Self::convert_offset_to_index(Self::MODULE_VARIABLE_COUNT_OFFSET)
    }

    pub unsafe fn module_variables_index(&self) -> i32 { Self::convert_offset_to_index(self.module_variables_offset()) }

    pub unsafe fn module_variables_hashtable_index(&self) -> i32 {
        Self::convert_offset_to_index(self.module_variables_hashtable_offset())
    }

    /// Get metadata of i-th MODULE-allocated variable, where 0 <= i <
    /// module_variable_count.  The metadata is returned via out-arguments, which may
    /// be nullptr if the corresponding information is not requested
    pub unsafe fn module_variable(
        &self,
        i: i32,
        name: Ptr<Tagged<String>>,
        index: Ptr<i32>,
        mode: Ptr<VariableMode>,
        init_flag: Ptr<InitializationFlag>,
        maybe_assigned_flag: Ptr<MaybeAssignedFlag>,
        initializer_position: Ptr<i32>,
    ) {
        let properties = self.module_variables_properties(i);
        if !name.is_null() {
            *name.m() = self.module_variables_name(i);
        }
        if !index.is_null() {
            *index.m() = self.module_variables_index_with_i32(i);
            rt::dcheck!(*index != 0);
        }
        if !mode.is_null() {
            *mode.m() = <BitField<VariableMode, 0, 4>>::decode(properties as u32);
        }
        if !init_flag.is_null() {
            *init_flag.m() = <BitField<InitializationFlag, 4, 1>>::decode(properties as u32);
        }
        if !maybe_assigned_flag.is_null() {
            *maybe_assigned_flag.m() = <BitField<MaybeAssignedFlag, 5, 1>>::decode(properties as u32);
        }
        if !initializer_position.is_null() {
            let position = BitField::<u32, 7, 16, u32>::decode::<
                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                { BIT_FIELD_SHIFT_7 },
            >(properties as u32) as i32;
            if position == BitField::<u32, 7, 16, u32>::MAX as i32 {
                *initializer_position.m() = MAX_INT;
            } else {
                *initializer_position.m() = self.start_position().wrapping_add(position);
            }
        }
    }

    pub unsafe fn dependent_code_index(&self) -> i32 { Self::convert_offset_to_index(self.dependent_code_offset()) }

    pub unsafe fn unused_parameter_bits_index(&self) -> i32 {
        Self::convert_offset_to_index(self.unused_parameter_bits_offset())
    }

    pub unsafe fn hash(&self) -> u32 {
        // Hash ScopeInfo based on its start and end position.
        // Note: Ideally we'd also have the script ID. But since we only use the
        // hash in a debug-evaluate cache, we don't worry too much about collisions.
        rt::dcheck!(!self.is_empty());
        hash_combine_i32(
            self.flags_with_relaxed_load_tag(RELAXED_LOAD),
            Ptr::to(&mut self.start_position()),
            Ptr::to(&mut self.end_position()),
        ) as u32
    }
}

pub unsafe fn print_variable_allocation_info(os: Ptr<ostream>, var_info: VariableAllocationInfo) -> Ptr<ostream> {
    match var_info {
        VariableAllocationInfo::NONE => print_str(os, c"NONE".p()),
        VariableAllocationInfo::STACK => print_str(os, c"STACK".p()),
        VariableAllocationInfo::CONTEXT => print_str(os, c"CONTEXT".p()),
        VariableAllocationInfo::UNUSED => print_str(os, c"UNUSED".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<VariableAllocationInfo>: op_shl(os: Self, var_info: VariableAllocationInfo) -> Self = print_variable_allocation_info);

impl ModuleRequest {
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        mut specifier: DirectHandle<String>,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle<FixedArray>,
        mut position: i32,
    ) -> Handle_2<Self> {
        indirect_handle_with_isolate(
            FactoryBase::<Factory>::make_ref_2::<
                Self,
                { AllocationType::Old as u8 },
                String,
                Handle_2<String>,
                ModuleImportPhase,
                FixedArray,
                i32,
                Isolate,
            >(&*isolate.factory(), specifier.p(), phase.p(), import_attributes.p(), position.p()),
            isolate,
        )
    }

    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        mut specifier: DirectHandle<String>,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle<FixedArray>,
        mut position: i32,
    ) -> Handle_2<Self> {
        indirect_handle_with_isolate_local_isolate(isolate.factory().make_ref_2::<Self, { AllocationType::Old as u8 }, String, Handle_2<String>, ModuleImportPhase, FixedArray, i32, LocalIsolate>(specifier.p(), phase.p(), import_attributes.p(), position.p()), isolate)
    }
}

impl SourceTextModuleInfoEntry {
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        mut export_name: DirectHandleString,
        mut local_name: DirectHandleString,
        mut import_name: DirectHandleString,
        mut module_request: i32,
        mut cell_index: i32,
        mut beg_pos: i32,
        mut end_pos: i32,
    ) -> Handle_2<Self> {
        indirect_handle_with_isolate(
            FactoryBase::<Factory>::make_string::<Isolate>(
                &*isolate.factory(),
                export_name.p(),
                local_name.p(),
                import_name.p(),
                module_request.p(),
                cell_index.p(),
                beg_pos.p(),
                end_pos.p(),
            ),
            isolate,
        )
    }

    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        mut export_name: DirectHandleString,
        mut local_name: DirectHandleString,
        mut import_name: DirectHandleString,
        mut module_request: i32,
        mut cell_index: i32,
        mut beg_pos: i32,
        mut end_pos: i32,
    ) -> Handle_2<Self> {
        indirect_handle_with_isolate_local_isolate(
            isolate.factory().make_string::<LocalIsolate>(
                export_name.p(),
                local_name.p(),
                import_name.p(),
                module_request.p(),
                cell_index.p(),
                beg_pos.p(),
                end_pos.p(),
            ),
            isolate,
        )
    }
}

rt::forward!(SourceTextModuleInfoEntry as Make<Isolate>: make(isolate: Ptr<Isolate>, export_name: DirectHandleString, local_name: DirectHandleString, import_name: DirectHandleString, module_request: i32, cell_index: i32, beg_pos: i32, end_pos: i32) -> Handle_2<SourceTextModuleInfoEntry> = Self::make_isolate);
rt::forward!(SourceTextModuleInfoEntry as Make<LocalIsolate>: make(isolate: Ptr<LocalIsolate>, export_name: DirectHandleString, local_name: DirectHandleString, import_name: DirectHandleString, module_request: i32, cell_index: i32, beg_pos: i32, end_pos: i32) -> Handle_2<SourceTextModuleInfoEntry> = Self::make_local_isolate);

impl SourceTextModuleInfo {
    pub unsafe fn make_isolate(
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        descr: Ptr<SourceTextModuleDescriptor>,
    ) -> DirectHandle<Self> {
        // Serialize module requests.
        let size = SetAstModuleRequest::size(&*descr.module_requests()) as i32;
        let module_requests = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            size as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let range = descr.module_requests();
        let begin = SetAstModuleRequest::begin(&*range);
        let end = SetAstModuleRequest::end(&*range);
        while ne_tree_const_iterator(begin, end) {
            let elem = begin.deref();
            let serialized_module_request = (*elem).serialize_isolate(isolate);
            module_requests.set_value(
                (*elem).index() as u32,
                TaggedObject::from_tagged_impl(serialized_module_request.deref().base.base),
                DEFAULT_MODE,
            );
            begin.inc();
        }
        // Serialize special exports.
        let special_exports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.special_exports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_2 = descr.special_exports();
        for entry in rt::values(range_2.begin(), range_2.end()) {
            let serialized_entry = entry.serialize(isolate);
            special_exports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.namespace_imports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_3 = descr.namespace_imports();
        let begin_2 = range_3.begin();
        let end_2 = range_3.end();
        while map::ne_tree_const_iterator(begin_2, end_2) {
            let entry = *begin_2.deref();
            let serialized_entry = entry.second.serialize(isolate);
            namespace_imports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            begin_2.inc();
        }
        // Serialize regular exports.
        let regular_exports = descr.serialize_regular_exports_isolate(isolate, zone);
        // Serialize regular imports.
        let regular_imports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.regular_imports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_4 = descr.regular_imports();
        let begin_3 = range_4.begin();
        let end_3 = range_4.end();
        while map::ne_tree_const_iterator(begin_3, end_3) {
            let elem = begin_3.deref();
            let serialized_entry = elem.second.serialize(isolate);
            regular_imports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            begin_3.inc();
        }
        let result = isolate.factory().new_source_text_module_info::<Isolate>();
        result.set_value(
            Self::MODULE_REQUESTS_INDEX,
            TaggedObject::from_tagged_impl(module_requests.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::SPECIAL_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(special_exports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::REGULAR_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_exports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::NAMESPACE_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(namespace_imports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::REGULAR_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_imports.deref().base.base),
            DEFAULT_MODE,
        );
        result
    }

    pub unsafe fn make_local_isolate(
        isolate: Ptr<LocalIsolate>,
        zone: Ptr<Zone>,
        descr: Ptr<SourceTextModuleDescriptor>,
    ) -> DirectHandle<Self> {
        // Serialize module requests.
        let size = SetAstModuleRequest::size(&*descr.module_requests()) as i32;
        let module_requests = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            size as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let range = descr.module_requests();
        let begin = SetAstModuleRequest::begin(&*range);
        let end = SetAstModuleRequest::end(&*range);
        while ne_tree_const_iterator(begin, end) {
            let elem = begin.deref();
            let serialized_module_request = (*elem).serialize_local_isolate(isolate);
            module_requests.set_value(
                (*elem).index() as u32,
                TaggedObject::from_tagged_impl(serialized_module_request.deref().base.base),
                DEFAULT_MODE,
            );
            begin.inc();
        }
        // Serialize special exports.
        let special_exports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.special_exports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_2 = descr.special_exports();
        for entry in rt::values(range_2.begin(), range_2.end()) {
            let serialized_entry = entry.serialize(isolate);
            special_exports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.namespace_imports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_3 = descr.namespace_imports();
        let begin_2 = range_3.begin();
        let end_2 = range_3.end();
        while map::ne_tree_const_iterator(begin_2, end_2) {
            let entry = *begin_2.deref();
            let serialized_entry = entry.second.serialize(isolate);
            namespace_imports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            begin_2.inc();
        }
        // Serialize regular exports.
        let regular_exports = descr.serialize_regular_exports_local_isolate(isolate, zone);
        // Serialize regular imports.
        let regular_imports = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            descr.regular_imports().size() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_4 = descr.regular_imports();
        let begin_3 = range_4.begin();
        let end_3 = range_4.end();
        while map::ne_tree_const_iterator(begin_3, end_3) {
            let elem = begin_3.deref();
            let serialized_entry = elem.second.serialize(isolate);
            regular_imports.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            begin_3.inc();
        }
        let result = isolate.factory().new_source_text_module_info::<LocalIsolate>();
        result.set_value(
            Self::MODULE_REQUESTS_INDEX,
            TaggedObject::from_tagged_impl(module_requests.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::SPECIAL_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(special_exports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::REGULAR_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_exports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::NAMESPACE_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(namespace_imports.deref().base.base),
            DEFAULT_MODE,
        );
        result.set_value(
            Self::REGULAR_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_imports.deref().base.base),
            DEFAULT_MODE,
        );
        result
    }

    /// Accessors for [regular_exports].
    pub unsafe fn regular_export_count(&self) -> u32 {
        let len = *Ptr::to(&mut self.regular_exports().ulength()).value_move();
        rt::dcheck!(len % Self::REGULAR_EXPORT_LENGTH == 0);
        len / Self::REGULAR_EXPORT_LENGTH
    }

    pub unsafe fn regular_export_local_name(&self, i: i32) -> Tagged<String> {
        cast::<String, Object, _, _>(
            self.regular_exports()
                .get((i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH) + Self::REGULAR_EXPORT_LOCAL_NAME_OFFSET),
        )
    }

    pub unsafe fn regular_export_cell_index(&self, i: i32) -> i32 {
        Smi::to_int(self.regular_exports().get(
            (i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH).wrapping_add(Self::REGULAR_EXPORT_CELL_INDEX_OFFSET),
        ))
    }

    pub unsafe fn regular_export_export_names(&self, i: i32) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.regular_exports().get(
            (i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH).wrapping_add(Self::REGULAR_EXPORT_EXPORT_NAMES_OFFSET),
        ))
    }

    /// Whether the module has at least one `export * from '...'` statement.
    pub unsafe fn has_star_exports(&self) -> bool {
        let exports = self.special_exports();
        let length = *Ptr::to(&mut exports.ulength()).value_move();
        for i in 0..length {
            // Star exports are the only special exports without a name.
            if is_undefined(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(exports.get(i))
                    .export_name()
                    .base,
            ) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn to_string(type_: ScopeType) -> Ptr<i8> {
    match type_ {
        ScopeType::EVAL_SCOPE => c"EVAL_SCOPE".p(),
        ScopeType::FUNCTION_SCOPE => c"FUNCTION_SCOPE".p(),
        ScopeType::MODULE_SCOPE => c"MODULE_SCOPE".p(),
        ScopeType::SCRIPT_SCOPE => c"SCRIPT_SCOPE".p(),
        ScopeType::CATCH_SCOPE => c"CATCH_SCOPE".p(),
        ScopeType::BLOCK_SCOPE => c"BLOCK_SCOPE".p(),
        ScopeType::CLASS_SCOPE => c"CLASS_SCOPE".p(),
        ScopeType::WITH_SCOPE => c"WITH_SCOPE".p(),
        ScopeType::SHADOW_REALM_SCOPE => c"SHADOW_REALM_SCOPE".p(),
        ScopeType::REPL_MODE_SCOPE => c"REPL_MODE_SCOPE".p(),
    }
}
