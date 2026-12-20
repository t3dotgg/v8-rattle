// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/scope-info-inl.h, src/objects/scope-info.cc, src/objects/scope-info.h

use std::ptr;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::lib::map;
use crate::lib::atomic::{AtomicScopeInfoFlags, MEMORY_ORDER_RELAXED, __atomic_base};
use crate::lib::map::{
    MapConstIteratorSourceTextModuleDescriptorEntry, MapConstIteratorSourceTextModuleDescriptorEntry_2,
    MapPairZoneAllocator,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::SetAstModuleRequest;
use crate::lib::tree::{
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeSourceTextModuleDescriptorEntry_2, __tree_const_iterator,
    ne_tree_const_iterator,
};
use crate::lib::utility::{make_pair, pair};
use crate::src::ast::{ast_value_factory, modules};
use crate::src::ast::ast::UndefinedValue;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    AstModuleRequest, AstRawStringComparer, NewFixedArray, SourceTextModuleDescriptor, SourceTextModuleDescriptorEntry,
};
use crate::src::ast::scopes::{ClassScope, Create, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15,
    BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_21, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24,
    BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_29,
    BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_9,
    BIT_FIELD_SIZE_1, BitField,
};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, InitializationFlag, IsStaticFlag, LANGUAGE_MODE_SIZE, LanguageMode, MAX_INT,
    MaybeAssignedFlag, MinimumCapacity, NO_SOURCE_POSITION, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag,
    RelaxedStoreTag, SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE, ScopeType, TAGGED_SIZE, VariableAllocationInfo,
    VariableLocation, VariableMode, is_sloppy,
};
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::hashing::hash_combine_scope_info_flags;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory_base;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{AllocateRaw, AllocateRawArray, FactoryBase, IndirectHandle, RootsTable};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::heap_object;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::dependent_code::{DependentCode, DependentCode_2};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{FunctionKind, is_default_constructor};
use crate::src::objects::hash_table::{HashTable, HashTableBase, NameToIndexHashTable, NameToIndexShape};
use crate::src::objects::heap_object::{
    HeapObject, is_dependent_code, is_name_to_index_hash_table, is_oddball, is_scope_info, is_string,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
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
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_internalized_string, src::objects::heap_object::is_internalized_string_heap_object,
    src::objects::heap_object::is_string_heap_object,
};

#[inline]
pub unsafe fn print_scope_type(os: *mut ostream, type_: ScopeType) -> *mut ostream { print_str(os, to_string(type_)) }

rt::forward!(*mut ostream as OpShl<ScopeType>: op_shl(os: Self, type_: ScopeType) -> Self = print_scope_type);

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
const _: () = assert!(LANGUAGE_MODE_SIZE == (1i32 << BIT_FIELD_SIZE_1) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoFlags {
    pub base: BitFieldGroup<ScopeInfoFlags, u32>,
}

impl ScopeInfoFlags {
    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { self.base.get::<ScopeType, 0, 4, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_scope_type(self, value: ScopeType) -> Self {
        self.base.with::<_, 0, 4, { <BitField<ScopeType, 0, 4>>::MASK_SCOPE_TYPE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(self) -> bool {
        self.base.get::<bool, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_sloppy_eval_can_extend_vars(self, value: bool) -> Self {
        self.base.with::<_, 4, 1, { <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn language_mode(self) -> LanguageMode {
        self.base.get::<LanguageMode, 5, 1, { <BitField<LanguageMode, 5, 1>>::MASK_LANGUAGE_MODE }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_language_mode(self, value: LanguageMode) -> Self {
        self.base
            .with_language_mode::<5, { <BitField<LanguageMode, 5, 1>>::MASK_LANGUAGE_MODE }, { BIT_FIELD_SHIFT_5 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn declaration_scope(self) -> bool {
        self.base.get::<bool, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_declaration_scope(self, value: bool) -> Self {
        self.base.with::<_, 6, 1, { <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn receiver_variable(self) -> VariableAllocationInfo {
        self.base.get::<VariableAllocationInfo, 7, 2, { <BitField<VariableAllocationInfo, 7, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_7 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_receiver_variable(self, value: VariableAllocationInfo) -> Self {
        self.base.with::<_, 7, 2, { <BitField<VariableAllocationInfo, 7, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_7 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool {
        self.base.get::<bool, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_class_scope_has_private_brand(self, value: bool) -> Self {
        self.base.with::<_, 9, 1, { <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_saved_class_variable(self) -> bool {
        self.base.get::<bool, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_saved_class_variable(self, value: bool) -> Self {
        self.base.with::<_, 10, 1, { <BitField<bool, 10, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_10 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn allocates_arguments(self) -> bool {
        self.base.get::<bool, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_allocates_arguments(self, value: bool) -> Self {
        self.base.with::<_, 11, 1, { <BitField<bool, 11, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_11 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_variable(self) -> VariableAllocationInfo {
        self.base.get::<VariableAllocationInfo, 12, 2, { <BitField<VariableAllocationInfo, 12, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_12 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_function_variable(self, value: VariableAllocationInfo) -> Self {
        self.base.with::<_, 12, 2, { <BitField<VariableAllocationInfo, 12, 2>>::MASK_VARIABLE_ALLOCATION_INFO }, { BIT_FIELD_SHIFT_12 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_inferred_function_name(self) -> bool {
        self.base.get::<bool, 14, 1, { <BitField<bool, 14, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_inferred_function_name(self, value: bool) -> Self {
        self.base.with::<_, 14, 1, { <BitField<bool, 14, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_14 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_simple_parameters(self) -> bool {
        self.base.get::<bool, 15, 1, { <BitField<bool, 15, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_simple_parameters(self, value: bool) -> Self {
        self.base.with::<_, 15, 1, { <BitField<bool, 15, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_15 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.base.get::<FunctionKind, 16, 5, { <BitField<FunctionKind, 16, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_16 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base
            .with::<_, 16, 5, { <BitField<FunctionKind, 16, 5>>::MASK_FUNCTION_KIND }, { BIT_FIELD_SHIFT_16 }, 0, 0, 0>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_outer_scope_info(self) -> bool {
        self.base.get::<bool, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_outer_scope_info(self, value: bool) -> Self {
        self.base.with::<_, 21, 1, { <BitField<bool, 21, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_21 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_debug_evaluate_scope(self) -> bool {
        self.base.get::<bool, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_debug_evaluate_scope(self, value: bool) -> Self {
        self.base.with::<_, 22, 1, { <BitField<bool, 22, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_22 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn force_context_allocation(self) -> bool {
        self.base.get::<bool, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_force_context_allocation(self, value: bool) -> Self {
        self.base.with::<_, 23, 1, { <BitField<bool, 23, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_23 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool {
        self.base.get::<bool, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_private_name_lookup_skips_outer_class(self, value: bool) -> Self {
        self.base.with::<_, 24, 1, { <BitField<bool, 24, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_24 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool {
        self.base.get::<bool, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_context_extension_slot(self, value: bool) -> Self {
        self.base.with::<_, 25, 1, { <BitField<bool, 25, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_25 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn some_context_has_extension(self) -> bool {
        self.base.get::<bool, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_some_context_has_extension(self, value: bool) -> Self {
        self.base.with::<_, 26, 1, { <BitField<bool, 26, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_26 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_hidden(self, value: bool) -> Self {
        self.base.with::<_, 27, 1, { <BitField<bool, 27, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_27 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_wrapped_function(self) -> bool {
        self.base.get::<bool, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_wrapped_function(self, value: bool) -> Self {
        self.base.with::<_, 28, 1, { <BitField<bool, 28, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_28 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn has_context_cells(self) -> bool {
        self.base.get::<bool, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_has_context_cells(self, value: bool) -> Self {
        self.base.with::<_, 29, 1, { <BitField<bool, 29, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_29 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool {
        self.base.get::<bool, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_is_hoisted_in_context(self, value: bool) -> Self {
        self.base.with::<_, 30, 1, { <BitField<bool, 30, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_30 }, 0, 0, 0>(value)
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
    pub unsafe fn data(this: *const Self) -> *const [TaggedMember<Object>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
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
    pub unsafe fn has_simple_parameters(this: *const Self) -> bool { Self::flags(this).has_simple_parameters() }

    #[inline]
    pub unsafe fn has_context_cells(this: *const Self) -> bool { Self::flags(this).has_context_cells() }

    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool { Self::flags(this).is_hoisted_in_context() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> ScopeInfoFlags { Self::flags_with_relaxed_load_tag(this, RELAXED_LOAD) }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> i32 { Self::parameter_count_2(this) }

    #[inline]
    pub unsafe fn context_local_count(this: *const Self) -> i32 { Self::context_local_count_2(this) }

    // -----------------------------------------------------------------------
    // Named field accessors.

    /// Named field accessors.
    #[inline]
    pub unsafe fn flags_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> ScopeInfoFlags {
        __atomic_base::load(&raw const (*this).flags.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: ScopeInfoFlags, p2: RelaxedStoreTag) {
        __atomic_base::store(&raw mut (*this).flags.base, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn parameter_count_2(this: *const Self) -> i32 { (*this).parameter_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).parameter_count,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn context_local_count_2(this: *const Self) -> i32 { (*this).context_local_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_context_local_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).context_local_count,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_start(this: *const Self) -> i32 { (*this).position_info.start.load_smi().value() }

    #[inline]
    pub unsafe fn set_position_info_start(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).position_info.start,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_end(this: *const Self) -> i32 { (*this).position_info.end.load_smi().value() }

    #[inline]
    pub unsafe fn set_position_info_end(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).position_info.end,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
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
    pub unsafe fn module_variable_count_offset(this: *const Self) -> i32 {
        // module_variable_count is the first slot of the variable tail. It's
        // always at OFFSET_OF_DATA_START(ScopeInfo) regardless of whether the
        // field is actually present (length 0 when not a module scope).
        Self::offset_of_data_start()
    }

    #[inline]
    pub unsafe fn context_local_names_offset(this: *const Self) -> i32 {
        let is_module = matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE);
        Self::module_variable_count_offset(this).wrapping_add(if is_module { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable_offset(this: *const Self) -> i32 {
        let local_count = Self::context_local_count_2(this);
        let inlined_count: i32 = if local_count < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE { local_count } else { 0 };
        Self::context_local_names_offset(this).wrapping_add(inlined_count.wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn context_local_infos_offset(this: *const Self) -> i32 {
        let local_count = Self::context_local_count_2(this);
        let has_hashtable = local_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        Self::context_local_names_hashtable_offset(this).wrapping_add(if has_hashtable { TAGGED_SIZE } else { 0 })
    }

    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:ScopeInfoContextLocalOffsets)

    #[inline]
    pub unsafe fn saved_class_variable_info_offset(this: *const Self) -> i32 {
        Self::context_local_infos_offset(this).wrapping_add(Self::context_local_count_2(this).wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn function_variable_info_offset(this: *const Self) -> i32 {
        let has_saved_class_variable = Self::flags(this).has_saved_class_variable();
        Self::saved_class_variable_info_offset(this).wrapping_add(if has_saved_class_variable {
            TAGGED_SIZE
        } else {
            0
        })
    }

    #[inline]
    pub unsafe fn inferred_function_name_offset(this: *const Self) -> i32 {
        let has_function_variable = !matches!(Self::flags(this).function_variable(), VariableAllocationInfo::NONE);
        Self::function_variable_info_offset(this).wrapping_add(if has_function_variable {
            size_of::<FunctionVariableInfo>()
        } else {
            0usize
        } as i32)
    }

    #[inline]
    pub unsafe fn outer_scope_info_offset(this: *const Self) -> i32 {
        let has_inferred_name = Self::flags(this).has_inferred_function_name();
        Self::inferred_function_name_offset(this).wrapping_add(if has_inferred_name { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_info_offset(this: *const Self) -> i32 {
        let has_outer = Self::flags(this).has_outer_scope_info();
        Self::outer_scope_info_offset(this).wrapping_add(if has_outer { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_variables_offset(this: *const Self) -> i32 {
        let is_module = matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE);
        Self::module_info_offset(this).wrapping_add(if is_module { TAGGED_SIZE } else { 0 })
    }

    #[inline]
    pub unsafe fn module_variables_hashtable_offset(this: *const Self) -> i32 {
        let is_module = matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE);
        let mod_var_count: i32 = if is_module { Self::module_variable_count(this) } else { 0 };
        Self::module_variables_offset(this)
            .wrapping_add(mod_var_count.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
    }

    #[inline]
    pub unsafe fn dependent_code_offset(this: *const Self) -> i32 {
        Self::module_variables_hashtable_offset(this).wrapping_add(if Self::has_module_variables_hashtable(this) {
            TAGGED_SIZE
        } else {
            0
        })
    }

    #[inline]
    pub unsafe fn unused_parameter_bits_offset(this: *const Self) -> i32 {
        let has_dependent_code = Self::flags(this).sloppy_eval_can_extend_vars();
        Self::dependent_code_offset(this).wrapping_add(if has_dependent_code { TAGGED_SIZE } else { 0 })
    }

    /// Total byte size of this object (depends on flags and local counts).
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 {
        let is_function = matches!(Self::flags(this).scope_type(), ScopeType::FUNCTION_SCOPE);
        Self::unused_parameter_bits_offset(this).wrapping_add(if is_function { TAGGED_SIZE } else { 0 })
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
    pub unsafe fn module_variable_count(this: *const Self) -> i32 {
        // Only valid when scope_type == MODULE_SCOPE.
        rt::dcheck!(matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE));
        cast::<Smi, Object, _, TaggedSmi>((*(Self::data(this) as *const TaggedMember<Object>).add(0)).load_object())
            .value()
    }

    #[inline]
    pub unsafe fn set_module_variable_count(this: *mut Self, value: i32) {
        rt::dcheck!(matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE));
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).add(0),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(Smi::from_int(value).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Variable-length array accessors. Indices are bounds-checked in debug
    /// builds against the corresponding slice length.
    #[inline]
    pub unsafe fn context_local_names(this: *const Self, i: i32) -> Tagged<String> {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < Self::context_local_count_2(this));
        rt::dcheck!(Self::context_local_count_2(this) < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(Self::context_local_names_offset(this).wrapping_add(i.wrapping_mul(TAGGED_SIZE)));
        cast::<String, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable(this: *const Self) -> Tagged<NameToIndexHashTable> {
        rt::dcheck!(Self::context_local_count_2(this) >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(Self::context_local_names_hashtable_offset(this));
        cast::<NameToIndexHashTable, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_context_local_names_hashtable(
        this: *mut Self,
        value: Tagged<NameToIndexHashTable>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(Self::context_local_count_2(this) >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE);
        let slot = data_slot_index(Self::context_local_names_hashtable_offset(this));
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(slot as isize),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn context_local_infos(this: *const Self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < Self::context_local_count_2(this));
        let slot = data_slot_index(Self::context_local_infos_offset(this).wrapping_add(i.wrapping_mul(TAGGED_SIZE)));
        cast::<Smi, Object, _, TaggedSmi>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn saved_class_variable_info(this: *const Self) -> TaggedUnion<Union<Name, Smi>, TaggedObject> {
        rt::dcheck!(Self::flags(this).has_saved_class_variable());
        let slot = data_slot_index(Self::saved_class_variable_info_offset(this));
        cast::<Union<Name, Smi>, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn function_variable_info_name(this: *const Self) -> TaggedUnion<Union<Smi, String>, TaggedObject> {
        rt::dcheck!(!matches!(Self::flags(this).function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            Self::function_variable_info_offset(this).wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        cast::<Union<Smi, String>, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_function_variable_info_name(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, String>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(!matches!(Self::flags(this).function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            Self::function_variable_info_offset(this).wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(slot as isize),
            this as *mut HeapObject,
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_variable_info_context_or_stack_slot_index(this: *const Self) -> i32 {
        rt::dcheck!(!matches!(Self::flags(this).function_variable(), VariableAllocationInfo::NONE));
        let slot = data_slot_index(
            Self::function_variable_info_offset(this)
                .wrapping_add(offset_of!(FunctionVariableInfo, context_or_stack_slot_index) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn inferred_function_name(this: *const Self) -> TaggedUnion<Union<String, Undefined>> {
        rt::dcheck!(Self::flags(this).has_inferred_function_name());
        let slot = data_slot_index(Self::inferred_function_name_offset(this));
        cast::<Union<String, Undefined>, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_inferred_function_name_union(
        this: *mut Self,
        value: TaggedUnion<Union<String, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        rt::dcheck!(Self::flags(this).has_inferred_function_name());
        let slot = data_slot_index(Self::inferred_function_name_offset(this));
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(slot as isize),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> Tagged<Self> {
        rt::dcheck!(Self::flags(this).has_outer_scope_info());
        let slot = data_slot_index(Self::outer_scope_info_offset(this));
        cast::<Self, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn set_outer_scope_info(this: *mut Self, value: Tagged<Self>, mode: WriteBarrierMode) {
        rt::dcheck!(Self::flags(this).has_outer_scope_info());
        let slot = data_slot_index(Self::outer_scope_info_offset(this));
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(slot as isize),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn module_info(this: *const Self) -> Tagged<FixedArray> {
        rt::dcheck!(matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE));
        let slot = data_slot_index(Self::module_info_offset(this));
        cast::<FixedArray, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn module_variables_name(this: *const Self, i: i32) -> Tagged<String> {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < Self::module_variable_count(this));
        let slot = data_slot_index(
            Self::module_variables_offset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, name) as i32),
        );
        cast::<String, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn module_variables_index_with_i32(this: *const Self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < Self::module_variable_count(this));
        let slot = data_slot_index(
            Self::module_variables_offset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, index) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn module_variables_properties(this: *const Self, i: i32) -> i32 {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < Self::module_variable_count(this));
        let slot = data_slot_index(
            Self::module_variables_offset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, properties) as i32),
        );
        cast::<Smi, Object, _, TaggedSmi>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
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
    pub unsafe fn has_module_variables_hashtable(this: *const Self) -> bool {
        matches!(Self::flags(this).scope_type(), ScopeType::MODULE_SCOPE)
            && Self::module_variable_count(this) >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE
    }

    #[inline]
    pub unsafe fn module_variables_hashtable(this: *const Self) -> Tagged<NameToIndexHashTable> {
        rt::dcheck!(Self::has_module_variables_hashtable(this));
        let slot = data_slot_index(Self::module_variables_hashtable_offset(this));
        cast::<NameToIndexHashTable, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged<DependentCode> {
        rt::dcheck!(Self::flags(this).sloppy_eval_can_extend_vars());
        let slot = data_slot_index(Self::dependent_code_offset(this));
        cast::<DependentCode, Object, _, _>(
            (*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object(),
        )
    }
}

rt::forward!(ScopeInfo as DependentCode_2: dependent_code(this: *const Self) -> Tagged<DependentCode> = Self::dependent_code);

impl ScopeInfo {
    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged<DependentCode>, mode: WriteBarrierMode) {
        rt::dcheck!(Self::flags(this).sloppy_eval_can_extend_vars());
        let slot = data_slot_index(Self::dependent_code_offset(this));
        <TaggedMember<Object>>::store_object(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(slot as isize),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(this: *const Self) -> u32 {
        rt::dcheck!(matches!(Self::flags(this).scope_type(), ScopeType::FUNCTION_SCOPE));
        let slot = data_slot_index(Self::unused_parameter_bits_offset(this));
        Smi::to31_bit_pattern((*(Self::data(this) as *const TaggedMember<Object>).offset(slot as isize)).load_object())
    }

    /// Zero-initializes all GC-visible tagged slots (4 fixed Smi header fields
    /// plus |tail_length| variable-part slots) with `value`. Safe to call only
    /// immediately after allocation, before GC or any reader observes the
    /// object; callers pass `tail_length` explicitly because the flags-derived
    /// accessors (including length()) are not yet valid at this point.
    #[inline]
    pub unsafe fn initialize_tagged_members(this: *mut Self, value: TaggedObject, tail_length: i32) {
        // Covers the fixed TaggedMember<Smi> header slots
        // (parameter_count..position_info_end) plus the |tail_length| tail
        // slots. Matches the GC-visible range of ScopeInfo::BodyDescriptor.
        memset_tagged_slot_base(
            CompressedObjectSlot::new((this as usize).wrapping_add(offset_of!(Self, parameter_count))).base,
            TaggedUnion::from_tagged_object(value),
            Self::FIXED_TAGGED_HEADER_SLOT_COUNT.wrapping_add(tail_length) as usize,
        );
    }

    /// Return true if the local names are inlined in the scope info object.
    #[inline]
    pub unsafe fn has_inlined_local_names(this: *const Self) -> bool {
        Self::context_local_count(this) < SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE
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
    pub range: *const LocalNamesRange<ScopeInfoPtr>,
    pub index: InternalIndex,
}

impl<ScopeInfoPtr: Copy> LocalNamesRangeIterator<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, range: *const LocalNamesRange<ScopeInfoPtr>, index: InternalIndex)
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined + MaxIndex,
        Self: Table,
    {
        (*this).range = range;
        (*this).index = index;
        // DCHECK_NOT_NULL(range);
        if !<LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(*(*this).range) {
            Self::advance_hashtable_index(this);
        }
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined + MaxIndex,
        Self: Table,
    {
        // DCHECK_LT(index, range->max_index());
        InternalIndex::inc(&raw mut (*this).index);
        if <LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(*(*this).range) {
            return this;
        }
        Self::advance_hashtable_index(this);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const Self { this }

    #[inline]
    pub unsafe fn index(this: *const Self) -> i32
    where
        LocalNamesRange<ScopeInfoPtr>: Inlined,
        Self: Table,
    {
        if <LocalNamesRange<ScopeInfoPtr> as Inlined>::inlined(*(*this).range) {
            return (*this).index.as_int();
        }
        NameToIndexHashTable::index_at(<Self as Table>::table(*this).arrow(), (*this).index)
    }

    #[inline]
    pub unsafe fn scope_info(self) -> ScopeInfoPtr { (*self.range).scope_info }

    #[inline]
    pub unsafe fn advance_hashtable_index(this: *mut Self)
    where
        LocalNamesRange<ScopeInfoPtr>: MaxIndex,
        Self: Table,
    {
        let roots = get_read_only_roots();
        let max = <LocalNamesRange<ScopeInfoPtr> as MaxIndex>::max_index(*(*this).range);
        // Increment until iterator points to a valid key or max.
        while (*this).index.lt(max) {
            let key = HashTable::key_at::<
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
            >(
                <Self as Table>::table(*this).arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                (*this).index,
            );
            <Self as Table>::table(*this).arrow();
            if HashTable::<NameToIndexHashTable, NameToIndexShape>::is_key(roots, key) {
                break;
            }
            InternalIndex::inc(&raw mut (*this).index);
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
    pub unsafe fn name(this: *const Self) -> Tagged<String> {
        // DCHECK_LT(index, range->max_index());
        if (*(*this).range).inlined() {
            return ScopeInfo::context_inlined_local_name(
                (*this).scope_info().arrow().arrow().arrow(),
                (*this).index.as_int(),
            );
        }
        cast::<String, Object, _, _>(HashTable::key_at::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(
            (*this).table().arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
            (*this).index,
        ))
    }

    #[inline]
    pub unsafe fn table(self) -> Tagged<NameToIndexHashTable> {
        ScopeInfo::context_local_names_hashtable(self.scope_info().arrow().arrow().arrow())
    }
}

impl LocalNamesRangeIterator<Tagged<ScopeInfo>> {
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged<String> {
        // DCHECK_LT(index, range->max_index());
        if (*(*this).range).inlined() {
            return ScopeInfo::context_inlined_local_name((*this).scope_info().arrow(), (*this).index.as_int());
        }
        cast::<String, Object, _, _>(HashTable::key_at::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(
            (*this).table().arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
            (*this).index,
        ))
    }

    #[inline]
    pub unsafe fn table(self) -> Tagged<NameToIndexHashTable> {
        ScopeInfo::context_local_names_hashtable(self.scope_info().arrow())
    }
}

impl LocalNamesRange<DirectHandle<ScopeInfo>> {
    #[inline]
    pub unsafe fn inlined(self) -> bool { ScopeInfo::has_inlined_local_names(self.scope_info.arrow().arrow().arrow()) }

    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            ScopeInfo::context_local_count(self.scope_info.arrow().arrow().arrow()) as u32
        } else {
            HashTableBase::capacity(
                ScopeInfo::context_local_names_hashtable(self.scope_info.arrow().arrow().arrow()).arrow()
                    as *const HashTableBase,
            )
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl LocalNamesRange<Tagged<ScopeInfo>> {
    #[inline]
    pub unsafe fn inlined(self) -> bool { ScopeInfo::has_inlined_local_names(self.scope_info.arrow()) }

    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            ScopeInfo::context_local_count(self.scope_info.arrow()) as u32
        } else {
            HashTableBase::capacity(
                ScopeInfo::context_local_names_hashtable(self.scope_info.arrow()).arrow() as *const HashTableBase
            )
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl<ScopeInfoPtr: Copy> LocalNamesRange<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoPtr) -> Self { Self { scope_info } }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> LocalNamesRangeIterator<ScopeInfoPtr>
    where
        Self: Inlined + MaxIndex,
        LocalNamesRangeIterator<ScopeInfoPtr>: Table,
    {
        rt::local!(v = LocalNamesRangeIterator::<ScopeInfoPtr>::construct(this, InternalIndex::new(0)));
        *v
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> LocalNamesRangeIterator<ScopeInfoPtr>
    where
        Self: Inlined + MaxIndex,
        LocalNamesRangeIterator<ScopeInfoPtr>: Table,
    {
        rt::local!(v = LocalNamesRangeIterator::<ScopeInfoPtr>::construct(this, <Self as MaxIndex>::max_index(*this)));
        *v
    }
}

pub trait Inlined: Sized {
    unsafe fn inlined(this: Self) -> bool;
}

pub trait Table: Sized {
    unsafe fn table(this: Self) -> Tagged<NameToIndexHashTable>;
}

rt::forward!(LocalNamesRangeIterator<DirectHandle<ScopeInfo>> as Table: table(this: Self) -> Tagged<NameToIndexHashTable> = Self::table);
rt::forward!(LocalNamesRangeIterator<Tagged<ScopeInfo>> as Table: table(this: Self) -> Tagged<NameToIndexHashTable> = Self::table);

pub trait MaxIndex: Sized {
    unsafe fn max_index(this: Self) -> InternalIndex;
}

rt::forward!(LocalNamesRange<DirectHandle<ScopeInfo>> as Inlined: inlined(this: Self) -> bool = Self::inlined);
rt::forward!(LocalNamesRange<Tagged<ScopeInfo>> as Inlined: inlined(this: Self) -> bool = Self::inlined);
rt::forward!(LocalNamesRange<DirectHandle<ScopeInfo>> as MaxIndex: max_index(this: Self) -> InternalIndex = Self::max_index);
rt::forward!(LocalNamesRange<Tagged<ScopeInfo>> as MaxIndex: max_index(this: Self) -> InternalIndex = Self::max_index);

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
    if HashTableBase::capacity(a.arrow() as *const HashTableBase)
        != HashTableBase::capacity(b.arrow() as *const HashTableBase)
    {
        return false;
    }
    if HashTableBase::number_of_elements(a.arrow() as *const HashTableBase)
        != HashTableBase::number_of_elements(b.arrow() as *const HashTableBase)
    {
        return false;
    }
    let max = InternalIndex::new(HashTableBase::capacity(a.arrow() as *const HashTableBase) as usize);
    let entry = InternalIndex::new(0);
    while entry.lt(max) {
        let key_a = HashTable::key_at::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(a.arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>, entry);
        let key_b = HashTable::key_at::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(b.arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>, entry);
        if key_a.base.ne(key_b.base) {
            return false;
        }
        let value_a = NameToIndexHashTable::value_at(a.arrow(), entry);
        let value_b = NameToIndexHashTable::value_at(b.arrow(), entry);
        if value_a.base.ne(value_b.base) {
            return false;
        }
    }
    true
}

impl ScopeInfo {
    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    pub unsafe fn equals(this: *const Self, other: Tagged<Self>, out_last_checked_field: *mut i32) -> bool {
        if Self::length(this) != Self::length(other.arrow()) {
            return false;
        }
        // Fixed header fields.
        if Self::flags(this).base.to_value() != Self::flags(other.arrow()).base.to_value() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = ScopeInfoFields::Flags as i32;
        }
        if Self::parameter_count_2(this) != Self::parameter_count_2(other.arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = ScopeInfoFields::ParameterCount as i32;
        }
        if Self::context_local_count_2(this) != Self::context_local_count_2(other.arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = ScopeInfoFields::ContextLocalCount as i32;
        }
        if Self::position_info_start(this) != Self::position_info_start(other.arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = ScopeInfoFields::PositionInfoStart as i32;
        }
        if Self::position_info_end(this) != Self::position_info_end(other.arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = ScopeInfoFields::PositionInfoEnd as i32;
        }
        // Variable-part tail.
        let mut index: i32 = 0;
        while index < Self::length(this) {
            if !out_last_checked_field.is_null() {
                *out_last_checked_field = (ScopeInfoFields::VariablePartStart as i32).wrapping_add(index);
            }
            let entry = Self::get(this, index);
            let other_entry = Self::get(other.arrow(), index);
            if HeapObject::is_smi_object(entry) {
                if entry.base.ne(other_entry.base) {
                    return false;
                }
            } else {
                if Map::instance_type(
                    HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(entry).arrow()).arrow(),
                ) != Map::instance_type(
                    HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(other_entry).arrow()).arrow(),
                ) {
                    return false;
                }
                if is_string(entry) {
                    if !String::equals(
                        cast::<String, Object, _, Tagged<String>>(entry).arrow(),
                        cast::<String, Object, _, _>(other_entry),
                    ) {
                        return false;
                    }
                } else if is_scope_info(entry) {
                    if !Self::equals(
                        cast::<Self, Object, _, Tagged<Self>>(entry).arrow(),
                        cast::<Self, Object, _, _>(other_entry),
                        ptr::null_mut(),
                    ) {
                        return false;
                    }
                } else if is_source_text_module_info(entry) {
                    if !SourceTextModuleInfo::equals(
                        cast::<SourceTextModuleInfo, Object, _, Tagged<SourceTextModuleInfo>>(entry).arrow(),
                        cast::<SourceTextModuleInfo, Object, _, _>(other_entry),
                    ) {
                        return false;
                    }
                } else if is_oddball(entry) {
                    if Oddball::kind(cast::<Oddball, Object, _, Tagged<Oddball>>(entry).arrow())
                        != Oddball::kind(cast::<Oddball, Object, _, Tagged<Oddball>>(other_entry).arrow())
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
        isolate: *mut Isolate,
        zone: *mut Zone,
        scope: *mut Scope,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> Handle<Self> {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range = Scope::locals(scope);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let var = *ThreadedListBaseIterator::deref(&raw mut begin);
            match Variable::location(var) {
                VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                VariableLocation::MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info = VariableAllocationInfo::NONE;
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::as_declaration_scope_mut(scope))
        {
            let var = DeclarationScope::receiver(Scope::as_declaration_scope_mut(scope));
            if !Variable::is_used(var) {
                receiver_info = VariableAllocationInfo::UNUSED;
            } else if Variable::is_context_slot(var) {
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
        let allocates_arguments = Scope::is_function_scope(scope)
            && !DeclarationScope::arguments(Scope::as_declaration_scope_mut(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let mut function_name_info = VariableAllocationInfo::NONE;
        if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
                if !Variable::is_used(var) {
                    function_name_info = VariableAllocationInfo::UNUSED;
                } else if Variable::is_context_slot(var) {
                    function_name_info = VariableAllocationInfo::CONTEXT;
                } else {
                    // DCHECK(var->is_stack_local());
                    function_name_info = VariableAllocationInfo::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = VariableAllocationInfo::UNUSED;
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            function_name_info = VariableAllocationInfo::UNUSED;
        } else {
            function_name_info = VariableAllocationInfo::NONE;
        }
        let has_brand: bool = if Scope::is_class_scope(scope) {
            !ClassScope::brand(Scope::as_class_scope_mut(scope)).is_null()
        } else {
            Scope::is_constructor_scope(scope)
                && DeclarationScope::class_scope_has_private_brand(Scope::as_declaration_scope_mut(scope))
        };
        let should_save_class_variable: bool = if Scope::is_class_scope(scope) {
            ClassScope::should_save_class_variable(Scope::as_class_scope_mut(scope))
        } else {
            false
        };
        let has_function_name = !matches!(function_name_info, VariableAllocationInfo::NONE);
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::as_declaration_scope_mut(scope))
        } else {
            0
        };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = DirectHandle::<SourceTextModuleInfo>::new();
        if Scope::is_module_scope(scope) {
            module_info = SourceTextModuleInfo::make::<Isolate, Factory>(
                isolate,
                zone,
                ModuleScope::module(Scope::as_module_scope_mut(scope)),
            );
        }
        let mut function_kind = FunctionKind::NormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
        if Scope::is_declaration_scope(scope) {
            function_kind = DeclarationScope::function_kind(Scope::as_declaration_scope_mut(scope));
            sloppy_eval_can_extend_vars =
                DeclarationScope::sloppy_eval_can_extend_vars(Scope::as_declaration_scope_mut(scope));
        }
        // DCHECK_IMPLIES(sloppy_eval_can_extend_vars, scope->has_context_extension_slot());
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so module_index() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable =
            Scope::is_module_scope(scope) && module_vars_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let length = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::FUNCTION_NAME_ENTRIES } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if Scope::is_module_scope(scope) {
                2i32.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if Scope::is_function_scope(scope) { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make(
                isolate,
                context_local_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut module_vars_hashtable = Handle::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make(
                isolate,
                module_vars_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let scope_info_handle = FactoryBase::<Factory>::new_scope_info::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            AllocationType::Old,
        );
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info = scope_info_handle.deref();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::get_write_barrier_mode(&raw mut mode, scope_info.arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::as_declaration_scope_mut(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags = ScopeInfoFlags::new()
                .with_scope_type(Scope::scope_type(scope))
                .with_sloppy_eval_can_extend_vars(sloppy_eval_can_extend_vars)
                .with_language_mode(Scope::language_mode(scope))
                .with_declaration_scope(Scope::is_declaration_scope(scope))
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
                .with_force_context_allocation(Scope::force_context_for_language_mode(scope))
                .with_private_name_lookup_skips_outer_class(Scope::private_name_lookup_skips_outer_class(scope))
                .with_has_context_extension_slot(Scope::has_context_extension_slot(scope))
                .with_is_hidden(Scope::is_hidden(scope))
                .with_is_wrapped_function(Scope::is_wrapped_function(scope))
                .with_has_context_cells(Scope::has_context_cells(scope))
                .with_is_hoisted_in_context(Scope::is_hoisted_in_context(scope));
            Self::set_flags(scope_info.arrow(), flags, RELAXED_STORE);
            Self::set_parameter_count(scope_info.arrow(), parameter_count);
            Self::set_context_local_count(scope_info.arrow(), context_local_count);
            Self::set_position_info_start(scope_info.arrow(), Scope::start_position(scope));
            Self::set_position_info_end(scope_info.arrow(), Scope::end_position(scope));
            if Scope::is_module_scope(scope) {
                Self::set_module_variable_count(scope_info.arrow(), module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                Self::set_context_local_names_hashtable(
                    scope_info.arrow(),
                    local_names_hashtable.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::module_variables_index(scope_info.arrow());
            let mut module_var_number: i32 = 0;
            let range_2 = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase::begin_mut(range_2);
            let end_2 = ThreadedListBase::end_mut(range_2);
            while !begin_2.eq(end_2) {
                let var = *ThreadedListBaseIterator::deref(&raw mut begin_2);
                match Variable::location(var) {
                    VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = Variable::index(var).wrapping_sub(Scope::context_header_length(scope));
                        // DCHECK_LE(0, local_index);
                        // DCHECK_LT(local_index, context_local_count);
                        let mut info = <BitField<VariableMode, 0, 4>>::encode(Variable::mode(var))
                            | <BitField<InitializationFlag, 4, 1>>::encode(Variable::initialization_flag(var))
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(Variable::maybe_assigned(var))
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            info = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        if has_inlined_local_names {
                            Self::set_object(
                                scope_info.arrow(),
                                context_local_base.wrapping_add(local_index),
                                TaggedObject::from_tagged_impl(Variable::name(var).deref().base.base),
                                WriteBarrierModeScope::deref(&raw mut mode),
                            );
                        } else {
                            NameToIndexHashTable::add::<
                                _,
                                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
                                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
                            >(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::from_handle_internalized_string(Variable::name(var)),
                                local_index,
                            );
                            // DCHECK_EQ(*new_table, *local_names_hashtable);
                        }
                        Self::set(
                            scope_info.arrow(),
                            context_local_info_base.wrapping_add(local_index),
                            Smi::from_int(info as i32),
                        );
                    }
                    VariableLocation::MODULE => {
                        Self::set_object(
                            scope_info.arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / TAGGED_SIZE as usize) as i32),
                            TaggedObject::from_tagged_impl(Variable::name(var).deref().base.base),
                            WriteBarrierModeScope::deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / TAGGED_SIZE as usize) as i32),
                            Smi::from_int(Variable::index(var)),
                        );
                        let mut properties = <BitField<VariableMode, 0, 4>>::encode(Variable::mode(var))
                            | <BitField<InitializationFlag, 4, 1>>::encode(Variable::initialization_flag(var))
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(Variable::maybe_assigned(var))
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            properties = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        Self::set(
                            scope_info.arrow(),
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / TAGGED_SIZE as usize) as i32,
                            ),
                            Smi::from_int(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            NameToIndexHashTable::add::<
                                _,
                                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
                                { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
                            >(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::from_handle_internalized_string(Variable::name(var)),
                                module_var_number,
                            );
                            // DCHECK_EQ(*new_table, *module_vars_hashtable);
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBaseIterator::inc(&raw mut begin_2);
            }
            if Scope::is_declaration_scope(scope) {
                // Mark contexts slots with the parameter number they represent. We walk
                // the list of parameters. That can include duplicate entries if a
                // parameter name is repeated. By walking upwards, we'll automatically
                // mark the context slot with the highest parameter number that uses this
                // variable. That will be the parameter number that is represented by the
                // context slot. All lower parameters will only be available on the stack
                // through the arguments object.
                for i in 0..parameter_count {
                    let parameter = DeclarationScope::parameter(Scope::as_declaration_scope_mut(scope), i);
                    if !matches!(Variable::location(parameter), VariableLocation::CONTEXT) {
                        continue;
                    }
                    let param_index = Variable::index(parameter).wrapping_sub(Scope::context_header_length(scope));
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::to_int(Self::get(scope_info.arrow(), info_index));
                    info = <BitField<bool, 6, 1>>::update::<
                        { <BitField<bool, 6, 1>>::MASK_BOOL },
                        { BIT_FIELD_SHIFT_6 },
                        0,
                    >(info as u32, true) as i32;
                    info = BitField::<u32, 7, 16, u32>::update_u32::<
                        { BitField::<u32, 7, 16, u32>::MASK_U32 },
                        { BitField::<u32, 7, 16, u32>::MAX },
                        { BIT_FIELD_SHIFT_7 },
                    >(info as u32, i as u32) as i32;
                    Self::set(scope_info.arrow(), info_index, Smi::from_int(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // DCHECK_EQ(index, scope_info->saved_class_variable_info_index());
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = ClassScope::class_variable(Scope::as_class_scope_mut(scope));
                // DCHECK_EQ(class_variable->location(), VariableLocation::CONTEXT);
                if has_inlined_local_names {
                    Self::set(scope_info.arrow(), index, Smi::from_int(Variable::index(class_variable)));
                    index = index.wrapping_add(1);
                } else {
                    Self::set_object(
                        scope_info.arrow(),
                        index,
                        TaggedObject::from_tagged_impl(Variable::name(class_variable).deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            // DCHECK_EQ(index, scope_info->function_variable_info_index());
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
                let mut var_index: i32 = -1;
                let mut name = TaggedObject::from_tagged_impl(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    TaggedObject::assign(&raw mut name, Variable::name(var).deref().base.base);
                }
                Self::set_object(scope_info.arrow(), index, name, WriteBarrierModeScope::deref(&raw mut mode));
                index = index.wrapping_add(1);
                Self::set(scope_info.arrow(), index, Smi::from_int(var_index));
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
                Self::set_object(
                    scope_info.arrow(),
                    index,
                    TaggedObject::from_tagged_impl(outer_scope.to_handle_checked().deref().base.base),
                    WriteBarrierModeScope::deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                // DCHECK_EQ(index, scope_info->module_info_index());
                Self::set_object(
                    scope_info.arrow(),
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
                    Self::set_object(
                        scope_info.arrow(),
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
                Self::set_object(
                    scope_info.arrow(),
                    index,
                    TaggedObject::from_tagged_impl(DependentCode::empty_dependent_code(&raw const roots).base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
            if Scope::is_function_scope(scope) {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = Scope::as_declaration_scope_mut(scope);
                let count = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                Self::set(scope_info.arrow(), index, Smi::from31_bit_pattern(unused_parameter_bits as i32));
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
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        scope: *mut Scope,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> Handle<Self> {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range = Scope::locals(scope);
        let mut begin = ThreadedListBase::begin_mut(range);
        let end = ThreadedListBase::end_mut(range);
        while !begin.eq(end) {
            let var = *ThreadedListBaseIterator::deref(&raw mut begin);
            match Variable::location(var) {
                VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                VariableLocation::MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            ThreadedListBaseIterator::inc(&raw mut begin);
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info = VariableAllocationInfo::NONE;
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::as_declaration_scope_mut(scope))
        {
            let var = DeclarationScope::receiver(Scope::as_declaration_scope_mut(scope));
            if !Variable::is_used(var) {
                receiver_info = VariableAllocationInfo::UNUSED;
            } else if Variable::is_context_slot(var) {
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
        let allocates_arguments = Scope::is_function_scope(scope)
            && !DeclarationScope::arguments(Scope::as_declaration_scope_mut(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let mut function_name_info = VariableAllocationInfo::NONE;
        if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
                if !Variable::is_used(var) {
                    function_name_info = VariableAllocationInfo::UNUSED;
                } else if Variable::is_context_slot(var) {
                    function_name_info = VariableAllocationInfo::CONTEXT;
                } else {
                    // DCHECK(var->is_stack_local());
                    function_name_info = VariableAllocationInfo::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = VariableAllocationInfo::UNUSED;
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            function_name_info = VariableAllocationInfo::UNUSED;
        } else {
            function_name_info = VariableAllocationInfo::NONE;
        }
        let has_brand: bool = if Scope::is_class_scope(scope) {
            !ClassScope::brand(Scope::as_class_scope_mut(scope)).is_null()
        } else {
            Scope::is_constructor_scope(scope)
                && DeclarationScope::class_scope_has_private_brand(Scope::as_declaration_scope_mut(scope))
        };
        let should_save_class_variable: bool = if Scope::is_class_scope(scope) {
            ClassScope::should_save_class_variable(Scope::as_class_scope_mut(scope))
        } else {
            false
        };
        let has_function_name = !matches!(function_name_info, VariableAllocationInfo::NONE);
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::as_declaration_scope_mut(scope))
        } else {
            0
        };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = DirectHandle::<SourceTextModuleInfo>::new();
        if Scope::is_module_scope(scope) {
            module_info = SourceTextModuleInfo::make::<LocalIsolate, LocalFactory>(
                isolate,
                zone,
                ModuleScope::module(Scope::as_module_scope_mut(scope)),
            );
        }
        let mut function_kind = FunctionKind::NormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
        if Scope::is_declaration_scope(scope) {
            function_kind = DeclarationScope::function_kind(Scope::as_declaration_scope_mut(scope));
            sloppy_eval_can_extend_vars =
                DeclarationScope::sloppy_eval_can_extend_vars(Scope::as_declaration_scope_mut(scope));
        }
        // DCHECK_IMPLIES(sloppy_eval_can_extend_vars, scope->has_context_extension_slot());
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so module_index() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable =
            Scope::is_module_scope(scope) && module_vars_count >= SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE;
        let length = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::FUNCTION_NAME_ENTRIES } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if Scope::is_module_scope(scope) {
                2i32.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if Scope::is_function_scope(scope) { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make_local_isolate(
                isolate,
                context_local_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut module_vars_hashtable = Handle::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::make_local_isolate(
                isolate,
                module_vars_count as u32,
                AllocationType::Old,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let scope_info_handle = FactoryBase::<LocalFactory>::new_scope_info::<LocalIsolate>(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            length,
            AllocationType::Old,
        );
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info = scope_info_handle.deref();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::get_write_barrier_mode(&raw mut mode, scope_info.arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::as_declaration_scope_mut(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags = ScopeInfoFlags::new()
                .with_scope_type(Scope::scope_type(scope))
                .with_sloppy_eval_can_extend_vars(sloppy_eval_can_extend_vars)
                .with_language_mode(Scope::language_mode(scope))
                .with_declaration_scope(Scope::is_declaration_scope(scope))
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
                .with_force_context_allocation(Scope::force_context_for_language_mode(scope))
                .with_private_name_lookup_skips_outer_class(Scope::private_name_lookup_skips_outer_class(scope))
                .with_has_context_extension_slot(Scope::has_context_extension_slot(scope))
                .with_is_hidden(Scope::is_hidden(scope))
                .with_is_wrapped_function(Scope::is_wrapped_function(scope))
                .with_has_context_cells(Scope::has_context_cells(scope))
                .with_is_hoisted_in_context(Scope::is_hoisted_in_context(scope));
            Self::set_flags(scope_info.arrow(), flags, RELAXED_STORE);
            Self::set_parameter_count(scope_info.arrow(), parameter_count);
            Self::set_context_local_count(scope_info.arrow(), context_local_count);
            Self::set_position_info_start(scope_info.arrow(), Scope::start_position(scope));
            Self::set_position_info_end(scope_info.arrow(), Scope::end_position(scope));
            if Scope::is_module_scope(scope) {
                Self::set_module_variable_count(scope_info.arrow(), module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                Self::set_context_local_names_hashtable(
                    scope_info.arrow(),
                    local_names_hashtable.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::module_variables_index(scope_info.arrow());
            let mut module_var_number: i32 = 0;
            let range_2 = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase::begin_mut(range_2);
            let end_2 = ThreadedListBase::end_mut(range_2);
            while !begin_2.eq(end_2) {
                let var = *ThreadedListBaseIterator::deref(&raw mut begin_2);
                match Variable::location(var) {
                    VariableLocation::CONTEXT | VariableLocation::REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = Variable::index(var).wrapping_sub(Scope::context_header_length(scope));
                        // DCHECK_LE(0, local_index);
                        // DCHECK_LT(local_index, context_local_count);
                        let mut info = <BitField<VariableMode, 0, 4>>::encode(Variable::mode(var))
                            | <BitField<InitializationFlag, 4, 1>>::encode(Variable::initialization_flag(var))
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(Variable::maybe_assigned(var))
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            info = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(info, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        if has_inlined_local_names {
                            Self::set_object(
                                scope_info.arrow(),
                                context_local_base.wrapping_add(local_index),
                                TaggedObject::from_tagged_impl(Variable::name(var).deref().base.base),
                                WriteBarrierModeScope::deref(&raw mut mode),
                            );
                        } else {
                            NameToIndexHashTable::add::<_, 0, 0>(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::from_handle_internalized_string(Variable::name(var)),
                                local_index,
                            );
                            // DCHECK_EQ(*new_table, *local_names_hashtable);
                        }
                        Self::set(
                            scope_info.arrow(),
                            context_local_info_base.wrapping_add(local_index),
                            Smi::from_int(info as i32),
                        );
                    }
                    VariableLocation::MODULE => {
                        Self::set_object(
                            scope_info.arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / TAGGED_SIZE as usize) as i32),
                            TaggedObject::from_tagged_impl(Variable::name(var).deref().base.base),
                            WriteBarrierModeScope::deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / TAGGED_SIZE as usize) as i32),
                            Smi::from_int(Variable::index(var)),
                        );
                        let mut properties = <BitField<VariableMode, 0, 4>>::encode(Variable::mode(var))
                            | <BitField<InitializationFlag, 4, 1>>::encode(Variable::initialization_flag(var))
                            | <BitField<MaybeAssignedFlag, 5, 1>>::encode(Variable::maybe_assigned(var))
                            | <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(false)
                            | <BitField<IsStaticFlag, 23, 1>>::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != NO_SOURCE_POSITION {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField::<u32, 7, 16, u32>::MAX as i32 {
                                relative_position = BitField::<u32, 7, 16, u32>::MAX as i32;
                            }
                            properties = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField::<u32, 7, 16, u32>::update_u32::<
                                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                                { BitField::<u32, 7, 16, u32>::MAX },
                                { BIT_FIELD_SHIFT_7 },
                            >(properties, BitField::<u32, 7, 16, u32>::MAX);
                        }
                        Self::set(
                            scope_info.arrow(),
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / TAGGED_SIZE as usize) as i32,
                            ),
                            Smi::from_int(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            NameToIndexHashTable::add::<_, 0, 0>(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::from_handle_internalized_string(Variable::name(var)),
                                module_var_number,
                            );
                            // DCHECK_EQ(*new_table, *module_vars_hashtable);
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::MODULE_VARIABLE_ENTRY_LENGTH);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBaseIterator::inc(&raw mut begin_2);
            }
            if Scope::is_declaration_scope(scope) {
                // Mark contexts slots with the parameter number they represent. We walk
                // the list of parameters. That can include duplicate entries if a
                // parameter name is repeated. By walking upwards, we'll automatically
                // mark the context slot with the highest parameter number that uses this
                // variable. That will be the parameter number that is represented by the
                // context slot. All lower parameters will only be available on the stack
                // through the arguments object.
                for i in 0..parameter_count {
                    let parameter = DeclarationScope::parameter(Scope::as_declaration_scope_mut(scope), i);
                    if !matches!(Variable::location(parameter), VariableLocation::CONTEXT) {
                        continue;
                    }
                    let param_index = Variable::index(parameter).wrapping_sub(Scope::context_header_length(scope));
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::to_int(Self::get(scope_info.arrow(), info_index));
                    info = <BitField<bool, 6, 1>>::update::<
                        { <BitField<bool, 6, 1>>::MASK_BOOL },
                        { BIT_FIELD_SHIFT_6 },
                        0,
                    >(info as u32, true) as i32;
                    info = BitField::<u32, 7, 16, u32>::update_u32::<
                        { BitField::<u32, 7, 16, u32>::MASK_U32 },
                        { BitField::<u32, 7, 16, u32>::MAX },
                        { BIT_FIELD_SHIFT_7 },
                    >(info as u32, i as u32) as i32;
                    Self::set(scope_info.arrow(), info_index, Smi::from_int(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // DCHECK_EQ(index, scope_info->saved_class_variable_info_index());
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = ClassScope::class_variable(Scope::as_class_scope_mut(scope));
                // DCHECK_EQ(class_variable->location(), VariableLocation::CONTEXT);
                if has_inlined_local_names {
                    Self::set(scope_info.arrow(), index, Smi::from_int(Variable::index(class_variable)));
                    index = index.wrapping_add(1);
                } else {
                    Self::set_object(
                        scope_info.arrow(),
                        index,
                        TaggedObject::from_tagged_impl(Variable::name(class_variable).deref().base.base),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            // DCHECK_EQ(index, scope_info->function_variable_info_index());
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::as_declaration_scope_mut(scope));
                let mut var_index: i32 = -1;
                let mut name = TaggedObject::from_tagged_impl(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    TaggedObject::assign(&raw mut name, Variable::name(var).deref().base.base);
                }
                Self::set_object(scope_info.arrow(), index, name, WriteBarrierModeScope::deref(&raw mut mode));
                index = index.wrapping_add(1);
                Self::set(scope_info.arrow(), index, Smi::from_int(var_index));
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
                Self::set_object(
                    scope_info.arrow(),
                    index,
                    TaggedObject::from_tagged_impl(outer_scope.to_handle_checked().deref().base.base),
                    WriteBarrierModeScope::deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                // DCHECK_EQ(index, scope_info->module_info_index());
                Self::set_object(
                    scope_info.arrow(),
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
                    Self::set_object(
                        scope_info.arrow(),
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
                Self::set_object(
                    scope_info.arrow(),
                    index,
                    TaggedObject::from_tagged_impl(DependentCode::empty_dependent_code(&raw const roots).base.base),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            // DCHECK_EQ(index, scope_info->unused_parameter_bits_index());
            if Scope::is_function_scope(scope) {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = Scope::as_declaration_scope_mut(scope);
                let count = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                Self::set(scope_info.arrow(), index, Smi::from31_bit_pattern(unused_parameter_bits as i32));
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

rt::forward!(ScopeInfo as Create<Isolate>: create(isolate: *mut Isolate, zone: *mut Zone, scope: *mut Scope, outer_scope: MaybeDirectHandle<ScopeInfo>) -> Handle<ScopeInfo> = Self::create_isolate);
rt::forward!(ScopeInfo as Create<LocalIsolate>: create(isolate: *mut LocalIsolate, zone: *mut Zone, scope: *mut Scope, outer_scope: MaybeDirectHandle<ScopeInfo>) -> Handle<ScopeInfo> = Self::create_local_isolate);

impl ScopeInfo {
    pub unsafe fn create_for_with_scope(
        isolate: *mut Isolate,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let has_outer_scope_info = !outer_scope.is_null();
        let length: i32 = if has_outer_scope_info { 1 } else { 0 };
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle::from_handle(FactoryBase::<Factory>::new_scope_info::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            length,
            AllocationType::Old,
        ));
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
        Self::set_flags(scope_info.arrow().arrow().arrow(), flags, RELAXED_STORE);
        Self::set_parameter_count(scope_info.arrow().arrow().arrow(), 0);
        Self::set_context_local_count(scope_info.arrow().arrow().arrow(), 0);
        Self::set_position_info_start(scope_info.arrow().arrow().arrow(), 0);
        Self::set_position_info_end(scope_info.arrow().arrow().arrow(), 0);
        let mut index: i32 = 0;
        // DCHECK_EQ(index, scope_info->function_variable_info_index());
        // DCHECK_EQ(index, scope_info->inferred_function_name_index());
        // DCHECK_EQ(index, scope_info->outer_scope_info_index());
        if has_outer_scope_info {
            let outer = outer_scope.to_handle_checked().deref();
            Self::set_object(
                scope_info.arrow().arrow().arrow(),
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

    pub unsafe fn create_global_this_binding(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::Script)
    }

    pub unsafe fn create_for_empty_function(isolate: *mut Isolate) -> DirectHandle<Self> {
        let scope_info = Self::create_for_bootstrapping(isolate, BootstrappingType::Function);
        if V8_FLAGS.function_context_cells.to_value() {
            // An empty function scope will set the has_context_cells flag, since it is
            // set to true for all function scopes with the number of context locals (in
            // this case zero) below the threshold
            // v8_flags.function_context_cells_max_size.
            Self::set_flags(
                scope_info.arrow().arrow().arrow(),
                Self::flags(scope_info.arrow().arrow().arrow()).with_has_context_cells(true),
                RELAXED_STORE,
            );
        }
        scope_info
    }

    pub unsafe fn create_for_native_context(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::Native)
    }

    pub unsafe fn create_for_shadow_realm_native_context(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::create_for_bootstrapping(isolate, BootstrappingType::ShadowRealm)
    }

    pub unsafe fn create_for_bootstrapping(isolate: *mut Isolate, type_: BootstrappingType) -> DirectHandle<Self> {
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
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle::from_handle(FactoryBase::<Factory>::new_scope_info::<Isolate>(
            factory as *mut FactoryBase<Factory>,
            length,
            AllocationType::ReadOnly,
        ));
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
        Self::set_flags(raw_scope_info.arrow(), flags, RELAXED_STORE);
        Self::set_parameter_count(raw_scope_info.arrow(), parameter_count);
        Self::set_context_local_count(raw_scope_info.arrow(), context_local_count);
        Self::set_position_info_start(raw_scope_info.arrow(), 0);
        Self::set_position_info_end(raw_scope_info.arrow(), 0);
        let mut index: i32 = 0;
        // Here we add info for context-allocated "this".
        // DCHECK_EQ(index, raw_scope_info->context_local_names_index());
        let roots = ReadOnlyRoots::from_isolate(isolate);
        if context_local_count != 0 {
            Self::set_object(
                raw_scope_info.arrow(),
                index,
                TaggedObject::from_tagged_impl(roots.this_string().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->context_local_infos_index());
        if context_local_count > 0 {
            let value: u32 = 8388497;
            Self::set(raw_scope_info.arrow(), index, Smi::from_int(value as i32));
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->function_variable_info_index());
        if is_empty_function {
            Self::set_object(
                raw_scope_info.arrow(),
                index,
                TaggedObject::from_tagged_impl(roots.empty_string().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
            Self::set(raw_scope_info.arrow(), index, Smi::zero());
            index = index.wrapping_add(1);
        }
        // DCHECK_EQ(index, raw_scope_info->inferred_function_name_index());
        if has_inferred_function_name {
            Self::set_object(
                raw_scope_info.arrow(),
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
            Self::set(raw_scope_info.arrow(), index, Smi::zero());
            index = index.wrapping_add(1);
        }
        scope_info
    }

    // DCHECK_LT(static_cast<unsigned>(index), static_cast<unsigned>(length()));
    pub unsafe fn get(this: *const Self, index: i32) -> TaggedObject {
        TaggedMember::relaxed_load((Self::data(this) as *const TaggedMember<Object>).offset(index as isize))
    }

    /// Setter that doesn't need write barrier.
    pub unsafe fn set(this: *mut Self, index: i32, value: TaggedSmi) {
        rt::dcheck!((index as u32) < Self::length(this) as u32);
        rt::dcheck!(HeapObject::is_smi_object(TaggedObject::from_tagged_impl(value.base)));
        TaggedMember::relaxed_store(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(index as isize),
            this as *mut HeapObject,
            TaggedObject::from_tagged_impl(value.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    /// Setter with explicit barrier mode.
    pub unsafe fn set_object(this: *mut Self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        rt::dcheck!((index as u32) < Self::length(this) as u32);
        TaggedMember::relaxed_store(
            (Self::data_mut(this) as *mut TaggedMember<Object>).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    pub unsafe fn copy_elements(
        this: *mut Self,
        isolate: *mut Isolate,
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
        let dst_slot = Self::raw_field_of_element_at(this, dst_index);
        let src_slot = Self::raw_field_of_element_at(src.arrow(), src_index);
        Heap::copy_range_compressed_object_slot(
            Isolate::heap_mut(isolate),
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            dst_slot,
            src_slot,
            len as u32,
            mode,
        );
    }

    pub unsafe fn raw_field_of_element_at(this: *mut Self, index: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new((this as usize).wrapping_add(Self::offset_of_element_at(index) as usize))
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        // allocated_size() represents the total size in bytes of the object, as
        // computed from flags, context_local_count, and possibly
        // module_variable_count. Subtract the fixed header and convert the
        // remaining bytes into variable-part slots.
        Self::allocated_size(this).wrapping_sub(Self::offset_of_data_start()) / TAGGED_SIZE
    }

    pub unsafe fn empty(isolate: *mut Isolate) -> Tagged<Self> {
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_scope_info())
    }

    pub unsafe fn is_empty(this: *const Self) -> bool {
        heap_object::eq(
            this as *const HeapObject,
            ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(this as *const HeapObject))
                .base
                .empty_scope_info()
                .base
                .base
                .base,
        )
    }

    /// Return the type of this scope.
    // DCHECK(!this->IsEmpty());
    pub unsafe fn scope_type(this: *const Self) -> ScopeType { Self::flags(this).scope_type() }

    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::SCRIPT_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::REPL_MODE_SCOPE)
    }

    /// Does this scope make a sloppy eval call?
    pub unsafe fn sloppy_eval_can_extend_vars(this: *const Self) -> bool {
        let sloppy_eval_can_extend_vars = Self::flags(this).sloppy_eval_can_extend_vars();
        rt::dcheck!(!sloppy_eval_can_extend_vars || is_sloppy(Self::language_mode(this)));
        rt::dcheck!(!sloppy_eval_can_extend_vars || Self::is_declaration_scope(this));
        sloppy_eval_can_extend_vars
    }

    /// Return the language mode of this scope.
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { Self::flags(this).language_mode() }

    /// True if this scope is a (var) declaration scope.
    pub unsafe fn is_declaration_scope(this: *const Self) -> bool { Self::flags(this).declaration_scope() }

    /// Return the number of context slots for code if a context is allocated. This
    /// number consists of three parts:
    ///  1. Size of header for every context.
    ///  2. One context slot per context allocated local.
    ///  3. One context slot for the function name if it is context allocated.
    /// Parameters allocated in the context count as context allocated locals. If
    /// no contexts are allocated for this scope context_length returns 0.
    pub unsafe fn context_length(this: *const Self) -> i32 {
        let context_locals = Self::context_local_count(this);
        let function_name_context_slot = Self::has_context_allocated_function_name(this);
        let force_context = Self::flags(this).force_context_allocation();
        let has_context = context_locals > 0
            || force_context
            || function_name_context_slot
            || matches!(Self::scope_type(this), ScopeType::WITH_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::CLASS_SCOPE)
            || (matches!(Self::scope_type(this), ScopeType::BLOCK_SCOPE)
                && Self::sloppy_eval_can_extend_vars(this)
                && Self::is_declaration_scope(this))
            || (matches!(Self::scope_type(this), ScopeType::FUNCTION_SCOPE) && Self::sloppy_eval_can_extend_vars(this))
            || matches!(Self::scope_type(this), ScopeType::MODULE_SCOPE);
        if !has_context {
            return 0;
        }
        Self::context_header_length(this).wrapping_add(context_locals).wrapping_add(if function_name_context_slot {
            1
        } else {
            0
        })
    }

    /// Needs to be kept in sync with Scope::unique_id_in_script and
    /// SharedFunctionInfo::unique_id_in_script.
    pub unsafe fn unique_id_in_script(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::is_script_scope(this)
            || matches!(Self::scope_type(this), ScopeType::EVAL_SCOPE)
            || matches!(Self::scope_type(this), ScopeType::MODULE_SCOPE)
        {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if Self::is_wrapped_function_scope(this) {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        Self::start_position(this).wrapping_add(is_default_constructor(Self::function_kind(this)) as i32)
    }

    pub unsafe fn has_context_extension_slot(this: *const Self) -> bool {
        Self::flags(this).has_context_extension_slot()
    }

    /// Returns true if there is a context with created context extension
    /// (meaningful only for contexts that call sloppy eval, see
    /// sloppy_eval_can_extend_vars()).
    pub unsafe fn some_context_has_extension(this: *const Self) -> bool {
        Self::flags(this).some_context_has_extension()
    }

    pub unsafe fn mark_some_context_has_extension(this: *mut Self) {
        Self::set_flags(this, Self::flags(this).with_some_context_has_extension(true), RELAXED_STORE);
    }

    pub unsafe fn context_header_length(this: *const Self) -> i32 {
        (if Self::has_context_extension_slot(this) {
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            ContextField::MIN_CONTEXT_SLOTS
        }) as i32
    }

    /// Does this scope declare a "this" binding?
    pub unsafe fn has_receiver(this: *const Self) -> bool {
        !matches!(Self::flags(this).receiver_variable(), VariableAllocationInfo::NONE)
    }

    /// Does this scope declare a "this" binding, and the "this" binding is stack-
    /// or context-allocated?
    pub unsafe fn has_allocated_receiver(this: *const Self) -> bool {
        // The receiver is allocated and needs to be deserialized during reparsing
        // when:
        // 1. During the initial parsing, it's been observed that the inner
        //    scopes are accessing this, so the receiver should be allocated
        //    again. This can be inferred when the receiver variable is
        //    recorded as being allocated on the stack or context.
        // 2. The scope is created as a debug evaluate scope, so this is not
        //    an actual reparse, we are not sure if the inner scope will access
        //    this, but the receiver should be allocated just in case.
        let allocation = Self::flags(this).receiver_variable();
        matches!(allocation, VariableAllocationInfo::STACK | VariableAllocationInfo::CONTEXT)
            || Self::is_debug_evaluate_scope(this)
    }

    /// Does this scope has class brand (for private methods)? If it's a class
    /// scope, this indicates whether the class has a private brand. If it's a
    /// constructor scope, this indicates whether it needs to initialize the
    /// brand.
    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        Self::flags(this).class_scope_has_private_brand()
    }

    /// Does this scope contain a saved class variable for checking receivers of
    /// static private methods?
    pub unsafe fn has_saved_class_variable(this: *const Self) -> bool { Self::flags(this).has_saved_class_variable() }

    pub unsafe fn is_sloppy_normal_js_function(this: *const Self) -> bool {
        matches!(Self::function_kind(this), FunctionKind::NormalFunction) && is_sloppy(Self::language_mode(this))
    }

    pub unsafe fn can_only_access_fixed_formal_parameters(this: *const Self) -> bool {
        rt::dcheck!(!Self::is_empty(this));
        let function_kind = Self::function_kind(this);
        // Can't be a SloppyNormalJSFunction.
        // TODO(dcarney): Make this function kind filter exact. It's currently
        //                fine if it's not as this results in conservation
        //                optimizations.
        // Can't have arguments allocated in the frame for any reason since this
        // indicates potential reachability.
        // Can't have rest parameters.
        !Self::is_sloppy_normal_js_function(this)
            && matches!(function_kind, FunctionKind::NormalFunction | FunctionKind::ArrowFunction)
            && !Self::flags(this).allocates_arguments()
            && Self::has_simple_parameters(this)
    }

    pub unsafe fn has_function_name(this: *const Self) -> bool {
        !matches!(Self::flags(this).function_variable(), VariableAllocationInfo::NONE)
    }

    pub unsafe fn has_context_allocated_function_name(this: *const Self) -> bool {
        matches!(Self::flags(this).function_variable(), VariableAllocationInfo::CONTEXT)
    }

    pub unsafe fn has_inferred_function_name(this: *const Self) -> bool {
        Self::flags(this).has_inferred_function_name()
    }

    pub unsafe fn has_shared_function_name(this: *const Self) -> bool {
        Self::function_name(this).base.base.ne(SharedFunctionInfo::NO_SHARED_NAME_SENTINEL.base)
    }

    pub unsafe fn set_function_name(this: *mut Self, name: TaggedUnion<Union<Smi, String>, TaggedObject>) {
        rt::dcheck!(Self::has_function_name(this));
        // DCHECK(IsString(name) || name == SharedFunctionInfo::NO_SHARED_NAME_SENTINEL);
        rt::dcheck!(!Self::has_context_allocated_function_name(this) || is_internalized_string(name.base));
        Self::set_function_variable_info_name(this, name, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn set_inferred_function_name(this: *mut Self, name: Tagged<String>) {
        rt::dcheck!(Self::has_inferred_function_name(this));
        Self::set_inferred_function_name_union(
            this,
            TaggedUnion::from_tagged(name),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns true if this ScopeInfo is linked to an outer ScopeInfo.
    pub unsafe fn has_outer_scope_info(this: *const Self) -> bool { Self::flags(this).has_outer_scope_info() }

    /// Returns true if this ScopeInfo was created for a debug-evaluate scope.
    pub unsafe fn is_debug_evaluate_scope(this: *const Self) -> bool { Self::flags(this).is_debug_evaluate_scope() }

    /// Can be used to mark a ScopeInfo that looks like a with-scope as actually
    /// being a debug-evaluate scope.
    pub unsafe fn set_is_debug_evaluate_scope(this: *mut Self) {
        check!(!Self::is_empty(this), c"!this->IsEmpty()");
        rt::dcheck!(matches!(Self::scope_type(this), ScopeType::WITH_SCOPE));
        Self::set_flags(this, Self::flags(this).with_is_debug_evaluate_scope(true), RELAXED_STORE);
    }

    /// Returns true if this ScopeInfo was created for a scope that skips the
    /// closest outer class when resolving private names.
    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Self::flags(this).private_name_lookup_skips_outer_class()
    }

    /// REPL mode scopes allow re-declaraction of let and const variables. They
    /// come from debug evaluate but are different to is_debug_evaluate_scope().
    pub unsafe fn is_repl_mode_scope(this: *const Self) -> bool {
        matches!(Self::scope_type(this), ScopeType::REPL_MODE_SCOPE)
    }

    // DCHECK_IMPLIES(flags().is_wrapped_function(), scope_type() == FUNCTION_SCOPE);
    pub unsafe fn is_wrapped_function_scope(this: *const Self) -> bool { Self::flags(this).is_wrapped_function() }

    /// Return if contexts are allocated for this scope.
    pub unsafe fn has_context(this: *const Self) -> bool { Self::context_length(this) > 0 }

    // DCHECK(has_function_name());
    pub unsafe fn function_name(this: *const Self) -> TaggedUnion<Union<Smi, String>, TaggedObject> {
        Self::function_variable_info_name(this)
    }

    // DCHECK(has_inferred_function_name());
    pub unsafe fn inferred_function_name_2(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl(Self::inferred_function_name(this).base.base)
    }

    /// The function's name if it is non-empty, otherwise the inferred name or an
    /// empty string.
    pub unsafe fn function_debug_name(this: *const Self) -> Tagged<String> {
        if !Self::has_function_name(this) {
            return Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string());
        }
        let mut name = Self::function_name(this).base;
        if is_string(name) && String::length(cast::<String, Object, _, Tagged<String>>(name).arrow()) > 0 {
            return cast::<String, Object, _, _>(name);
        }
        if Self::has_inferred_function_name(this) {
            name = Self::inferred_function_name_2(this);
            if is_string(name) {
                return cast::<String, Object, _, _>(name);
            }
        }
        Tagged::from_tagged_internalized_string(get_read_only_roots().empty_string())
    }

    /// Position information accessors.
    // DCHECK(!this->IsEmpty());
    pub unsafe fn start_position(this: *const Self) -> i32 { Self::position_info_start(this) }

    // DCHECK(!this->IsEmpty());
    pub unsafe fn end_position(this: *const Self) -> i32 { Self::position_info_end(this) }

    pub unsafe fn set_position_info(this: *mut Self, start: i32, end: i32) {
        rt::dcheck!(!Self::is_empty(this));
        rt::dcheck!(start <= end);
        Self::set_position_info_start(this, start);
        Self::set_position_info_end(this, end);
    }

    // DCHECK(has_outer_scope_info());
    pub unsafe fn outer_scope_info_2(this: *const Self) -> Tagged<Self> {
        cast::<Self, Self, _, _>(Self::outer_scope_info(this))
    }

    // DCHECK(scope_type() == MODULE_SCOPE);
    pub unsafe fn module_descriptor_info(this: *const Self) -> Tagged<SourceTextModuleInfo> {
        cast::<SourceTextModuleInfo, FixedArray, _, _>(Self::module_info(this))
    }

    // DCHECK(has_inlined_local_names());
    pub unsafe fn context_inlined_local_name(this: *const Self, var: i32) -> Tagged<String> {
        Self::context_local_names(this, var)
    }

    /// Return the mode of the given context local.
    pub unsafe fn context_local_mode(this: *const Self, var: i32) -> VariableMode {
        let value = Self::context_local_infos(this, var);
        <BitField<VariableMode, 0, 4>>::decode(value as u32)
    }

    /// Return whether the given context local variable is static.
    pub unsafe fn context_local_is_static_flag(this: *const Self, var: i32) -> IsStaticFlag {
        let value = Self::context_local_infos(this, var);
        <BitField<IsStaticFlag, 23, 1>>::decode(value as u32)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn context_local_init_flag(this: *const Self, var: i32) -> InitializationFlag {
        let value = Self::context_local_infos(this, var);
        <BitField<InitializationFlag, 4, 1>>::decode(value as u32)
    }

    pub unsafe fn context_local_is_parameter(this: *const Self, var: i32) -> bool {
        let value = Self::context_local_infos(this, var);
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(value as u32)
    }

    pub unsafe fn context_local_parameter_number(this: *const Self, var: i32) -> u32 {
        rt::dcheck!(Self::context_local_is_parameter(this, var));
        let value = Self::context_local_infos(this, var);
        BitField::<u32, 7, 16, u32>::decode::<{ BitField::<u32, 7, 16, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_7 }>(
            value as u32,
        )
    }

    pub unsafe fn context_local_initializer_position(this: *const Self, var: i32) -> i32 {
        rt::dcheck!(!Self::context_local_is_parameter(this, var));
        let value = Self::context_local_infos(this, var);
        let position = BitField::<u32, 7, 16, u32>::decode::<
            { BitField::<u32, 7, 16, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_7 },
        >(value as u32) as i32;
        if position == BitField::<u32, 7, 16, u32>::MAX as i32 {
            return MAX_INT;
        }
        Self::start_position(this).wrapping_add(position)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn context_local_maybe_assigned_flag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        let value = Self::context_local_infos(this, var);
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
        String::length(name.arrow()) == 0
            || String::get(name.arrow(), 0) == b'.' as u16
            || String::get(name.arrow(), 0) == b'#' as u16
            || String::equals(
                name.arrow(),
                Tagged::from_tagged_internalized_string(get_read_only_roots().this_string()),
            )
    }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:variable_is_synthetic)

    // DCHECK_EQ(scope_type(), MODULE_SCOPE);
    pub unsafe fn module_variable_count_2(this: *const Self) -> i32 { Self::module_variable_count(this) }

    /// Lookup metadata of a MODULE-allocated variable.  Return 0 if there is no
    /// module variable with the given name (the index value of a MODULE variable
    /// is never 0).
    pub unsafe fn module_index(
        this: *mut Self,
        name: Tagged<String>,
        mode: *mut VariableMode,
        init_flag: *mut InitializationFlag,
        maybe_assigned_flag: *mut MaybeAssignedFlag,
        initializer_position: *mut i32,
    ) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        rt::dcheck!(matches!(Self::scope_type(this), ScopeType::MODULE_SCOPE));
        rt::dcheck!(!mode.is_null());
        rt::dcheck!(!init_flag.is_null());
        rt::dcheck!(!maybe_assigned_flag.is_null());
        if Self::has_module_variables_hashtable(this) {
            let i =
                NameToIndexHashTable::lookup(Self::module_variables_hashtable(this).arrow(), Tagged::from_tagged(name));
            if i == -1 {
                return 0;
            }
            rt::dcheck!(i < Self::module_variable_count(this));
            // DCHECK(name->Equals(module_variables_name(i)));
            let mut index: i32 = 0;
            Self::module_variable(
                this,
                i,
                ptr::null_mut(),
                &raw mut index,
                mode,
                init_flag,
                maybe_assigned_flag,
                initializer_position,
            );
            return index;
        }
        let module_vars_count = Self::module_variable_count(this);
        for i in 0..module_vars_count {
            let var_name = Self::module_variables_name(this, i);
            if String::equals(name.arrow(), var_name) {
                let mut index: i32 = 0;
                Self::module_variable(
                    this,
                    i,
                    ptr::null_mut(),
                    &raw mut index,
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

    pub unsafe fn inlined_local_names_lookup(this: *mut Self, name: Tagged<String>) -> i32 {
        let local_count = Self::context_local_count_2(this);
        for i in 0..local_count {
            if name.base.base.eq(Self::context_inlined_local_name(this, i).base.base) {
                return i;
            }
        }
        -1
    }

    pub unsafe fn context_slot_index_with_lookup_result(
        this: *mut Self,
        name: Tagged<String>,
        lookup_result: *mut VariableLookupResult,
    ) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        rt::dcheck!(!lookup_result.is_null());
        rt::dcheck!(!Self::is_empty(this) || Self::context_local_count(this) == 0);
        let index: i32 = if Self::has_inlined_local_names(this) {
            Self::inlined_local_names_lookup(this, name)
        } else {
            NameToIndexHashTable::lookup(Self::context_local_names_hashtable(this).arrow(), Tagged::from_tagged(name))
        };
        if index != -1 {
            (*lookup_result).mode = Self::context_local_mode(this, index);
            (*lookup_result).is_static_flag = Self::context_local_is_static_flag(this, index);
            (*lookup_result).init_flag = Self::context_local_init_flag(this, index);
            (*lookup_result).maybe_assigned_flag = Self::context_local_maybe_assigned_flag(this, index);
            (*lookup_result).is_repl_mode = Self::is_repl_mode_scope(this);
            (*lookup_result).initializer_position = if Self::context_local_is_parameter(this, index) {
                NO_SOURCE_POSITION
            } else {
                Self::context_local_initializer_position(this, index)
            };
            let context_slot = Self::context_header_length(this).wrapping_add(index);
            rt::dcheck!(context_slot < Self::context_length(this));
            return context_slot;
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the local context slot
    /// index for a given slot name if the slot is present; otherwise
    /// returns a value < 0. The name must be an internalized string.
    /// If the slot is present and mode != nullptr, sets *mode to the corresponding
    /// mode for that variable.
    pub unsafe fn context_slot_index(this: *mut Self, name: Tagged<String>) -> i32 {
        let mut lookup_result = rt::room!(VariableLookupResult);
        Self::context_slot_index_with_lookup_result(this, name, &raw mut lookup_result)
    }

    /// Lookup support for serialized scope info.  Returns the name and index of
    /// the saved class variable in context local slots if scope is a class scope
    /// and it contains static private methods that may be accessed.
    pub unsafe fn saved_class_variable(this: *const Self) -> pair<Tagged<String>, i32> {
        rt::dcheck!(Self::flags(this).has_saved_class_variable());
        let class_variable_info = Self::saved_class_variable_info(this);
        if Self::has_inlined_local_names(this) {
            // The saved class variable info corresponds to the context slot index.
            // DCHECK(class_variable_info.is_smi());
            let index =
                class_variable_info.base.base.to_smi().value().wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32);
            rt::dcheck!(index >= 0);
            rt::dcheck!(index < Self::context_local_count(this));
            let name = Self::context_inlined_local_name(this, index);
            make_pair(name, index)
        } else {
            // The saved class variable info corresponds to the name.
            let name = cast::<Name, Union<Name, Smi>, _, Tagged<Name>>(class_variable_info);
            let table = Self::context_local_names_hashtable(this);
            let index = NameToIndexHashTable::lookup(table.arrow(), name);
            rt::dcheck!(index >= 0);
            rt::dcheck!(is_string_heap_object(name.base));
            make_pair(cast::<String, Name, _, Tagged<String>>(name), index)
        }
    }

    /// Lookup support for serialized scope info.  Returns the receiver context
    /// slot index if scope has a "this" binding, and the binding is
    /// context-allocated.  Otherwise returns a value < 0.
    pub unsafe fn receiver_context_slot_index(this: *const Self) -> i32 {
        if matches!(Self::flags(this).receiver_variable(), VariableAllocationInfo::CONTEXT) {
            return Self::context_header_length(this);
        }
        -1
    }

    /// Returns the first parameter context slot index.
    pub unsafe fn parameters_start_index(this: *const Self) -> i32 {
        if matches!(Self::flags(this).receiver_variable(), VariableAllocationInfo::CONTEXT) {
            return Self::context_header_length(this).wrapping_add(1);
        }
        Self::context_header_length(this)
    }

    /// Same as above but works without knowing the name.
    pub unsafe fn function_context_slot_index(this: *const Self) -> i32 {
        if Self::has_context_allocated_function_name(this) {
            return Self::function_variable_info_context_or_stack_slot_index(this);
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the function context
    /// slot index if the function name is present and context-allocated (named
    /// function expressions, only), otherwise returns a value < 0. The name
    /// must be an internalized string.
    pub unsafe fn function_context_slot_index_with_name(this: *const Self, name: Tagged<String>) -> i32 {
        rt::dcheck!(is_internalized_string_heap_object(name.base));
        if Self::has_context_allocated_function_name(this) {
            rt::dcheck!(!Self::has_function_name(this) || is_internalized_string(Self::function_name(this).base));
            if Self::function_name(this).base.base.eq(name.base.base) {
                return Self::function_variable_info_context_or_stack_slot_index(this);
            }
        }
        -1
    }

    pub unsafe fn function_kind(this: *const Self) -> FunctionKind { Self::flags(this).function_kind() }

    pub unsafe fn context_local_names_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::context_local_names_offset(this))
    }

    pub unsafe fn context_local_infos_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::context_local_infos_offset(this))
    }

    pub unsafe fn saved_class_variable_info_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::saved_class_variable_info_offset(this))
    }

    pub unsafe fn function_variable_info_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::function_variable_info_offset(this))
    }

    pub unsafe fn inferred_function_name_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::inferred_function_name_offset(this))
    }

    pub unsafe fn outer_scope_info_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::outer_scope_info_offset(this))
    }

    pub unsafe fn module_info_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::module_info_offset(this))
    }

    pub unsafe fn module_variable_count_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::MODULE_VARIABLE_COUNT_OFFSET)
    }

    pub unsafe fn module_variables_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::module_variables_offset(this))
    }

    pub unsafe fn module_variables_hashtable_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::module_variables_hashtable_offset(this))
    }

    /// Get metadata of i-th MODULE-allocated variable, where 0 <= i <
    /// module_variable_count.  The metadata is returned via out-arguments, which may
    /// be nullptr if the corresponding information is not requested
    pub unsafe fn module_variable(
        this: *mut Self,
        i: i32,
        name: *mut Tagged<String>,
        index: *mut i32,
        mode: *mut VariableMode,
        init_flag: *mut InitializationFlag,
        maybe_assigned_flag: *mut MaybeAssignedFlag,
        initializer_position: *mut i32,
    ) {
        let properties = Self::module_variables_properties(this, i);
        if !name.is_null() {
            *name = Self::module_variables_name(this, i);
        }
        if !index.is_null() {
            *index = Self::module_variables_index_with_i32(this, i);
            rt::dcheck!(*index != 0);
        }
        if !mode.is_null() {
            *mode = <BitField<VariableMode, 0, 4>>::decode(properties as u32);
        }
        if !init_flag.is_null() {
            *init_flag = <BitField<InitializationFlag, 4, 1>>::decode(properties as u32);
        }
        if !maybe_assigned_flag.is_null() {
            *maybe_assigned_flag = <BitField<MaybeAssignedFlag, 5, 1>>::decode(properties as u32);
        }
        if !initializer_position.is_null() {
            let position = BitField::<u32, 7, 16, u32>::decode::<
                { BitField::<u32, 7, 16, u32>::MASK_U32 },
                { BIT_FIELD_SHIFT_7 },
            >(properties as u32) as i32;
            if position == BitField::<u32, 7, 16, u32>::MAX as i32 {
                *initializer_position = MAX_INT;
            } else {
                *initializer_position = Self::start_position(this).wrapping_add(position);
            }
        }
    }

    pub unsafe fn dependent_code_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::dependent_code_offset(this))
    }

    pub unsafe fn unused_parameter_bits_index(this: *const Self) -> i32 {
        Self::convert_offset_to_index(Self::unused_parameter_bits_offset(this))
    }

    pub unsafe fn hash(this: *mut Self) -> u32 {
        // Hash ScopeInfo based on its start and end position.
        // Note: Ideally we'd also have the script ID. But since we only use the
        // hash in a debug-evaluate cache, we don't worry too much about collisions.
        rt::dcheck!(!Self::is_empty(this));
        hash_combine_scope_info_flags(
            Self::flags_with_relaxed_load_tag(this, RELAXED_LOAD),
            &Self::start_position(this),
            &Self::end_position(this),
        ) as u32
    }
}

pub unsafe fn print_variable_allocation_info(os: *mut ostream, var_info: VariableAllocationInfo) -> *mut ostream {
    match var_info {
        VariableAllocationInfo::NONE => print_str(os, c"NONE".as_ptr()),
        VariableAllocationInfo::STACK => print_str(os, c"STACK".as_ptr()),
        VariableAllocationInfo::CONTEXT => print_str(os, c"CONTEXT".as_ptr()),
        VariableAllocationInfo::UNUSED => print_str(os, c"UNUSED".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<VariableAllocationInfo>: op_shl(os: Self, var_info: VariableAllocationInfo) -> Self = print_variable_allocation_info);

impl ModuleRequest {
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        mut specifier: DirectHandle<String>,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle<FixedArray>,
        mut position: i32,
    ) -> Handle<Self>
    where
        DirectHandle<Self>: IndirectHandle<IsolateT, Self>,
        T: AllocateRaw,
        FactoryBase<T>: factory_base::ReadOnlyRoots + factory_base::Isolate<IsolateT>,
        *const Self: factory_base::DirectHandle<IsolateT, Self>,
        IsolateT: ast_value_factory::Factory<T>,
    {
        <DirectHandle<Self> as IndirectHandle<IsolateT, Self>>::indirect_handle(
            FactoryBase::<T>::make_ref::<
                Self,
                { AllocationType::Old as u8 },
                String,
                ModuleImportPhase,
                FixedArray,
                i32,
                Tagged<String>,
                IsolateT,
            >(
                <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                &raw mut specifier,
                &raw mut phase,
                &raw mut import_attributes,
                &raw mut position,
            ),
            isolate,
        )
    }
}

impl SourceTextModuleInfoEntry {
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        mut export_name: DirectHandle<Union<String, Undefined>>,
        mut local_name: DirectHandle<Union<String, Undefined>>,
        mut import_name: DirectHandle<Union<String, Undefined>>,
        mut module_request: i32,
        mut cell_index: i32,
        mut beg_pos: i32,
        mut end_pos: i32,
    ) -> Handle<Self>
    where
        DirectHandle<Self>: IndirectHandle<IsolateT, Self>,
        T: AllocateRaw,
        FactoryBase<T>: factory_base::ReadOnlyRoots + factory_base::Isolate<IsolateT>,
        *const Self: factory_base::DirectHandle<IsolateT, Self>,
        IsolateT: ast_value_factory::Factory<T>,
    {
        <DirectHandle<Self> as IndirectHandle<IsolateT, Self>>::indirect_handle(
            FactoryBase::<T>::make_string_union::<IsolateT>(
                <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                &raw mut export_name,
                &raw mut local_name,
                &raw mut import_name,
                &raw mut module_request,
                &raw mut cell_index,
                &raw mut beg_pos,
                &raw mut end_pos,
            ),
            isolate,
        )
    }
}

impl SourceTextModuleInfo {
    pub unsafe fn make<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        zone: *mut Zone,
        descr: *mut SourceTextModuleDescriptor,
    ) -> DirectHandle<Self>
    where
        FactoryBase<T>: NewFixedArray
            + factory_base::ReadOnlyRoots
            + factory_base::Isolate<IsolateT>
            + UndefinedValue
            + AllocateRawArray,
        IsolateT: ast_value_factory::Factory<T> + RootsTable,
        DirectHandle<ModuleRequest>: IndirectHandle<IsolateT, ModuleRequest>,
        T: AllocateRaw,
        *const ModuleRequest: factory_base::DirectHandle<IsolateT, ModuleRequest>,
        DirectHandle<SourceTextModuleInfoEntry>: IndirectHandle<IsolateT, SourceTextModuleInfoEntry>,
        *const SourceTextModuleInfoEntry: factory_base::DirectHandle<IsolateT, SourceTextModuleInfoEntry>,
        TaggedSmi: modules::Handle<IsolateT, Smi>,
        Tagged<FixedArray>: modules::Handle<IsolateT, FixedArray>,
    {
        // Serialize module requests.
        let size =
            SetAstModuleRequest::size(SourceTextModuleDescriptor::module_requests(descr) as *const SetAstModuleRequest)
                as i32;
        let module_requests = DirectHandle::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            size as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let range = SourceTextModuleDescriptor::module_requests(descr);
        let mut begin = SetAstModuleRequest::begin(range as *const SetAstModuleRequest);
        let end = SetAstModuleRequest::end(range as *const SetAstModuleRequest);
        while ne_tree_const_iterator(begin, end) {
            let elem = __tree_const_iterator::deref::<*const AstModuleRequest>(&raw const begin);
            let serialized_module_request = AstModuleRequest::serialize::<_, T>(*elem, isolate);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                module_requests.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                AstModuleRequest::index(*elem) as u32,
                TaggedObject::from_tagged_impl(serialized_module_request.deref().base.base),
                DEFAULT_MODE,
            );
            __tree_const_iterator::inc(&raw mut begin);
        }
        // Serialize special exports.
        let special_exports = DirectHandle::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            ZoneVector::size(SourceTextModuleDescriptor::special_exports(descr)) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_2 = SourceTextModuleDescriptor::special_exports(descr);
        for entry in rt::values(ZoneVector::begin(range_2), ZoneVector::end(range_2)) {
            let serialized_entry = SourceTextModuleDescriptorEntry::serialize::<_, T>(entry, isolate);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                special_exports.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = DirectHandle::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            MapPairZoneAllocator::size(SourceTextModuleDescriptor::namespace_imports(descr)
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *const SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry,
                >) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_3 = SourceTextModuleDescriptor::namespace_imports(descr);
        let mut begin_2 = MapPairZoneAllocator::begin(
            range_3
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *const SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry,
                >,
        );
        let end_2 = MapPairZoneAllocator::end(
            range_3
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *const SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry,
                >,
        );
        while map::ne_tree_const_iterator(begin_2, end_2) {
            let entry = *MapConstIteratorSourceTextModuleDescriptorEntry::deref(&raw const begin_2);
            let serialized_entry = SourceTextModuleDescriptorEntry::serialize::<_, T>(entry.second, isolate);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                namespace_imports.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            MapConstIteratorSourceTextModuleDescriptorEntry::inc(&raw mut begin_2);
        }
        // Serialize regular exports.
        let regular_exports =
            SourceTextModuleDescriptor::serialize_regular_exports::<IsolateT, T>(descr, isolate, zone);
        // Serialize regular imports.
        let regular_imports = DirectHandle::from_handle(<FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            MapPairZoneAllocator::size(SourceTextModuleDescriptor::regular_imports(descr)
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_4 = SourceTextModuleDescriptor::regular_imports(descr);
        let mut begin_3 = MapPairZoneAllocator::begin(
            range_4
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >,
        );
        let end_3 = MapPairZoneAllocator::end(
            range_4
                as *const MapPairZoneAllocator<
                    *const AstRawString,
                    *mut SourceTextModuleDescriptorEntry,
                    AstRawStringComparer,
                    TreeNodeSourceTextModuleDescriptorEntry_2,
                >,
        );
        while map::ne_tree_const_iterator(begin_3, end_3) {
            let elem = MapConstIteratorSourceTextModuleDescriptorEntry_2::deref(&raw const begin_3);
            let serialized_entry = SourceTextModuleDescriptorEntry::serialize::<_, T>((*elem).second, isolate);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                regular_imports.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(serialized_entry.deref().base.base),
                DEFAULT_MODE,
            );
            i = i.wrapping_add(1);
            MapConstIteratorSourceTextModuleDescriptorEntry_2::inc(&raw mut begin_3);
        }
        let result = FactoryBase::<T>::new_source_text_module_info::<IsolateT>(
            <IsolateT as ast_value_factory::Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::MODULE_REQUESTS_INDEX,
            TaggedObject::from_tagged_impl(module_requests.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::SPECIAL_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(special_exports.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::REGULAR_EXPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_exports.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::NAMESPACE_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(namespace_imports.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            result.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::REGULAR_IMPORTS_INDEX,
            TaggedObject::from_tagged_impl(regular_imports.deref().base.base),
            DEFAULT_MODE,
        );
        result
    }

    /// Accessors for [regular_exports].
    pub unsafe fn regular_export_count(this: *const Self) -> u32 {
        let len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            Self::regular_exports(this).arrow() as *const FixedArrayBase
        ));
        rt::dcheck!(len % Self::REGULAR_EXPORT_LENGTH == 0);
        len / Self::REGULAR_EXPORT_LENGTH
    }

    pub unsafe fn regular_export_local_name(this: *const Self, i: i32) -> Tagged<String> {
        cast::<String, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            Self::regular_exports(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            (i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH) + Self::REGULAR_EXPORT_LOCAL_NAME_OFFSET,
        ))
    }

    pub unsafe fn regular_export_cell_index(this: *const Self, i: i32) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            Self::regular_exports(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            (i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH).wrapping_add(Self::REGULAR_EXPORT_CELL_INDEX_OFFSET),
        ))
    }

    pub unsafe fn regular_export_export_names(this: *const Self, i: i32) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            Self::regular_exports(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            (i as u32).wrapping_mul(Self::REGULAR_EXPORT_LENGTH).wrapping_add(Self::REGULAR_EXPORT_EXPORT_NAMES_OFFSET),
        ))
    }

    /// Whether the module has at least one `export * from '...'` statement.
    pub unsafe fn has_star_exports(this: *const Self) -> bool {
        let exports = Self::special_exports(this);
        let length =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(exports.arrow() as *const FixedArrayBase));
        for i in 0..length {
            // Star exports are the only special exports without a name.
            if is_undefined(
                SourceTextModuleInfoEntry::export_name(
                    cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        exports.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ))
                    .arrow(),
                )
                .base,
            ) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn to_string(type_: ScopeType) -> *const i8 {
    match type_ {
        ScopeType::EVAL_SCOPE => c"EVAL_SCOPE".as_ptr(),
        ScopeType::FUNCTION_SCOPE => c"FUNCTION_SCOPE".as_ptr(),
        ScopeType::MODULE_SCOPE => c"MODULE_SCOPE".as_ptr(),
        ScopeType::SCRIPT_SCOPE => c"SCRIPT_SCOPE".as_ptr(),
        ScopeType::CATCH_SCOPE => c"CATCH_SCOPE".as_ptr(),
        ScopeType::BLOCK_SCOPE => c"BLOCK_SCOPE".as_ptr(),
        ScopeType::CLASS_SCOPE => c"CLASS_SCOPE".as_ptr(),
        ScopeType::WITH_SCOPE => c"WITH_SCOPE".as_ptr(),
        ScopeType::SHADOW_REALM_SCOPE => c"SHADOW_REALM_SCOPE".as_ptr(),
        ScopeType::REPL_MODE_SCOPE => c"REPL_MODE_SCOPE".as_ptr(),
    }
}
