// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/scope-info-inl.h, src/objects/scope-info.cc, src/objects/scope-info.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_Flags_0_34f59, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_aa6b, __tree_const_iterator_e3e2,
    __tree_const_iterator_ff28, __tree_node_a337, __tree_node_c9a1,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_Tagged_String__i32};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator, map_40e3, map_7e33};
use crate::lib::set::set_e53c;
use crate::opaque::HeapObjectSizeTag;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor, SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_Entry,
};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_CodeKind_0_4, BitField_FunctionKind_16_5, BitField_InitializationFlag_4_1, BitField_IsStaticFlag_23_1,
    BitField_MaybeAssignedFlag_5_1, BitField_VariableAllocationInfo_12_2, BitField_VariableAllocationInfo_7_2,
    BitField_bool_10_1, BitField_bool_11_1, BitField_bool_14_1, BitField_bool_15_1, BitField_bool_21_1,
    BitField_bool_22_1, BitField_bool_23_1, BitField_bool_24_1, BitField_bool_25_1, BitField_bool_26_1,
    BitField_bool_27_1, BitField_bool_28_1, BitField_bool_29_1, BitField_bool_30_1, BitField_bool_4_1,
    BitField_bool_5_1, BitField_bool_6_1, BitField_bool_9_1, BitField_u32_7_16, base_kShift_0b8df, base_kShift_148a0,
    base_kShift_185f4, base_kShift_1b599, base_kShift_21828, base_kShift_2d3a5, base_kShift_39a91, base_kShift_445f6,
    base_kShift_46c08, base_kShift_59609, base_kShift_5b854, base_kShift_65137, base_kShift_a1b38, base_kShift_aba77,
    base_kShift_ac8b2, base_kShift_af837, base_kShift_c1c55, base_kShift_c9e3a, base_kShift_caed2, base_kShift_ef6c2,
    base_kShift_f0bc7, base_kShift_f2d60,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, EVAL_SCOPE, FUNCTION_SCOPE, InitializationFlag,
    IsStaticFlag, LanguageMode, MODULE, MODULE_SCOPE, MaybeAssignedFlag, REPL_GLOBAL, REPL_MODE_SCOPE, RelaxedLoadTag,
    RelaxedStoreTag, SCRIPT_SCOPE, SHADOW_REALM_SCOPE, ScopeType, USE_DEFAULT_MINIMUM_CAPACITY, VariableAllocationInfo,
    VariableMode, WITH_SCOPE, allocation_type, is_sloppy, kMaxInt, kNoSourcePosition, kRelaxedLoad, kRelaxedStore,
    kScopeInfoMaxInlinedLocalNamesSize, kTaggedSize, language_mode, variable_allocation_info,
};
use crate::src::copies::base::hashing::hash_combine_Flags_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_Union_String__Undefined, Handle, indirect_handle_Isolate_ptr,
    indirect_handle_LocalIsolate_ptr,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5, internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{FunctionKind, IsDefaultConstructor, function_kind};
use crate::src::objects::hash_table::{HashTable, HashTableBase, NameToIndexHashTable, NameToIndexShape};
use crate::src::objects::heap_object::{
    HeapObject, IsDependentCode, IsNameToIndexHashTable, IsOddball, IsScopeInfo, IsString,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsSourceTextModuleInfo, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequest, SourceTextModuleInfo, SourceTextModuleInfoEntry};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_Name_Smi, Tagged_Union_Smi_String_,
    Tagged_Union_String__Undefined, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedMember_Object, TaggedMember_Smi, TaggedMember_String_};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl ScopeInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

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

    // -----------------------------------------------------------------------
    // Named field accessors.

    /// Named field accessors.
    #[inline]
    pub unsafe fn flags_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> ScopeInfo_Flags {
        __Cr___atomic_base_Flags_0_34f59::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: ScopeInfo_Flags, p2: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_34f59::store(&raw mut (*this).flags_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> i32 {
        (*this).parameter_count_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_parameter_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).parameter_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn context_local_count(this: *const Self) -> i32 {
        (*this).context_local_count_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_context_local_count(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).context_local_count_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_start(this: *const Self) -> i32 {
        (*this).position_info_.start_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_position_info_start(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).position_info_.start_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn position_info_end(this: *const Self) -> i32 {
        (*this).position_info_.end_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_position_info_end(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).position_info_.end_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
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
    pub unsafe fn ModuleVariableCountOffset(this: *const Self) -> i32 {
        // ModuleVariableCount is the first slot of the variable tail. It's
        // always at OFFSET_OF_DATA_START(ScopeInfo) regardless of whether the
        // field is actually present (length 0 when not a module scope).
        Self::OffsetOfDataStart_ScopeInfo()
    }

    #[inline]
    pub unsafe fn ContextLocalNamesOffset(this: *const Self) -> i32 {
        let is_module = Self::flags(this).scope_type() == MODULE_SCOPE;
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
        let has_hashtable = local_count >= kScopeInfoMaxInlinedLocalNamesSize;
        Self::ContextLocalNamesHashtableOffset(this).wrapping_add(if has_hashtable { kTaggedSize } else { 0 })
    }

    // LINT.ThenChange(/src/codegen/code-stub-assembler.cc:ScopeInfoContextLocalOffsets)

    #[inline]
    pub unsafe fn SavedClassVariableInfoOffset(this: *const Self) -> i32 {
        Self::ContextLocalInfosOffset(this).wrapping_add(Self::context_local_count(this).wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn FunctionVariableInfoOffset(this: *const Self) -> i32 {
        let has_saved_class_variable = Self::flags(this).has_saved_class_variable();
        Self::SavedClassVariableInfoOffset(this).wrapping_add(if has_saved_class_variable { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn InferredFunctionNameOffset(this: *const Self) -> i32 {
        let has_function_variable = Self::flags(this).function_variable() != variable_allocation_info::NONE;
        Self::FunctionVariableInfoOffset(this).wrapping_add(if has_function_variable {
            size_of::<FunctionVariableInfo>()
        } else {
            0usize
        } as i32)
    }

    #[inline]
    pub unsafe fn OuterScopeInfoOffset(this: *const Self) -> i32 {
        let has_inferred_name = Self::flags(this).has_inferred_function_name();
        Self::InferredFunctionNameOffset(this).wrapping_add(if has_inferred_name { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleInfoOffset(this: *const Self) -> i32 {
        let has_outer = Self::flags(this).has_outer_scope_info();
        Self::OuterScopeInfoOffset(this).wrapping_add(if has_outer { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleVariablesOffset(this: *const Self) -> i32 {
        let is_module = Self::flags(this).scope_type() == MODULE_SCOPE;
        Self::ModuleInfoOffset(this).wrapping_add(if is_module { kTaggedSize } else { 0 })
    }

    #[inline]
    pub unsafe fn ModuleVariablesHashtableOffset(this: *const Self) -> i32 {
        let is_module = Self::flags(this).scope_type() == MODULE_SCOPE;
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
        let has_dependent_code = Self::flags(this).sloppy_eval_can_extend_vars();
        Self::DependentCodeOffset(this).wrapping_add(if has_dependent_code { kTaggedSize } else { 0 })
    }

    /// Total byte size of this object (depends on flags and local counts).
    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        let is_function = Self::flags(this).scope_type() == FUNCTION_SCOPE;
        Self::UnusedParameterBitsOffset(this).wrapping_add(if is_function { kTaggedSize } else { 0 })
    }
}

// -----------------------------------------------------------------------
// Raw slot accessors for variable-length fields. Given a byte offset
// in the variable tail, compute the corresponding index into `data()`.

#[inline]
pub unsafe fn DataSlotIndex(byte_offset: i32) -> i32 {
    byte_offset.wrapping_sub(ScopeInfo::OffsetOfDataStart_ScopeInfo()) / kTaggedSize
}

impl ScopeInfo {
    #[inline]
    pub unsafe fn module_variable_count(this: *const Self) -> i32 {
        // Only valid when scope_type == MODULE_SCOPE.
        Cast_Smi_Object_Tagged(
            (*(Self::data_const(this) as *const TaggedMember_Object).add(0)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn set_module_variable_count(this: *mut Self, value: i32) {
        TaggedMember_Object::store_Tagged_Object(
            (Self::data(this) as *mut TaggedMember_Object).add(0),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Variable-length array accessors. Indices are bounds-checked in debug
    /// builds against the corresponding slice length.
    #[inline]
    pub unsafe fn context_local_names(this: *const Self, i: i32) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::ContextLocalNamesOffset(this).wrapping_add(i.wrapping_mul(kTaggedSize)));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn context_local_names_hashtable(
        this: *const Self,
    ) -> internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::ContextLocalNamesHashtableOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<NameToIndexHashTable>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_context_local_names_hashtable(
        this: *mut Self,
        value: internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(Self::ContextLocalNamesHashtableOffset(this));
        TaggedMember_Object::store_Tagged_Object(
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
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn saved_class_variable_info(this: *const Self) -> Tagged_Union_Name_Smi {
        let slot = DataSlotIndex(Self::SavedClassVariableInfoOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Name, Smi>>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn function_variable_info_name(this: *const Self) -> Tagged_Union_Smi_String_ {
        let slot = DataSlotIndex(
            Self::FunctionVariableInfoOffset(this).wrapping_add(offset_of!(FunctionVariableInfo, name) as i32),
        );
        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, String_>>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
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
        TaggedMember_Object::store_Tagged_Object(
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
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    #[inline]
    pub unsafe fn inferred_function_name(this: *const Self) -> Tagged_Union_String__Undefined {
        let slot = DataSlotIndex(Self::InferredFunctionNameOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<internal_Union_e13b5<String_, Undefined>>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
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
        TaggedMember_Object::store_Tagged_Object(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn outer_scope_info(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::OuterScopeInfoOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_outer_scope_info(
        this: *mut Self,
        value: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(Self::OuterScopeInfoOffset(this));
        TaggedMember_Object::store_Tagged_Object(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn module_info(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::ModuleInfoOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn module_variables_name(
        this: *const Self,
        i: i32,
    ) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        let slot = DataSlotIndex(
            Self::ModuleVariablesOffset(this)
                .wrapping_add(i.wrapping_mul(size_of::<ModuleVariableInfo>() as i32))
                .wrapping_add(offset_of!(ModuleVariableInfo, name) as i32),
        );
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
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
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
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
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
        .value()
    }

    /// Present only for module scopes with at least
    /// kScopeInfoMaxInlinedLocalNamesSize module variables: maps a module
    /// variable's name to its entry index in module_variables, so ModuleIndex()
    /// does not have to scan the entries linearly. (Bundlers routinely emit
    /// modules with hundreds of imported/exported bindings, and every free
    /// variable of every lazily compiled function inside them is resolved
    /// through ModuleIndex().)
    #[inline]
    pub unsafe fn HasModuleVariablesHashtable(this: *const Self) -> bool {
        Self::flags(this).scope_type() == MODULE_SCOPE
            && Self::module_variable_count(this) >= kScopeInfoMaxInlinedLocalNamesSize
    }

    #[inline]
    pub unsafe fn module_variables_hashtable(
        this: *const Self,
    ) -> internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::ModuleVariablesHashtableOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<NameToIndexHashTable>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> internal_Tagged_c3d49<DependentCode, Tagged_HeapObject> {
        let slot = DataSlotIndex(Self::DependentCodeOffset(this));
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<DependentCode>(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_dependent_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<DependentCode, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        let slot = DataSlotIndex(Self::DependentCodeOffset(this));
        TaggedMember_Object::store_Tagged_Object(
            (Self::data(this) as *mut TaggedMember_Object).offset(slot as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn unused_parameter_bits(this: *const Self) -> u32 {
        let slot = DataSlotIndex(Self::UnusedParameterBitsOffset(this));
        Smi::To31BitPattern(
            (*(Self::data_const(this) as *const TaggedMember_Object).offset(slot as isize)).internal_load_const_8fdac(),
        )
    }

    /// Zero-initializes all GC-visible tagged slots (4 fixed Smi header fields
    /// plus |tail_length| variable-part slots) with `value`. Safe to call only
    /// immediately after allocation, before GC or any reader observes the
    /// object; callers pass `tail_length` explicitly because the flags-derived
    /// accessors (including length()) are not yet valid at this point.
    #[inline]
    pub unsafe fn InitializeTaggedMembers(this: *mut Self, value: Tagged_Object, tail_length: i32) {
        // Covers the fixed TaggedMember<Smi> header slots
        // (parameter_count_..position_info_end_) plus the |tail_length| tail
        // slots. Matches the GC-visible range of ScopeInfo::BodyDescriptor.
        MemsetTagged_T::<CompressedObjectSlot>(
            CompressedObjectSlot::new((this as usize).wrapping_add(offset_of!(Self, parameter_count_))).base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(value),
            Self::kFixedTaggedHeaderSlotCount.wrapping_add(tail_length) as usize,
        );
    }

    /// Return true if the local names are inlined in the scope info object.
    #[inline]
    pub unsafe fn HasInlinedLocalNames(this: *const Self) -> bool {
        Self::ContextLocalCount(this) < kScopeInfoMaxInlinedLocalNamesSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange<ScopeInfoPtr> {
    pub scope_info_: ScopeInfoPtr,
}

pub type ScopeInfo_LocalNamesRange_Tagged_ScopeInfo =
    ScopeInfo_LocalNamesRange<internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr> {
    pub range_: *const ScopeInfo_LocalNamesRange<ScopeInfoPtr>,
    pub index_: InternalIndex,
}

pub type ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ =
    ScopeInfo_LocalNamesRange_Iterator_<internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>>;

impl ScopeInfo_LocalNamesRange_Iterator_<DirectHandle<ScopeInfo>> {
    #[inline]
    pub unsafe fn ctor_LocalNamesRange_DirectHandle_ScopeInfo_ptr(
        this: *mut Self,
        range: *const ScopeInfo_LocalNamesRange<DirectHandle<ScopeInfo>>,
        index: InternalIndex,
    ) {
        (*this).range_ = range;
        (*this).index_ = index;
        if !(*(*this).range_).internal_inlined_const_5dced() {
            Self::internal_advance_hashtable_index_0c479(this);
        }
    }

    #[inline]
    pub unsafe fn internal_op_inc_96c5c(this: *mut Self) -> *mut Self {
        InternalIndex::op_inc(&raw mut (*this).index_);
        if (*(*this).range_).internal_inlined_const_5dced() {
            return this;
        }
        Self::internal_advance_hashtable_index_0c479(this);
        this
    }

    #[inline]
    pub unsafe fn internal_name_const_f27d8(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        if (*(*this).range_).internal_inlined_const_5dced() {
            return ScopeInfo::ContextInlinedLocalName(
                (*this).scope_info().op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                (*this).index_.as_int(),
            );
        }
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(
                (*this).internal_table_const_9bc04().op_arrow()
                    as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                (*this).index_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_index_const_911ea(this: *const Self) -> i32 {
        if (*(*this).range_).internal_inlined_const_5dced() {
            return (*this).index_.as_int();
        }
        NameToIndexHashTable::IndexAt((*this).internal_table_const_9bc04().op_arrow(), (*this).index_)
    }

    #[inline]
    pub unsafe fn internal_table_const_9bc04(self) -> internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject> {
        ScopeInfo::context_local_names_hashtable(
            self.scope_info().op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn internal_advance_hashtable_index_0c479(this: *mut Self) {
        let roots = GetReadOnlyRoots();
        let max = (*(*this).range_).internal_max_index_const_e83cb();
        // Increment until iterator points to a valid key or max.
        while (*this).index_.op_lt(max) {
            let key = HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(
                (*this).internal_table_const_9bc04().op_arrow()
                    as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                (*this).index_,
            );
            (*this).internal_table_const_9bc04().op_arrow();
            if HashTable::<NameToIndexHashTable, NameToIndexShape>::IsKey(roots, key) {
                break;
            }
            InternalIndex::op_inc(&raw mut (*this).index_);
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
        if !(*(*this).range_).internal_inlined_const_d0926() {
            Self::internal_advance_hashtable_index_d0b3a(this);
        }
    }

    #[inline]
    pub unsafe fn internal_op_inc_9a0ba(this: *mut Self) -> *mut Self {
        InternalIndex::op_inc(&raw mut (*this).index_);
        if (*(*this).range_).internal_inlined_const_d0926() {
            return this;
        }
        Self::internal_advance_hashtable_index_d0b3a(this);
        this
    }

    #[inline]
    pub unsafe fn internal_name_const_4e7b9(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        if (*(*this).range_).internal_inlined_const_d0926() {
            return ScopeInfo::ContextInlinedLocalName((*this).scope_info().op_arrow(), (*this).index_.as_int());
        }
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(
                (*this).internal_table_const_1c31a().op_arrow()
                    as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                (*this).index_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn internal_index_const_c7829(this: *const Self) -> i32 {
        if (*(*this).range_).internal_inlined_const_d0926() {
            return (*this).index_.as_int();
        }
        NameToIndexHashTable::IndexAt((*this).internal_table_const_1c31a().op_arrow(), (*this).index_)
    }

    #[inline]
    pub unsafe fn internal_table_const_1c31a(self) -> internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject> {
        ScopeInfo::context_local_names_hashtable(self.scope_info().op_arrow())
    }

    #[inline]
    pub unsafe fn internal_advance_hashtable_index_d0b3a(this: *mut Self) {
        let roots = GetReadOnlyRoots();
        let max = (*(*this).range_).internal_max_index_const_29c67();
        // Increment until iterator points to a valid key or max.
        while (*this).index_.op_lt(max) {
            let key = HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(
                (*this).internal_table_const_1c31a().op_arrow()
                    as *mut HashTable<NameToIndexHashTable, NameToIndexShape>,
                (*this).index_,
            );
            (*this).internal_table_const_1c31a().op_arrow();
            if HashTable::<NameToIndexHashTable, NameToIndexShape>::IsKey(roots, key) {
                break;
            }
            InternalIndex::op_inc(&raw mut (*this).index_);
        }
    }
}

#[inline]
pub unsafe fn op_eq<ScopeInfoPtr: Copy>(
    a: ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr>,
    b: ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr>,
) -> bool {
    a.range_ == b.range_ && a.index_.op_eq(b.index_)
}

#[inline]
pub unsafe fn op_ne<ScopeInfoPtr: Copy>(
    a: ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr>,
    b: ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr>,
) -> bool {
    !op_eq::<ScopeInfoPtr>(a, b)
}

impl<ScopeInfoPtr: Copy> ScopeInfo_LocalNamesRange_Iterator_<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Self { this }

    #[inline]
    pub unsafe fn scope_info(self) -> ScopeInfoPtr { (*self.range_).scope_info_ }
}

impl ScopeInfo_LocalNamesRange<DirectHandle<ScopeInfo>> {
    #[inline]
    pub unsafe fn internal_inlined_const_5dced(self) -> bool {
        ScopeInfo::HasInlinedLocalNames(self.scope_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn internal_max_index_const_e83cb(self) -> InternalIndex {
        let max = if self.internal_inlined_const_5dced() {
            ScopeInfo::ContextLocalCount(self.scope_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32
        } else {
            HashTableBase::Capacity(
                ScopeInfo::context_local_names_hashtable(
                    self.scope_info_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow() as *const HashTableBase,
            )
        } as i32;
        InternalIndex::new(max as usize)
    }

    #[inline]
    pub unsafe fn internal_begin_const_61a4a(
        this: *const Self,
    ) -> ScopeInfo_LocalNamesRange_Iterator_<DirectHandle<ScopeInfo>> {
        rt::local!(v_1, ScopeInfo_LocalNamesRange_Iterator_<DirectHandle<ScopeInfo>>);
        ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::ctor_LocalNamesRange_DirectHandle_ScopeInfo_ptr(
            v_1,
            this,
            InternalIndex::new(0),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn internal_end_const_7bf7f(
        this: *const Self,
    ) -> ScopeInfo_LocalNamesRange_Iterator_<DirectHandle<ScopeInfo>> {
        rt::local!(v_1, ScopeInfo_LocalNamesRange_Iterator_<DirectHandle<ScopeInfo>>);
        ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::ctor_LocalNamesRange_DirectHandle_ScopeInfo_ptr(
            v_1,
            this,
            (*this).internal_max_index_const_e83cb(),
        );
        *v_1
    }
}

impl ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn internal_inlined_const_d0926(self) -> bool {
        ScopeInfo::HasInlinedLocalNames(self.scope_info_.op_arrow())
    }

    #[inline]
    pub unsafe fn internal_max_index_const_29c67(self) -> InternalIndex {
        let max = if self.internal_inlined_const_d0926() {
            ScopeInfo::ContextLocalCount(self.scope_info_.op_arrow()) as u32
        } else {
            HashTableBase::Capacity(ScopeInfo::context_local_names_hashtable(self.scope_info_.op_arrow()).op_arrow()
                as *const HashTableBase)
        } as i32;
        InternalIndex::new(max as usize)
    }

    #[inline]
    pub unsafe fn internal_begin_const_c7128(
        this: *const Self,
    ) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
        rt::local!(v_1, ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::ctor(v_1, this, InternalIndex::new(0));
        *v_1
    }

    #[inline]
    pub unsafe fn internal_end_const_ca820(this: *const Self) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_ {
        rt::local!(v_1, ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_);
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo_Iterator_::ctor(v_1, this, (*this).internal_max_index_const_29c67());
        *v_1
    }
}

impl<ScopeInfoPtr: Copy> ScopeInfo_LocalNamesRange<ScopeInfoPtr> {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoPtr) -> Self { Self { scope_info_: scope_info } }
}

impl ScopeInfo {
    #[inline]
    pub unsafe fn IterateLocalNames(scope_info: DirectHandle<Self>) -> ScopeInfo_LocalNamesRange<DirectHandle<Self>> {
        ScopeInfo_LocalNamesRange::<DirectHandle<Self>>::new(scope_info)
    }

    #[inline]
    pub unsafe fn IterateLocalNames_Tagged_ScopeInfo(
        scope_info: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> ScopeInfo_LocalNamesRange_Tagged_ScopeInfo {
        ScopeInfo_LocalNamesRange_Tagged_ScopeInfo::new(scope_info)
    }
}

// Has to be the last include (doesn't have include guards):

pub unsafe fn NameToIndexHashTableEquals(
    a: internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject>,
    b: internal_Tagged_c3d49<NameToIndexHashTable, Tagged_HeapObject>,
) -> bool {
    if HashTableBase::Capacity(a.op_arrow() as *const HashTableBase)
        != HashTableBase::Capacity(b.op_arrow() as *const HashTableBase)
    {
        return false;
    }
    if HashTableBase::NumberOfElements(a.op_arrow() as *const HashTableBase)
        != HashTableBase::NumberOfElements(b.op_arrow() as *const HashTableBase)
    {
        return false;
    }
    let max = InternalIndex::new(HashTableBase::Capacity(a.op_arrow() as *const HashTableBase) as usize);
    let entry = InternalIndex::new(0);
    while entry.op_lt(max) {
        let key_a = HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
        >(a.op_arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>, entry);
        let key_b = HashTable::<NameToIndexHashTable, NameToIndexShape>::KeyAt::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
        >(b.op_arrow() as *mut HashTable<NameToIndexHashTable, NameToIndexShape>, entry);
        if key_a.base.op_ne::<1>(key_b.base) {
            return false;
        }
        let value_a = NameToIndexHashTable::ValueAt(a.op_arrow(), entry);
        let value_b = NameToIndexHashTable::ValueAt(b.op_arrow(), entry);
        if value_a.base.op_ne::<1>(value_b.base) {
            return false;
        }
    }
    true
}

impl ScopeInfo {
    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    pub unsafe fn Equals(
        this: *const Self,
        other: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        out_last_checked_field: *mut i32,
    ) -> bool {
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
                if entry.base.op_ne::<1>(other_entry.base) {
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
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            entry,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            other_entry,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ) {
                        return false;
                    }
                } else if IsScopeInfo(entry) {
                    if !Self::Equals(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                            entry,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                            other_entry,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        std::ptr::null_mut::<i32>(),
                    ) {
                        return false;
                    }
                } else if IsSourceTextModuleInfo(entry) {
                    if !SourceTextModuleInfo::Equals(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfo>(
                            entry,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfo>(
                            other_entry,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ) {
                        return false;
                    }
                } else if IsOddball(entry) {
                    if Oddball::kind(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Oddball>(
                            entry,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ) != Oddball::kind(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Oddball>(
                            other_entry,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ) {
                        return false;
                    }
                } else if !IsDependentCode(entry) {
                    if IsNameToIndexHashTable(entry) {
                        if !NameToIndexHashTableEquals(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<NameToIndexHashTable>(
                                entry,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<NameToIndexHashTable>(
                                other_entry,
                                SourceLocation::CurrentIfDebug(),
                            ),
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

    pub unsafe fn Create_Isolate(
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
        let range_1 = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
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
            ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
        }
        // Determine use and location of the "this" binding if it is present.
        let receiver_info: VariableAllocationInfo = if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(scope))
        {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            if !Variable::is_used(var) {
                variable_allocation_info::UNUSED
            } else if Variable::IsContextSlot(var) {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            }
        } else {
            variable_allocation_info::NONE
        };
        // Make sure we allocate the correct amount.
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names = context_local_count < kScopeInfoMaxInlinedLocalNamesSize;
        let allocates_arguments =
            Scope::is_function_scope(scope) && !DeclarationScope::arguments(Scope::AsDeclarationScope(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let function_name_info: VariableAllocationInfo = if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::AsDeclarationScope(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                if !Variable::is_used(var) {
                    variable_allocation_info::UNUSED
                } else if Variable::IsContextSlot(var) {
                    variable_allocation_info::CONTEXT
                } else {
                    variable_allocation_info::STACK
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                variable_allocation_info::UNUSED
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            variable_allocation_info::UNUSED
        } else {
            variable_allocation_info::NONE
        };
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
        let has_function_name = function_name_info != variable_allocation_info::NONE;
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::AsDeclarationScope(scope))
        } else {
            0
        };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = DirectHandle::<SourceTextModuleInfo>::new();
        if Scope::is_module_scope(scope) {
            module_info =
                SourceTextModuleInfo::New_Isolate(isolate, zone, ModuleScope::module(Scope::AsModuleScope(scope)));
        }
        let mut function_kind = function_kind::kNormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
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
        let has_module_vars_hashtable =
            Scope::is_module_scope(scope) && module_vars_count >= kScopeInfoMaxInlinedLocalNamesSize;
        let length = local_names_container_size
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
        let mut local_names_hashtable = Handle::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__e70a0(isolate, context_local_count as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY);
        }
        let mut module_vars_hashtable = Handle::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__e70a0(isolate, module_vars_count as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY);
        }
        let scope_info_handle = FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kOld,
        );
        let mut index: i32 = 0;
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let scope_info = scope_info_handle.internal_op_deref_const_a21ff();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::GetWriteBarrierMode(&raw mut mode, scope_info.op_arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::AsDeclarationScope(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags = ScopeInfo_Flags::new()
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
                    local_names_hashtable.internal_op_deref_const_a21ff(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::ModuleVariablesIndex(scope_info.op_arrow());
            let mut module_var_number: i32 = 0;
            let range_2 = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_2);
            let end_2 = ThreadedListBase_Variable_EmptyBase::end(range_2);
            while !begin_2.op_eq(end_2) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                match Variable::location(var) {
                    CONTEXT | REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = Variable::index(var).wrapping_sub(Scope::ContextHeaderLength(scope));
                        let mut info =
                            BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(Variable::mode(var))
                                | BitField_InitializationFlag_4_1::base_encode_T_32665::<{ base_kShift_148a0 }>(
                                    Variable::initialization_flag(var),
                                )
                                | BitField_MaybeAssignedFlag_5_1::base_encode_T_32665::<{ base_kShift_aba77 }>(
                                    Variable::maybe_assigned(var),
                                )
                                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(false)
                                | BitField_IsStaticFlag_23_1::base_encode_T_32665::<{ base_kShift_ac8b2 }>(
                                    Variable::is_static_flag(var),
                                );
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::base_kMax_21e9e as i32 {
                                relative_position = BitField_u32_7_16::base_kMax_21e9e as i32;
                            }
                            info = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(info, BitField_u32_7_16::base_kMax_21e9e);
                        }
                        if has_inlined_local_names {
                            Self::set_Tagged_Object(
                                scope_info.op_arrow(),
                                context_local_base.wrapping_add(local_index),
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Variable::name(var).internal_op_deref_const_a21ff().base.base,
                                ),
                                WriteBarrierModeScope::op_deref(&raw mut mode),
                            );
                        } else {
                            NameToIndexHashTable::Add_Isolate(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(Variable::name(
                                    var,
                                )),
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
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Variable::name(var).internal_op_deref_const_a21ff().base.base,
                            ),
                            WriteBarrierModeScope::op_deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / kTaggedSize as usize) as i32),
                            Smi::FromInt(Variable::index(var)),
                        );
                        let mut properties =
                            BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(Variable::mode(var))
                                | BitField_InitializationFlag_4_1::base_encode_T_32665::<{ base_kShift_148a0 }>(
                                    Variable::initialization_flag(var),
                                )
                                | BitField_MaybeAssignedFlag_5_1::base_encode_T_32665::<{ base_kShift_aba77 }>(
                                    Variable::maybe_assigned(var),
                                )
                                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(false)
                                | BitField_IsStaticFlag_23_1::base_encode_T_32665::<{ base_kShift_ac8b2 }>(
                                    Variable::is_static_flag(var),
                                );
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::base_kMax_21e9e as i32 {
                                relative_position = BitField_u32_7_16::base_kMax_21e9e as i32;
                            }
                            properties = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(properties, BitField_u32_7_16::base_kMax_21e9e);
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
                            NameToIndexHashTable::Add_Isolate(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(Variable::name(
                                    var,
                                )),
                                module_var_number,
                            );
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::kModuleVariableEntryLength);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_2);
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
                    let param_index = Variable::index(parameter).wrapping_sub(Scope::ContextHeaderLength(scope));
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::ToInt(Self::get(scope_info.op_arrow(), info_index));
                    info = BitField_bool_6_1::update_u32_bool::<
                        { BitField_bool_6_1::base_kMask_f0941 },
                        { base_kShift_1b599 },
                    >(info as u32, true) as i32;
                    info = BitField_u32_7_16::update_u32_u32::<
                        { BitField_u32_7_16::base_kMask_5201c },
                        { BitField_u32_7_16::base_kMax_21e9e },
                        { base_kShift_0b8df },
                    >(info as u32, i as u32) as i32;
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
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Variable::name(class_variable).internal_op_deref_const_a21ff().base.base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                let mut var_index: i32 = -1;
                let mut name = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    Tagged_Object::op_assign(
                        &raw mut name,
                        Variable::name(var).internal_op_deref_const_a21ff().base.base,
                    );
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
            // If present, add the outer scope info.
            if has_outer_scope_info {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        outer_scope.ToHandleChecked().internal_op_deref_const_6bcd5().base.base,
                    ),
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(module_info.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count));
                if has_module_vars_hashtable {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            module_vars_hashtable.internal_op_deref_const_a21ff().base.base,
                        ),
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
                let count = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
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
        outer_scope: MaybeDirectHandle<Self>,
    ) -> Handle<Self> {
        // Collect variables.
        let mut context_local_count: i32 = 0;
        let mut module_vars_count: i32 = 0;
        // Stack allocated block scope variables are allocated in the parent
        // declaration scope, but are recorded in the block scope's scope info. First
        // slot index indicates at which offset a particular scope starts in the
        // parent declaration scope.
        let range_1 = Scope::locals(scope);
        let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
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
            ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
        }
        // Determine use and location of the "this" binding if it is present.
        let receiver_info: VariableAllocationInfo = if Scope::is_declaration_scope(scope)
            && DeclarationScope::has_this_declaration(Scope::AsDeclarationScope(scope))
        {
            let var = DeclarationScope::receiver(Scope::AsDeclarationScope(scope));
            if !Variable::is_used(var) {
                variable_allocation_info::UNUSED
            } else if Variable::IsContextSlot(var) {
                variable_allocation_info::CONTEXT
            } else {
                variable_allocation_info::STACK
            }
        } else {
            variable_allocation_info::NONE
        };
        // Make sure we allocate the correct amount.
        // If the number of locals is small, we inline directly
        // in the scope info object.
        let has_inlined_local_names = context_local_count < kScopeInfoMaxInlinedLocalNamesSize;
        let allocates_arguments =
            Scope::is_function_scope(scope) && !DeclarationScope::arguments(Scope::AsDeclarationScope(scope)).is_null();
        // TODO(cbruni): Don't always waste a field for the inferred name.
        let has_inferred_function_name = Scope::is_function_scope(scope);
        // Determine use and location of the function variable if it is present.
        let function_name_info: VariableAllocationInfo = if Scope::is_function_scope(scope) {
            if !DeclarationScope::function_var(Scope::AsDeclarationScope(scope)).is_null() {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                if !Variable::is_used(var) {
                    variable_allocation_info::UNUSED
                } else if Variable::IsContextSlot(var) {
                    variable_allocation_info::CONTEXT
                } else {
                    variable_allocation_info::STACK
                }
            } else {
                // Always reserve space for the debug name in the scope info.
                variable_allocation_info::UNUSED
            }
        } else if Scope::is_module_scope(scope) || Scope::is_script_scope(scope) || Scope::is_eval_scope(scope) {
            // Always reserve space for the debug name in the scope info.
            variable_allocation_info::UNUSED
        } else {
            variable_allocation_info::NONE
        };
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
        let has_function_name = function_name_info != variable_allocation_info::NONE;
        let parameter_count: i32 = if Scope::is_declaration_scope(scope) {
            DeclarationScope::num_parameters(Scope::AsDeclarationScope(scope))
        } else {
            0
        };
        let has_outer_scope_info = !outer_scope.is_null();
        let mut module_info = DirectHandle::<SourceTextModuleInfo>::new();
        if Scope::is_module_scope(scope) {
            module_info =
                SourceTextModuleInfo::New_LocalIsolate(isolate, zone, ModuleScope::module(Scope::AsModuleScope(scope)));
        }
        let mut function_kind = function_kind::kNormalFunction;
        let mut sloppy_eval_can_extend_vars = false;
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
        let has_module_vars_hashtable =
            Scope::is_module_scope(scope) && module_vars_count >= kScopeInfoMaxInlinedLocalNamesSize;
        let length = local_names_container_size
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
        let mut local_names_hashtable = Handle::<NameToIndexHashTable>::new();
        if !has_inlined_local_names {
            local_names_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_New_LocalIsolate_LocalIsolate_ptr_u32_AllocationType_MinimumCapa_21e94(isolate, context_local_count as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY);
        }
        let mut module_vars_hashtable = Handle::<NameToIndexHashTable>::new();
        if has_module_vars_hashtable {
            module_vars_hashtable = HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_New_LocalIsolate_LocalIsolate_ptr_u32_AllocationType_MinimumCapa_21e94(isolate, module_vars_count as u32, allocation_type::kOld, USE_DEFAULT_MINIMUM_CAPACITY);
        }
        let scope_info_handle = FactoryBase::<LocalFactory>::internal_NewScopeInfo_i32_AllocationType_3514e(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            length,
            allocation_type::kOld,
        );
        let mut index: i32 = 0;
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let scope_info = scope_info_handle.internal_op_deref_const_a21ff();
            let mut mode = rt::room!(WriteBarrierModeScope);
            HeapObject::GetWriteBarrierMode(&raw mut mode, scope_info.op_arrow() as *mut HeapObject, no_gc);
            let _mode = rt::guard(&raw mut mode);
            let mut has_simple_parameters = false;
            if Scope::is_function_scope(scope) {
                let function_scope = Scope::AsDeclarationScope(scope);
                has_simple_parameters = DeclarationScope::has_simple_parameters(function_scope);
            }
            // Encode the flags.
            let flags = ScopeInfo_Flags::new()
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
                    local_names_hashtable.internal_op_deref_const_a21ff(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            // Add context locals' names and info, module variables' names and info.
            // Context locals are added using their index.
            let context_local_base = index;
            let context_local_info_base = context_local_base.wrapping_add(local_names_container_size);
            let mut module_var_entry = Self::ModuleVariablesIndex(scope_info.op_arrow());
            let mut module_var_number: i32 = 0;
            let range_2 = Scope::locals(scope);
            let mut begin_2 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_2);
            let end_2 = ThreadedListBase_Variable_EmptyBase::end(range_2);
            while !begin_2.op_eq(end_2) {
                let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                match Variable::location(var) {
                    CONTEXT | REPL_GLOBAL => {
                        // Due to duplicate parameters, context locals aren't guaranteed to
                        // come in order.
                        let local_index = Variable::index(var).wrapping_sub(Scope::ContextHeaderLength(scope));
                        let mut info =
                            BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(Variable::mode(var))
                                | BitField_InitializationFlag_4_1::base_encode_T_32665::<{ base_kShift_148a0 }>(
                                    Variable::initialization_flag(var),
                                )
                                | BitField_MaybeAssignedFlag_5_1::base_encode_T_32665::<{ base_kShift_aba77 }>(
                                    Variable::maybe_assigned(var),
                                )
                                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(false)
                                | BitField_IsStaticFlag_23_1::base_encode_T_32665::<{ base_kShift_ac8b2 }>(
                                    Variable::is_static_flag(var),
                                );
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::base_kMax_21e9e as i32 {
                                relative_position = BitField_u32_7_16::base_kMax_21e9e as i32;
                            }
                            info = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(info, relative_position as u32);
                        } else {
                            info = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(info, BitField_u32_7_16::base_kMax_21e9e);
                        }
                        if has_inlined_local_names {
                            Self::set_Tagged_Object(
                                scope_info.op_arrow(),
                                context_local_base.wrapping_add(local_index),
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    Variable::name(var).internal_op_deref_const_a21ff().base.base,
                                ),
                                WriteBarrierModeScope::op_deref(&raw mut mode),
                            );
                        } else {
                            NameToIndexHashTable::Add_LocalIsolate(
                                isolate,
                                local_names_hashtable,
                                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(Variable::name(
                                    var,
                                )),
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
                            Tagged_Object::new_TaggedImpl_1_usize(
                                Variable::name(var).internal_op_deref_const_a21ff().base.base,
                            ),
                            WriteBarrierModeScope::op_deref(&raw mut mode),
                        );
                        Self::set(
                            scope_info.op_arrow(),
                            module_var_entry
                                .wrapping_add((offset_of!(ModuleVariableInfo, index) / kTaggedSize as usize) as i32),
                            Smi::FromInt(Variable::index(var)),
                        );
                        let mut properties =
                            BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(Variable::mode(var))
                                | BitField_InitializationFlag_4_1::base_encode_T_32665::<{ base_kShift_148a0 }>(
                                    Variable::initialization_flag(var),
                                )
                                | BitField_MaybeAssignedFlag_5_1::base_encode_T_32665::<{ base_kShift_aba77 }>(
                                    Variable::maybe_assigned(var),
                                )
                                | BitField_bool_6_1::base_encode_bool_2f93b::<{ base_kShift_1b599 }>(false)
                                | BitField_IsStaticFlag_23_1::base_encode_T_32665::<{ base_kShift_ac8b2 }>(
                                    Variable::is_static_flag(var),
                                );
                        let position = Variable::initializer_position(var);
                        if position != kNoSourcePosition {
                            let mut relative_position = position.wrapping_sub(Scope::start_position(scope)).max(0);
                            if relative_position >= BitField_u32_7_16::base_kMax_21e9e as i32 {
                                relative_position = BitField_u32_7_16::base_kMax_21e9e as i32;
                            }
                            properties = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(properties, relative_position as u32);
                        } else {
                            properties = BitField_u32_7_16::update_u32_u32::<
                                { BitField_u32_7_16::base_kMask_5201c },
                                { BitField_u32_7_16::base_kMax_21e9e },
                                { base_kShift_0b8df },
                            >(properties, BitField_u32_7_16::base_kMax_21e9e);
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
                            NameToIndexHashTable::Add_LocalIsolate(
                                isolate,
                                module_vars_hashtable,
                                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(Variable::name(
                                    var,
                                )),
                                module_var_number,
                            );
                        }
                        module_var_entry = module_var_entry.wrapping_add(Self::kModuleVariableEntryLength);
                        module_var_number = module_var_number.wrapping_add(1);
                    }
                    _ => {}
                }
                ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_2);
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
                    let param_index = Variable::index(parameter).wrapping_sub(Scope::ContextHeaderLength(scope));
                    let info_index = context_local_info_base.wrapping_add(param_index);
                    let mut info = Smi::ToInt(Self::get(scope_info.op_arrow(), info_index));
                    info = BitField_bool_6_1::update_u32_bool::<
                        { BitField_bool_6_1::base_kMask_f0941 },
                        { base_kShift_1b599 },
                    >(info as u32, true) as i32;
                    info = BitField_u32_7_16::update_u32_u32::<
                        { BitField_u32_7_16::base_kMask_5201c },
                        { BitField_u32_7_16::base_kMax_21e9e },
                        { base_kShift_0b8df },
                    >(info as u32, i as u32) as i32;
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
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Variable::name(class_variable).internal_op_deref_const_a21ff().base.base,
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                    index = index.wrapping_add(1);
                }
            }
            // If present, add the function variable name and its index.
            if has_function_name {
                let var = DeclarationScope::function_var(Scope::AsDeclarationScope(scope));
                let mut var_index: i32 = -1;
                let mut name = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
                if !var.is_null() {
                    var_index = Variable::index(var);
                    Tagged_Object::op_assign(
                        &raw mut name,
                        Variable::name(var).internal_op_deref_const_a21ff().base.base,
                    );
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
            // If present, add the outer scope info.
            if has_outer_scope_info {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        outer_scope.ToHandleChecked().internal_op_deref_const_6bcd5().base.base,
                    ),
                    WriteBarrierModeScope::op_deref(&raw mut mode),
                );
                index = index.wrapping_add(1);
            }
            // Module-specific information (only for module scopes).
            if Scope::is_module_scope(scope) {
                Self::set_Tagged_Object(
                    scope_info.op_arrow(),
                    index,
                    Tagged_Object::new_TaggedImpl_1_usize(module_info.internal_op_deref_const_6bcd5().base.base),
                    UPDATE_WRITE_BARRIER,
                );
                index = index.wrapping_add(1);
                // The variable entries themselves have already been written above.
                index = index.wrapping_add(Self::kModuleVariableEntryLength.wrapping_mul(module_vars_count));
                if has_module_vars_hashtable {
                    Self::set_Tagged_Object(
                        scope_info.op_arrow(),
                        index,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            module_vars_hashtable.internal_op_deref_const_a21ff().base.base,
                        ),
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
                let count = DeclarationScope::num_parameters(func_scope).min(31);
                for i in 0..count {
                    let unused = !Variable::is_used(DeclarationScope::parameter(func_scope, i));
                    unused_parameter_bits |= (unused as u32).wrapping_shl(i as u32);
                }
                Self::set(scope_info.op_arrow(), index, Smi::From31BitPattern(unused_parameter_bits as i32));
                index = index.wrapping_add(1);
            }
        }
        scope_info_handle
    }

    pub unsafe fn CreateForWithScope(
        isolate: *mut Isolate,
        outer_scope: MaybeDirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let has_outer_scope_info = !outer_scope.is_null();
        let length: i32 = if has_outer_scope_info { 1 } else { 0 };
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
                factory as *mut FactoryBase<Factory>,
                length,
                allocation_type::kOld,
            ),
        );
        // Encode the flags.
        let flags = ScopeInfo_Flags::new()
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
        Self::set_flags(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), flags, kRelaxedStore);
        Self::set_parameter_count(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_context_local_count(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_position_info_start(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_position_info_end(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        let mut index: i32 = 0;
        if has_outer_scope_info {
            let outer = outer_scope.ToHandleChecked().internal_op_deref_const_6bcd5();
            Self::set_Tagged_Object(
                scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                index,
                Tagged_Object::new_TaggedImpl_1_usize(outer.base.base),
                UPDATE_WRITE_BARRIER,
            );
            index = index.wrapping_add(1);
        }
        scope_info
    }

    pub unsafe fn CreateGlobalThisBinding(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kScript)
    }

    pub unsafe fn CreateForEmptyFunction(isolate: *mut Isolate) -> DirectHandle<Self> {
        let scope_info = Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kFunction);
        if (*v8_flags.p()).function_context_cells.to_bool() {
            // An empty function scope will set the has_context_cells_ flag, since it is
            // set to true for all function scopes with the number of context locals (in
            // this case zero) below the threshold
            // v8_flags.function_context_cells_max_size.
            Self::set_flags(
                scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::flags(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .with_has_context_cells(true),
                kRelaxedStore,
            );
        }
        scope_info
    }

    pub unsafe fn CreateForNativeContext(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kNative)
    }

    pub unsafe fn CreateForShadowRealmNativeContext(isolate: *mut Isolate) -> DirectHandle<Self> {
        Self::CreateForBootstrapping(isolate, scope_info_bootstrapping_type::kShadowRealm)
    }

    pub unsafe fn CreateForBootstrapping(
        isolate: *mut Isolate,
        type_: ScopeInfo_BootstrappingType,
    ) -> DirectHandle<Self> {
        let parameter_count: i32 = 0;
        let is_empty_function = type_ == scope_info_bootstrapping_type::kFunction;
        let is_native_context =
            type_ == scope_info_bootstrapping_type::kNative || type_ == scope_info_bootstrapping_type::kShadowRealm;
        let is_script = type_ == scope_info_bootstrapping_type::kScript;
        let is_shadow_realm = type_ == scope_info_bootstrapping_type::kShadowRealm;
        let context_local_count: i32 = if is_empty_function || is_native_context { 0 } else { 1 };
        let has_inferred_function_name = is_empty_function;
        // NOTE: Local names are always inlined here, since context_local_count < 2.
        let length: i32 = 2i32
            .wrapping_mul(context_local_count)
            .wrapping_add(if is_empty_function { Self::kFunctionNameEntries } else { 0 })
            .wrapping_add(if has_inferred_function_name { 1 } else { 0 })
            .wrapping_add(if is_empty_function { 1 } else { 0 });
        let factory = Isolate::factory(isolate);
        let scope_info = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewScopeInfo_i32_AllocationType_d0bfc(
                factory as *mut FactoryBase<Factory>,
                length,
                allocation_type::kReadOnly,
            ),
        );
        // Encode the flags.
        // We don't know the value of this flag, so set defensively.
        let flags = ScopeInfo_Flags::new()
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
        let raw_scope_info = scope_info.internal_op_deref_const_6bcd5();
        Self::set_flags(raw_scope_info.op_arrow(), flags, kRelaxedStore);
        Self::set_parameter_count(raw_scope_info.op_arrow(), parameter_count);
        Self::set_context_local_count(raw_scope_info.op_arrow(), context_local_count);
        Self::set_position_info_start(raw_scope_info.op_arrow(), 0);
        Self::set_position_info_end(raw_scope_info.op_arrow(), 0);
        let mut index: i32 = 0;
        // Here we add info for context-allocated "this".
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
        scope_info
    }

    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_Object {
        TaggedMember_Object::internal_Relaxed_Load_const_40312(
            (Self::data_const(this) as *const TaggedMember_Object).offset(index as isize),
        )
    }

    /// Setter that doesn't need write barrier.
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Smi) {
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
            (Self::data(this) as *mut TaggedMember_Object).offset(index as isize),
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base),
            SKIP_WRITE_BARRIER,
        );
    }

    /// Setter with explicit barrier mode.
    pub unsafe fn set_Tagged_Object(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::Relaxed_Store_Tagged_Object(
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
        src: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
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

    pub unsafe fn Empty(isolate: *mut Isolate) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_ad19d::<Self>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_scope_info(),
        )
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        crate::src::objects::heap_object::op_eq(
            this as *const HeapObject,
            ReadOnlyHeap::EarlyGetReadOnlyRoots(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject))
                .base
                .empty_scope_info()
                .base
                .base
                .base,
        )
    }

    /// Return the type of this scope.
    pub unsafe fn scope_type(this: *const Self) -> ScopeType { Self::flags(this).scope_type() }

    pub unsafe fn is_script_scope(this: *const Self) -> bool {
        Self::scope_type(this) == SCRIPT_SCOPE || Self::scope_type(this) == REPL_MODE_SCOPE
    }

    /// Does this scope make a sloppy eval call?
    pub unsafe fn SloppyEvalCanExtendVars(this: *const Self) -> bool {
        let sloppy_eval_can_extend_vars = Self::flags(this).sloppy_eval_can_extend_vars();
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
    /// no contexts are allocated for this scope ContextLength returns 0.
    pub unsafe fn ContextLength(this: *const Self) -> i32 {
        let context_locals = Self::ContextLocalCount(this);
        let function_name_context_slot = Self::HasContextAllocatedFunctionName(this);
        let force_context = Self::flags(this).force_context_allocation();
        let has_context = context_locals > 0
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

    /// Needs to be kept in sync with Scope::UniqueIdInScript and
    /// SharedFunctionInfo::UniqueIdInScript.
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

    /// Returns true if there is a context with created context extension
    /// (meaningful only for contexts that call sloppy eval, see
    /// SloppyEvalCanExtendVars()).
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

    /// Does this scope declare a "this" binding?
    pub unsafe fn HasReceiver(this: *const Self) -> bool {
        variable_allocation_info::NONE != Self::flags(this).receiver_variable()
    }

    /// Does this scope declare a "this" binding, and the "this" binding is stack-
    /// or context-allocated?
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
        let allocation = Self::flags(this).receiver_variable();
        allocation == variable_allocation_info::STACK
            || allocation == variable_allocation_info::CONTEXT
            || Self::IsDebugEvaluateScope(this)
    }

    /// Does this scope has class brand (for private methods)? If it's a class
    /// scope, this indicates whether the class has a private brand. If it's a
    /// constructor scope, this indicates whether it needs to initialize the
    /// brand.
    pub unsafe fn ClassScopeHasPrivateBrand(this: *const Self) -> bool {
        Self::flags(this).class_scope_has_private_brand()
    }

    /// Does this scope contain a saved class variable for checking receivers of
    /// static private methods?
    pub unsafe fn HasSavedClassVariable(this: *const Self) -> bool { Self::flags(this).has_saved_class_variable() }

    pub unsafe fn IsSloppyNormalJSFunction(this: *const Self) -> bool {
        Self::function_kind(this) == function_kind::kNormalFunction && is_sloppy(Self::language_mode(this))
    }

    pub unsafe fn CanOnlyAccessFixedFormalParameters(this: *const Self) -> bool {
        let function_kind = Self::function_kind(this);
        // Can't be a SloppyNormalJSFunction.
        // TODO(dcarney): Make this function kind filter exact. It's currently
        //                fine if it's not as this results in conservation
        //                optimizations.
        // Can't have arguments allocated in the frame for any reason since this
        // indicates potential reachability.
        // Can't have rest parameters.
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
        Self::FunctionName(this).base.base.op_ne::<1>(SharedFunctionInfo::kNoSharedNameSentinel.base)
    }

    pub unsafe fn SetFunctionName(this: *mut Self, name: Tagged_Union_Smi_String_) {
        Self::set_function_variable_info_name(this, name, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SetInferredFunctionName(this: *mut Self, name: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        Self::set_inferred_function_name(
            this,
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(name),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns true if this ScopeInfo is linked to an outer ScopeInfo.
    pub unsafe fn HasOuterScopeInfo(this: *const Self) -> bool { Self::flags(this).has_outer_scope_info() }

    /// Returns true if this ScopeInfo was created for a debug-evaluate scope.
    pub unsafe fn IsDebugEvaluateScope(this: *const Self) -> bool { Self::flags(this).is_debug_evaluate_scope() }

    /// Can be used to mark a ScopeInfo that looks like a with-scope as actually
    /// being a debug-evaluate scope.
    pub unsafe fn SetIsDebugEvaluateScope(this: *mut Self) {
        rt::check!(!Self::IsEmpty(this), V8_Fatal, c"!this->IsEmpty()");
        Self::set_flags(this, Self::flags(this).with_is_debug_evaluate_scope(true), kRelaxedStore);
    }

    /// Returns true if this ScopeInfo was created for a scope that skips the
    /// closest outer class when resolving private names.
    pub unsafe fn PrivateNameLookupSkipsOuterClass(this: *const Self) -> bool {
        Self::flags(this).private_name_lookup_skips_outer_class()
    }

    /// REPL mode scopes allow re-declaraction of let and const variables. They
    /// come from debug evaluate but are different to IsDebugEvaluateScope().
    pub unsafe fn IsReplModeScope(this: *const Self) -> bool { Self::scope_type(this) == REPL_MODE_SCOPE }

    pub unsafe fn IsWrappedFunctionScope(this: *const Self) -> bool { Self::flags(this).is_wrapped_function() }

    /// Return if contexts are allocated for this scope.
    pub unsafe fn HasContext(this: *const Self) -> bool { Self::ContextLength(this) > 0 }

    pub unsafe fn FunctionName(this: *const Self) -> Tagged_Union_Smi_String_ {
        Self::function_variable_info_name(this)
    }

    pub unsafe fn InferredFunctionName(this: *const Self) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(Self::inferred_function_name(this).base.base)
    }

    /// The function's name if it is non-empty, otherwise the inferred name or an
    /// empty string.
    pub unsafe fn FunctionDebugName(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        if !Self::HasFunctionName(this) {
            return internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                GetReadOnlyRoots().empty_string(),
            );
        }
        let mut name = Self::FunctionName(this).base;
        if IsString(name)
            && String_::length(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(name, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            ) > 0
        {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                name,
                SourceLocation::CurrentIfDebug(),
            );
        }
        if Self::HasInferredFunctionName(this) {
            name = Self::InferredFunctionName(this);
            if IsString(name) {
                return internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    name,
                    SourceLocation::CurrentIfDebug(),
                );
            }
        }
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
            GetReadOnlyRoots().empty_string(),
        )
    }

    /// Position information accessors.
    pub unsafe fn StartPosition(this: *const Self) -> i32 { Self::position_info_start(this) }

    pub unsafe fn EndPosition(this: *const Self) -> i32 { Self::position_info_end(this) }

    pub unsafe fn SetPositionInfo(this: *mut Self, start: i32, end: i32) {
        Self::set_position_info_start(this, start);
        Self::set_position_info_end(this, end);
    }

    pub unsafe fn OuterScopeInfo(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<Self, Self>(
            Self::outer_scope_info(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ModuleDescriptorInfo(
        this: *const Self,
    ) -> internal_Tagged_c3d49<SourceTextModuleInfo, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, SourceTextModuleInfo>(
            Self::module_info(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ContextInlinedLocalName(
        this: *const Self,
        var: i32,
    ) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        Self::context_local_names(this, var)
    }

    /// Return the mode of the given context local.
    pub unsafe fn ContextLocalMode(this: *const Self, var: i32) -> VariableMode {
        let value = Self::context_local_infos(this, var);
        BitField_CodeKind_0_4::base_decode_u32_b9b77::<{ BitField_CodeKind_0_4::base_kMask_b5ef6 }, { base_kShift_185f4 }>(
            value as u32,
        )
    }

    /// Return whether the given context local variable is static.
    pub unsafe fn ContextLocalIsStaticFlag(this: *const Self, var: i32) -> IsStaticFlag {
        let value = Self::context_local_infos(this, var);
        BitField_IsStaticFlag_23_1::base_decode_u32_b9b77::<
            { BitField_IsStaticFlag_23_1::base_kMask_9ad22 },
            { base_kShift_ac8b2 },
        >(value as u32)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn ContextLocalInitFlag(this: *const Self, var: i32) -> InitializationFlag {
        let value = Self::context_local_infos(this, var);
        BitField_InitializationFlag_4_1::base_decode_u32_b9b77::<
            { BitField_InitializationFlag_4_1::base_kMask_73e1a },
            { base_kShift_148a0 },
        >(value as u32)
    }

    pub unsafe fn ContextLocalIsParameter(this: *const Self, var: i32) -> bool {
        let value = Self::context_local_infos(this, var);
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(value as u32)
    }

    pub unsafe fn ContextLocalParameterNumber(this: *const Self, var: i32) -> u32 {
        let value = Self::context_local_infos(this, var);
        BitField_u32_7_16::base_decode_u32_f0a0f::<{ BitField_u32_7_16::base_kMask_5201c }, { base_kShift_0b8df }>(
            value as u32,
        )
    }

    pub unsafe fn ContextLocalInitializerPosition(this: *const Self, var: i32) -> i32 {
        let value = Self::context_local_infos(this, var);
        let position = BitField_u32_7_16::base_decode_u32_f0a0f::<
            { BitField_u32_7_16::base_kMask_5201c },
            { base_kShift_0b8df },
        >(value as u32) as i32;
        if position == BitField_u32_7_16::base_kMax_21e9e as i32 {
            return kMaxInt;
        }
        Self::StartPosition(this).wrapping_add(position)
    }

    /// Return the initialization flag of the given context local.
    pub unsafe fn ContextLocalMaybeAssignedFlag(this: *const Self, var: i32) -> MaybeAssignedFlag {
        let value = Self::context_local_infos(this, var);
        BitField_MaybeAssignedFlag_5_1::base_decode_u32_b9b77::<
            { BitField_MaybeAssignedFlag_5_1::base_kMask_b09c5 },
            { base_kShift_aba77 },
        >(value as u32)
    }

    /// Return true if this local was introduced by the compiler, and should not be
    /// exposed to the user in a debugger.
    /// LINT.IfChange(VariableIsSynthetic)
    /// static
    pub unsafe fn VariableIsSynthetic(name: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> bool {
        // There's currently no flag stored on the ScopeInfo to indicate that a
        // variable is a compiler-introduced temporary. However, to avoid conflict
        // with user declarations, the current temporaries like .generator_object and
        // .result start with a dot, so we can use that as a flag. It's a hack!
        String_::length(name.op_arrow()) == 0
            || String_::Get(name.op_arrow(), 0) == b'.' as u16
            || String_::Get(name.op_arrow(), 0) == b'#' as u16
            || String_::Equals(
                name.op_arrow(),
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                    GetReadOnlyRoots().this_string(),
                ),
            )
    }

    // LINT.ThenChange(/src/debug/debug-scope-info.cc:VariableIsSynthetic)

    pub unsafe fn ModuleVariableCount(this: *const Self) -> i32 { Self::module_variable_count(this) }

    /// Lookup metadata of a MODULE-allocated variable.  Return 0 if there is no
    /// module variable with the given name (the index value of a MODULE variable
    /// is never 0).
    pub unsafe fn ModuleIndex(
        this: *mut Self,
        name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: *mut VariableMode,
        init_flag: *mut InitializationFlag,
        maybe_assigned_flag: *mut MaybeAssignedFlag,
        initializer_position: *mut i32,
    ) -> i32 {
        if Self::HasModuleVariablesHashtable(this) {
            let i = NameToIndexHashTable::Lookup(
                Self::module_variables_hashtable(this).op_arrow(),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(name),
            );
            if i == -1 {
                return 0;
            }
            let mut index: i32 = 0;
            Self::ModuleVariable(
                this,
                i,
                std::ptr::null_mut::<internal_Tagged_c3d49<String_, Tagged_HeapObject>>(),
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
                    std::ptr::null_mut::<internal_Tagged_c3d49<String_, Tagged_HeapObject>>(),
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

    pub unsafe fn InlinedLocalNamesLookup(
        this: *mut Self,
        name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> i32 {
        let local_count = Self::context_local_count(this);
        for i in 0..local_count {
            if name.base.base.op_eq::<1>(Self::ContextInlinedLocalName(this, i).base.base) {
                return i;
            }
        }
        -1
    }

    pub unsafe fn ContextSlotIndex_VariableLookupResult_ptr(
        this: *mut Self,
        name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        lookup_result: *mut VariableLookupResult,
    ) -> i32 {
        let index: i32 = if Self::HasInlinedLocalNames(this) {
            Self::InlinedLocalNamesLookup(this, name)
        } else {
            NameToIndexHashTable::Lookup(
                Self::context_local_names_hashtable(this).op_arrow(),
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(name),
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
            let context_slot = Self::ContextHeaderLength(this).wrapping_add(index);
            return context_slot;
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the local context slot
    /// index for a given slot name if the slot is present; otherwise
    /// returns a value < 0. The name must be an internalized string.
    /// If the slot is present and mode != nullptr, sets *mode to the corresponding
    /// mode for that variable.
    pub unsafe fn ContextSlotIndex(this: *mut Self, name: internal_Tagged_c3d49<String_, Tagged_HeapObject>) -> i32 {
        let mut lookup_result = rt::room!(VariableLookupResult);
        Self::ContextSlotIndex_VariableLookupResult_ptr(this, name, &raw mut lookup_result)
    }

    /// Lookup support for serialized scope info.  Returns the name and index of
    /// the saved class variable in context local slots if scope is a class scope
    /// and it contains static private methods that may be accessed.
    pub unsafe fn SavedClassVariable(this: *const Self) -> pair_Tagged_String__i32 {
        let class_variable_info = Self::saved_class_variable_info(this);
        if Self::HasInlinedLocalNames(this) {
            // The saved class variable info corresponds to the context slot index.
            let index = class_variable_info.base.base.ToSmi().value().wrapping_sub(Context::MIN_CONTEXT_SLOTS as i32);
            let name = Self::ContextInlinedLocalName(this, index);
            __Cr_make_pair_T_T_525_9be21::<internal_Tagged_c3d49<String_, Tagged_HeapObject>, i32>(name, index)
        } else {
            // The saved class variable info corresponds to the name.
            let name = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Name, Smi>, Name>(
                class_variable_info,
                SourceLocation::CurrentIfDebug(),
            );
            let table = Self::context_local_names_hashtable(this);
            let index = NameToIndexHashTable::Lookup(table.op_arrow(), name);
            __Cr_make_pair_T_T_525_9be21::<internal_Tagged_c3d49<String_, Tagged_HeapObject>, i32>(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug()),
                index,
            )
        }
    }

    /// Lookup support for serialized scope info.  Returns the receiver context
    /// slot index if scope has a "this" binding, and the binding is
    /// context-allocated.  Otherwise returns a value < 0.
    pub unsafe fn ReceiverContextSlotIndex(this: *const Self) -> i32 {
        if Self::flags(this).receiver_variable() == variable_allocation_info::CONTEXT {
            return Self::ContextHeaderLength(this);
        }
        -1
    }

    /// Returns the first parameter context slot index.
    pub unsafe fn ParametersStartIndex(this: *const Self) -> i32 {
        if Self::flags(this).receiver_variable() == variable_allocation_info::CONTEXT {
            return Self::ContextHeaderLength(this).wrapping_add(1);
        }
        Self::ContextHeaderLength(this)
    }

    /// Same as above but works without knowing the name.
    pub unsafe fn FunctionContextSlotIndex(this: *const Self) -> i32 {
        if Self::HasContextAllocatedFunctionName(this) {
            return Self::function_variable_info_context_or_stack_slot_index(this);
        }
        -1
    }

    /// Lookup support for serialized scope info. Returns the function context
    /// slot index if the function name is present and context-allocated (named
    /// function expressions, only), otherwise returns a value < 0. The name
    /// must be an internalized string.
    pub unsafe fn FunctionContextSlotIndex_Tagged_String_(
        this: *const Self,
        name: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> i32 {
        if Self::HasContextAllocatedFunctionName(this) {
            if Self::FunctionName(this).base.base.op_eq::<1>(name.base.base) {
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

    /// Get metadata of i-th MODULE-allocated variable, where 0 <= i <
    /// ModuleVariableCount.  The metadata is returned via out-arguments, which may
    /// be nullptr if the corresponding information is not requested
    pub unsafe fn ModuleVariable(
        this: *mut Self,
        i: i32,
        name: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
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
            *mode = BitField_CodeKind_0_4::base_decode_u32_b9b77::<
                { BitField_CodeKind_0_4::base_kMask_b5ef6 },
                { base_kShift_185f4 },
            >(properties as u32);
        }
        if !init_flag.is_null() {
            *init_flag = BitField_InitializationFlag_4_1::base_decode_u32_b9b77::<
                { BitField_InitializationFlag_4_1::base_kMask_73e1a },
                { base_kShift_148a0 },
            >(properties as u32);
        }
        if !maybe_assigned_flag.is_null() {
            *maybe_assigned_flag = BitField_MaybeAssignedFlag_5_1::base_decode_u32_b9b77::<
                { BitField_MaybeAssignedFlag_5_1::base_kMask_b09c5 },
                { base_kShift_aba77 },
            >(properties as u32);
        }
        if !initializer_position.is_null() {
            let position = BitField_u32_7_16::base_decode_u32_f0a0f::<
                { BitField_u32_7_16::base_kMask_5201c },
                { base_kShift_0b8df },
            >(properties as u32) as i32;
            if position == BitField_u32_7_16::base_kMax_21e9e as i32 {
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
        // Hash ScopeInfo based on its start and end position.
        // Note: Ideally we'd also have the script ID. But since we only use the
        // hash in a debug-evaluate cache, we don't worry too much about collisions.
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
        mut specifier: DirectHandle<String_>,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle<FixedArray>,
        mut position: i32,
    ) -> Handle<Self> {
        indirect_handle_Isolate_ptr::<Self>(
            FactoryBase::<Factory>::New_ModuleRequest_1_e33c(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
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
        mut specifier: DirectHandle<String_>,
        mut phase: ModuleImportPhase,
        mut import_attributes: DirectHandle<FixedArray>,
        mut position: i32,
    ) -> Handle<Self> {
        indirect_handle_LocalIsolate_ptr::<Self>(
            FactoryBase::<LocalFactory>::New_ModuleRequest_1_2494(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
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
    ) -> Handle<Self> {
        indirect_handle_Isolate_ptr::<Self>(
            FactoryBase::<Factory>::New_05e8(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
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
    ) -> Handle<Self> {
        indirect_handle_LocalIsolate_ptr::<Self>(
            FactoryBase::<LocalFactory>::New_ff3d(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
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
    ) -> DirectHandle<Self> {
        // Serialize module requests.
        let size = set_e53c::__Cr_size_const_bb77d(SourceTextModuleDescriptor::module_requests(descr) as *const set_e53c)
            as i32;
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                size as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let range_1 = SourceTextModuleDescriptor::module_requests(descr);
        let mut begin_1 = set_e53c::__Cr_begin_const_02dad(range_1 as *const set_e53c);
        let end_1 = set_e53c::__Cr_end_const_c1a97(range_1 as *const set_e53c);
        while __Cr_op_ne_T_T_76893::<
            *const SourceTextModuleDescriptor_AstModuleRequest,
            __Cr___tree_node_c55ed<
                *const SourceTextModuleDescriptor_AstModuleRequest,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >,
        >(begin_1, end_1)
        {
            let elem = __tree_const_iterator_aa6b::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            let serialized_module_request =
                SourceTextModuleDescriptor_AstModuleRequest::Serialize_Isolate(*elem, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                SourceTextModuleDescriptor_AstModuleRequest::index(*elem) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    serialized_module_request.internal_op_deref_const_6bcd5().base.base,
                ),
                kDefaultMode,
            );
            __tree_const_iterator_aa6b::op_inc(&raw mut begin_1);
        }
        // Serialize special exports.
        let special_exports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ZoneVector::<*const SourceTextModuleDescriptor_Entry>::size(
                    SourceTextModuleDescriptor::special_exports(descr),
                ) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_2 = SourceTextModuleDescriptor::special_exports(descr);
        for entry in rt::values(
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::begin_const(range_2),
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::end_const(range_2),
        ) {
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate(entry, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                map_40e3::size(SourceTextModuleDescriptor::namespace_imports(descr) as *const map_40e3) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_3 = SourceTextModuleDescriptor::namespace_imports(descr);
        let mut begin_3 = map_40e3::begin_const(range_3 as *const map_40e3);
        let end_3 = map_40e3::end_const(range_3 as *const map_40e3);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *const SourceTextModuleDescriptor_Entry, __tree_node_c9a1>(
            begin_3, end_3,
        ) {
            let entry =
                *__map_const_iterator::<__tree_const_iterator_e3e2>::__Cr_op_deref_const_ff0ab(&raw const begin_3);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate(entry.second, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                namespace_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_e3e2>::op_inc(&raw mut begin_3);
        }
        // Serialize regular exports.
        let regular_exports = SourceTextModuleDescriptor::SerializeRegularExports_Isolate(descr, isolate, zone);
        // Serialize regular imports.
        let regular_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                map_7e33::size(SourceTextModuleDescriptor::regular_imports(descr) as *const map_7e33) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_4 = SourceTextModuleDescriptor::regular_imports(descr);
        let mut begin_4 = map_7e33::begin_const(range_4 as *const map_7e33);
        let end_4 = map_7e33::end_const(range_4 as *const map_7e33);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_4, end_4,
        ) {
            let elem =
                __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_deref_const_ff0ab(&raw const begin_4);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_Isolate((*elem).second, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                regular_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut begin_4);
        }
        let result = FactoryBase::<Factory>::internal_NewSourceTextModuleInfo_d3abe(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kModuleRequestsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(module_requests.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kSpecialExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(special_exports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kRegularExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_exports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kNamespaceImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(namespace_imports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kRegularImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_imports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        result
    }

    pub unsafe fn New_LocalIsolate(
        isolate: *mut LocalIsolate,
        zone: *mut Zone,
        descr: *mut SourceTextModuleDescriptor,
    ) -> DirectHandle<Self> {
        // Serialize module requests.
        let size = set_e53c::__Cr_size_const_bb77d(SourceTextModuleDescriptor::module_requests(descr) as *const set_e53c)
            as i32;
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                size as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let range_1 = SourceTextModuleDescriptor::module_requests(descr);
        let mut begin_1 = set_e53c::__Cr_begin_const_02dad(range_1 as *const set_e53c);
        let end_1 = set_e53c::__Cr_end_const_c1a97(range_1 as *const set_e53c);
        while __Cr_op_ne_T_T_76893::<
            *const SourceTextModuleDescriptor_AstModuleRequest,
            __Cr___tree_node_c55ed<
                *const SourceTextModuleDescriptor_AstModuleRequest,
                *const SourceTextModuleDescriptor_AstModuleRequest,
            >,
        >(begin_1, end_1)
        {
            let elem = __tree_const_iterator_aa6b::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            let serialized_module_request =
                SourceTextModuleDescriptor_AstModuleRequest::Serialize_LocalIsolate(*elem, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                SourceTextModuleDescriptor_AstModuleRequest::index(*elem) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    serialized_module_request.internal_op_deref_const_6bcd5().base.base,
                ),
                kDefaultMode,
            );
            __tree_const_iterator_aa6b::op_inc(&raw mut begin_1);
        }
        // Serialize special exports.
        let special_exports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                ZoneVector::<*const SourceTextModuleDescriptor_Entry>::size(
                    SourceTextModuleDescriptor::special_exports(descr),
                ) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_2 = SourceTextModuleDescriptor::special_exports(descr);
        for entry in rt::values(
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::begin_const(range_2),
            ZoneVector::<*const SourceTextModuleDescriptor_Entry>::end_const(range_2),
        ) {
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate(entry, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
        // Serialize namespace imports.
        let namespace_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                map_40e3::size(SourceTextModuleDescriptor::namespace_imports(descr) as *const map_40e3) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_3 = SourceTextModuleDescriptor::namespace_imports(descr);
        let mut begin_3 = map_40e3::begin_const(range_3 as *const map_40e3);
        let end_3 = map_40e3::end_const(range_3 as *const map_40e3);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *const SourceTextModuleDescriptor_Entry, __tree_node_c9a1>(
            begin_3, end_3,
        ) {
            let entry =
                *__map_const_iterator::<__tree_const_iterator_e3e2>::__Cr_op_deref_const_ff0ab(&raw const begin_3);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate(entry.second, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                namespace_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_e3e2>::op_inc(&raw mut begin_3);
        }
        // Serialize regular exports.
        let regular_exports = SourceTextModuleDescriptor::SerializeRegularExports_LocalIsolate(descr, isolate, zone);
        // Serialize regular imports.
        let regular_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                map_7e33::size(SourceTextModuleDescriptor::regular_imports(descr) as *const map_7e33) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut i: i32 = 0;
        let range_4 = SourceTextModuleDescriptor::regular_imports(descr);
        let mut begin_4 = map_7e33::begin_const(range_4 as *const map_7e33);
        let end_4 = map_7e33::end_const(range_4 as *const map_7e33);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *mut SourceTextModuleDescriptor_Entry, __tree_node_a337>(
            begin_4, end_4,
        ) {
            let elem =
                __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_op_deref_const_ff0ab(&raw const begin_4);
            let serialized_entry = SourceTextModuleDescriptor_Entry::Serialize_LocalIsolate((*elem).second, isolate);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                regular_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                Tagged_Object::new_TaggedImpl_1_usize(serialized_entry.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            i = i.wrapping_add(1);
            __map_const_iterator::<__tree_const_iterator_ff28>::op_inc(&raw mut begin_4);
        }
        let result = FactoryBase::<LocalFactory>::internal_NewSourceTextModuleInfo_1a8ad(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kModuleRequestsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(module_requests.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kSpecialExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(special_exports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kRegularExportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_exports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kNamespaceImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(namespace_imports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kRegularImportsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(regular_imports.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        result
    }

    /// Accessors for [regular_exports].
    pub unsafe fn RegularExportCount(this: *const Self) -> u32 {
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::regular_exports(this).op_arrow() as *const FixedArrayBase,
        ));
        len / Self::kRegularExportLength
    }

    pub unsafe fn RegularExportLocalName(
        this: *const Self,
        i: i32,
    ) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportLocalNameOffset),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn RegularExportCellIndex(this: *const Self, i: i32) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportCellIndexOffset),
        ))
    }

    pub unsafe fn RegularExportExportNames(
        this: *const Self,
        i: i32,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                (i as u32).wrapping_mul(Self::kRegularExportLength).wrapping_add(Self::kRegularExportExportNamesOffset),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Whether the module has at least one `export * from '...'` statement.
    pub unsafe fn HasStarExports(this: *const Self) -> bool {
        let exports = Self::special_exports(this);
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            exports.op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            // Star exports are the only special exports without a name.
            if IsUndefined_Tagged_HeapObject(
                SourceTextModuleInfoEntry::export_name(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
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
    pub flags_: __Cr_atomic_d82f7<ScopeInfo_Flags, __Cr___atomic_base_Flags_0_34f59>,
    /// TODO(jgruber): Consider plain uint32_t (or similar) for these.
    pub parameter_count_: TaggedMember_Smi,
    pub context_local_count_: TaggedMember_Smi,
    pub position_info_: ScopeInfo_PositionInfo,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_Flags {
    pub base: BitFieldGroup<ScopeInfo_Flags, u32>,
}

impl ScopeInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType {
        self.base
            .internal_get_const_64_83407::<0, 4, { BitField_CodeKind_0_4::base_kMask_d6734 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_scope_type(self, value: ScopeType) -> Self {
        self.base
            .internal_with_T_const_70_0bda7::<0, 4, { BitField_CodeKind_0_4::base_kMask_d6734 }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn sloppy_eval_can_extend_vars(self) -> bool {
        self.base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn with_sloppy_eval_can_extend_vars(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn language_mode(self) -> LanguageMode {
        self.base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_85302 }>()
    }

    #[inline]
    pub unsafe fn with_language_mode(self, value: LanguageMode) -> Self {
        self.base.with_BitField_LanguageMode_5_1(value)
    }

    #[inline]
    pub unsafe fn declaration_scope(self) -> bool {
        self.base.internal_get_const_64_fa84f::<6, { BitField_bool_6_1::base_kMask_f0941 }>()
    }

    #[inline]
    pub unsafe fn with_declaration_scope(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<6, { BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn receiver_variable(self) -> VariableAllocationInfo {
        self.base.internal_get_const_64_83e79::<7, 2, { BitField_VariableAllocationInfo_7_2::base_kMask_f527a }, { base_kShift_0b8df }>()
    }

    #[inline]
    pub unsafe fn with_receiver_variable(self, value: VariableAllocationInfo) -> Self {
        self.base.with_VariableAllocationInfo::<7, { BitField_VariableAllocationInfo_7_2::base_kMask_f527a }, { base_kShift_0b8df }>(value)
    }

    #[inline]
    pub unsafe fn class_scope_has_private_brand(self) -> bool {
        self.base.internal_get_const_64_fa84f::<9, { BitField_bool_9_1::base_kMask_fa0a0 }>()
    }

    #[inline]
    pub unsafe fn with_class_scope_has_private_brand(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<9, { BitField_bool_9_1::base_kMask_fa0a0 }, { base_kShift_2d3a5 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_saved_class_variable(self) -> bool {
        self.base.internal_get_const_64_fa84f::<10, { BitField_bool_10_1::base_kMask_687a2 }>()
    }

    #[inline]
    pub unsafe fn with_has_saved_class_variable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<10, { BitField_bool_10_1::base_kMask_687a2 }, { base_kShift_f0bc7 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allocates_arguments(self) -> bool {
        self.base.internal_get_const_64_fa84f::<11, { BitField_bool_11_1::base_kMask_6d536 }>()
    }

    #[inline]
    pub unsafe fn with_allocates_arguments(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<11, { BitField_bool_11_1::base_kMask_6d536 }, { base_kShift_59609 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn function_variable(self) -> VariableAllocationInfo {
        self.base.internal_get_const_64_83e79::<12, 2, { BitField_VariableAllocationInfo_12_2::base_kMask_bf8b0 }, { base_kShift_46c08 }>()
    }

    #[inline]
    pub unsafe fn with_function_variable(self, value: VariableAllocationInfo) -> Self {
        self.base.with_VariableAllocationInfo::<12, { BitField_VariableAllocationInfo_12_2::base_kMask_bf8b0 }, { base_kShift_46c08 }>(value)
    }

    #[inline]
    pub unsafe fn has_inferred_function_name(self) -> bool {
        self.base.internal_get_const_64_fa84f::<14, { BitField_bool_14_1::base_kMask_c30cd }>()
    }

    #[inline]
    pub unsafe fn with_has_inferred_function_name(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<14, { BitField_bool_14_1::base_kMask_c30cd }, { base_kShift_af837 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_simple_parameters(self) -> bool {
        self.base.internal_get_const_64_fa84f::<15, { BitField_bool_15_1::base_kMask_bceab }>()
    }

    #[inline]
    pub unsafe fn with_has_simple_parameters(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<15, { BitField_bool_15_1::base_kMask_bceab }, { base_kShift_c9e3a }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn function_kind(self) -> FunctionKind {
        self.base.internal_get_const_64_83407::<16, 5, { BitField_FunctionKind_16_5::base_kMask_033e6 }, { base_kShift_21828 }>()
    }

    #[inline]
    pub unsafe fn with_function_kind(self, value: FunctionKind) -> Self {
        self.base.internal_with_T_const_70_0bda7::<16, 5, { BitField_FunctionKind_16_5::base_kMask_033e6 }, { base_kShift_21828 }>(value)
    }

    #[inline]
    pub unsafe fn has_outer_scope_info(self) -> bool {
        self.base.internal_get_const_64_fa84f::<21, { BitField_bool_21_1::base_kMask_2f521 }>()
    }

    #[inline]
    pub unsafe fn with_has_outer_scope_info(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<21, { BitField_bool_21_1::base_kMask_2f521 }, { base_kShift_f2d60 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_debug_evaluate_scope(self) -> bool {
        self.base.internal_get_const_64_fa84f::<22, { BitField_bool_22_1::base_kMask_ff123 }>()
    }

    #[inline]
    pub unsafe fn with_is_debug_evaluate_scope(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<22, { BitField_bool_22_1::base_kMask_ff123 }, { base_kShift_a1b38 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn force_context_allocation(self) -> bool {
        self.base.internal_get_const_64_fa84f::<23, { BitField_bool_23_1::base_kMask_d28f5 }>()
    }

    #[inline]
    pub unsafe fn with_force_context_allocation(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<23, { BitField_bool_23_1::base_kMask_d28f5 }, { base_kShift_ac8b2 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn private_name_lookup_skips_outer_class(self) -> bool {
        self.base.internal_get_const_64_fa84f::<24, { BitField_bool_24_1::base_kMask_19afd }>()
    }

    #[inline]
    pub unsafe fn with_private_name_lookup_skips_outer_class(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<24, { BitField_bool_24_1::base_kMask_19afd }, { base_kShift_caed2 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_context_extension_slot(self) -> bool {
        self.base.internal_get_const_64_fa84f::<25, { BitField_bool_25_1::base_kMask_c768b }>()
    }

    #[inline]
    pub unsafe fn with_has_context_extension_slot(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<25, { BitField_bool_25_1::base_kMask_c768b }, { base_kShift_65137 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn some_context_has_extension(self) -> bool {
        self.base.internal_get_const_64_fa84f::<26, { BitField_bool_26_1::base_kMask_f0dde }>()
    }

    #[inline]
    pub unsafe fn with_some_context_has_extension(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<26, { BitField_bool_26_1::base_kMask_f0dde }, { base_kShift_39a91 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn with_is_hidden(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<27, { BitField_bool_27_1::base_kMask_d522e }, { base_kShift_5b854 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_wrapped_function(self) -> bool {
        self.base.internal_get_const_64_fa84f::<28, { BitField_bool_28_1::base_kMask_687a3 }>()
    }

    #[inline]
    pub unsafe fn with_is_wrapped_function(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<28, { BitField_bool_28_1::base_kMask_687a3 }, { base_kShift_c1c55 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn has_context_cells(self) -> bool {
        self.base.internal_get_const_64_fa84f::<29, { BitField_bool_29_1::base_kMask_1d1c1 }>()
    }

    #[inline]
    pub unsafe fn with_has_context_cells(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<29, { BitField_bool_29_1::base_kMask_1d1c1 }, { base_kShift_445f6 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_hoisted_in_context(self) -> bool {
        self.base.internal_get_const_64_fa84f::<30, { BitField_bool_30_1::base_kMask_4f662 }>()
    }

    #[inline]
    pub unsafe fn with_is_hoisted_in_context(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_39a2f::<30, { BitField_bool_30_1::base_kMask_4f662 }, { base_kShift_ef6c2 }>(
                value,
            )
    }
}

impl ScopeInfo {
    /// The maximum distance from the start position that can be stored for a
    /// variable's initializer position. High distance results in kMaxInt.
    pub const kMaxVariablePositionDistance: i32 = 0xFFFF;
}

/// Pre-port flat-index field identifiers, preserved for the crash-dump
/// `out_last_checked_field` encoding in Equals(). Indices 0..4 identify
/// fixed-header fields; values >= kVariablePartStart encode
/// (kVariablePartStart + tail_index).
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

/// Match the Torque PositionInfo struct as one struct-typed field.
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

    /// ModuleVariableCount is the first slot of the variable tail (data[0]).
    pub const kModuleVariableCountOffset: i32 = 24;

    /// Derived from the C++ layout so adding/removing a TaggedMember<Smi>
    /// header field keeps this in sync automatically.
    pub const kFixedTaggedHeaderSlotCount: i32 = 4;

    /// Returns the size in bytes for a ScopeInfo with |length| variable-part
    /// (tail) slots. |length| is the count returned by length(). Defined
    /// out-of-line because it depends on OFFSET_OF_DATA_START(ScopeInfo).
    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 { Self::OffsetOfElementAt(length) }

    /// Conversions between offset (bytes from the beginning of the object)
    /// and index (0-based position in the variable-part tail). Defined
    /// out-of-line below the class because they depend on
    /// OFFSET_OF_DATA_START(ScopeInfo).
    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        Self::OffsetOfDataStart_ScopeInfo().wrapping_add(index.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn ConvertOffsetToIndex(offset: i32) -> i32 {
        let index = offset.wrapping_sub(Self::OffsetOfDataStart_ScopeInfo()) / kTaggedSize;
        index
    }
}
