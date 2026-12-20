// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/scope-info-inl.h, src/objects/scope-info.cc, src/objects/scope-info.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::ast::modules::{
    SourceTextModuleDescriptor, SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_Entry,
};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_InitializationFlag_4_1, BitField_IsStaticFlag_23_1, BitField_MaybeAssignedFlag_5_1,
    BitField_VariableMode_0_4, BitField_bool_6_1, BitField_u32_7_16,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::threaded_list::{ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, EVAL_SCOPE, FUNCTION_SCOPE, InitializationFlag,
    IsStaticFlag, LanguageMode, MODULE, MODULE_SCOPE, MaybeAssignedFlag, REPL_GLOBAL, REPL_MODE_SCOPE, RelaxedLoadTag,
    RelaxedStoreTag, SCRIPT_SCOPE, SHADOW_REALM_SCOPE, ScopeType, USE_DEFAULT_MINIMUM_CAPACITY, VariableAllocationInfo,
    VariableMode, WITH_SCOPE, allocation_type, is_sloppy, kMaxInt, kNoSourcePosition, kRelaxedLoad, kRelaxedStore,
    kScopeInfoMaxInlinedLocalNamesSize, kTaggedSize, language_mode, variable_allocation_info,
};
use crate::src::copies::base::hashing::hash_combine_Flags_i32_i32;
use crate::src::copies::lib::__atomic::atomic::{__Cr___atomic_base_Flags_0_34f59, __Cr_atomic_Flags_ce1b4};
use crate::src::copies::lib::__tree::{__tree_const_iterator_aa6b, op_ne___tree_const_iterator_aa6b_ref};
use crate::src::copies::lib::__utility::pair::{
    make_pair_Tagged_String__i32_ref, make_pair_Tagged_String__ref_i32_ref, pair_Tagged_String__i32,
    pair_const_AstRawString_ptr_Entry_ptr,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_7f20, __map_const_iterator_e014, map_40e3, map_7e33, op_ne___map_const_iterator_7f20_ref,
    op_ne___map_const_iterator_e014_ref,
};
use crate::src::copies::lib::set::set_e53c;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_Name, DirectHandle_ScopeInfo, DirectHandle_SourceTextModuleInfo,
    DirectHandle_String_, DirectHandle_Union_String__Undefined, Handle_ModuleRequest, Handle_NameToIndexHashTable,
    Handle_ScopeInfo, Handle_SourceTextModuleInfoEntry, indirect_handle_ModuleRequest,
    indirect_handle_ModuleRequest_LocalIsolate_ptr, indirect_handle_SourceTextModuleInfoEntry,
    indirect_handle_SourceTextModuleInfoEntry_LocalIsolate_ptr,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_ScopeInfo;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_39540;
use crate::src::objects::casting::{
    Cast_0e62, Cast_95db, Cast_966e, Cast_DependentCode_Object_Tagged, Cast_FixedArray_Object_Tagged,
    Cast_HeapObject_Object_Tagged, Cast_Name_Union_Name_Smi_Tagged, Cast_Oddball_Object_Tagged,
    Cast_ScopeInfo_Object_Tagged, Cast_ScopeInfo_ScopeInfo_Tagged, Cast_Smi_Object_Tagged, Cast_String__Name_Tagged,
    Cast_String__Object_Tagged, Cast_Union_Name_Smi_Object_Tagged, Cast_Union_Smi_String__Object_Tagged, Cast_e874,
    Cast_fd5c,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{FunctionKind, IsDefaultConstructor, function_kind};
use crate::src::objects::hash_table::{HashTableBase, HashTable_3975, NameToIndexHashTable};
use crate::src::objects::heap_object::{
    HeapObject, IsDependentCode, IsNameToIndexHashTable, IsOddball, IsScopeInfo, IsString, op_eq,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsSourceTextModuleInfo, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Oddball;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_DependentCode, Tagged_FixedArray, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Name,
    Tagged_NameToIndexHashTable, Tagged_Object, Tagged_ScopeInfo, Tagged_Smi, Tagged_SourceTextModuleInfo,
    Tagged_String_, Tagged_Union_Name_Smi, Tagged_Union_Smi_String_, Tagged_Union_String__Undefined,
};
use crate::src::objects::tagged_field::{TaggedMember_Object, TaggedMember_Smi, TaggedMember_String_};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap_2290, ZoneMap_ccce, ZoneSet_83d4, ZoneVector_const_Entry_ptr};
use std::mem::offset_of;

impl ScopeInfo {
    #[inline]
    pub unsafe fn HasSimpleParameters(this: *const Self) -> bool { Self::flags(this).has_simple_parameters() }

    #[inline]
    pub unsafe fn HasContextCells(this: *const Self) -> bool { Self::flags(this).has_context_cells() }

    #[inline]
    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool { Self::flags(this).is_hoisted_in_context() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> ScopeInfo_Flags { Self::flags_RelaxedLoadTag(this, kRelaxedLoad) }

    #[inline]
    pub unsafe fn ParameterCount(this: *const Self) -> i32 { Self::parameter_count(this) }

    #[inline]
    pub unsafe fn ContextLocalCount(this: *const Self) -> i32 { Self::context_local_count(this) }

    #[inline]
    pub unsafe fn flags_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> ScopeInfo_Flags {
        __Cr___atomic_base_Flags_0_34f59::load(&raw const (*this).flags_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: ScopeInfo_Flags, p2: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_34f59::store(&raw mut (*this).flags_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> i32 { (*this).parameter_count_.load().value() }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).parameter_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn context_local_count(this: *const Self) -> i32 { (*this).context_local_count_.load().value() }

    #[inline]
    pub unsafe fn set_context_local_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).context_local_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_start(this: *const Self) -> i32 { (*this).position_info_.start_.load().value() }

    #[inline]
    pub unsafe fn set_position_info_start(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).position_info_.start_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_end(this: *const Self) -> i32 { (*this).position_info_.end_.load().value() }

    #[inline]
    pub unsafe fn set_position_info_end(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).position_info_.end_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    // LINT.IfChange(ContextLocalOffsets)
    #[inline]
    pub unsafe fn ModuleVariableCountOffset(this: *const Self) -> i32 {
        // ModuleVariableCount is the first slot of the variable tail. It's
        // always at OFFSET_OF_DATA_START(ScopeInfo) regardless of whether the
        // field is actually present (length 0 when not a module scope).
        Self::OffsetOfDataStart_ScopeInfo()
    }

    #[inline]
    pub unsafe fn ContextLocalNamesOffset(this: *const Self) -> i32 {
        let is_module: bool = Self::flags(this).scope_type() == MODULE_SCOPE;
        Self::ModuleVariableCountOffset(this).wrapping_add(if is_module { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ContextLocalNamesHashtableOffset(this: *const Self) -> i32 {
        let local_count = Self::context_local_count(this);
        let inlined_count: i32 = if local_count < kScopeInfoMaxInlinedLocalNamesSize { local_count } else { 0 };
        Self::ContextLocalNamesOffset(this).wrapping_add(inlined_count.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn ContextLocalInfosOffset(this: *const Self) -> i32 {
        let local_count = Self::context_local_count(this);
        let has_hashtable: bool = local_count >= kScopeInfoMaxInlinedLocalNamesSize;
        Self::ContextLocalNamesHashtableOffset(this).wrapping_add(if has_hashtable { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn SavedClassVariableInfoOffset(this: *const Self) -> i32 {
        Self::ContextLocalInfosOffset(this).wrapping_add(Self::context_local_count(this).wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn FunctionVariableInfoOffset(this: *const Self) -> i32 {
        let has_saved_class_variable: bool = Self::flags(this).has_saved_class_variable();
        Self::SavedClassVariableInfoOffset(this).wrapping_add(if has_saved_class_variable { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn InferredFunctionNameOffset(this: *const Self) -> i32 {
        let has_function_variable: bool = Self::flags(this).function_variable() != variable_allocation_info::NONE;
        Self::FunctionVariableInfoOffset(this).wrapping_add(if has_function_variable {
            size_of::<FunctionVariableInfo>()
        } else {
            0usize
        } as i32)
    }

    #[inline]
    pub unsafe fn OuterScopeInfoOffset(this: *const Self) -> i32 {
        let has_inferred_name: bool = Self::flags(this).has_inferred_function_name();
        Self::InferredFunctionNameOffset(this).wrapping_add(if has_inferred_name { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleInfoOffset(this: *const Self) -> i32 {
        let has_outer: bool = Self::flags(this).has_outer_scope_info();
        Self::OuterScopeInfoOffset(this).wrapping_add(if has_outer { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleVariablesOffset(this: *const Self) -> i32 {
        let is_module: bool = Self::flags(this).scope_type() == MODULE_SCOPE;
        Self::ModuleInfoOffset(this).wrapping_add(if is_module { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleVariablesHashtableOffset(this: *const Self) -> i32 {
        let is_module: bool = Self::flags(this).scope_type() == MODULE_SCOPE;
        let mod_var_count: i32 = if is_module { Self::module_variable_count(this) } else { 0 };
        Self::ModuleVariablesOffset(this)
            .wrapping_add(mod_var_count.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
    }

    #[inline]
    pub unsafe fn DependentCodeOffset(this: *const Self) -> i32 {
        Self::ModuleVariablesHashtableOffset(this).wrapping_add(if Self::HasModuleVariablesHashtable(this) {
            kTaggedSize
        } else {
            0
        })
    }

    #[inline]
    pub unsafe fn UnusedParameterBitsOffset(this: *const Self) -> i32 {
        let has_dependent_code: bool = Self::flags(this).sloppy_eval_can_extend_vars();
        Self::DependentCodeOffset(this).wrapping_add(if has_dependent_code { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        let is_function: bool = Self::flags(this).scope_type() == FUNCTION_SCOPE;
        Self::UnusedParameterBitsOffset(this).wrapping_add(if is_function { kTaggedSize } else { 0 })
    }
}

#[inline]
pub unsafe fn DataSlotIndex(byte_offset: i32) -> i32 {
    byte_offset.wrapping_sub(ScopeInfo::OffsetOfDataStart_ScopeInfo()) / kTaggedSize
}

impl ScopeInfo {
    #[inline]
    pub unsafe fn module_variable_count(this: *const Self) -> i32 {
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).add(0)).load(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_module_variable_count(this: *mut Self, value: i32) {
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).add(0),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn context_local_names(this: *const Self, i: i32) -> Tagged_String_ {
        let slot = DataSlotIndex(Self::ContextLocalNamesOffset(this).wrapping_add(i.wrapping_mul(kTaggedSize)));
        Cast_String__Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable(this: *const Self) -> Tagged_NameToIndexHashTable {
        let slot = DataSlotIndex(Self::ContextLocalNamesHashtableOffset(this));
        Cast_fd5c(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_context_local_names_hashtable(
        this: *mut Self,
        value: Tagged_NameToIndexHashTable,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(Self::ContextLocalNamesHashtableOffset(this));
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn context_local_infos(this: *const Self, i: i32) -> i32 {
        let slot = DataSlotIndex(Self::ContextLocalInfosOffset(this).wrapping_add(i.wrapping_mul(kTaggedSize)));
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn saved_class_variable_info(this: *const Self) -> Tagged_Union_Name_Smi {
        let slot = DataSlotIndex(Self::SavedClassVariableInfoOffset(this));
        Cast_Union_Name_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_variable_info_name(this: *const Self) -> Tagged_Union_Smi_String_ {
        let slot = DataSlotIndex(
            Self::FunctionVariableInfoOffset(this).wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        Cast_Union_Smi_String__Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_function_variable_info_name(
        this: *mut Self,
        value: Tagged_Union_Smi_String_,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(
            Self::FunctionVariableInfoOffset(this).wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_variable_info_context_or_stack_slot_index(this: *const Self) -> i32 {
        let slot = DataSlotIndex(
            Self::FunctionVariableInfoOffset(this)
                .wrapping_add(offset_of!(FunctionVariableInfo, context_or_stack_slot_index) as i32),
        );
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn inferred_function_name(this: *const Self) -> Tagged_Union_String__Undefined {
        let slot = DataSlotIndex(Self::InferredFunctionNameOffset(this));
        Cast_95db(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_inferred_function_name(
        this: *mut Self,
        value: Tagged_Union_String__Undefined,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(Self::InferredFunctionNameOffset(this));
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> Tagged_ScopeInfo {
        let slot = DataSlotIndex(Self::OuterScopeInfoOffset(this));
        Cast_ScopeInfo_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_outer_scope_info(this: *mut Self, value: Tagged_ScopeInfo, mode: WriteBarrierMode) {
        let slot = DataSlotIndex(Self::OuterScopeInfoOffset(this));
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn module_info(this: *const Self) -> Tagged_FixedArray {
        let slot = DataSlotIndex(Self::ModuleInfoOffset(this));
        Cast_FixedArray_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn module_variables_name(this: *const Self, i: i32) -> Tagged_String_ {
        let slot = DataSlotIndex(
            Self::ModuleVariablesOffset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, name) as i32),
        );
        Cast_String__Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn module_variables_index(this: *const Self, i: i32) -> i32 {
        let slot = DataSlotIndex(
            Self::ModuleVariablesOffset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, index) as i32),
        );
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn module_variables_properties(this: *const Self, i: i32) -> i32 {
        let slot = DataSlotIndex(
            Self::ModuleVariablesOffset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, properties) as i32),
        );
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn HasModuleVariablesHashtable(this: *const Self) -> bool {
        Self::flags(this).scope_type() == MODULE_SCOPE
            && Self::module_variable_count(this) >= kScopeInfoMaxInlinedLocalNamesSize
    }

    #[inline]
    pub unsafe fn module_variables_hashtable(this: *const Self) -> Tagged_NameToIndexHashTable {
        let slot = DataSlotIndex(Self::ModuleVariablesHashtableOffset(this));
        Cast_fd5c(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged_DependentCode {
        let slot = DataSlotIndex(Self::DependentCodeOffset(this));
        Cast_DependentCode_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged_DependentCode, mode: WriteBarrierMode) {
        let slot = DataSlotIndex(Self::DependentCodeOffset(this));
        TaggedMember_Object::store(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(this: *const Self) -> u32 {
        let slot = DataSlotIndex(Self::UnusedParameterBitsOffset(this));
        Smi::To31BitPattern((*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).load())
    }

    #[inline]
    pub unsafe fn InitializeTaggedMembers(this: *mut Self, value: Tagged_Object, tail_length: i32) {
        // Covers the fixed TaggedMember<Smi> header slots
        // (parameter_count_..position_info_end_) plus the |tail_length| tail
        // slots. Matches the GC-visible range of ScopeInfo::BodyDescriptor.
        MemsetTagged_CompressedObjectSlot(
            CompressedObjectSlot::new((this as usize).wrapping_add(offset_of!(Self, parameter_count_))).base,
            Tagged_MaybeObject::new_Object(value),
            Self::kFixedTaggedHeaderSlotCount.wrapping_add(tail_length) as usize,
        );
    }

    #[inline]
    pub unsafe fn HasInlinedLocalNames(this: *const Self) -> bool {
        Self::ContextLocalCount(this) < kScopeInfoMaxInlinedLocalNamesSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    pub scope_info_: DirectHandle_ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    pub scope_info_: Tagged_ScopeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    pub range_: *const ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo,
    pub index_: InternalIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    pub range_: *const ScopeInfo_LocalNamesRange_Tagged_ScopeInfo,
    pub index_: InternalIndex,
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        range: *const ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo,
        index: InternalIndex,
    ) {
        (*this).range_ = range;
        (*this).index_ = index;
        if !(*(*this).range_).inlined() {
            Self::advance_hashtable_index(this);
        }
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        range: *const ScopeInfo_LocalNamesRange_Tagged_ScopeInfo,
        index: InternalIndex,
    ) {
        (*this).range_ = range;
        (*this).index_ = index;
        if !(*(*this).range_).inlined() {
            Self::advance_hashtable_index(this);
        }
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        InternalIndex::op_inc(&raw mut (*this).index_);
        if (*(*this).range_).inlined() {
            return this;
        }
        Self::advance_hashtable_index(this);
        this
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        InternalIndex::op_inc(&raw mut (*this).index_);
        if (*(*this).range_).inlined() {
            return this;
        }
        Self::advance_hashtable_index(this);
        this
    }
}

#[inline]
pub unsafe fn internal_op_eq_Iterator__ref_Iterator__ref_68d0c(
    a: ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_,
    b: ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_,
) -> bool {
    a.range_ == b.range_ && a.index_.op_eq(b.index_)
}

#[inline]
pub unsafe fn internal_op_eq_Iterator__ref_Iterator__ref_a6c73(
    a: ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_,
    b: ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_,
) -> bool {
    a.range_ == b.range_ && a.index_.op_eq(b.index_)
}

#[inline]
pub unsafe fn internal_op_ne_Iterator__ref_Iterator__ref_7dee6(
    a: ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_,
    b: ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_,
) -> bool {
    !internal_op_eq_Iterator__ref_Iterator__ref_68d0c(a, b)
}

#[inline]
pub unsafe fn internal_op_ne_Iterator__ref_Iterator__ref_0e936(
    a: ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_,
    b: ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_,
) -> bool {
    !internal_op_eq_Iterator__ref_Iterator__ref_a6c73(a, b)
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_String_ {
        if (*(*this).range_).inlined() {
            return ScopeInfo::ContextInlinedLocalName(
                (*this).scope_info().op_arrow().op_arrow().op_arrow(),
                (*this).index_.as_int(),
            );
        }
        Cast_String__Object_Tagged(
            HashTable_3975::KeyAt((*this).table().op_arrow() as *mut HashTable_3975, (*this).index_),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_String_ {
        if (*(*this).range_).inlined() {
            return ScopeInfo::ContextInlinedLocalName((*this).scope_info().op_arrow(), (*this).index_.as_int());
        }
        Cast_String__Object_Tagged(
            HashTable_3975::KeyAt((*this).table().op_arrow() as *mut HashTable_3975, (*this).index_),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Self { this }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Self { this }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 {
        if (*(*this).range_).inlined() {
            return (*this).index_.as_int();
        }
        NameToIndexHashTable::IndexAt((*this).table().op_arrow(), (*this).index_)
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn index(this: *const Self) -> i32 {
        if (*(*this).range_).inlined() {
            return (*this).index_.as_int();
        }
        NameToIndexHashTable::IndexAt((*this).table().op_arrow(), (*this).index_)
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn scope_info(self) -> DirectHandle_ScopeInfo { (*self.range_).scope_info_ }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn scope_info(self) -> Tagged_ScopeInfo { (*self.range_).scope_info_ }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn table(self) -> Tagged_NameToIndexHashTable {
        ScopeInfo::context_local_names_hashtable(self.scope_info().op_arrow().op_arrow().op_arrow())
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn table(self) -> Tagged_NameToIndexHashTable {
        ScopeInfo::context_local_names_hashtable(self.scope_info().op_arrow())
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn advance_hashtable_index(this: *mut Self) {
        let roots = GetReadOnlyRoots();
        let max: InternalIndex = (*(*this).range_).max_index();
        // Increment until iterator points to a valid key or max.
        while (*this).index_.op_lt(max) {
            let key = HashTable_3975::KeyAt((*this).table().op_arrow() as *mut HashTable_3975, (*this).index_);
            (*this).table().op_arrow();
            if HashTable_3975::IsKey(roots, key) {
                break;
            }
            InternalIndex::op_inc(&raw mut (*this).index_);
        }
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
    #[inline]
    pub unsafe fn advance_hashtable_index(this: *mut Self) {
        let roots = GetReadOnlyRoots();
        let max: InternalIndex = (*(*this).range_).max_index();
        // Increment until iterator points to a valid key or max.
        while (*this).index_.op_lt(max) {
            let key = HashTable_3975::KeyAt((*this).table().op_arrow() as *mut HashTable_3975, (*this).index_);
            (*this).table().op_arrow();
            if HashTable_3975::IsKey(roots, key) {
                break;
            }
            InternalIndex::op_inc(&raw mut (*this).index_);
        }
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    #[inline]
    pub unsafe fn inlined(self) -> bool {
        ScopeInfo::HasInlinedLocalNames(self.scope_info_.op_arrow().op_arrow().op_arrow())
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn inlined(self) -> bool { ScopeInfo::HasInlinedLocalNames(self.scope_info_.op_arrow()) }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            ScopeInfo::ContextLocalCount(self.scope_info_.op_arrow().op_arrow().op_arrow()) as u32
        } else {
            HashTableBase::Capacity(
                &raw const (*ScopeInfo::context_local_names_hashtable(
                    self.scope_info_.op_arrow().op_arrow().op_arrow(),
                )
                .op_arrow())
                .base
                .base,
            )
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn max_index(self) -> InternalIndex {
        let max = if self.inlined() {
            ScopeInfo::ContextLocalCount(self.scope_info_.op_arrow()) as u32
        } else {
            HashTableBase::Capacity(
                &raw const (*ScopeInfo::context_local_names_hashtable(self.scope_info_.op_arrow()).op_arrow())
                    .base
                    .base,
            )
        } as i32;
        InternalIndex::new(max as usize)
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    #[inline]
    pub unsafe fn new(scope_info: DirectHandle_ScopeInfo) -> Self { Self { scope_info_: scope_info } }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn new(scope_info: Tagged_ScopeInfo) -> Self { Self { scope_info_: scope_info } }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
        let mut v_1 = rt::room!(ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::ctor(&raw mut v_1, this, InternalIndex::new(0));
        v_1
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
        let mut v_1 = rt::room!(ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::ctor(&raw mut v_1, this, InternalIndex::new(0));
        v_1
    }
}

impl ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_ {
        let mut v_1 = rt::room!(ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo_Iterator_::ctor(&raw mut v_1, this, (*this).max_index());
        v_1
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
        let mut v_1 = rt::room!(ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::ctor(&raw mut v_1, this, (*this).max_index());
        v_1
    }
}

impl ScopeInfo {
    // static
    #[inline]
    pub unsafe fn IterateLocalNames(
        scope_info: DirectHandle_ScopeInfo,
    ) -> ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo {
        ScopeInfo_LocalNamesRange_DirectHandle_ScopeInfo::new(scope_info)
    }

    // static
    #[inline]
    pub unsafe fn IterateLocalNames_Tagged_ScopeInfo(
        scope_info: Tagged_ScopeInfo,
        no_gc: DisallowGarbageCollection,
    ) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo::new(scope_info)
    }
}

pub unsafe fn NameToIndexHashTableEquals(a: Tagged_NameToIndexHashTable, b: Tagged_NameToIndexHashTable) -> bool {
    if HashTableBase::Capacity(&raw const (*a.op_arrow()).base.base)
        != HashTableBase::Capacity(&raw const (*b.op_arrow()).base.base)
    {
        return false;
    }
    if HashTableBase::NumberOfElements(&raw const (*a.op_arrow()).base.base)
        != HashTableBase::NumberOfElements(&raw const (*b.op_arrow()).base.base)
    {
        return false;
    }
    let max = InternalIndex::new(HashTableBase::Capacity(&raw const (*a.op_arrow()).base.base) as usize);
    let entry = InternalIndex::new(0);
    while entry.op_lt(max) {
        let key_a = HashTable_3975::KeyAt(a.op_arrow() as *mut HashTable_3975, entry);
        let key_b = HashTable_3975::KeyAt(b.op_arrow() as *mut HashTable_3975, entry);
        if key_a.base.op_ne_1_usize(key_b.base) {
            return false;
        }
        let value_a = NameToIndexHashTable::ValueAt(a.op_arrow(), entry);
        let value_b = NameToIndexHashTable::ValueAt(b.op_arrow(), entry);
        if value_a.base.op_ne_1_usize(value_b.base) {
            return false;
        }
    }
    true
}

impl ScopeInfo {
    // TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    pub unsafe fn Equals(this: *const Self, other: Tagged_ScopeInfo, out_last_checked_field: *mut i32) -> bool {
        if Self::length(this) != Self::length(other.op_arrow()) {
            return false;
        }
        // Fixed header fields.
        if Self::flags(this).base.to_u32() != Self::flags(other.op_arrow()).base.to_u32() {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = Self::kFlags as i32;
        }
        if Self::parameter_count(this) != Self::parameter_count(other.op_arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = Self::kParameterCount as i32;
        }
        if Self::context_local_count(this) != Self::context_local_count(other.op_arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = Self::kContextLocalCount as i32;
        }
        if Self::position_info_start(this) != Self::position_info_start(other.op_arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = Self::kPositionInfoStart as i32;
        }
        if Self::position_info_end(this) != Self::position_info_end(other.op_arrow()) {
            return false;
        }
        if !out_last_checked_field.is_null() {
            *out_last_checked_field = Self::kPositionInfoEnd as i32;
        }
        // Variable-part tail.
        let mut index: i32 = 0;
        while index < Self::length(this) {
            if !out_last_checked_field.is_null() {
                *out_last_checked_field = (Self::kVariablePartStart as i32).wrapping_add(index);
            }
            let entry = Self::get(this, index);
            let other_entry = Self::get(other.op_arrow(), index);
            if HeapObject::IsSmi_Object(entry) {
                if entry.base.op_ne_1_usize(other_entry.base) {
                    return false;
                }
            } else {
                if Map::instance_type(
                    HeapObject::map(Cast_HeapObject_Object_Tagged(entry, SourceLocation::CurrentIfDebug()).op_arrow())
                        .op_arrow(),
                ) != Map::instance_type(
                    HeapObject::map(
                        Cast_HeapObject_Object_Tagged(other_entry, SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .op_arrow(),
                ) {
                    return false;
                }
                if IsString(entry) {
                    if !String_::Equals(
                        Cast_String__Object_Tagged(entry, SourceLocation::CurrentIfDebug()).op_arrow(),
                        Cast_String__Object_Tagged(other_entry, SourceLocation::CurrentIfDebug()),
                    ) {
                        return false;
                    }
                } else if IsScopeInfo(entry) {
                    if !Self::Equals(
                        Cast_ScopeInfo_Object_Tagged(entry, SourceLocation::CurrentIfDebug()).op_arrow(),
                        Cast_ScopeInfo_Object_Tagged(other_entry, SourceLocation::CurrentIfDebug()),
                        std::ptr::null_mut::<i32>(),
                    ) {
                        return false;
                    }
                } else if IsSourceTextModuleInfo(entry) {
                    if !SourceTextModuleInfo::Equals(
                        Cast_966e(entry, SourceLocation::CurrentIfDebug()).op_arrow(),
                        Cast_966e(other_entry, SourceLocation::CurrentIfDebug()),
                    ) {
                        return false;
                    }
                } else if IsOddball(entry) {
                    if Oddball::kind(Cast_Oddball_Object_Tagged(entry, SourceLocation::CurrentIfDebug()).op_arrow())
                        != Oddball::kind(
                            Cast_Oddball_Object_Tagged(other_entry, SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                    {
                        return false;
                    }
                } else if !IsDependentCode(entry) {
                    if IsNameToIndexHashTable(entry) {
                        if !NameToIndexHashTableEquals(
                            Cast_fd5c(entry, SourceLocation::CurrentIfDebug()),
                            Cast_fd5c(other_entry, SourceLocation::CurrentIfDebug()),
                        ) {
                            return false;
                        }
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            index = index.wrapping_add(1);
        }
        true
    }

    // static
    pub unsafe fn Create_Isolate(
        isolate: *mut Isolate,
        zone: *mut Zone,
        scope: *mut Scope,
        outer_scope: MaybeDirectHandle_ScopeInfo,
    ) -> Handle_ScopeInfo {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            match Variable::location(var) {
                CONTEXT | REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info: VariableAllocationInfo = 0;
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(scope))
        {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            if !Variable::is_used(var) {
                receiver_info = variable_allocation_info::UNUSED;
            } else if Variable::IsContextSlot(var) {
                receiver_info = variable_allocation_info::CONTEXT;
            } else {
                receiver_info = variable_allocation_info::STACK;
            }
        } else {
            receiver_info = variable_allocation_info::NONE;
        }
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names: bool = context_local_count < kScopeInfoMaxInlinedLocalNamesSize;
        let allocates_arguments: bool =
            Scope::is_function_scope(scope) && !DeclarationScope::arguments(Scope::AsDeclarationScope(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let mut function_name_info: VariableAllocationInfo = 0;
        if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::AsDeclarationScope(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                if !Variable::is_used(var) {
                    function_name_info = variable_allocation_info::UNUSED;
                } else if Variable::IsContextSlot(var) {
                    function_name_info = variable_allocation_info::CONTEXT;
                } else {
                    function_name_info = variable_allocation_info::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = variable_allocation_info::UNUSED;
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            function_name_info = variable_allocation_info::UNUSED;
        } else {
            function_name_info = variable_allocation_info::NONE;
        }
        let has_brand: bool = if Scope::is_class_scope(scope) {
            !ClassScope::brand(Scope::AsClassScope(scope)).is_null()
        } else {
            Scope::IsConstructorScope(scope)
                && DeclarationScope::class_scope_has_private_brand(Scope::AsDeclarationScope(scope))
        };
        let should_save_class_variable: bool = if Scope::is_class_scope(scope) {
            ClassScope::should_save_class_variable(Scope::AsClassScope(scope))
        } else {
            false
        };
        let has_function_name: bool = function_name_info != variable_allocation_info::NONE;
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::AsDeclarationScope(scope))
        } else {
            0
        };
        let has_outer_scope_info: bool = !outer_scope.is_null();
        let mut module_info = DirectHandle_SourceTextModuleInfo::new();
        if Scope::is_module_scope(scope) {
            module_info =
                SourceTextModuleInfo::New_Isolate(isolate, zone, ModuleScope::module(Scope::AsModuleScope(scope)));
        }
        let mut function_kind: FunctionKind = function_kind::kNormalFunction;
        let mut sloppy_eval_can_extend_vars: bool = false;
        if Scope::is_declaration_scope(scope) {
            function_kind = DeclarationScope::function_kind(Scope::AsDeclarationScope(scope));
            sloppy_eval_can_extend_vars =
                DeclarationScope::sloppy_eval_can_extend_vars(Scope::AsDeclarationScope(scope));
        }
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so ModuleIndex() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable: bool =
            Scope::is_module_scope(scope) && module_vars_count >= kScopeInfoMaxInlinedLocalNamesSize;
        let length: i32 = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::kFunctionNameEntries } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if Scope::is_module_scope(scope) {
                2i32.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if Scope::is_function_scope(scope) { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle_NameToIndexHashTable::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable_3975::New_Isolate(
                isolate,
                context_local_count as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut module_vars_hashtable = Handle_NameToIndexHashTable::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable_3975::New_Isolate(
                isolate,
                module_vars_count as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let scope_info_handle = FactoryBase_Factory::NewScopeInfo(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
            allocation_type::kOld,
        );
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info: Tagged_ScopeInfo = scope_info_handle.op_deref();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::GetWriteBarrierMode(&raw mut mode, scope_info.op_arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters: bool = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::AsDeclarationScope(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags: ScopeInfo_Flags = ScopeInfo_Flags::new()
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
                .with_force_context_allocation(Scope::ForceContextForLanguageMode(scope))
                .with_private_name_lookup_skips_outer_class(Scope::private_name_lookup_skips_outer_class(scope))
                .with_has_context_extension_slot(Scope::HasContextExtensionSlot(scope))
                .with_is_hidden(Scope::is_hidden(scope))
                .with_is_wrapped_function(Scope::is_wrapped_function(scope))
                .with_has_context_cells(Scope::has_context_cells(scope))
                .with_is_hoisted_in_context(Scope::is_hoisted_in_context(scope));
            Self::set_flags(scope_info.op_arrow(), flags, kRelaxedStore);
            Self::set_parameter_count(scope_info.op_arrow(), parameter_count);
            Self::set_context_local_count(scope_info.op_arrow(), context_local_count);
            Self::set_position_info_start(scope_info.op_arrow(), Scope::start_position(scope));
            Self::set_position_info_end(scope_info.op_arrow(), Scope::end_position(scope));
            if Scope::is_module_scope(scope) {
                Self::set_module_variable_count(scope_info.op_arrow(), module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                Self::set_context_local_names_hashtable(
                    scope_info.op_arrow(),
                    local_names_hashtable.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base: i32 = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::ModuleVariablesIndex(scope_info.op_arrow());
            let mut module_var_number: i32 = 0;
            let range_2: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase_Variable_EmptyBase::begin(range_2);
            let end_2 = ThreadedListBase_Variable_EmptyBase::end(range_2);
            while !begin_2.op_eq(end_2) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                match Variable::location(var) {
                    CONTEXT | REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index: i32 = Variable::index(var).wrapping_sub(Scope::ContextHeaderLength(scope));
                        let mut info: u32 = BitField_VariableMode_0_4::encode(Variable::mode(var))
                            | BitField_InitializationFlag_4_1::encode(Variable::initialization_flag(var))
                            | BitField_MaybeAssignedFlag_5_1::encode(Variable::maybe_assigned(var))
                            | BitField_bool_6_1::encode(false)
                            | BitField_IsStaticFlag_23_1::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position: i32 = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::kMax as i32 {
                                relative_position = BitField_u32_7_16::kMax as i32;
                            }
                            info = BitField_u32_7_16::update(info, relative_position as u32);
                        } else {
                            info = BitField_u32_7_16::update(info, BitField_u32_7_16::kMax);
                        }
                        if has_inlined_local_names {
                            Self::set_Tagged_Object(
                                scope_info.op_arrow(),
                                context_local_base.wrapping_add(local_index),
                                Tagged_Object::new_TaggedImpl_1_usize(Variable::name(var).op_deref().base.base),
                                WriteBarrierModeScope::op_deref(&raw mut mode),
                            );
                        } else {
                            let new_table = NameToIndexHashTable::Add_Isolate(
                                isolate,
                                local_names_hashtable,
                                DirectHandle_Name::new_InternalizedString(Variable::name(var)),
                                local_index,
                            );
                        }
                        Self::set(
                            scope_info.op_arrow(),
                            context_local_info_base.wrapping_add(local_index),
                            Smi::FromInt(info as i32),
                        );
                    }
                    MODULE => {
                        Self::set_Tagged_Object(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / kTaggedSize as usize) as i32),
                            Tagged_Object::new_TaggedImpl_1_usize(Variable::name(var).op_deref().base.base),
                            WriteBarrierModeScope::op_deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / kTaggedSize as usize) as i32),
                            Smi::FromInt(Variable::index(var)),
                        );
                        let mut properties: u32 = BitField_VariableMode_0_4::encode(Variable::mode(var))
                            | BitField_InitializationFlag_4_1::encode(Variable::initialization_flag(var))
                            | BitField_MaybeAssignedFlag_5_1::encode(Variable::maybe_assigned(var))
                            | BitField_bool_6_1::encode(false)
                            | BitField_IsStaticFlag_23_1::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position: i32 = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::kMax as i32 {
                                relative_position = BitField_u32_7_16::kMax as i32;
                            }
                            properties = BitField_u32_7_16::update(properties, relative_position as u32);
                        } else {
                            properties = BitField_u32_7_16::update(properties, BitField_u32_7_16::kMax);
                        }
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / kTaggedSize as usize) as i32,
                            ),
                            Smi::FromInt(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            let new_table = NameToIndexHashTable::Add_Isolate(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle_Name::new_InternalizedString(Variable::name(var)),
                                module_var_number,
                            );
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::kModuleVariableEntryLength);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_2);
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
                    let parameter = DeclarationScope::parameter(Scope::AsDeclarationScope(scope), i);
                    if Variable::location(parameter) != CONTEXT {
                        continue;
                    }
                    let param_index: i32 = Variable::index(parameter).wrapping_sub(Scope::ContextHeaderLength(scope));
                    let info_index: i32 = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::ToInt(Self::get(scope_info.op_arrow(), info_index));
                    info = BitField_bool_6_1::update(info as u32, true) as i32;
                    info = BitField_u32_7_16::update(info as u32, i as u32) as i32;
                    Self::set(scope_info.op_arrow(), info_index, Smi::FromInt(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = ClassScope::class_variable(Scope::AsClassScope(scope));
                if has_inlined_local_names {
                    Self::set(scope_info.op_arrow(), index, Smi::FromInt(Variable::index(class_variable)));
                    index = index.wrapping_add(1);
                } else {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(Variable::name(class_variable).op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                let mut var_index: i32 = -1;
                let mut name = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    Tagged_Object::op_assign(&raw mut name, Variable::name(var).op_deref().base.base);
                }
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    name,
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
                Self::set(scope_info.op_arrow(), index, Smi::FromInt(var_index));
                index = index.wrapping_add(1);
            }
            if has_inferred_function_name {
                // The inferred function name is taken from the SFI.
                index = index.wrapping_add(1);
            }
            if has_outer_scope_info {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(outer_scope.ToHandleChecked().op_deref().base.base),
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(module_info.op_deref().base.base),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count));
                if has_module_vars_hashtable {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(module_vars_hashtable.op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            if has_dependent_code != 0 {
                let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        DependentCode::empty_dependent_code(&raw const roots).base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            if Scope::is_function_scope(scope) {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = Scope::AsDeclarationScope(scope);
                let count: i32 = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused: bool = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                Self::set(scope_info.op_arrow(), index, Smi::From31BitPattern(unused_parameter_bits as i32));
                index = index.wrapping_add(1);
            }
        }
        scope_info_handle
    }

    pub unsafe fn Create_LocalIsolate(
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        scope: *mut Scope,
        outer_scope: MaybeDirectHandle_ScopeInfo,
    ) -> Handle_ScopeInfo {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range_1: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            match Variable::location(var) {
                CONTEXT | REPL_GLOBAL => {
                    context_local_count = context_local_count.wrapping_add(1);
                }
                MODULE => {
                    module_vars_count = module_vars_count.wrapping_add(1);
                }
                _ => {}
            }
            ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
        // Determine use and location of the "this" binding if it is present.
        let mut receiver_info: VariableAllocationInfo = 0;
        if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(scope))
        {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            if !Variable::is_used(var) {
                receiver_info = variable_allocation_info::UNUSED;
            } else if Variable::IsContextSlot(var) {
                receiver_info = variable_allocation_info::CONTEXT;
            } else {
                receiver_info = variable_allocation_info::STACK;
            }
        } else {
            receiver_info = variable_allocation_info::NONE;
        }
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names: bool = context_local_count < kScopeInfoMaxInlinedLocalNamesSize;
        let allocates_arguments: bool =
            Scope::is_function_scope(scope) && !DeclarationScope::arguments(Scope::AsDeclarationScope(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let mut function_name_info: VariableAllocationInfo = 0;
        if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::AsDeclarationScope(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                if !Variable::is_used(var) {
                    function_name_info = variable_allocation_info::UNUSED;
                } else if Variable::IsContextSlot(var) {
                    function_name_info = variable_allocation_info::CONTEXT;
                } else {
                    function_name_info = variable_allocation_info::STACK;
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                function_name_info = variable_allocation_info::UNUSED;
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            function_name_info = variable_allocation_info::UNUSED;
        } else {
            function_name_info = variable_allocation_info::NONE;
        }
        let has_brand: bool = if Scope::is_class_scope(scope) {
            !ClassScope::brand(Scope::AsClassScope(scope)).is_null()
        } else {
            Scope::IsConstructorScope(scope)
                && DeclarationScope::class_scope_has_private_brand(Scope::AsDeclarationScope(scope))
        };
        let should_save_class_variable: bool = if Scope::is_class_scope(scope) {
            ClassScope::should_save_class_variable(Scope::AsClassScope(scope))
        } else {
            false
        };
        let has_function_name: bool = function_name_info != variable_allocation_info::NONE;
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::AsDeclarationScope(scope))
        } else {
            0
        };
        let has_outer_scope_info: bool = !outer_scope.is_null();
        let mut module_info = DirectHandle_SourceTextModuleInfo::new();
        if Scope::is_module_scope(scope) {
            module_info =
                SourceTextModuleInfo::New_LocalIsolate(isolate, zone, ModuleScope::module(Scope::AsModuleScope(scope)));
        }
        let mut function_kind: FunctionKind = function_kind::kNormalFunction;
        let mut sloppy_eval_can_extend_vars: bool = false;
        if Scope::is_declaration_scope(scope) {
            function_kind = DeclarationScope::function_kind(Scope::AsDeclarationScope(scope));
            sloppy_eval_can_extend_vars =
                DeclarationScope::sloppy_eval_can_extend_vars(Scope::AsDeclarationScope(scope));
        }
        let local_names_container_size: i32 = if has_inlined_local_names { context_local_count } else { 1 };
        let has_dependent_code = sloppy_eval_can_extend_vars as i32;
        // Module scopes with many module variables also carry a name -> entry
        // hash table so ModuleIndex() need not scan the entries linearly (same
        // threshold as the context-local names hashtable).
        let has_module_vars_hashtable: bool =
            Scope::is_module_scope(scope) && module_vars_count >= kScopeInfoMaxInlinedLocalNamesSize;
        let length: i32 = local_names_container_size
            .wrapping_add(context_local_count)
            .wrapping_add(if should_save_class_variable { 1 } else { 0 })
            .wrapping_add(if has_function_name { Self::kFunctionNameEntries } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if has_outer_scope_info { 1 } else { 0 })
            .wrapping_add(if Scope::is_module_scope(scope) {
                2i32.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count))
            } else {
                0
            })
            .wrapping_add(if has_module_vars_hashtable { 1 } else { 0 })
            .wrapping_add(if has_dependent_code != 0 { 1 } else { 0 })
            .wrapping_add(if Scope::is_function_scope(scope) { 1 } else { 0 });
        // Create hash table if local names are not inlined.
        let mut local_names_hashtable = Handle_NameToIndexHashTable::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable_3975::New_LocalIsolate(
                isolate,
                context_local_count as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let mut module_vars_hashtable = Handle_NameToIndexHashTable::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable_3975::New_LocalIsolate(
                isolate,
                module_vars_count as u32,
                allocation_type::kOld,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        let scope_info_handle = FactoryBase_LocalFactory::NewScopeInfo(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            length,
            allocation_type::kOld,
        );
        let mut index: i32 = 0;
        {
            let no_gc = DisallowGarbageCollection::new();
            let scope_info: Tagged_ScopeInfo = scope_info_handle.op_deref();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::GetWriteBarrierMode(&raw mut mode, scope_info.op_arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters: bool = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::AsDeclarationScope(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags: ScopeInfo_Flags = ScopeInfo_Flags::new()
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
                .with_force_context_allocation(Scope::ForceContextForLanguageMode(scope))
                .with_private_name_lookup_skips_outer_class(Scope::private_name_lookup_skips_outer_class(scope))
                .with_has_context_extension_slot(Scope::HasContextExtensionSlot(scope))
                .with_is_hidden(Scope::is_hidden(scope))
                .with_is_wrapped_function(Scope::is_wrapped_function(scope))
                .with_has_context_cells(Scope::has_context_cells(scope))
                .with_is_hoisted_in_context(Scope::is_hoisted_in_context(scope));
            Self::set_flags(scope_info.op_arrow(), flags, kRelaxedStore);
            Self::set_parameter_count(scope_info.op_arrow(), parameter_count);
            Self::set_context_local_count(scope_info.op_arrow(), context_local_count);
            Self::set_position_info_start(scope_info.op_arrow(), Scope::start_position(scope));
            Self::set_position_info_end(scope_info.op_arrow(), Scope::end_position(scope));
            if Scope::is_module_scope(scope) {
                Self::set_module_variable_count(scope_info.op_arrow(), module_vars_count);
                index = index.wrapping_add(1);
            }
            if !has_inlined_local_names {
                Self::set_context_local_names_hashtable(
                    scope_info.op_arrow(),
                    local_names_hashtable.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base: i32 = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::ModuleVariablesIndex(scope_info.op_arrow());
            let mut module_var_number: i32 = 0;
            let range_2: *mut ThreadedListBase_Variable_EmptyBase = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase_Variable_EmptyBase::begin(range_2);
            let end_2 = ThreadedListBase_Variable_EmptyBase::end(range_2);
            while !begin_2.op_eq(end_2) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                match Variable::location(var) {
                    CONTEXT | REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index: i32 = Variable::index(var).wrapping_sub(Scope::ContextHeaderLength(scope));
                        let mut info: u32 = BitField_VariableMode_0_4::encode(Variable::mode(var))
                            | BitField_InitializationFlag_4_1::encode(Variable::initialization_flag(var))
                            | BitField_MaybeAssignedFlag_5_1::encode(Variable::maybe_assigned(var))
                            | BitField_bool_6_1::encode(false)
                            | BitField_IsStaticFlag_23_1::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position: i32 = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::kMax as i32 {
                                relative_position = BitField_u32_7_16::kMax as i32;
                            }
                            info = BitField_u32_7_16::update(info, relative_position as u32);
                        } else {
                            info = BitField_u32_7_16::update(info, BitField_u32_7_16::kMax);
                        }
                        if has_inlined_local_names {
                            Self::set_Tagged_Object(
                                scope_info.op_arrow(),
                                context_local_base.wrapping_add(local_index),
                                Tagged_Object::new_TaggedImpl_1_usize(Variable::name(var).op_deref().base.base),
                                WriteBarrierModeScope::op_deref(&raw mut mode),
                            );
                        } else {
                            let new_table = NameToIndexHashTable::Add_LocalIsolate(
                                isolate,
                                local_names_hashtable,
                                DirectHandle_Name::new_InternalizedString(Variable::name(var)),
                                local_index,
                            );
                        }
                        Self::set(
                            scope_info.op_arrow(),
                            context_local_info_base.wrapping_add(local_index),
                            Smi::FromInt(info as i32),
                        );
                    }
                    MODULE => {
                        Self::set_Tagged_Object(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, name) / kTaggedSize as usize) as i32),
                            Tagged_Object::new_TaggedImpl_1_usize(Variable::name(var).op_deref().base.base),
                            WriteBarrierModeScope::op_deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / kTaggedSize as usize) as i32),
                            Smi::FromInt(Variable::index(var)),
                        );
                        let mut properties: u32 = BitField_VariableMode_0_4::encode(Variable::mode(var))
                            | BitField_InitializationFlag_4_1::encode(Variable::initialization_flag(var))
                            | BitField_MaybeAssignedFlag_5_1::encode(Variable::maybe_assigned(var))
                            | BitField_bool_6_1::encode(false)
                            | BitField_IsStaticFlag_23_1::encode(Variable::is_static_flag(var));
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position: i32 = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::kMax as i32 {
                                relative_position = BitField_u32_7_16::kMax as i32;
                            }
                            properties = BitField_u32_7_16::update(properties, relative_position as u32);
                        } else {
                            properties = BitField_u32_7_16::update(properties, BitField_u32_7_16::kMax);
                        }
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry.wrapping_add(
                                (offset_of!(ModuleVariableInfo, properties) / kTaggedSize as usize) as i32,
                            ),
                            Smi::FromInt(properties as i32),
                        );
                        if has_module_vars_hashtable {
                            // The table was sized for module_vars_count entries, so Add()
                            // never reallocates (and thus never allocates under no_gc).
                            let new_table = NameToIndexHashTable::Add_LocalIsolate(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle_Name::new_InternalizedString(Variable::name(var)),
                                module_var_number,
                            );
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::kModuleVariableEntryLength);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::op_inc(&raw mut begin_2);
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
                    let parameter = DeclarationScope::parameter(Scope::AsDeclarationScope(scope), i);
                    if Variable::location(parameter) != CONTEXT {
                        continue;
                    }
                    let param_index: i32 = Variable::index(parameter).wrapping_sub(Scope::ContextHeaderLength(scope));
                    let info_index: i32 = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::ToInt(Self::get(scope_info.op_arrow(), info_index));
                    info = BitField_bool_6_1::update(info as u32, true) as i32;
                    info = BitField_u32_7_16::update(info as u32, i as u32) as i32;
                    Self::set(scope_info.op_arrow(), info_index, Smi::FromInt(info));
                }
            }
            // Advance past local names and local names info.
            index = index.wrapping_add(local_names_container_size.wrapping_add(context_local_count));
            // If the scope is a class scope and has used static private methods,
            // save context slot index if locals are inlined, otherwise save the name.
            if should_save_class_variable {
                let class_variable = ClassScope::class_variable(Scope::AsClassScope(scope));
                if has_inlined_local_names {
                    Self::set(scope_info.op_arrow(), index, Smi::FromInt(Variable::index(class_variable)));
                    index = index.wrapping_add(1);
                } else {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(Variable::name(class_variable).op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                let mut var_index: i32 = -1;
                let mut name = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    Tagged_Object::op_assign(&raw mut name, Variable::name(var).op_deref().base.base);
                }
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    name,
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
                Self::set(scope_info.op_arrow(), index, Smi::FromInt(var_index));
                index = index.wrapping_add(1);
            }
            if has_inferred_function_name {
                // The inferred function name is taken from the SFI.
                index = index.wrapping_add(1);
            }
            if has_outer_scope_info {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(outer_scope.ToHandleChecked().op_deref().base.base),
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(module_info.op_deref().base.base),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count));
                if has_module_vars_hashtable {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(module_vars_hashtable.op_deref().base.base),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            if has_dependent_code != 0 {
                let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        DependentCode::empty_dependent_code(&raw const roots).base.base,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
            }
            if Scope::is_function_scope(scope) {
                let mut unused_parameter_bits: u32 = 0;
                let func_scope = Scope::AsDeclarationScope(scope);
                let count: i32 = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused: bool = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                Self::set(scope_info.op_arrow(), index, Smi::From31BitPattern(unused_parameter_bits as i32));
                index = index.wrapping_add(1);
            }
        }
        scope_info_handle
    }

    // static
    pub unsafe fn CreateForWithScope(
        isolate: *mut Isolate,
        outer_scope: MaybeDirectHandle_ScopeInfo,
    ) -> DirectHandle_ScopeInfo {
        let has_outer_scope_info: bool = !outer_scope.is_null();
        let length: i32 = if has_outer_scope_info { 1 } else { 0 };
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(FactoryBase_Factory::NewScopeInfo(
            factory as *mut FactoryBase_Factory,
            length,
            allocation_type::kOld,
        ));
        // Encode the flags.
        let flags: ScopeInfo_Flags = ScopeInfo_Flags::new()
            .with_scope_type(WITH_SCOPE)
            .with_sloppy_eval_can_extend_vars(false)
            .with_language_mode(language_mode::kSloppy)
            .with_declaration_scope(false)
            .with_receiver_variable(variable_allocation_info::NONE)
            .with_class_scope_has_private_brand(false)
            .with_has_saved_class_variable(false)
            .with_allocates_arguments(false)
            .with_function_variable(variable_allocation_info::NONE)
            .with_has_simple_parameters(true)
            .with_function_kind(function_kind::kNormalFunction)
            .with_has_outer_scope_info(has_outer_scope_info)
            .with_is_debug_evaluate_scope(false)
            .with_force_context_allocation(false)
            .with_private_name_lookup_skips_outer_class(false)
            .with_has_context_extension_slot(true)
            .with_is_hidden(false)
            .with_is_wrapped_function(false)
            .with_is_hoisted_in_context(false);
        Self::set_flags(scope_info.op_arrow().op_arrow().op_arrow(), flags, kRelaxedStore);
        Self::set_parameter_count(scope_info.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_context_local_count(scope_info.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_position_info_start(scope_info.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_position_info_end(scope_info.op_arrow().op_arrow().op_arrow(), 0);
        let mut index: i32 = 0;
        if has_outer_scope_info {
            let outer: Tagged_ScopeInfo = outer_scope.ToHandleChecked().op_deref();
            Self::set_Tagged_Object(
                scope_info.op_arrow().op_arrow().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(outer.base.base),
                UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        scope_info
    }

    // static
    pub unsafe fn CreateGlobalThisBinding(isolate: *mut Isolate) -> DirectHandle_ScopeInfo {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kScript)
    }

    // static
    pub unsafe fn CreateForEmptyFunction(isolate: *mut Isolate) -> DirectHandle_ScopeInfo {
        let scope_info = Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kFunction);
        if (*v8_flags.p()).function_context_cells.to_bool() {
            // An empty function scope will set the has_context_cells_ flag, since it is
            // set to true for all function scopes with the number of context locals (in
            // this case zero) below the threshold
            // v8_flags.function_context_cells_max_size.
            Self::set_flags(
                scope_info.op_arrow().op_arrow().op_arrow(),
                Self::flags(scope_info.op_arrow().op_arrow().op_arrow()).with_has_context_cells(true),
                kRelaxedStore,
            );
        }
        scope_info
    }

    // static
    pub unsafe fn CreateForNativeContext(isolate: *mut Isolate) -> DirectHandle_ScopeInfo {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kNative)
    }

    // static
    pub unsafe fn CreateForShadowRealmNativeContext(isolate: *mut Isolate) -> DirectHandle_ScopeInfo {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kShadowRealm)
    }

    // static
    pub unsafe fn CreateForBootstrapping(
        isolate: *mut Isolate,
        type_: ScopeInfo_BootstrappingType,
    ) -> DirectHandle_ScopeInfo {
        let parameter_count: i32 = 0;
        let is_empty_function: bool = type_ == scope_info_bootstrapping_type::kFunction;
        let is_native_context: bool =
            type_ == scope_info_bootstrapping_type::kNative || type_ == scope_info_bootstrapping_type::kShadowRealm;
        let is_script: bool = type_ == scope_info_bootstrapping_type::kScript;
        let is_shadow_realm: bool = type_ == scope_info_bootstrapping_type::kShadowRealm;
        let context_local_count: i32 = if is_empty_function || is_native_context { 0 } else { 1 };
        let has_inferred_function_name = is_empty_function;
        let length: i32 = 2i32
            .wrapping_mul(context_local_count)
            .wrapping_add(if is_empty_function { Self::kFunctionNameEntries } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if is_empty_function { 1 } else { 0 });
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(FactoryBase_Factory::NewScopeInfo(
            factory as *mut FactoryBase_Factory,
            length,
            allocation_type::kReadOnly,
        ));
        let flags: ScopeInfo_Flags = ScopeInfo_Flags::new()
            .with_scope_type(if is_empty_function {
                FUNCTION_SCOPE
            } else if is_shadow_realm {
                SHADOW_REALM_SCOPE
            } else {
                SCRIPT_SCOPE
            })
            .with_sloppy_eval_can_extend_vars(false)
            .with_language_mode(language_mode::kSloppy)
            .with_declaration_scope(true)
            .with_receiver_variable(if is_script {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::UNUSED
            })
            .with_class_scope_has_private_brand(false)
            .with_has_saved_class_variable(false)
            .with_allocates_arguments(type_ == scope_info_bootstrapping_type::kFunction && !is_empty_function)
            .with_function_variable(if is_empty_function {
                variable_allocation_info::UNUSED
            } else {
                variable_allocation_info::NONE
            })
            .with_has_inferred_function_name(has_inferred_function_name)
            .with_has_simple_parameters(true)
            .with_function_kind(function_kind::kNormalFunction)
            .with_has_outer_scope_info(false)
            .with_is_debug_evaluate_scope(false)
            .with_force_context_allocation(false)
            .with_private_name_lookup_skips_outer_class(false)
            .with_has_context_extension_slot(is_native_context)
            .with_is_hidden(false)
            .with_is_wrapped_function(false)
            .with_has_context_cells(false)
            .with_is_hoisted_in_context(false);
        let raw_scope_info: Tagged_ScopeInfo = scope_info.op_deref();
        Self::set_flags(raw_scope_info.op_arrow(), flags, kRelaxedStore);
        Self::set_parameter_count(raw_scope_info.op_arrow(), parameter_count);
        Self::set_context_local_count(raw_scope_info.op_arrow(), context_local_count);
        Self::set_position_info_start(raw_scope_info.op_arrow(), 0);
        Self::set_position_info_end(raw_scope_info.op_arrow(), 0);
        let mut index: i32 = 0;
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        if context_local_count != 0 {
            Self::set_Tagged_Object(
                raw_scope_info.op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(roots.this_string().base.base.base),
                UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        if context_local_count > 0 {
            let value: u32 = 8388497;
            Self::set(raw_scope_info.op_arrow(), index, Smi::FromInt(value as i32));
            index = index.wrapping_add(1);
        }
        if is_empty_function {
            Self::set_Tagged_Object(
                raw_scope_info.op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(roots.empty_string().base.base.base),
                UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
            Self::set(raw_scope_info.op_arrow(), index, Smi::zero());
            index = index.wrapping_add(1);
        }
        if has_inferred_function_name {
            Self::set_Tagged_Object(
                raw_scope_info.op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(roots.empty_string().base.base.base),
                UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        if is_empty_function {
            // unused parameters
            Self::set(raw_scope_info.op_arrow(), index, Smi::zero());
            index = index.wrapping_add(1);
        }
        if is_empty_function || is_native_context {}
        scope_info
    }

    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_Object {
        TaggedMember_Object::Relaxed_Load((Self::data_const(this) as *const TaggedMember_Object).offset(index as isize))
    }

    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Smi) {
        TaggedMember_Object::Relaxed_Store(
            (Self::data(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn set_Tagged_Object(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::Relaxed_Store(
            (Self::data(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    pub unsafe fn CopyElements(
        this: *mut Self,
        isolate: *mut Isolate,
        dst_index: i32,
        src: Tagged_ScopeInfo,
        src_index: i32,
        len: i32,
        mode: WriteBarrierMode,
    ) {
        if len == 0 {
            return;
        }
        let dst_slot = Self::RawFieldOfElementAt(this, dst_index);
        let src_slot = Self::RawFieldOfElementAt(src.op_arrow(), src_index);
        Heap::CopyRange_CompressedObjectSlot(
            Isolate::heap(isolate),
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            dst_slot,
            src_slot,
            len as u32,
            mode,
        );
    }

    pub unsafe fn RawFieldOfElementAt(this: *mut Self, index: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new((this as usize).wrapping_add(Self::OffsetOfElementAt(index) as usize))
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        // AllocatedSize() represents the total size in bytes of the object, as
        // computed from flags, context_local_count, and possibly
        // module_variable_count. Subtract the fixed header and convert the
        // remaining bytes into variable-part slots.
        Self::AllocatedSize(this).wrapping_sub(Self::OffsetOfDataStart_ScopeInfo()) / kTaggedSize
    }

    pub unsafe fn Empty(isolate: *mut Isolate) -> Tagged_ScopeInfo {
        Tagged_ScopeInfo::new_ReadOnly_ScopeInfo(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_scope_info())
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        op_eq(
            this as *const HeapObject,
            ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject))
                .base
                .empty_scope_info()
                .base
                .base
                .base,
        )
    }

    pub unsafe fn scope_type(this: *const Self) -> ScopeType { Self::flags(this).scope_type() }

    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        Self::scope_type(this) == SCRIPT_SCOPE || Self::scope_type(this) == REPL_MODE_SCOPE
    }

    pub unsafe fn SloppyEvalCanExtendVars(this: *const Self) -> bool {
        let sloppy_eval_can_extend_vars: bool = Self::flags(this).sloppy_eval_can_extend_vars();
        sloppy_eval_can_extend_vars
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { Self::flags(this).language_mode() }

    pub unsafe fn is_declaration_scope(this: *const Self) -> bool { Self::flags(this).declaration_scope() }

    pub unsafe fn ContextLength(this: *const Self) -> i32 {
        let context_locals = Self::ContextLocalCount(this);
        let function_name_context_slot = Self::HasContextAllocatedFunctionName(this);
        let force_context: bool = Self::flags(this).force_context_allocation();
        let has_context: bool = context_locals > 0
            || force_context
            || function_name_context_slot
            || Self::scope_type(this) == WITH_SCOPE
            || Self::scope_type(this) == CLASS_SCOPE
            || (Self::scope_type(this) == BLOCK_SCOPE
                && Self::SloppyEvalCanExtendVars(this)
                && Self::is_declaration_scope(this))
            || (Self::scope_type(this) == FUNCTION_SCOPE && Self::SloppyEvalCanExtendVars(this))
            || Self::scope_type(this) == MODULE_SCOPE;
        if !has_context {
            return 0;
        }
        Self::ContextHeaderLength(this).wrapping_add(context_locals).wrapping_add(if function_name_context_slot {
            1
        } else {
            0
        })
    }

    // Needs to be kept in sync with Scope::UniqueIdInScript and
    // SharedFunctionInfo::UniqueIdInScript.
    pub unsafe fn UniqueIdInScript(this: *const Self) -> i32 {
        // Script scopes start "before" the script to avoid clashing with a scope that
        // starts on character 0.
        if Self::is_script_scope(this) || Self::scope_type(this) == EVAL_SCOPE || Self::scope_type(this) == MODULE_SCOPE
        {
            return -2;
        }
        // Wrapped functions start before the function body, but after the script
        // start, to avoid clashing with a scope starting on character 0.
        if Self::IsWrappedFunctionScope(this) {
            return -1;
        }
        // Default constructors have the same start position as their parent class
        // scope. Use the next char position to distinguish this scope.
        Self::StartPosition(this).wrapping_add(IsDefaultConstructor(Self::function_kind(this)) as i32)
    }

    pub unsafe fn HasContextExtensionSlot(this: *const Self) -> bool { Self::flags(this).has_context_extension_slot() }

    pub unsafe fn SomeContextHasExtension(this: *const Self) -> bool { Self::flags(this).some_context_has_extension() }

    pub unsafe fn mark_some_context_has_extension(this: *mut Self) {
        Self::set_flags(this, Self::flags(this).with_some_context_has_extension(true), kRelaxedStore);
    }

    pub unsafe fn ContextHeaderLength(this: *const Self) -> i32 {
        (if Self::HasContextExtensionSlot(this) {
            Context::MIN_CONTEXT_EXTENDED_SLOTS
        } else {
            Context::MIN_CONTEXT_SLOTS
        }) as i32
    }

    pub unsafe fn HasReceiver(this: *const Self) -> bool {
        variable_allocation_info::NONE != Self::flags(this).receiver_variable()
    }

    pub unsafe fn HasAllocatedReceiver(this: *const Self) -> bool {
        // The receiver is allocated and needs to be deserialized during reparsing
        // when:
        // 1. During the initial parsing, it's been observed that the inner
        //    scopes are accessing this, so the receiver should be allocated
        //    again. This can be inferred when the receiver variable is
        //    recorded as being allocated on the stack or context.
        // 2. The scope is created as a debug evaluate scope, so this is not
        //    an actual reparse, we are not sure if the inner scope will access
        //    this, but the receiver should be allocated just in case.
        let allocation: VariableAllocationInfo = Self::flags(this).receiver_variable();
        allocation == variable_allocation_info::STACK
            || allocation == variable_allocation_info::CONTEXT
            || Self::IsDebugEvaluateScope(this)
    }

    pub unsafe fn ClassScopeHasPrivateBrand(this: *const Self) -> bool {
        Self::flags(this).class_scope_has_private_brand()
    }

    pub unsafe fn HasSavedClassVariable(this: *const Self) -> bool { Self::flags(this).has_saved_class_variable() }

    pub unsafe fn IsSloppyNormalJSFunction(this: *const Self) -> bool {
        Self::function_kind(this) == function_kind::kNormalFunction && is_sloppy(Self::language_mode(this))
    }

    pub unsafe fn CanOnlyAccessFixedFormalParameters(this: *const Self) -> bool {
        let function_kind = Self::function_kind(this);
        !Self::IsSloppyNormalJSFunction(this)
            && (function_kind == function_kind::kNormalFunction || function_kind == function_kind::kArrowFunction)
            && !Self::flags(this).allocates_arguments()
            && Self::HasSimpleParameters(this)
    }

    pub unsafe fn HasFunctionName(this: *const Self) -> bool {
        variable_allocation_info::NONE != Self::flags(this).function_variable()
    }

    pub unsafe fn HasContextAllocatedFunctionName(this: *const Self) -> bool {
        variable_allocation_info::CONTEXT == Self::flags(this).function_variable()
    }

    pub unsafe fn HasInferredFunctionName(this: *const Self) -> bool { Self::flags(this).has_inferred_function_name() }

    pub unsafe fn HasSharedFunctionName(this: *const Self) -> bool {
        Self::FunctionName(this).base.base.op_ne_1_usize(SharedFunctionInfo::kNoSharedNameSentinel.base)
    }

    pub unsafe fn SetFunctionName(this: *mut Self, name: Tagged_Union_Smi_String_) {
        Self::set_function_variable_info_name(this, name, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SetInferredFunctionName(this: *mut Self, name: Tagged_String_) {
        Self::set_inferred_function_name(this, Tagged_Union_String__Undefined::new_String_(name), UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool { Self::flags(this).has_outer_scope_info() }

    pub unsafe fn IsDebugEvaluateScope(this: *const Self) -> bool { Self::flags(this).is_debug_evaluate_scope() }

    pub unsafe fn SetIsDebugEvaluateScope(this: *mut Self) {
        rt::check!(!Self::IsEmpty(this), V8_Fatal, c"!this->IsEmpty()");
        Self::set_flags(this, Self::flags(this).with_is_debug_evaluate_scope(true), kRelaxedStore);
    }

    pub unsafe fn PrivateNameLookupSkipsOuterClass(this: *const Self) -> bool {
        Self::flags(this).private_name_lookup_skips_outer_class()
    }

    pub unsafe fn IsReplModeScope(this: *const Self) -> bool { Self::scope_type(this) == REPL_MODE_SCOPE }

    pub unsafe fn IsWrappedFunctionScope(this: *const Self) -> bool { Self::flags(this).is_wrapped_function() }

    pub unsafe fn HasContext(this: *const Self) -> bool { Self::ContextLength(this) > 0 }

    pub unsafe fn FunctionName(this: *const Self) -> Tagged_Union_Smi_String_ {
        Self::function_variable_info_name(this)
    }

    pub unsafe fn InferredFunctionName(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(Self::inferred_function_name(this).base.base)
    }

    pub unsafe fn FunctionDebugName(this: *const Self) -> Tagged_String_ {
        if !Self::HasFunctionName(this) {
            return Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().empty_string());
        }
        let mut name = Self::FunctionName(this).base;
        if IsString(name)
            && String_::length(Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow()) > 0
        {
            return Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug());
        }
        if Self::HasInferredFunctionName(this) {
            name = Self::InferredFunctionName(this);
            if IsString(name) {
                return Cast_String__Object_Tagged(name, SourceLocation::CurrentIfDebug());
            }
        }
        Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().empty_string())
    }

    pub unsafe fn StartPosition(this: *const Self) -> i32 { Self::position_info_start(this) }

    pub unsafe fn EndPosition(this: *const Self) -> i32 { Self::position_info_end(this) }

    pub unsafe fn SetPositionInfo(this: *mut Self, start: i32, end: i32) {
        Self::set_position_info_start(this, start);
        Self::set_position_info_end(this, end);
    }

    pub unsafe fn OuterScopeInfo(this: *const Self) -> Tagged_ScopeInfo {
        Cast_ScopeInfo_ScopeInfo_Tagged(Self::outer_scope_info(this), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ModuleDescriptorInfo(this: *const Self) -> Tagged_SourceTextModuleInfo {
        Cast_0e62(Self::module_info(this), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ContextInlinedLocalName(this: *const Self, var: i32) -> Tagged_String_ {
        Self::context_local_names(this, var)
    }

    pub unsafe fn ContextLocalMode(this: *const Self, var: i32) -> VariableMode {
        let value = Self::context_local_infos(this, var);
        BitField_VariableMode_0_4::decode(value as u32)
    }

    pub unsafe fn ContextLocalIsStaticFlag(this: *const Self, var: i32) -> IsStaticFlag {
        let value = Self::context_local_infos(this, var);
        BitField_IsStaticFlag_23_1::decode(value as u32)
    }

    pub unsafe fn ContextLocalInitFlag(this: *const Self, var: i32) -> InitializationFlag {
        let value = Self::context_local_infos(this, var);
        BitField_InitializationFlag_4_1::decode(value as u32)
    }

    pub unsafe fn ContextLocalIsParameter(this: *const Self, var: i32) -> bool {
        let value = Self::context_local_infos(this, var);
        BitField_bool_6_1::decode(value as u32)
    }

    pub unsafe fn ContextLocalParameterNumber(this: *const Self, var: i32) -> u32 {
        let value = Self::context_local_infos(this, var);
        BitField_u32_7_16::decode(value as u32)
    }

    pub unsafe fn ContextLocalInitializerPosition(this: *const Self, var: i32) -> i32 {
        let value = Self::context_local_infos(this, var);
        let position = BitField_u32_7_16::decode(value as u32) as i32;
        if position == BitField_u32_7_16::kMax as i32 {
            return kMaxInt;
        }
        Self::StartPosition(this).wrapping_add(position)
    }

    pub unsafe fn ContextLocalMaybeAssignedFlag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        let value = Self::context_local_infos(this, var);
        BitField_MaybeAssignedFlag_5_1::decode(value as u32)
    }

    // LINT.IfChange(VariableIsSynthetic)
    // static
    pub unsafe fn VariableIsSynthetic(name: Tagged_String_) -> bool {
        // There's currently no flag stored on the ScopeInfo to indicate that a
        // variable is a compiler-introduced temporary. However, to avoid conflict
        // with user declarations, the current temporaries like .generator_object and
        // .result start with a dot, so we can use that as a flag. It's a hack!
        String_::length(name.op_arrow()) == 0
            || String_::Get(name.op_arrow(), 0) == b'.' as u16
            || String_::Get(name.op_arrow(), 0) == b'#' as u16
            || String_::Equals(
                name.op_arrow(),
                Tagged_String_::new_ReadOnly_InternalizedString(GetReadOnlyRoots().this_string()),
            )
    }

    pub unsafe fn ModuleVariableCount(this: *const Self) -> i32 { Self::module_variable_count(this) }

    pub unsafe fn ModuleIndex(
        this: *mut Self,
        name: Tagged_String_,
        mode: *mut VariableMode,
        init_flag: *mut InitializationFlag,
        maybe_assigned_flag: *mut MaybeAssignedFlag,
        initializer_position: *mut i32,
    ) -> i32 {
        if Self::HasModuleVariablesHashtable(this) {
            let i = NameToIndexHashTable::Lookup(
                Self::module_variables_hashtable(this).op_arrow(),
                Tagged_Name::new_String_(name),
            );
            if i == -1 {
                return 0;
            }
            let mut index: i32 = 0;
            Self::ModuleVariable(
                this,
                i,
                std::ptr::null_mut::<Tagged_String_>(),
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
            if String_::Equals(name.op_arrow(), var_name) {
                let mut index: i32 = 0;
                Self::ModuleVariable(
                    this,
                    i,
                    std::ptr::null_mut::<Tagged_String_>(),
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

    pub unsafe fn InlinedLocalNamesLookup(this: *mut Self, name: Tagged_String_) -> i32 {
        let local_count = Self::context_local_count(this);
        for i in 0..local_count {
            if name.base.base.op_eq_1_usize(Self::ContextInlinedLocalName(this, i).base.base) {
                return i;
            }
        }
        -1
    }

    pub unsafe fn ContextSlotIndex_VariableLookupResult_ptr(
        this: *mut Self,
        name: Tagged_String_,
        lookup_result: *mut VariableLookupResult,
    ) -> i32 {
        let index: i32 = if Self::HasInlinedLocalNames(this) {
            Self::InlinedLocalNamesLookup(this, name)
        } else {
            NameToIndexHashTable::Lookup(
                Self::context_local_names_hashtable(this).op_arrow(),
                Tagged_Name::new_String_(name),
            )
        };
        if index != -1 {
            (*lookup_result).mode = Self::ContextLocalMode(this, index);
            (*lookup_result).is_static_flag = Self::ContextLocalIsStaticFlag(this, index);
            (*lookup_result).init_flag = Self::ContextLocalInitFlag(this, index);
            (*lookup_result).maybe_assigned_flag = Self::ContextLocalMaybeAssignedFlag(this, index);
            (*lookup_result).is_repl_mode = Self::IsReplModeScope(this);
            (*lookup_result).initializer_position = if Self::ContextLocalIsParameter(this, index) {
                kNoSourcePosition
            } else {
                Self::ContextLocalInitializerPosition(this, index)
            };
            let context_slot: i32 = Self::ContextHeaderLength(this).wrapping_add(index);
            return context_slot;
        }
        -1
    }

    pub unsafe fn ContextSlotIndex(this: *mut Self, name: Tagged_String_) -> i32 {
        let mut lookup_result = rt::room!(VariableLookupResult);
        Self::ContextSlotIndex_VariableLookupResult_ptr(this, name, &raw mut lookup_result)
    }

    pub unsafe fn SavedClassVariable(this: *const Self) -> pair_Tagged_String__i32 {
        let class_variable_info = Self::saved_class_variable_info(this);
        if Self::HasInlinedLocalNames(this) {
            let index: i32 =
                class_variable_info.base.base.ToSmi().value().wrapping_sub(Context::MIN_CONTEXT_SLOTS as i32);
            let name = Self::ContextInlinedLocalName(this, index);
            make_pair_Tagged_String__ref_i32_ref(name, index)
        } else {
            // The saved class variable info corresponds to the name.
            let name = Cast_Name_Union_Name_Smi_Tagged(class_variable_info, SourceLocation::CurrentIfDebug());
            let table = Self::context_local_names_hashtable(this);
            let index = NameToIndexHashTable::Lookup(table.op_arrow(), name);
            make_pair_Tagged_String__i32_ref(Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()), index)
        }
    }

    pub unsafe fn ReceiverContextSlotIndex(this: *const Self) -> i32 {
        if Self::flags(this).receiver_variable() == variable_allocation_info::CONTEXT {
            return Self::ContextHeaderLength(this);
        }
        -1
    }

    pub unsafe fn ParametersStartIndex(this: *const Self) -> i32 {
        if Self::flags(this).receiver_variable() == variable_allocation_info::CONTEXT {
            return Self::ContextHeaderLength(this).wrapping_add(1);
        }
        Self::ContextHeaderLength(this)
    }

    pub unsafe fn FunctionContextSlotIndex(this: *const Self) -> i32 {
        if Self::HasContextAllocatedFunctionName(this) {
            return Self::function_variable_info_context_or_stack_slot_index(this);
        }
        -1
    }

    pub unsafe fn FunctionContextSlotIndex_Tagged_String_(this: *const Self, name: Tagged_String_) -> i32 {
        if Self::HasContextAllocatedFunctionName(this) {
            if Self::FunctionName(this).base.base.op_eq_1_usize(name.base.base) {
                return Self::function_variable_info_context_or_stack_slot_index(this);
            }
        }
        -1
    }

    pub unsafe fn function_kind(this: *const Self) -> FunctionKind { Self::flags(this).function_kind() }

    pub unsafe fn ContextLocalNamesIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::ContextLocalNamesOffset(this))
    }

    pub unsafe fn ContextLocalInfosIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::ContextLocalInfosOffset(this))
    }

    pub unsafe fn SavedClassVariableInfoIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::SavedClassVariableInfoOffset(this))
    }

    pub unsafe fn FunctionVariableInfoIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::FunctionVariableInfoOffset(this))
    }

    pub unsafe fn InferredFunctionNameIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::InferredFunctionNameOffset(this))
    }

    pub unsafe fn OuterScopeInfoIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::OuterScopeInfoOffset(this))
    }

    pub unsafe fn ModuleInfoIndex(this: *const Self) -> i32 { Self::ConvertOffsetToIndex(Self::ModuleInfoOffset(this)) }

    pub unsafe fn ModuleVariableCountIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::kModuleVariableCountOffset)
    }

    pub unsafe fn ModuleVariablesIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::ModuleVariablesOffset(this))
    }

    pub unsafe fn ModuleVariablesHashtableIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::ModuleVariablesHashtableOffset(this))
    }

    pub unsafe fn ModuleVariable(
        this: *mut Self,
        i: i32,
        name: *mut Tagged_String_,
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
            *index = Self::module_variables_index(this, i);
        }
        if !mode.is_null() {
            *mode = BitField_VariableMode_0_4::decode(properties as u32);
        }
        if !init_flag.is_null() {
            *init_flag = BitField_InitializationFlag_4_1::decode(properties as u32);
        }
        if !maybe_assigned_flag.is_null() {
            *maybe_assigned_flag = BitField_MaybeAssignedFlag_5_1::decode(properties as u32);
        }
        if !initializer_position.is_null() {
            let position = BitField_u32_7_16::decode(properties as u32) as i32;
            if position == BitField_u32_7_16::kMax as i32 {
                *initializer_position = kMaxInt;
            } else {
                *initializer_position = Self::StartPosition(this).wrapping_add(position);
            }
        }
    }

    pub unsafe fn DependentCodeIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::DependentCodeOffset(this))
    }

    pub unsafe fn UnusedParameterBitsIndex(this: *const Self) -> i32 {
        Self::ConvertOffsetToIndex(Self::UnusedParameterBitsOffset(this))
    }

    pub unsafe fn Hash(this: *mut Self) -> u32 {
        hash_combine_Flags_i32_i32(
            Self::flags_RelaxedLoadTag(this, kRelaxedLoad),
            &Self::StartPosition(this),
            &Self::EndPosition(this),
        ) as u32
    }
}

pub unsafe fn op_shl_VariableAllocationInfo(os: *mut ostream, var_info: VariableAllocationInfo) -> *mut ostream {
    match var_info {
        variable_allocation_info::NONE => return op_shl_char_traits_i8_i8_ptr(os, c"NONE".as_ptr()),
        variable_allocation_info::STACK => return op_shl_char_traits_i8_i8_ptr(os, c"STACK".as_ptr()),
        variable_allocation_info::CONTEXT => return op_shl_char_traits_i8_i8_ptr(os, c"CONTEXT".as_ptr()),
        variable_allocation_info::UNUSED => return op_shl_char_traits_i8_i8_ptr(os, c"UNUSED".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ModuleRequest {
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        mut specifier: DirectHandle_String_,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle_FixedArray,
        mut position: i32,
    ) -> Handle_ModuleRequest {
        indirect_handle_ModuleRequest(
            FactoryBase_Factory::New_ModuleRequest_1_e33c(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                &raw mut specifier,
                &raw mut phase,
                &raw mut import_attributes,
                &raw mut position,
            ),
            isolate,
        )
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        mut specifier: DirectHandle_String_,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle_FixedArray,
        mut position: i32,
    ) -> Handle_ModuleRequest {
        indirect_handle_ModuleRequest_LocalIsolate_ptr(
            FactoryBase_LocalFactory::New_ModuleRequest_1_2494(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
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
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        mut export_name: DirectHandle_Union_String__Undefined,
        mut local_name: DirectHandle_Union_String__Undefined,
        mut import_name: DirectHandle_Union_String__Undefined,
        mut module_request: i32,
        mut cell_index: i32,
        mut beg_pos: i32,
        mut end_pos: i32,
    ) -> Handle_SourceTextModuleInfoEntry {
        indirect_handle_SourceTextModuleInfoEntry(
            FactoryBase_Factory::New_05e8(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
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

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        mut export_name: DirectHandle_Union_String__Undefined,
        mut local_name: DirectHandle_Union_String__Undefined,
        mut import_name: DirectHandle_Union_String__Undefined,
        mut module_request: i32,
        mut cell_index: i32,
        mut beg_pos: i32,
        mut end_pos: i32,
    ) -> Handle_SourceTextModuleInfoEntry {
        indirect_handle_SourceTextModuleInfoEntry_LocalIsolate_ptr(
            FactoryBase_LocalFactory::New_ff3d(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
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
    pub unsafe fn New_Isolate(
        isolate: *mut Isolate,
        zone: *mut Zone,
        descr: *mut SourceTextModuleDescriptor,
    ) -> DirectHandle_SourceTextModuleInfo {
        // Serialize module requests.
        let size = set_e53c::size(SourceTextModuleDescriptor::module_requests(descr) as *const set_e53c) as i32;
        let module_requests = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            size as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let range_1: *const ZoneSet_83d4 = SourceTextModuleDescriptor::module_requests(descr);
        let mut begin_1 = set_e53c::begin(range_1 as *const set_e53c);
        let end_1 = set_e53c::end(range_1 as *const set_e53c);
        while op_ne___tree_const_iterator_aa6b_ref(begin_1, end_1) {
            let elem: *const *const SourceTextModuleDescriptor_AstModuleRequest =
                __tree_const_iterator_aa6b::op_deref(&raw const begin_1);
            let serialized_module_request =
                SourceTextModuleDescriptor_AstModuleRequest::Serialize_Isolate(*elem, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                module_requests.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                SourceTextModuleDescriptor_AstModuleRequest::index(*elem) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_module_request.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            __tree_const_iterator_aa6b::op_inc(&raw mut begin_1);
        }
        // Serialize special exports.
        let special_exports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ZoneVector_const_Entry_ptr::size(SourceTextModuleDescriptor::special_exports(descr)) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_2: *const ZoneVector_const_Entry_ptr = SourceTextModuleDescriptor::special_exports(descr);
        for entry in rt::values(ZoneVector_const_Entry_ptr::begin(range_2), ZoneVector_const_Entry_ptr::end(range_2)) {
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate(entry, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                special_exports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            map_40e3::size(SourceTextModuleDescriptor::namespace_imports(descr) as *const map_40e3) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_3: *const ZoneMap_2290 = SourceTextModuleDescriptor::namespace_imports(descr);
        let mut begin_3 = map_40e3::begin(range_3 as *const map_40e3);
        let end_3 = map_40e3::end_const(range_3 as *const map_40e3);
        while op_ne___map_const_iterator_7f20_ref(begin_3, end_3) {
            let entry = *__map_const_iterator_7f20::op_deref(&raw const begin_3);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate(entry.second, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                namespace_imports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator_7f20::op_inc(&raw mut begin_3);
        }
        // Serialize regular exports.
        let regular_exports = SourceTextModuleDescriptor::SerializeRegularExports_Isolate(descr, isolate, zone);
        // Serialize regular imports.
        let regular_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            map_7e33::size(SourceTextModuleDescriptor::regular_imports(descr) as *const map_7e33) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_4: *const ZoneMap_ccce = SourceTextModuleDescriptor::regular_imports(descr);
        let mut begin_4 = map_7e33::begin_const(range_4 as *const map_7e33);
        let end_4 = map_7e33::end_const(range_4 as *const map_7e33);
        while op_ne___map_const_iterator_e014_ref(begin_4, end_4) {
            let elem: *const pair_const_AstRawString_ptr_Entry_ptr =
                __map_const_iterator_e014::op_deref(&raw const begin_4);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate((*elem).second, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                regular_imports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator_e014::op_inc(&raw mut begin_4);
        }
        let result =
            FactoryBase_Factory::NewSourceTextModuleInfo(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kModuleRequestsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(module_requests.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kSpecialExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(special_exports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kRegularExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_exports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kNamespaceImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(namespace_imports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kRegularImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_imports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        result
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        descr: *mut SourceTextModuleDescriptor,
    ) -> DirectHandle_SourceTextModuleInfo {
        // Serialize module requests.
        let size = set_e53c::size(SourceTextModuleDescriptor::module_requests(descr) as *const set_e53c) as i32;
        let module_requests = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            size as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let range_1: *const ZoneSet_83d4 = SourceTextModuleDescriptor::module_requests(descr);
        let mut begin_1 = set_e53c::begin(range_1 as *const set_e53c);
        let end_1 = set_e53c::end(range_1 as *const set_e53c);
        while op_ne___tree_const_iterator_aa6b_ref(begin_1, end_1) {
            let elem: *const *const SourceTextModuleDescriptor_AstModuleRequest =
                __tree_const_iterator_aa6b::op_deref(&raw const begin_1);
            let serialized_module_request =
                SourceTextModuleDescriptor_AstModuleRequest::Serialize_LocalIsolate(*elem, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                module_requests.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                SourceTextModuleDescriptor_AstModuleRequest::index(*elem) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_module_request.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            __tree_const_iterator_aa6b::op_inc(&raw mut begin_1);
        }
        // Serialize special exports.
        let special_exports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            ZoneVector_const_Entry_ptr::size(SourceTextModuleDescriptor::special_exports(descr)) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_2: *const ZoneVector_const_Entry_ptr = SourceTextModuleDescriptor::special_exports(descr);
        for entry in rt::values(ZoneVector_const_Entry_ptr::begin(range_2), ZoneVector_const_Entry_ptr::end(range_2)) {
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate(entry, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                special_exports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            map_40e3::size(SourceTextModuleDescriptor::namespace_imports(descr) as *const map_40e3) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_3: *const ZoneMap_2290 = SourceTextModuleDescriptor::namespace_imports(descr);
        let mut begin_3 = map_40e3::begin(range_3 as *const map_40e3);
        let end_3 = map_40e3::end_const(range_3 as *const map_40e3);
        while op_ne___map_const_iterator_7f20_ref(begin_3, end_3) {
            let entry = *__map_const_iterator_7f20::op_deref(&raw const begin_3);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate(entry.second, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                namespace_imports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator_7f20::op_inc(&raw mut begin_3);
        }
        // Serialize regular exports.
        let regular_exports = SourceTextModuleDescriptor::SerializeRegularExports_LocalIsolate(descr, isolate, zone);
        // Serialize regular imports.
        let regular_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_LocalFactory::NewFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            map_7e33::size(SourceTextModuleDescriptor::regular_imports(descr) as *const map_7e33) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut i: i32 = 0;
        let range_4: *const ZoneMap_ccce = SourceTextModuleDescriptor::regular_imports(descr);
        let mut begin_4 = map_7e33::begin_const(range_4 as *const map_7e33);
        let end_4 = map_7e33::end_const(range_4 as *const map_7e33);
        while op_ne___map_const_iterator_e014_ref(begin_4, end_4) {
            let elem: *const pair_const_AstRawString_ptr_Entry_ptr =
                __map_const_iterator_e014::op_deref(&raw const begin_4);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate((*elem).second, isolate);
            TaggedArrayBase_FixedArray_Object::set(
                regular_imports.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator_e014::op_inc(&raw mut begin_4);
        }
        let result = FactoryBase_LocalFactory::NewSourceTextModuleInfo(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kModuleRequestsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(module_requests.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kSpecialExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(special_exports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kRegularExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_exports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kNamespaceImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(namespace_imports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base,
            Self::kRegularImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_imports.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        result
    }

    pub unsafe fn RegularExportCount(this: *const Self) -> u32 {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::regular_exports(this).op_arrow()).base.base,
        ));
        len / Self::kRegularExportLength
    }

    pub unsafe fn RegularExportLocalName(this: *const Self, i: i32) -> Tagged_String_ {
        Cast_String__Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportLocalNameOffset),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn RegularExportCellIndex(this: *const Self, i: i32) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportCellIndexOffset),
        ))
    }

    pub unsafe fn RegularExportExportNames(this: *const Self, i: i32) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportExportNamesOffset),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn HasStarExports(this: *const Self) -> bool {
        let exports = Self::special_exports(this);
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*exports.op_arrow()).base.base,
        ));
        for i in 0..length {
            // Star exports are the only special exports without a name.
            if IsUndefined_Tagged_HeapObject(
                SourceTextModuleInfoEntry::export_name(
                    Cast_e874(
                        TaggedArrayBase_FixedArray_Object::get(
                            exports.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base,
            ) {
                return true;
            }
        }
        false
    }
}

pub unsafe fn ToString(type_: ScopeType) -> *const i8 {
    match type_ {
        EVAL_SCOPE => return c"EVAL_SCOPE".as_ptr(),
        FUNCTION_SCOPE => return c"FUNCTION_SCOPE".as_ptr(),
        MODULE_SCOPE => return c"MODULE_SCOPE".as_ptr(),
        SCRIPT_SCOPE => return c"SCRIPT_SCOPE".as_ptr(),
        CATCH_SCOPE => return c"CATCH_SCOPE".as_ptr(),
        BLOCK_SCOPE => return c"BLOCK_SCOPE".as_ptr(),
        CLASS_SCOPE => return c"CLASS_SCOPE".as_ptr(),
        WITH_SCOPE => return c"WITH_SCOPE".as_ptr(),
        SHADOW_REALM_SCOPE => return c"SHADOW_REALM_SCOPE".as_ptr(),
        REPL_MODE_SCOPE => return c"REPL_MODE_SCOPE".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, type_: ScopeType) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ToString(type_))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableLookupResult {
    pub context_index: u32,
    pub slot_index: i32,
    // repl_mode flag is needed to disable inlining of 'const' variables in REPL
    // mode.
    pub is_repl_mode: bool,
    pub is_static_flag: IsStaticFlag,
    pub mode: VariableMode,
    pub init_flag: InitializationFlag,
    pub maybe_assigned_flag: MaybeAssignedFlag,
    pub initializer_position: i32,
}

// Layout of the function_variable_info / module_variables sections of the
// ScopeInfo tail (see the layout comment at the end of the class).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionVariableInfo {
    pub name: TaggedMember_Object,
    pub context_or_stack_slot_index: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleVariableInfo {
    pub name: TaggedMember_String_,
    pub index: TaggedMember_Smi,
    pub properties: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo {
    pub base: HeapObject,
    pub flags_: __Cr_atomic_Flags_ce1b4,
    // TODO(jgruber): Consider plain uint32_t (or similar) for these.
    pub parameter_count_: TaggedMember_Smi,
    pub context_local_count_: TaggedMember_Smi,
    pub position_info_: ScopeInfo_PositionInfo,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_39540,
}

impl ScopeInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_39540::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_39540::new() } }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { self.base.get_BitField_ScopeType_0_4() }

    #[inline]
    pub unsafe fn with_scope_type(self, value: ScopeType) -> Self { self.base.with_BitField_ScopeType_0_4(value) }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(self) -> bool { self.base.get_BitField_bool_4_1() }

    #[inline]
    pub unsafe fn with_sloppy_eval_can_extend_vars(self, value: bool) -> Self {
        self.base.with_BitField_bool_4_1(value)
    }

    #[inline]
    pub unsafe fn language_mode(self) -> LanguageMode { self.base.get_BitField_LanguageMode_5_1() }

    #[inline]
    pub unsafe fn with_language_mode(self, value: LanguageMode) -> Self {
        self.base.with_BitField_LanguageMode_5_1(value)
    }

    #[inline]
    pub unsafe fn declaration_scope(self) -> bool { self.base.get_BitField_bool_6_1() }

    #[inline]
    pub unsafe fn with_declaration_scope(self, value: bool) -> Self { self.base.with_BitField_bool_6_1(value) }

    #[inline]
    pub unsafe fn receiver_variable(self) -> VariableAllocationInfo { self.base.get_4598() }

    #[inline]
    pub unsafe fn with_receiver_variable(self, value: VariableAllocationInfo) -> Self { self.base.with_3c29(value) }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool { self.base.get_BitField_bool_9_1() }

    #[inline]
    pub unsafe fn with_class_scope_has_private_brand(self, value: bool) -> Self {
        self.base.with_BitField_bool_9_1(value)
    }

    #[inline]
    pub unsafe fn has_saved_class_variable(self) -> bool { self.base.get_BitField_bool_10_1() }

    #[inline]
    pub unsafe fn with_has_saved_class_variable(self, value: bool) -> Self { self.base.with_BitField_bool_10_1(value) }

    #[inline]
    pub unsafe fn allocates_arguments(self) -> bool { self.base.get_BitField_bool_11_1() }

    #[inline]
    pub unsafe fn with_allocates_arguments(self, value: bool) -> Self { self.base.with_BitField_bool_11_1(value) }

    #[inline]
    pub unsafe fn function_variable(self) -> VariableAllocationInfo { self.base.get_926d() }

    #[inline]
    pub unsafe fn with_function_variable(self, value: VariableAllocationInfo) -> Self { self.base.with_c8f8(value) }

    #[inline]
    pub unsafe fn has_inferred_function_name(self) -> bool { self.base.get_BitField_bool_14_1() }

    #[inline]
    pub unsafe fn with_has_inferred_function_name(self, value: bool) -> Self {
        self.base.with_BitField_bool_14_1(value)
    }

    #[inline]
    pub unsafe fn has_simple_parameters(self) -> bool { self.base.get_BitField_bool_15_1() }

    #[inline]
    pub unsafe fn with_has_simple_parameters(self, value: bool) -> Self { self.base.with_BitField_bool_15_1(value) }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind { self.base.get_BitField_FunctionKind_16_5() }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base.with_BitField_FunctionKind_16_5(value)
    }

    #[inline]
    pub unsafe fn has_outer_scope_info(self) -> bool { self.base.get_BitField_bool_21_1() }

    #[inline]
    pub unsafe fn with_has_outer_scope_info(self, value: bool) -> Self { self.base.with_BitField_bool_21_1(value) }

    #[inline]
    pub unsafe fn is_debug_evaluate_scope(self) -> bool { self.base.get_BitField_bool_22_1() }

    #[inline]
    pub unsafe fn with_is_debug_evaluate_scope(self, value: bool) -> Self { self.base.with_BitField_bool_22_1(value) }

    #[inline]
    pub unsafe fn force_context_allocation(self) -> bool { self.base.get_BitField_bool_23_1() }

    #[inline]
    pub unsafe fn with_force_context_allocation(self, value: bool) -> Self { self.base.with_BitField_bool_23_1(value) }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool { self.base.get_BitField_bool_24_1() }

    #[inline]
    pub unsafe fn with_private_name_lookup_skips_outer_class(self, value: bool) -> Self {
        self.base.with_BitField_bool_24_1(value)
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool { self.base.get_BitField_bool_25_1() }

    #[inline]
    pub unsafe fn with_has_context_extension_slot(self, value: bool) -> Self {
        self.base.with_BitField_bool_25_1(value)
    }

    #[inline]
    pub unsafe fn some_context_has_extension(self) -> bool { self.base.get_BitField_bool_26_1() }

    #[inline]
    pub unsafe fn with_some_context_has_extension(self, value: bool) -> Self {
        self.base.with_BitField_bool_26_1(value)
    }

    #[inline]
    pub unsafe fn with_is_hidden(self, value: bool) -> Self { self.base.with_BitField_bool_27_1(value) }

    #[inline]
    pub unsafe fn is_wrapped_function(self) -> bool { self.base.get_BitField_bool_28_1() }

    #[inline]
    pub unsafe fn with_is_wrapped_function(self, value: bool) -> Self { self.base.with_BitField_bool_28_1(value) }

    #[inline]
    pub unsafe fn has_context_cells(self) -> bool { self.base.get_BitField_bool_29_1() }

    #[inline]
    pub unsafe fn with_has_context_cells(self, value: bool) -> Self { self.base.with_BitField_bool_29_1(value) }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool { self.base.get_BitField_bool_30_1() }

    #[inline]
    pub unsafe fn with_is_hoisted_in_context(self, value: bool) -> Self { self.base.with_BitField_bool_30_1(value) }
}

impl ScopeInfo {
    // The maximum distance from the start position that can be stored for a
    // variable's initializer position. High distance results in kMaxInt.
    pub const kMaxVariablePositionDistance: i32 = 0xFFFF;
}

// Pre-port flat-index field identifiers, preserved for the crash-dump
// `out_last_checked_field` encoding in Equals(). Indices 0..4 identify
// fixed-header fields; values >= kVariablePartStart encode
// (kVariablePartStart + tail_index).
pub type ScopeInfo_Fields = u32;
impl ScopeInfo {
    pub const kFlags: ScopeInfo_Fields = 0;
    pub const kParameterCount: ScopeInfo_Fields = 1;
    pub const kContextLocalCount: ScopeInfo_Fields = 2;
    pub const kPositionInfoStart: ScopeInfo_Fields = 3;
    pub const kPositionInfoEnd: ScopeInfo_Fields = 4;
    pub const kVariablePartStart: ScopeInfo_Fields = 5;
}

pub type ScopeInfo_BootstrappingType = i32;
pub mod scope_info_bootstrapping_type {
    pub const kScript: i32 = 0;
    pub const kFunction: i32 = 1;
    pub const kNative: i32 = 2;
    pub const kShadowRealm: i32 = 3;
}

impl ScopeInfo {
    pub const kFunctionNameEntries: i32 = (size_of::<FunctionVariableInfo>() / kTaggedSize as usize) as i32;

    pub const kModuleVariableEntryLength: i32 = (size_of::<ModuleVariableInfo>() / kTaggedSize as usize) as i32;
}

// Match the Torque PositionInfo struct as one struct-typed field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_PositionInfo {
    pub start_: TaggedMember_Smi,
    pub end_: TaggedMember_Smi,
}

impl ScopeInfo {
    #[inline]
    pub unsafe fn OffsetOfDataStart_ScopeInfo() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    // ModuleVariableCount is the first slot of the variable tail (data[0]).
    pub const kModuleVariableCountOffset: i32 = 24;

    // Derived from the C++ layout so adding/removing a TaggedMember<Smi>
    // header field keeps this in sync automatically.
    pub const kFixedTaggedHeaderSlotCount: i32 = 4;

    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 { Self::OffsetOfElementAt(length) }

    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        Self::OffsetOfDataStart_ScopeInfo().wrapping_add(index.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn ConvertOffsetToIndex(offset: i32) -> i32 {
        let index: i32 = offset.wrapping_sub(Self::OffsetOfDataStart_ScopeInfo()) / kTaggedSize;
        index
    }
}
