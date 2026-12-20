// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h

use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{WrappedIterator_0165, WrappedIterator_ec79};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::__hash_iterator_e3ed;
use crate::lib::__tree::{__Cr_op_ne_T_T_76893, __tree_const_iterator_6317, __tree_node_Handle_SourceTextModule_void_ptr};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_0776, pair_1640, pair_5b45};
use crate::lib::forward_list::{__forward_list_iterator, __forward_list_node, forward_list_3a85, forward_list_7333, op_ne};
use crate::lib::set::set_bdbb;
use crate::lib::stack::stack_f0ba;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_Handle_Module_0548, unordered_map_Handle_String__9318,
};
use crate::lib::unordered_set::{unordered_set_Handle_Module_a8af, unordered_set_Handle_String__a37c};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::base::bit_field::{BitField_i32_0_2, BitField_u32_2_29, base_kShift_185f4, base_kShift_e82a8};
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_a50cb, base_CmpEQImpl_Tagged_Object_ref_T_424_fe81d, base_CmpNEImpl_T_T_425_301d5,
};
use crate::src::base::macros::Use;
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, ReleaseStoreTag, allocation_type, kAcquireLoad, kReleaseStore,
};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector_JSGeneratorObject_4, DirectHandleVector, DirectHandle_InState_Module_2,
    DirectHandle_InState_Module_4, DirectHandle_InState_SourceTextModule_1, DirectHandle_InState_SourceTextModule_2,
    DirectHandle_InState_SourceTextModule_4, DirectHandle_InState_SourceTextModule_5,
    DirectHandle_InState_SourceTextModule_6, DirectHandle_InState_SourceTextModule_7, Handle,
    Handle_InState_SourceTextModule_1, Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_3,
    Handle_InState_SourceTextModule_4, Handle_InState_SourceTextModule_5, Handle_InState_SourceTextModule_6,
    Handle_Union_JSObject_TheHole, handle_Object, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    CheckedCast_383a, CheckedCast_96ac, CheckedCast_Handle_SourceTextModule, CheckedCast_JSFunction_398e,
    CheckedCast_Module_Object_Tagged, CheckedCast_c281, CheckedCast_c651, TryCast_SourceTextModule_Module_Handle,
    TryCast_ae07, internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::StackTraceInfo;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsCell, IsSourceTextModule_Tagged_HeapObject};
use crate::src::objects::hole::{TerminationException, TheHole};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{
    JSModuleNamespace, Module, ModuleHandleEqual, ModuleHandleHash, Module_InState_Module_3_6_7,
    Module_InState_SourceTextModule_1_2, Module_InState_SourceTextModule_1_2_3_5_6_7,
    Module_InState_SourceTextModule_2_3_4_5_6_7, Module_InState_SourceTextModule_3_4,
    Module_InState_SourceTextModule_3_6, Module_InState_SourceTextModule_4_5, Module_InState_SourceTextModule_5_4_6,
    Module_InState_SourceTextModule_5_6, Module_Status, Module_UserResolveCallbacks, UnorderedModuleSet,
    internal_Module_InState_25c13,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{
    IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_JSObject_TheHole, Tagged_Union_JSPromise_Undefined,
    Tagged_Union_SourceTextModule_TheHole, Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_9752, TaggedMember_ArrayList, TaggedMember_FixedArray, TaggedMember_Smi,
    TaggedMember_String_, TaggedMember_Union_SourceTextModule_TheHole, TaggedMember_Union_String__Undefined,
    TaggedMember_Union_TheHole_JSObject,
};
use crate::src::objects::union::{Union_1fd9, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneSet_8e61, ZoneStack, ZoneVector};

impl ModuleRequest {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        specifier: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        phase: ModuleImportPhase,
        import_attributes: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        position: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).module_request_map());
        TaggedMember_String_::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).specifier_,
            witness,
            specifier,
        );
        TaggedMember_FixedArray::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).import_attributes_,
            witness,
            import_attributes,
        );
        SmiBitFieldMember::<ModuleRequest_Flags>::internal_ctor_Flags_e42e9(
            &raw mut (*this).flags_,
            ModuleRequest_Flags::new().with_phase(phase).with_position(position as u32),
        );
    }

    #[inline]
    pub unsafe fn specifier(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).specifier_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn import_attributes(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).import_attributes_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> ModuleRequest_Flags { (*this).flags_.internal_load_const_185cb() }
}

impl SourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        export_name: Tagged_Union_String__Undefined,
        local_name: Tagged_Union_String__Undefined,
        import_name: Tagged_Union_String__Undefined,
        module_request: i32,
        cell_index: i32,
        beg_pos: i32,
        end_pos: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).module_info_entry_map());
        TaggedMember_Union_String__Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).export_name_,
            witness,
            export_name,
        );
        TaggedMember_Union_String__Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).local_name_,
            witness,
            local_name,
        );
        TaggedMember_Union_String__Undefined::internal_ctor_AllocationWitness_ref_T_e5ded(
            &raw mut (*this).import_name_,
            witness,
            import_name,
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).module_request_,
            Smi::FromInt(module_request),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).cell_index_, Smi::FromInt(cell_index));
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).beg_pos_, Smi::FromInt(beg_pos));
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).end_pos_, Smi::FromInt(end_pos));
    }

    #[inline]
    pub unsafe fn export_name(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).export_name_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn import_name(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).import_name_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn module_request(this: *const Self) -> i32 {
        (*this).module_request_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn cell_index(this: *const Self) -> i32 { (*this).cell_index_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn beg_pos(this: *const Self) -> i32 { (*this).beg_pos_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos_.internal_load_const_f32e3().value() }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn code(this: *const Self) -> internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject> {
        (*this).code_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_code(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_1fd9, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_9752::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).code_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).regular_exports_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_regular_exports(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).regular_exports_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).regular_imports_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_regular_imports(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).regular_imports_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn requested_modules(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).requested_modules_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_requested_modules(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).requested_modules_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn import_meta(this: *const Self, tag: AcquireLoadTag) -> Tagged_Union_TheHole_JSObject {
        TaggedMember_Union_TheHole_JSObject::internal_Acquire_Load_const_f16c1(&raw const (*this).import_meta_)
    }

    #[inline]
    pub unsafe fn set_import_meta(
        this: *mut Self,
        value: Tagged_Union_TheHole_JSObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_TheHole_JSObject::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
            &raw mut (*this).import_meta_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [[CycleRoot]]: the root of this module's strongly connected component, set
    /// when the component transitions out of kEvaluating. It stays TheHole if the
    /// component fails synchronously; a module that fails asynchronously keeps
    /// it, and its cycle root fails as well.
    #[inline]
    pub unsafe fn cycle_root(this: *const Self) -> Tagged_Union_SourceTextModule_TheHole {
        (*this).cycle_root_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_cycle_root(
        this: *mut Self,
        value: Tagged_Union_SourceTextModule_TheHole,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_SourceTextModule_TheHole::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).cycle_root_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn async_parent_modules(this: *const Self) -> internal_Tagged_c3d49<ArrayList, Tagged_HeapObject> {
        (*this).async_parent_modules_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_async_parent_modules(
        this: *mut Self,
        value: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_ArrayList::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).async_parent_modules_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { (*this).dfs_index_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_dfs_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).dfs_index_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 {
        (*this).dfs_ancestor_index_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_dfs_ancestor_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).dfs_ancestor_index_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn pending_async_dependencies(this: *const Self) -> i32 {
        (*this).pending_async_dependencies_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_pending_async_dependencies(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).pending_async_dependencies_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> SourceTextModule_Flags { (*this).flags_.internal_load_const_5a523() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SourceTextModule_Flags) {
        SmiBitFieldMember::<SourceTextModule_Flags>::internal_store_Flags_97500(&raw mut (*this).flags_, value);
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 1> {
    #[inline]
    pub unsafe fn sfi(this: *const Self) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        CheckedCast_c281(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 2> {
    #[inline]
    pub unsafe fn function(this: *const Self) -> internal_Tagged_c3d49<JSFunction, Tagged_HeapObject> {
        CheckedCast_JSFunction_398e(
            SourceTextModule::code(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl Module_InState_SourceTextModule_4_5 {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
        CheckedCast_c651(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn async_function_object(
        this: *const Self,
    ) -> internal_Tagged_c3d49<JSAsyncFunctionObject, Tagged_HeapObject> {
        CheckedCast_383a(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 5> {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> internal_Tagged_c3d49<JSGeneratorObject, Tagged_HeapObject> {
        CheckedCast_c651(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleHash {
    pub _empty: u8,
}

impl StringHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, string: DirectHandle<String_>) -> usize {
        Name::EnsureHash(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleEqual {
    pub _empty: u8,
}

impl StringHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle<String_>, rhs: DirectHandle<String_>) -> bool {
        String_::Equals(lhs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), rhs.internal_op_deref_const_6bcd5())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringSet {
    pub base: unordered_set_Handle_String__a37c,
}

impl UnorderedStringSet {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_set_Handle_String__a37c::ctor_usize_T_T_T(
            this as *mut unordered_set_Handle_String__a37c,
            2,
            &rt::zeroed!(StringHandleHash),
            &rt::zeroed!(StringHandleEqual),
            &ZoneAllocator::<Handle<String_>>::new(zone),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringMap {
    pub base: unordered_map_Handle_String__9318,
}

impl rt::Destroy for UnorderedStringMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedStringMap) { UnorderedStringMap::dtor(this) }
}

impl UnorderedStringMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_Handle_String__9318::__Cr_dtor_c6833(this as *mut unordered_map_Handle_String__9318);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_map_Handle_String__9318::ctor_usize(
            this as *mut unordered_map_Handle_String__9318,
            2,
            rt::zeroed!(StringHandleHash),
            rt::zeroed!(StringHandleEqual),
            ZoneAllocator::<pair_1640>::new(zone),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_ResolveSet {
    pub base: unordered_map_Handle_Module_0548,
    pub zone_: *mut Zone,
}

impl rt::Destroy for Module_ResolveSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut Module_ResolveSet) { Module_ResolveSet::dtor(this) }
}

impl Module_ResolveSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_Handle_Module_0548::__Cr_dtor_c6833(this as *mut unordered_map_Handle_Module_0548);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_map_Handle_Module_0548::ctor_usize(
            this as *mut unordered_map_Handle_Module_0548,
            2,
            rt::zeroed!(ModuleHandleHash),
            rt::zeroed!(ModuleHandleEqual),
            ZoneAllocator::<pair_0776>::new(zone),
        );
        (*this).zone_ = zone;
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncEvaluationOrdinalCompare {
    pub _empty: u8,
}

impl SourceTextModule_AsyncEvaluationOrdinalCompare {
    #[inline]
    pub unsafe fn call(self, lhs: DirectHandle<SourceTextModule>, rhs: DirectHandle<SourceTextModule>) -> bool {
        SourceTextModule::async_evaluation_ordinal(lhs.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            < SourceTextModule::async_evaluation_ordinal(rhs.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }
}

impl SourceTextModule {
    pub unsafe fn GetSharedFunctionInfo(
        this: *const Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        match Module::status(this as *const Module) {
            Module::kUnlinked | Module::kPreLinking => {
                return internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, SharedFunctionInfo>(
                    Self::code(this),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            Module::kLinking => {
                return JSFunction::shared(
                    internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, JSFunction>(
                        Self::code(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                );
            }
            Module::kLinked | Module::kEvaluating | Module::kEvaluatingAsync | Module::kEvaluated => {
                return JSFunction::shared(
                    JSGeneratorObject::function(
                        internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, JSGeneratorObject>(
                            Self::code(this),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                );
            }
            Module::kEvaluatedError => {
                return internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, SharedFunctionInfo>(
                    Self::code(this),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetScript(this: *const Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(Self::GetSharedFunctionInfo(this).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ExportIndex(cell_index: i32) -> i32 { cell_index.wrapping_sub(1) }

    pub unsafe fn ImportIndex(cell_index: i32) -> i32 { cell_index.wrapping_neg().wrapping_sub(1) }

    pub unsafe fn CreateIndirectExport(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        name: DirectHandle<String_>,
        entry: DirectHandle<SourceTextModuleInfoEntry>,
    ) {
        let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            isolate,
            exports,
            DirectHandle::<Object>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<SourceTextModuleInfoEntry>(entry),
        );
        internal_Module_InState_25c13::<Self, 1>::internal_set_exports_Tagged_ObjectHashTable_WriteBarrierMode_1e278(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Helpers for Instantiate and Evaluate.
    pub unsafe fn CreateExport(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        cell_index: i32,
        names: DirectHandle<FixedArray>,
    ) {
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(Factory::NewCell(Isolate::factory(isolate)));
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            Self::regular_exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::ExportIndex(cell_index) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(cell.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        for i in 0..names_len {
            let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
                isolate,
                exports,
                DirectHandle::<Object>::new_T_669::<String_>(name),
                DirectHandle::<Object>::new_T_669::<Cell>(cell),
            );
        }
        internal_Module_InState_25c13::<Self, 1>::internal_set_exports_Tagged_ObjectHashTable_WriteBarrierMode_1e278(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetCell(this: *mut Self, cell_index: i32) -> internal_Tagged_c3d49<Cell, Tagged_HeapObject> {
        let mut cell = Tagged_Object::new();
        match SourceTextModuleDescriptor::GetCellIndexKind(cell_index) {
            SourceTextModuleDescriptor::kImport => {
                cell = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::regular_imports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    Self::ImportIndex(cell_index) as u32,
                );
            }
            SourceTextModuleDescriptor::kExport => {
                cell = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    Self::ExportIndex(cell_index) as u32,
                );
            }
            SourceTextModuleDescriptor::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(cell, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn LoadVariable(isolate: *mut Isolate, module: DirectHandle<Self>, cell_index: i32) -> Handle<Object> {
        let value = Cell::value(
            Self::GetCell(module.op_arrow().internal_op_arrow_const_e867b().op_arrow(), cell_index).op_arrow(),
        );
        handle_Object(value, isolate)
    }

    pub unsafe fn StoreVariable(module: DirectHandle<Self>, cell_index: i32, value: DirectHandle<Object>) {
        Cell::set_value(
            Self::GetCell(module.op_arrow().internal_op_arrow_const_e867b().op_arrow(), cell_index).op_arrow(),
            value.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: Handle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
        module_specifier: DirectHandle<String_>,
        export_name: Handle<String_>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle<Cell> {
        let object = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                Module::exports(module.internal_op_arrow_const_e867b().op_arrow() as *const Module).op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(export_name),
            ),
            isolate,
        );
        if IsCell(object.internal_op_deref_const_2e33d()) {
            // Already resolved (e.g. because it's a local export).
            return MaybeHandle::<Cell>::new_T_39::<Cell>(internal_Cast_T_SourceLocation_520_d4b93::<Object, Cell>(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        // Check for cycle before recursing.
        // Attempt insertion with a null string set.
        let result = unordered_map_Handle_Module_0548::insert_pair_0776_ref(
            resolve_set as *mut unordered_map_Handle_Module_0548,
            &mut pair_0776::new_ead8(module, &mut std::ptr::null_mut::<rt::c_void>()),
        );
        let name_set = &raw mut (*result.first.op_arrow()).second;
        if result.second {
            // |module| wasn't in the map previously, so allocate a new name set.
            let zone = Module_ResolveSet::zone(resolve_set);
            *name_set = Zone::New_UnorderedStringSet(zone, zone);
        } else if unordered_set_Handle_String__a37c::count_Handle_String__ref(
            *name_set as *const unordered_set_Handle_String__a37c,
            &raw const export_name,
        ) != 0
        {
            // Cycle detected.
            if must_resolve {
                Isolate::ThrowAt(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_Handle_String__cee4(
                        Isolate::factory(isolate),
                        message_template::kCyclicModuleDependency,
                        export_name,
                        module_specifier,
                    )),
                    &raw mut loc,
                );
                return MaybeHandle::<Cell>::new();
            }
            return MaybeHandle::<Cell>::new();
        }
        unordered_set_Handle_String__a37c::__Cr_insert_Handle_String__ref_f70d1(
            *name_set as *mut unordered_set_Handle_String__a37c,
            &raw const export_name,
        );
        if IsTheHole(object.internal_op_deref_const_2e33d()) {
            return Self::ResolveExportUsingStarExports(
                isolate,
                DirectHandle::<Module_InState_SourceTextModule_1_2_3_5_6_7>::internal_new_T_674_f08ef(module),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            );
        }
        let linking_module = CheckedCast_96ac(module, SourceLocation::CurrentIfDebug());
        // Not yet resolved indirect export.
        let entry = internal_Cast_T_SourceLocation_520_d4b93::<Object, SourceTextModuleInfoEntry>(
            object,
            SourceLocation::CurrentIfDebug(),
        );
        let import_name: MaybeHandle<String_> = if IsUndefined_Tagged_HeapObject(
            SourceTextModuleInfoEntry::import_name(entry.internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            MaybeHandle::<String_>::new()
        } else {
            MaybeHandle::<String_>::new_T_39::<String_>(internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    SourceTextModuleInfoEntry::import_name(entry.internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ))
        };
        let script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
            Self::GetScript(linking_module.internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        rt::local!(new_loc, MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(
            new_loc,
            script,
            SourceTextModuleInfoEntry::beg_pos(entry.internal_op_arrow_const_e867b().op_arrow()),
            SourceTextModuleInfoEntry::end_pos(entry.internal_op_arrow_const_e867b().op_arrow()),
        );
        let mut cell = Handle::<Cell>::new();
        if !Self::ResolveImport(
            isolate,
            DirectHandle::<Module_InState_SourceTextModule_1_2_3_5_6_7>::internal_new_T_674_84c5b::<
                Module_InState_SourceTextModule_1_2,
            >(linking_module),
            import_name,
            SourceTextModuleInfoEntry::module_request(entry.internal_op_arrow_const_e867b().op_arrow()),
            *new_loc,
            must_resolve,
            resolve_set,
        )
        .internal_ToHandle_T_const_64_1503d(&raw mut cell)
        {
            return MaybeHandle::<Cell>::new();
        }
        // The export table may have changed but the entry in question should be
        // unchanged.
        let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Module::exports(linking_module.internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            isolate,
            exports,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(export_name),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Cell>(cell),
        );
        Module_InState_SourceTextModule_1_2::set_exports(
            linking_module.internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeHandle::<Cell>::new_T_39::<Cell>(cell)
    }

    pub unsafe fn ResolveImport(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
        maybe_name: MaybeHandle<String_>,
        module_request_index: i32,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle<Cell> {
        let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    SourceTextModuleInfo::module_requests(
                        Self::info(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                            .op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    module_request_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let phase = ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        match phase {
            module_import_phase::kSource => {
                // https://tc39.es/proposal-source-phase-imports/#sec-source-text-module-record-initialize-environment
                // InitializeEnvironment
                // 7.c. Else if in.[[ImportName]] is source, then
                // 7.c.i. Let moduleSourceObject be ? importedModule.GetModuleSource().
                // 7.c.ii. Perform ! env.CreateImmutableBinding(in.[[LocalName]], true).
                // 7.c.iii. Perform ! env.InitializeBinding(in.[[LocalName]],
                //          moduleSourceObject).
                let cell = Factory::NewCell(Isolate::factory(isolate));
                Cell::set_value(
                    cell.internal_op_arrow_const_e867b().op_arrow(),
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        Self::requested_modules(
                            module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self
                        )
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        module_request_index as u32,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                MaybeHandle::<Cell>::new_T_39::<Cell>(cell)
            }
            module_import_phase::kDefer | module_import_phase::kEvaluation => {
                let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                    CheckedCast_Module_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            Self::requested_modules(
                                module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self
                            )
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            module_request_index as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let module_specifier = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, String_>(
                        ModuleRequest::specifier(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let mut name = Handle::<String_>::new();
                if maybe_name.internal_ToHandle_T_const_64_1503d(&raw mut name) {
                    let result = Module::ResolveExport(
                        isolate,
                        requested_module,
                        module_specifier,
                        name,
                        loc,
                        must_resolve,
                        resolve_set,
                    );
                    result
                } else {
                    // This is to resolve an indirect include of the * as namespace.
                    // b. If in.[[ImportName]] is namespace-object, then
                    //   i. Let namespace be GetModuleNamespace(importedModule,
                    //   in.[[ModuleRequest]].[[Phase]]).
                    MaybeHandle::<Cell>::new_T_39::<Cell>(Module::GetModuleNamespaceCell(
                        isolate,
                        requested_module,
                        phase,
                    ))
                }
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ResolveExportUsingStarExports(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
        module_specifier: DirectHandle<String_>,
        export_name: Handle<String_>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle<Cell> {
        if !String_::Equals(
            export_name.internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).default_string(),
            ),
        ) {
            // Go through all star exports looking for the given name.  If multiple star
            // exports provide the name, make sure they all map it to the same cell.
            let mut unique_cell = Handle::<Cell>::new();
            let special_exports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                SourceTextModuleInfo::special_exports(
                    Self::info(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self).op_arrow(),
                ),
                isolate,
            );
            let special_exports_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                ));
            for i in 0..special_exports_len {
                let entry = DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                if !IsUndefined_Tagged_HeapObject(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base,
                ) {
                    // Indirect export.
                    continue;
                }
                let script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
                    Self::GetScript(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self),
                    isolate,
                );
                rt::local!(new_loc, MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(
                    new_loc,
                    script,
                    SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceTextModuleInfoEntry::end_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                );
                let mut cell = Handle::<Cell>::new();
                if Self::ResolveImport(
                    isolate,
                    module,
                    MaybeHandle::<String_>::new_T_39::<String_>(export_name),
                    SourceTextModuleInfoEntry::module_request(
                        entry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    *new_loc,
                    false,
                    resolve_set,
                )
                .internal_ToHandle_T_const_64_1503d(&raw mut cell)
                {
                    if unique_cell.base.is_null() {
                        unique_cell = cell;
                    }
                    if unique_cell
                        .internal_op_deref_const_a21ff()
                        .base
                        .base
                        .op_ne::<1>(cell.internal_op_deref_const_a21ff().base.base)
                    {
                        Isolate::ThrowAt(
                            isolate,
                            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_cd22(
                                Isolate::factory(isolate),
                                message_template::kAmbiguousExport,
                                module_specifier,
                                export_name,
                            )),
                            &raw mut loc,
                        );
                        return MaybeHandle::<Cell>::new();
                    }
                } else if Isolate::has_exception(isolate) {
                    return MaybeHandle::<Cell>::new();
                }
            }
            if !unique_cell.base.is_null() {
                // Found a unique star export for this name.
                let mut linking_module = DirectHandle::<Module_InState_SourceTextModule_1_2>::new();
                if TryCast_ae07(module, &raw mut linking_module) {
                    let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
                        Module::exports(
                            linking_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module
                        ),
                        isolate,
                    );
                    exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
                        isolate,
                        exports,
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(export_name),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Cell>(unique_cell),
                    );
                    Module_InState_SourceTextModule_1_2::set_exports(
                        linking_module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        exports.internal_op_deref_const_a21ff(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                return MaybeHandle::<Cell>::new_T_39::<Cell>(unique_cell);
            }
        }
        // Unresolvable.
        if must_resolve {
            Isolate::ThrowAt(
                isolate,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_cd22(
                    Isolate::factory(isolate),
                    message_template::kUnresolvableExport,
                    module_specifier,
                    export_name,
                )),
                &raw mut loc,
            );
            return MaybeHandle::<Cell>::new();
        }
        MaybeHandle::<Cell>::new()
    }

    pub unsafe fn PrepareInstantiate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        context: Local<Context>,
        callbacks: *const Module_UserResolveCallbacks,
    ) -> bool {
        // One of the callbacks must be set, otherwise we cannot resolve.
        // Obtain requested modules.
        let module_info = DirectHandle::<SourceTextModuleInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::info(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::module_requests(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::requested_modules(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        let module_requests_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..module_requests_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let specifier = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                ModuleRequest::specifier(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let import_attributes = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                ModuleRequest::import_attributes(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            match ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                module_import_phase::kDefer | module_import_phase::kEvaluation => {
                    let mut api_requested_module = Local::<crate::include::v8_script::Module>::new();
                    if !(*callbacks).module_callback().read_unaligned().is_none() {
                        if !MaybeLocal::<crate::include::v8_script::Module>::v8_ToLocal_T_const_756_2b9e9(
                            &rt::known((*callbacks).module_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier)),
                                rt::same_bytes(Utils::FixedArrayToLocal(import_attributes)),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                    DirectHandle::<Module>::new_T_669::<internal_Module_InState_25c13<Self, 1>>(module),
                                )),
                            ),
                            &raw mut api_requested_module,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<crate::include::v8_script::Module>::v8_ToLocal_T_const_756_2b9e9(
                        &rt::known((*callbacks).module_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::ToLocal_DirectHandle_Module(DirectHandle::<Module>::new_T_669::<
                                internal_Module_InState_25c13<Self, 1>,
                            >(module))),
                        ),
                        &raw mut api_requested_module,
                    ) {
                        return false;
                    }
                    let requested_module = Utils::OpenDirectHandle_Module_ptr(
                        Local::<crate::include::v8_script::Module>::op_deref(&raw const api_requested_module),
                        false,
                    );
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            requested_module.internal_op_deref_const_6bcd5().base.base,
                        ),
                        kDefaultMode,
                    );
                }
                module_import_phase::kSource => {
                    let mut api_requested_module_source = Local::<crate::include::v8_object::Object>::new();
                    if !(*callbacks).source_callback().read_unaligned().is_none() {
                        if !MaybeLocal::<crate::include::v8_object::Object>::v8_ToLocal_T_const_756_2b9e9(
                            &rt::known((*callbacks).source_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier)),
                                rt::same_bytes(Utils::FixedArrayToLocal(import_attributes)),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                    DirectHandle::<Module>::new_T_669::<internal_Module_InState_25c13<Self, 1>>(module),
                                )),
                            ),
                            &raw mut api_requested_module_source,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<crate::include::v8_object::Object>::v8_ToLocal_T_const_756_2b9e9(
                        &rt::known((*callbacks).source_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::ToLocal_DirectHandle_Module(DirectHandle::<Module>::new_T_669::<
                                internal_Module_InState_25c13<Self, 1>,
                            >(module))),
                        ),
                        &raw mut api_requested_module_source,
                    ) {
                        return false;
                    }
                    let requested_module_source = Utils::OpenDirectHandle_Object_ptr(
                        Local::<crate::include::v8_object::Object>::op_deref(&raw const api_requested_module_source),
                        false,
                    );
                    TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            requested_module_source.internal_op_deref_const_6bcd5().base.base,
                        ),
                        kDefaultMode,
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Recurse.
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kSource
            {
                continue;
            }
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Module>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !Module::PrepareInstantiate(isolate, requested_module, context, callbacks) {
                return false;
            }
        }
        // Set up local exports.
        // TODO(neis): Create regular_exports array here instead of in factory method?
        let mut i: u32 = 0;
        let n =
            SourceTextModuleInfo::RegularExportCount(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        while i < n {
            let cell_index = SourceTextModuleInfo::RegularExportCellIndex(
                module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i as i32,
            );
            let export_names = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                SourceTextModuleInfo::RegularExportExportNames(
                    module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i as i32,
                ),
                isolate,
            );
            Self::CreateExport(isolate, module, cell_index, export_names);
            i = i.wrapping_add(1);
        }
        // Partially set up indirect exports.
        // For each indirect export, we create the appropriate slot in the export
        // table and store its SourceTextModuleInfoEntry there.  When we later find
        // the correct Cell in the module that actually provides the value, we replace
        // the SourceTextModuleInfoEntry by that Cell (see ResolveExport).
        let special_exports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::special_exports(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let special_exports_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let export_name = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .base,
                ),
                isolate,
            );
            if IsUndefined(export_name.internal_op_deref_const_1a7e3()) {
                // Star export.
                continue;
            }
            Self::CreateIndirectExport(
                isolate,
                module,
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                    export_name,
                    SourceLocation::CurrentIfDebug(),
                ),
                entry,
            );
        }
        true
    }

    /// Atomic state transitions:
    pub unsafe fn TransitionToLinking(
        isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_1,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
        dfs_index: *mut u32,
    ) -> Handle_InState_SourceTextModule_2 {
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            internal_Module_InState_25c13::<Self, 1>::sfi(module.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let function: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                shared,
                DirectHandle::<crate::src::objects::contexts::Context>::internal_new_T_674_84c5b::<NativeContext>(
                    Isolate::native_context(isolate),
                ),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        Self::set_code(
            module.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            internal_Tagged_351e1::<Union_1fd9, Tagged_HeapObject>::internal_new_T_674_418ab::<JSFunction>(
                function.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let linking = Module::internal_TransitionStatus_T_221_8309b::<Self, 1, 2>(module);
        Self::set_dfs_index(linking.internal_op_arrow_const_e867b().op_arrow() as *mut Self, *dfs_index as i32);
        Self::set_dfs_ancestor_index(
            linking.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            *dfs_index as i32,
        );
        *dfs_index = (*dfs_index).wrapping_add(1);
        forward_list_7333::push_front(stack as *mut forward_list_7333, &raw const linking);
        linking
    }

    pub unsafe fn RunInitializationCode(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_2,
    ) -> MaybeDirectHandle<JSGeneratorObject> {
        let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Module_InState_25c13::<Self, 2>::function(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::scope_info(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        );
        let context = Factory::NewModuleContext(
            Isolate::factory(isolate),
            DirectHandle::<Self>::new_T_669::<internal_Module_InState_25c13<Self, 2>>(module),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            scope_info,
        );
        JSFunction::set_context(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            context.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let maybe_generator = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(function),
            receiver,
            base_Vector_d161b::<DirectHandle<Object>>::new(),
        ));
        let mut generator = DirectHandle::<Object>::new();
        if !maybe_generator.internal_ToHandle_T_const_282_87837(&raw mut generator) {
            return MaybeDirectHandle::<JSGeneratorObject>::new();
        }
        MaybeDirectHandle::<JSGeneratorObject>::new_T_259::<JSGeneratorObject>(
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSGeneratorObject>(
                generator,
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking and
    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn TransitionComponent_4_Lambda(
        module: DirectHandle_InState_SourceTextModule_4,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_4>,
        trace_status: Module_Status,
        transition_ancestor: *mut SourceTextModule_TransitionComponentAfterEvaluation_Lambda,
    ) {
        // Below, N/M means step N in InnerModuleLinking and step M in
        // InnerModuleEvaluation.

        // 11/14. Assert: module occurs exactly once in stack.
        // 12/15. Assert: module.[[DFSAncestorIndex]] ≤ module.[[DFSIndex]].
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if internal_Module_InState_25c13::<Self, 4>::dfs_ancestor_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) == internal_Module_InState_25c13::<Self, 4>::dfs_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *forward_list_3a85::front(stack as *mut forward_list_3a85);
                // ii. Remove the last element of stack.
                forward_list_3a85::pop_front(stack as *mut forward_list_3a85);
                // iii. Assert: requiredModule is a Cyclic Module Record.
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor
                    .internal_op_deref_const_a21ff()
                    .base
                    .base
                    .op_eq::<1>(module.internal_op_deref_const_6bcd5().base.base);
                SourceTextModule_TransitionComponentAfterEvaluation_Lambda::call(transition_ancestor, ancestor);
                if done {
                    break;
                }
            }
        }
    }

    pub unsafe fn TransitionComponent_2_Lambda(
        module: DirectHandle_InState_SourceTextModule_2,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
        trace_status: Module_Status,
        transition_ancestor: *mut SourceTextModule_TransitionComponentToLinked_Lambda,
    ) {
        // Below, N/M means step N in InnerModuleLinking and step M in
        // InnerModuleEvaluation.

        // 11/14. Assert: module occurs exactly once in stack.
        // 12/15. Assert: module.[[DFSAncestorIndex]] ≤ module.[[DFSIndex]].
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if internal_Module_InState_25c13::<Self, 2>::dfs_ancestor_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) == internal_Module_InState_25c13::<Self, 2>::dfs_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *forward_list_7333::front(stack as *mut forward_list_7333);
                // ii. Remove the last element of stack.
                forward_list_7333::pop_front(stack as *mut forward_list_7333);
                // iii. Assert: requiredModule is a Cyclic Module Record.
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor
                    .internal_op_deref_const_a21ff()
                    .base
                    .base
                    .op_eq::<1>(module.internal_op_deref_const_6bcd5().base.base);
                SourceTextModule_TransitionComponentToLinked_Lambda::call(transition_ancestor, ancestor);
                if done {
                    break;
                }
            }
        }
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking
    pub unsafe fn TransitionComponentToLinked(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_2,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
    ) -> bool {
        // In the spec, InnerModuleLinking step 10 performs
        // ? module.InitializeEnvironment() for every module in the strongly
        // connected component (SCC) before the SCC root reaches the infallible
        // status-transition loop at step 13, ensuring that all modules in an SCC
        // transition to ~linked~ atomically and that on abrupt completion every
        // module on stack still has [[Status]] == ~linking~ (Link step 4.a.i,
        // https://tc39.es/ecma262/#sec-moduledeclarationlinking).
        //
        // V8 splits InitializeEnvironment() into two parts: static import and
        // indirect-export resolution runs at the step-10 position in
        // FinishInstantiate, while environment and namespace instantiation
        // (RunInitializationCode) is deferred until all imports and indirect
        // exports across the SCC have been resolved. Because
        // RunInitializationCode can fail (e.g. stack overflow or termination), it
        // must complete for every module in the SCC before any module in the SCC
        // transitions to kLinked below.
        rt::local!(generators, DirectHandleSmallVector_JSGeneratorObject_4);
        DirectHandleSmallVector_JSGeneratorObject_4::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(generators, isolate);
        let _generators = rt::guard(generators);
        if internal_Module_InState_25c13::<Self, 2>::dfs_ancestor_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) == internal_Module_InState_25c13::<Self, 2>::dfs_index(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ) {
            let mut found = false;
            let mut begin_1 = forward_list_7333::__Cr_begin_003cd(stack as *mut forward_list_7333);
            let end_1 = forward_list_7333::end(stack as *mut forward_list_7333);
            while op_ne::<Handle_InState_SourceTextModule_2>(begin_1, end_1) {
                let required_module =
                    DirectHandle_InState_SourceTextModule_2::internal_new_T_674_f08ef(*__forward_list_iterator::<
                        *mut __forward_list_node<Handle_InState_SourceTextModule_2>,
                    >::op_deref(
                        &raw const begin_1
                    ));
                let mut generator = DirectHandle::<JSGeneratorObject>::new();
                if !Self::RunInitializationCode(isolate, required_module)
                    .internal_ToHandle_T_const_282_87837(&raw mut generator)
                {
                    return false;
                }
                DirectHandleSmallVector_JSGeneratorObject_4::push_back(generators, generator);
                if required_module
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(module.internal_op_deref_const_6bcd5().base.base)
                {
                    found = true;
                    break;
                }
                __forward_list_iterator::<*mut __forward_list_node<Handle_InState_SourceTextModule_2>>::op_inc(
                    &raw mut begin_1,
                );
            }
            rt::check!(found, V8_Fatal, c"found");
        }
        let mut gen_it = DirectHandleSmallVector_JSGeneratorObject_4::begin(generators);
        Self::TransitionComponent_2_Lambda(
            module,
            stack,
            Module::kLinked,
            &mut SourceTextModule_TransitionComponentToLinked_Lambda { gen_it: &raw mut gen_it },
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_TransitionComponentToLinked_Lambda {
    pub gen_it: *mut WrappedIterator_ec79,
}

impl SourceTextModule_TransitionComponentToLinked_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ancestor: Handle_InState_SourceTextModule_2) {
        // iv. Set requiredModule.[[Status]] to LINKED.
        SourceTextModule::set_code(
            ancestor.internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
            internal_Tagged_351e1::<Union_1fd9, Tagged_HeapObject>::internal_new_T_674_418ab::<JSGeneratorObject>(
                (*WrappedIterator_ec79::op_post_inc((*this).gen_it, 0).internal_op_deref_const_421d1())
                    .internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Module::internal_TransitionStatus_T_221_8309b::<SourceTextModule, 2, 3>(ancestor);
    }
}

impl SourceTextModule {
    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn TransitionComponentAfterEvaluation(
        mut module: DirectHandle_InState_SourceTextModule_4,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_4>,
    ) {
        Self::TransitionComponent_4_Lambda(
            module,
            stack,
            Module::kEvaluated,
            &mut SourceTextModule_TransitionComponentAfterEvaluation_Lambda { module: &raw mut module },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_TransitionComponentAfterEvaluation_Lambda {
    pub module: *mut DirectHandle_InState_SourceTextModule_4,
}

impl SourceTextModule_TransitionComponentAfterEvaluation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ancestor: Handle_InState_SourceTextModule_4) {
        // iv. Assert: requiredModule.[[AsyncEvaluationOrder]] is either an
        //     integer or unset.
        // viii. Assert: requiredModule.[[CycleRoot]] is empty.
        // ix. Set requiredModule.[[CycleRoot]] to module.
        SourceTextModule::set_cycle_root(
            ancestor.internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
            Tagged_Union_SourceTextModule_TheHole::internal_new_T_674_418ab::<
                internal_Module_InState_25c13<SourceTextModule, 4>,
            >((*(*this).module).internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        // v. If requiredModule.[[AsyncEvaluation]] is false, set
        //    requiredModule.[[Status]] to EVALUATED.
        // vi. Else, set requiredModule.[[Status]] to EVALUATING-ASYNC.
        if SourceTextModule::HasAsyncEvaluationOrdinal(
            ancestor.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
        ) {
            Module::internal_TransitionStatus_T_221_8309b::<SourceTextModule, 4, 5>(ancestor);
        } else {
            Module::internal_TransitionStatus_T_221_8309b::<SourceTextModule, 4, 6>(ancestor);
        }
    }
}

impl SourceTextModule {
    pub unsafe fn FinishInstantiate(
        isolate: *mut Isolate,
        pre_linking_module: Handle_InState_SourceTextModule_1,
        stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
        dfs_index: *mut u32,
        zone: *mut Zone,
        depth: u32,
        max_depth: *mut u32,
    ) -> bool {
        // Instantiate SharedFunctionInfo and mark module as instantiating for
        // the recursion.
        let mut module = Self::TransitionToLinking(isolate, pre_linking_module, stack, dfs_index);
        // Recurse.
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::module_requests(
                Self::info(module.internal_op_arrow_const_e867b().op_arrow() as *const Self).op_arrow(),
            ),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::requested_modules(module.internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kSource
            {
                continue;
            }
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !Module::FinishInstantiate(
                isolate,
                requested_module,
                stack,
                dfs_index,
                zone,
                depth.wrapping_add(1),
                max_depth,
            ) {
                return false;
            }
            Module::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_0f9e8(
                requested_module,
                &mut SourceTextModule_FinishInstantiate_Lambda_737 { module: &raw mut module },
                &mut SourceTextModule_FinishInstantiate_Lambda_742 { _empty: 0 },
            );
        }
        let script = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
            Self::GetScript(module.internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        let module_info = DirectHandle::<SourceTextModuleInfo>::internal_new_T_Isolate_ptr_439a9(
            Self::info(module.internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        // Resolve imports (InitializeEnvironment step 7) and indirect exports
        // (InitializeEnvironment step 1).
        //
        // Note: Environment and namespace creation (InitializeEnvironment steps 5-6
        // and 7.b-26) is performed by RunInitializationCode in
        // TransitionComponentToLinked once all imports and indirect exports in the
        // strongly connected component are resolved.
        let regular_imports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::regular_imports(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let regular_imports_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                regular_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..regular_imports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        regular_imports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    SourceTextModuleInfoEntry::import_name(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            rt::local!(loc, MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(
                loc,
                script,
                SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceTextModuleInfoEntry::end_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::local!(resolve_set, Module_ResolveSet);
            Module_ResolveSet::ctor(resolve_set, zone);
            let _resolve_set = rt::guard(resolve_set);
            let mut cell = DirectHandle::<Cell>::new();
            if !Self::ResolveImport(
                isolate,
                DirectHandle::<Module_InState_SourceTextModule_1_2_3_5_6_7>::internal_new_T_674_84c5b::<
                    internal_Module_InState_25c13<Self, 2>,
                >(module),
                MaybeHandle::<String_>::new_T_39::<String_>(name),
                SourceTextModuleInfoEntry::module_request(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                *loc,
                true,
                resolve_set,
            )
            .internal_ToHandle_T_const_35_257d1(&raw mut cell)
            {
                return false;
            }
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                Self::regular_imports(module.internal_op_arrow_const_e867b().op_arrow() as *const Self).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                Self::ImportIndex(SourceTextModuleInfoEntry::cell_index(
                    entry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(cell.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        // Resolve indirect exports.
        let special_exports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::special_exports(module_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let special_exports_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .base
                        .base,
                ),
                isolate,
            );
            if IsUndefined(name.internal_op_deref_const_2e33d()) {
                // Star export.
                continue;
            }
            rt::local!(loc, MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(
                loc,
                script,
                SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceTextModuleInfoEntry::end_pos(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::local!(resolve_set, Module_ResolveSet);
            Module_ResolveSet::ctor(resolve_set, zone);
            let _resolve_set_2 = rt::guard(resolve_set);
            if Self::ResolveExport(
                isolate,
                Handle::<Module_InState_SourceTextModule_1_2_3_5_6_7>::new_T_172::<
                    internal_Module_InState_25c13<Self, 2>,
                >(module),
                DirectHandle::<String_>::new(),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(name, SourceLocation::CurrentIfDebug()),
                *loc,
                true,
                resolve_set,
            )
            .base
            .is_null()
            {
                return false;
            }
        }
        Self::TransitionComponentToLinked(
            isolate,
            DirectHandle_InState_SourceTextModule_2::internal_new_T_674_f08ef(module),
            stack,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_FinishInstantiate_Lambda_737 {
    /// SyntheticModules go straight to kLinked so this must be a
    /// SourceTextModule.
    pub module: *mut Handle_InState_SourceTextModule_2,
}

impl SourceTextModule_FinishInstantiate_Lambda_737 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_2) {
        // SyntheticModules go straight to kLinked so this must be a
        // SourceTextModule.
        internal_Module_InState_25c13::<SourceTextModule, 2>::UpdateDfsAncestorIndex(
            (*(*this).module).internal_op_arrow_const_e867b().op_arrow(),
            internal_Cast_T_SourceLocation_520_cef79::<
                internal_Module_InState_25c13<Module, 2>,
                internal_Module_InState_25c13<SourceTextModule, 2>,
            >(m, SourceLocation::CurrentIfDebug()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_FinishInstantiate_Lambda_742 {
    pub _empty: u8,
}

impl SourceTextModule {
    pub unsafe fn FetchStarExports(
        isolate: *mut Isolate,
        module: Handle<Module_InState_SourceTextModule_2_3_4_5_6_7>,
        zone: *mut Zone,
        visited: *mut UnorderedModuleSet,
    ) {
        // Shortcut.
        if Module_InState_SourceTextModule_2_3_4_5_6_7::ExportsFinalized(
            module.internal_op_arrow_const_e867b().op_arrow(),
        ) {
            return;
        }
        let cycle = !unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
            visited as *mut unordered_set_Handle_Module_a8af,
            &mut Handle::<Module>::new_T_172::<Module_InState_SourceTextModule_2_3_4_5_6_7>(module),
        )
        .second;
        if cycle {
            return;
        }
        let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Module::exports(module.internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        rt::local!(more_exports, UnorderedStringMap);
        UnorderedStringMap::ctor(more_exports, zone);
        let _more_exports = rt::guard(more_exports);
        // TODO(neis): Only allocate more_exports if there are star exports.
        // Maybe split special_exports into indirect_exports and star_exports.

        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let special_exports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::special_exports(
                Self::info(module.internal_op_arrow_const_e867b().op_arrow() as *const Self).op_arrow(),
            ),
            isolate,
        );
        let special_exports_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModuleInfoEntry>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        special_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !IsUndefined_Tagged_HeapObject(
                SourceTextModuleInfoEntry::export_name(entry.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .base,
            ) {
                // Indirect export.
                continue;
            }
            // Source phase imports store a JSReceiver (not a Module) in
            // requested_modules. Guard against type confusion if a future change
            // breaks the invariant that star exports only reference evaluation-phase
            // imports.
            let _cmp = base_CmpEQImpl_T_T_424_a50cb(
                ModuleRequest::phase(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            SourceTextModuleInfo::module_requests(
                                Self::info(module.internal_op_arrow_const_e867b().op_arrow() as *const Self).op_arrow(),
                            )
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            SourceTextModuleInfoEntry::module_request(
                                entry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ) as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                module_import_phase::kEvaluation,
            );
            rt::check!(_cmp, V8_Fatal, c"Cast<ModuleRequest>(module->info()->module_requests()->get( entry->module_request())) ->phase() == ModuleImportPhase::kEvaluation");
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        Self::requested_modules(module.internal_op_arrow_const_e867b().op_arrow() as *const Self)
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        SourceTextModuleInfoEntry::module_request(
                            entry.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ) as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Recurse.
            let mut requested_stm = Handle::<Self>::new();
            if TryCast_SourceTextModule_Module_Handle(requested_module, &raw mut requested_stm) {
                Self::FetchStarExports(
                    isolate,
                    CheckedCast_Handle_SourceTextModule::<2, 3, 4>(requested_stm, SourceLocation::CurrentIfDebug()),
                    zone,
                    visited,
                );
            }
            // Collect all of [requested_module]'s exports that must be added to
            // [module]'s exports (i.e. to [exports]).  We record these in
            // [more_exports].  Ambiguities (conflicting exports) are marked by mapping
            // the name to undefined instead of a Cell.
            let requested_exports = DirectHandle::<ObjectHashTable>::internal_new_T_Isolate_ptr_439a9(
                Module::exports(requested_module.internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let mut range_1 = HashTableBase::IterateEntries(
                requested_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
            );
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                'next: {
                    let index = InternalIndex::op_deref(&raw mut begin_1);
                    let mut key = Tagged_Object::new();
                    if !HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<DirectHandle<Object>, { kEntrySize }, { kElementsStartIndex }>(requested_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, roots, index, &raw mut key) {
                        break 'next;
                    }
                    let name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            key,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    if String_::Equals(
                        name.internal_op_arrow_const_e867b().op_arrow(),
                        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_ad19d::<
                            InternalizedString,
                        >(roots.default_string()),
                    ) {
                        break 'next;
                    }
                    if !IsTheHole(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(exports.internal_op_arrow_const_e867b().op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>, DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(name))) {
                        break 'next;
                    }
                    let cell = Handle::<Cell>::internal_new_T_Isolate_ptr_8d6f3(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::ValueAt(
                                requested_exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                                index,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    let insert_result = unordered_map_Handle_String__9318::insert_5e2d(
                        more_exports as *mut unordered_map_Handle_String__9318,
                        &mut __Cr_make_pair_T_T_525_9be21::<Handle<String_>, Handle<Cell>>(name, cell),
                    );
                    if !insert_result.second {
                        let it = insert_result.first;
                        if (*it.op_arrow())
                            .second
                            .internal_op_deref_const_2e33d()
                            .base
                            .op_eq::<1>(cell.internal_op_deref_const_a21ff().base.base)
                            || IsUndefined((*it.op_arrow()).second.internal_op_deref_const_2e33d())
                        {
                            // We already recorded this mapping before, or the name is already
                            // known to be ambiguous.  In either case, there's nothing to do.
                        } else {
                            // Different star exports provide different cells for this name, hence
                            // mark the name as ambiguous.
                            (*it.op_arrow()).second = Handle::<Object>::new_T_172::<Undefined>(
                                FactoryBase::<Factory>::internal_undefined_value_cd139(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            );
                        }
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
        // Copy [more_exports] into [exports].
        let mut begin_2 =
            unordered_map_Handle_String__9318::begin(more_exports as *mut unordered_map_Handle_String__9318);
        let end_2 = unordered_map_Handle_String__9318::end(more_exports as *mut unordered_map_Handle_String__9318);
        while !__Cr_op_eq_T_T_95895::<Handle<String_>, Handle<Object>>(begin_2, end_2) {
            'next: {
                let elem = begin_2.op_deref() as *const pair_1640;
                if IsUndefined((*elem).second.internal_op_deref_const_2e33d()) {
                    // Ambiguous export.
                    break 'next;
                }
                exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
                    isolate,
                    exports,
                    DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>((*elem).first),
                    DirectHandle::<Object>::internal_new_T_674_f08ef((*elem).second),
                );
            }
            __hash_map_iterator::<__hash_iterator_e3ed>::op_inc(&raw mut begin_2);
        }
        Module_InState_SourceTextModule_2_3_4_5_6_7::set_star_exports(
            module.internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GatherAvailableAncestors(
        mut isolate: *mut Isolate,
        zone: *mut Zone,
        start: Handle_InState_SourceTextModule_6,
        mut exec_list: *mut ZoneSet_8e61,
    ) {
        // The spec algorithm is recursive. It is transformed to an equivalent
        // iterative one here.
        let mut worklist = ZoneStack::<Handle<Module_InState_SourceTextModule_5_6>>::new(zone);
        let _worklist = rt::guard(&raw mut worklist);
        stack_f0ba::__Cr_push_T_fe67f::<64>(
            &raw mut worklist.base,
            &mut Handle::<Module_InState_SourceTextModule_5_6>::new_T_172::<internal_Module_InState_25c13<Self, 6>>(
                start,
            ),
        );
        while !stack_f0ba::__Cr_empty_const_c3bf3(&raw const worklist.base) {
            let module = *stack_f0ba::__Cr_top_ce181::<64>(&raw mut worklist.base);
            stack_f0ba::__Cr_pop_ab3a7::<64>(&raw mut worklist.base);
            // 1. For each Cyclic Module Record m of module.[[AsyncParentModules]], do
            let module_count =
                Self::AsyncParentModuleCount(module.internal_op_arrow_const_e867b().op_arrow() as *mut Self);
            let mut i = module_count as i32;
            while {
                let v_1 = i;
                i = v_1.wrapping_sub(1);
                v_1
            } > 0
            {
                let m = Self::GetAsyncParentModule(
                    module.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    isolate,
                    i as u32,
                );
                // a. If execList does not contain m and m.[[EvaluationError]] is empty,
                //    then
                Module::MatchState_Handle_6816(
                    m,
                    &mut SourceTextModule_GatherAvailableAncestors_Lambda_909 { _empty: 0 },
                    &mut SourceTextModule_GatherAvailableAncestors_Lambda_910 {
                        exec_list: &raw mut exec_list,
                        isolate: &raw mut isolate,
                        worklist: &raw mut worklist,
                    },
                );
            }
        }
        // 2. Return UNUSED.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_GatherAvailableAncestors_Lambda_909 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_GatherAvailableAncestors_Lambda_910 {
    pub exec_list: *mut *mut ZoneSet_8e61,
    pub isolate: *mut *mut Isolate,
    pub worklist: *mut ZoneStack<Handle<Module_InState_SourceTextModule_5_6>>,
}

impl SourceTextModule_GatherAvailableAncestors_Lambda_910 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_parent: Handle_InState_SourceTextModule_5) {
        // i. Assert: m.[[Status]] is EVALUATING-ASYNC.
        if __Cr_op_ne_T_T_76893::<Handle<SourceTextModule>, __tree_node_Handle_SourceTextModule_void_ptr>(
            set_bdbb::find_Handle_SourceTextModule_ref(
                *(*this).exec_list as *mut set_bdbb,
                &Handle::<SourceTextModule>::new_T_172::<internal_Module_InState_25c13<SourceTextModule, 5>>(
                    evaluating_parent,
                ),
            ),
            set_bdbb::__Cr_end_fab3b::<__tree_node_Handle_SourceTextModule_void_ptr>(
                *(*this).exec_list as *mut set_bdbb,
            ),
        ) {
            return;
        }
        // ii. Assert: m.[[CycleRoot]] is not empty.
        // iii. If m.[[CycleRoot]].[[EvaluationError]] is empty, then
        if Module::status(
            internal_Module_InState_25c13::<SourceTextModule, 5>::GetCycleRoot_Isolate_ptr(
                evaluating_parent.internal_op_arrow_const_e867b().op_arrow(),
                *(*this).isolate,
            )
            .internal_op_arrow_const_e867b()
            .op_arrow() as *const Module,
        ) != Module::kEvaluatedError
        {
            // 1. Assert: m.[[AsyncEvaluation]] is true.
            // 2. Assert: m.[[PendingAsyncDependencies]] > 0.
            // 3. Set m.[[PendingAsyncDependencies]] to
            //    m.[[PendingAsyncDependencies]] - 1.
            internal_Module_InState_25c13::<SourceTextModule, 5>::DecrementPendingAsyncDependencies(
                evaluating_parent.internal_op_arrow_const_e867b().op_arrow(),
            );
            // 4. If m.[[PendingAsyncDependencies]] = 0, then
            if !internal_Module_InState_25c13::<SourceTextModule, 5>::HasPendingAsyncDependencies(
                evaluating_parent.internal_op_arrow_const_e867b().op_arrow(),
            ) {
                // a. Append m to execList.
                set_bdbb::insert_Handle_SourceTextModule_ref(
                    *(*this).exec_list as *mut set_bdbb,
                    &mut Handle::<SourceTextModule>::new_T_172::<internal_Module_InState_25c13<SourceTextModule, 5>>(
                        evaluating_parent,
                    ),
                );
                // b. If m.[[HasTLA]] is false,
                //    perform ! GatherAvailableAncestors(m, execList).
                if !SourceTextModule::has_toplevel_await(
                    evaluating_parent.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
                ) {
                    stack_f0ba::__Cr_push_T_fe67f::<64>(
                        (*this).worklist as *mut stack_f0ba,
                        &mut Handle::<Module_InState_SourceTextModule_5_6>::new_T_172::<
                            internal_Module_InState_25c13<SourceTextModule, 5>,
                        >(evaluating_parent),
                    );
                }
            }
        }
    }
}

impl SourceTextModule {
    /// Get the namespace object for [module_request] of [module].  If it doesn't
    /// exist yet, it is created.
    pub unsafe fn GetModuleNamespace(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        module_request_index: i32,
    ) -> DirectHandle<JSModuleNamespace> {
        let module_request = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                SourceTextModuleInfo::module_requests(
                    Self::info(module.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                module_request_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // Source phase imports store a JSReceiver (not a Module) in
        // requested_modules. Guard against type confusion if a future change
        // routes a source-phase request through GetModuleNamespace.
        let _cmp =
            base_CmpNEImpl_T_T_425_301d5(ModuleRequest::phase(module_request.op_arrow()), module_import_phase::kSource);
        rt::check!(_cmp, V8_Fatal, c"module_request->phase() != ModuleImportPhase::kSource");
        let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
            CheckedCast_Module_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::requested_modules(module.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    module_request_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Module::GetModuleNamespace(isolate, requested_module, ModuleRequest::phase(module_request.op_arrow()))
    }

    pub unsafe fn GetImportMeta(isolate: *mut Isolate, module: DirectHandle<Self>) -> MaybeHandle<JSObject> {
        let mut import_meta = Handle_Union_JSObject_TheHole::internal_new_T_Isolate_ptr_7cd87(
            Tagged_Union_JSObject_TheHole::internal_new_T_674_03053::<internal_Union_e13b5<TheHole, JSObject>>(
                Self::import_meta(module.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad),
            ),
            isolate,
        );
        if IsTheHole_Tagged_HeapObject(import_meta.internal_op_deref_const_693fd().base) {
            if !Isolate::RunHostInitializeImportMetaObjectCallback(isolate, module)
                .internal_ToHandle_T_const_64_87d7b::<internal_Union_e13b5<JSObject, TheHole>>(&raw mut import_meta)
            {
                return MaybeHandle::<JSObject>::new();
            }
            Self::set_import_meta(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_TheHole_JSObject::internal_new_T_674_03053::<internal_Union_e13b5<JSObject, TheHole>>(
                    import_meta.internal_op_deref_const_693fd(),
                ),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        MaybeHandle::<JSObject>::new_T_39::<JSObject>(internal_Cast_T_SourceLocation_520_d4b93::<
            internal_Union_e13b5<JSObject, TheHole>,
            JSObject,
        >(import_meta, SourceLocation::CurrentIfDebug()))
    }

    /// https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    /// Steps 2-7 (for the fulfilled module itself) and steps 12.c.iii.1-3 (for each
    /// available synchronous ancestor whose execution succeeded).
    pub unsafe fn TransitionAsyncToEvaluated(
        isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_5,
    ) -> Handle_InState_SourceTextModule_6 {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        // 5. (12.c.iii.1.) Set module.[[AsyncEvaluationOrder]] to DONE.
        Self::set_async_evaluation_ordinal(
            module.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::kAsyncEvaluateDidFinish,
        );
        // 6. (12.c.iii.2.) Set module.[[Status]] to EVALUATED.
        let evaluated = Module::internal_TransitionStatus_T_221_8309b::<Self, 5, 6>(module);
        // 7. (12.c.iii.3.) If module.[[TopLevelCapability]] is not EMPTY, then
        if !IsUndefined_Tagged_HeapObject(
            Module::top_level_capability(evaluated.internal_op_arrow_const_e867b().op_arrow() as *const Module).base,
        ) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module Record.
            // b. Perform ! Call(module.[[TopLevelCapability]].[[Resolve]],
            //                   undefined, « undefined »).
            let capability = DirectHandle::<JSPromise>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSPromise, Undefined>, JSPromise>(
                    Module::top_level_capability(evaluated.internal_op_arrow_const_e867b().op_arrow() as *const Module),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if JSPromise::Resolve(
                capability,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            .base
            .is_null()
            {
                Module::set_top_level_capability(
                    evaluated.internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        evaluated
    }

    /// Implementation of spec concrete method Evaluate.
    /// https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn Evaluate(
        mut isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_3,
        debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle<JSPromise> {
        let mut unused_body_threw = false;
        if body_threw.is_null() {
            body_threw = &raw mut unused_body_threw;
        }
        // 5. Let stack be a new empty List.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"Evaluate".as_ptr());
        let _zone = rt::guard(zone);
        let mut stack = ZoneForwardList::<Handle_InState_SourceTextModule_4>::new(zone);
        let _stack = rt::guard(&raw mut stack);
        let mut dfs_index: u32 = 0;
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let mut capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            Isolate::factory(isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            module.internal_op_arrow_const_e867b().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                capability.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 8. Let result be InnerModuleEvaluation(module, stack, 0).
        // 9. If result is an abrupt completion, then
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        TryCatch::SetVerbose(try_catch, false);
        TryCatch::SetCaptureMessage(try_catch, false);
        if !Self::InnerModuleEvaluation(
            isolate,
            Handle::<Self>::new_T_172::<internal_Module_InState_25c13<Self, 3>>(module),
            &raw mut stack,
            &raw mut dfs_index,
            body_threw,
        ) {
            let exception = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            // a. For each Cyclic Module Record m in stack, do
            let mut errored_module = DirectHandle_InState_SourceTextModule_7::new();
            let mut begin_1 = forward_list_3a85::__Cr_begin_003cd(&raw mut stack.base);
            let end_1 = forward_list_3a85::end(&raw mut stack.base);
            while op_ne::<Handle_InState_SourceTextModule_4>(begin_1, end_1) {
                let m = DirectHandle_InState_SourceTextModule_4::internal_new_T_674_f08ef(*__forward_list_iterator::<
                    *mut __forward_list_node<Handle_InState_SourceTextModule_4>,
                >::op_deref(
                    &raw const begin_1
                ));
                //   i. Assert: m.[[Status]] is EVALUATING.
                //  ii. Set m.[[Status]] to EVALUATED.
                // iii. Set m.[[EvaluationError]] to result.
                let is_root = m
                    .internal_op_deref_const_6bcd5()
                    .base
                    .base
                    .op_eq::<1>(module.internal_op_deref_const_a21ff().base.base);
                let errored = Module::RecordError::<Self, 4>(isolate, m, exception);
                if is_root {
                    errored_module = errored;
                }
                __forward_list_iterator::<*mut __forward_list_node<Handle_InState_SourceTextModule_4>>::op_inc(
                    &raw mut begin_1,
                );
            }
            // b. Assert: module.[[Status]] is EVALUATED.
            rt::check!(!errored_module.is_null(), V8_Fatal, c"!errored_module.is_null()");
            // A termination exception cannot reject the capability: that would run
            // embedder code (see Isolate::ReportPromiseReject). Drop the capability
            // instead; Module::Evaluate materializes a rejected one for an errored
            // module.
            if Isolate::is_execution_terminating(isolate) {
                let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_fe81d::<Null>(
                    Module::exception(
                        errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module
                    ),
                    ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
                );
                rt::check!(_cmp, V8_Fatal, c"errored_module->exception() == ReadOnlyRoots(isolate).null_value()");
                Module::set_top_level_capability(
                    errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::<JSPromise>::new();
            }
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            // We are clearing the internal exception here because JSPromise::Reject can
            // call Isolate::ReportPromiseReject that will trap to a host defined hook
            // and given we are already registering this exception on promise
            // capability, we shouldn't keep it as pending on isolate. This is important
            // because host might have paths that call `Isolate::ReportPendingMessages`
            // while `AllowExceptions::IsAllowed` is `false` and leaving such exception
            // pending will cause a DCHECK failure.
            Isolate::clear_internal_exception(isolate);
            // d. Perform ! Call(capability.[[Reject]], undefined,
            //                   «result.[[Value]]»).
            if JSPromise::Reject(capability, exception, debug_event).base.is_null() {
                Module::set_top_level_capability(
                    errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::<JSPromise>::new();
            }
        } else {
            // 10. Else,
            // a. Assert: module.[[Status]] is either EVALUATING-ASYNC or EVALUATED.
            let resolved = Module::MatchState_Handle_68c6(
                Handle::<Self>::new_T_172::<internal_Module_InState_25c13<Self, 3>>(module),
                &mut SourceTextModule_Evaluate_Lambda_1088 { _empty: 0 },
                &mut SourceTextModule_Evaluate_Lambda_1092 {
                    capability: &raw mut capability,
                    isolate: &raw mut isolate,
                },
            );
            // d. Assert: stack is empty.
            if !resolved {
                return MaybeDirectHandle::<JSPromise>::new();
            }
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_Evaluate_Lambda_1088 {
    pub _empty: u8,
}

impl SourceTextModule_Evaluate_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_5) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_Evaluate_Lambda_1092 {
    pub capability: *mut DirectHandle<JSPromise>,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_Evaluate_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_6) -> bool {
        // c. If module.[[AsyncEvaluation]] is false, then
        // ii. Perform ! Call(capability.[[Resolve]], undefined,
        //                    «undefined»).
        if JSPromise::Resolve(
            *(*this).capability,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return false;
        }
        true
    }
}

impl SourceTextModule {
    /// Used by builtins to fulfill or reject the promise associated
    /// with async SourceTextModules. Return Nothing if the execution is
    /// terminated.
    /// https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    pub unsafe fn AsyncModuleExecutionFulfilled(mut isolate: *mut Isolate, module: Handle<Self>) -> Maybe<bool> {
        Module::MatchState_Handle_320e(
            module,
            &mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121 { _empty: 0 },
            &mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128 { isolate: &raw mut isolate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121 {
    pub _empty: u8,
}

impl SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored: DirectHandle_InState_SourceTextModule_7) -> Maybe<bool> {
        // 1. If module.[[Status]] is EVALUATED, then
        //   a. Assert: module.[[EvaluationError]] is not EMPTY.
        //   b. Return UNUSED.
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128 {
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_async: Handle_InState_SourceTextModule_5) -> Maybe<bool> {
        // Steps 2-7.
        let evaluated_module = SourceTextModule::TransitionAsyncToEvaluated(*(*this).isolate, evaluating_async);
        // 8. Let execList be a new empty List.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(*(*this).isolate), c"operator()".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(exec_set, ZoneSet_8e61);
        ZoneSet_8e61::ctor(exec_set, zone);
        let _exec_set = rt::guard(exec_set);
        // 9. Perform GatherAvailableAncestors(module, execList).
        SourceTextModule::GatherAvailableAncestors(*(*this).isolate, zone, evaluated_module, exec_set);
        // 12. For each Module m of sortedExecList, do
        let mut begin_1 =
            set_bdbb::__Cr_begin_7a6e7::<__tree_node_Handle_SourceTextModule_void_ptr>(exec_set as *mut set_bdbb);
        let end_1 = set_bdbb::__Cr_end_fab3b::<__tree_node_Handle_SourceTextModule_void_ptr>(exec_set as *mut set_bdbb);
        while __Cr_op_ne_T_T_76893::<Handle<SourceTextModule>, __tree_node_Handle_SourceTextModule_void_ptr>(
            begin_1, end_1,
        ) {
            let m = *__tree_const_iterator_6317::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            Module::MatchState_Handle_51fe(
                m,
                &mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163 { _empty: 0 },
                &mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168 {
                    isolate: (*this).isolate,
                },
            );
            __tree_const_iterator_6317::op_inc(&raw mut begin_1);
        }
        if Isolate::is_execution_terminating(*(*this).isolate) {
            return v8_Nothing_135_9b137();
        }
        // Return UNUSED.
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168 {
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_m: Handle_InState_SourceTextModule_5) {
        if !Isolate::is_execution_terminating(*(*this).isolate) {
            // b. Else if m.[[HasTLA]] is true, then
            if SourceTextModule::has_toplevel_await(
                evaluating_m.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
            ) {
                // i. Perform ExecuteAsyncModule(m).
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new::<Maybe<bool>>(&mut SourceTextModule::ExecuteAsyncModule(
                        *(*this).isolate,
                        DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                            internal_Module_InState_25c13<SourceTextModule, 5>,
                        >(evaluating_m),
                    ))];
            } else {
                // c. Else,
                // i. Let result be m.ExecuteModule().
                let mut exception = MaybeDirectHandle::<Object>::new();
                // ii. If result is an abrupt completion, then
                if SourceTextModule::ExecuteModule(
                    *(*this).isolate,
                    DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(evaluating_m),
                    &raw mut exception,
                ) {
                    // iii. Else, steps 12.c.iii.1-3.
                    SourceTextModule::TransitionAsyncToEvaluated(*(*this).isolate, evaluating_m);
                    return;
                } else if !Isolate::is_execution_terminating(*(*this).isolate) {
                    // 1. Perform AsyncModuleExecutionRejected(
                    //        m, result.[[Value]]).
                    SourceTextModule::AsyncModuleExecutionRejected(
                        *(*this).isolate,
                        DirectHandle::<SourceTextModule>::internal_new_T_674_84c5b::<
                            internal_Module_InState_25c13<SourceTextModule, 5>,
                        >(evaluating_m),
                        exception.ToHandleChecked(),
                    );
                }
            }
        }
        if Isolate::is_execution_terminating(*(*this).isolate) {
            SourceTextModule::AsyncModuleExecutionRejected(
                *(*this).isolate,
                DirectHandle::<SourceTextModule>::internal_new_T_674_84c5b::<
                    internal_Module_InState_25c13<SourceTextModule, 5>,
                >(evaluating_m),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<TerminationException>(
                    FactoryBase::<Factory>::internal_termination_exception_f5fc8(
                        Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        }
    }
}

impl SourceTextModule {
    /// https://tc39.es/ecma262/#sec-async-module-execution-rejected
    pub unsafe fn AsyncModuleExecutionRejected(
        mut isolate: *mut Isolate,
        module: DirectHandle<Self>,
        mut exception: DirectHandle<Object>,
    ) {
        Module::MatchState_DirectHandle_de1a(
            module,
            &mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1210 { _empty: 0 },
            &mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216 {
                isolate: &raw mut isolate,
                exception: &raw mut exception,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionRejected_Lambda_1210 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216 {
    pub isolate: *mut *mut Isolate,
    pub exception: *mut DirectHandle<Object>,
}

impl SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_module: DirectHandle_InState_SourceTextModule_5) {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        // 7. Set module.[[AsyncEvaluationOrder]] to DONE.
        SourceTextModule::set_async_evaluation_ordinal(
            evaluating_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
            SourceTextModule::kAsyncEvaluateDidFinish,
        );
        // 5. Set module.[[EvaluationError]] to ThrowCompletion(error).
        // 6. Set module.[[Status]] to EVALUATED.
        let errored_module =
            Module::RecordError::<SourceTextModule, 5>(*(*this).isolate, evaluating_module, *(*this).exception);
        // 8. If module.[[TopLevelCapability]] is not EMPTY, then
        if !IsUndefined_Tagged_HeapObject(
            Module::top_level_capability(
                errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module
            )
            .base,
        ) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module
            //    Record.
            // Even if `exception` itself is catchable, an earlier
            // `JSPromise::Reject` in this recursive walk may have triggered
            // termination; drop `top_level_capability` without returning early so
            // step 9 still records `exception` on all `AsyncParentModules`.
            if Isolate::is_catchable_by_javascript(
                *(*this).isolate,
                (*(*this).exception).internal_op_deref_const_1a7e3(),
            ) && !Isolate::is_execution_terminating(*(*this).isolate)
            {
                // b. Perform ! Call(module.[[TopLevelCapability]].[[Reject]],
                //                   undefined, «error»).
                let capability = DirectHandle::<JSPromise>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSPromise, Undefined>, JSPromise>(
                        Module::top_level_capability(
                            errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    *(*this).isolate,
                );
                if JSPromise::Reject(capability, *(*this).exception, true).base.is_null() {
                    Module::set_top_level_capability(
                        errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                        Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                            ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                Module::set_top_level_capability(
                    errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // 9. For each Cyclic Module Record m of module.[[AsyncParentModules]],
        //    do
        let module_count = SourceTextModule::AsyncParentModuleCount(
            errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
        );
        for i in 0..module_count {
            // a. Perform AsyncModuleExecutionRejected(m, error).
            let m = DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(SourceTextModule::GetAsyncParentModule(
                errored_module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
                *(*this).isolate,
                i,
            ));
            SourceTextModule::AsyncModuleExecutionRejected(*(*this).isolate, m, *(*this).exception);
        }
        // 10. Return UNUSED.
    }
}

impl SourceTextModule {
    /// Implementation of spec ExecuteAsyncModule. Return Nothing if the execution
    /// is been terminated.
    pub unsafe fn ExecuteAsyncModule(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_4_5>,
    ) -> Maybe<bool> {
        // 1. Assert: module.[[Status]] is either EVALUATING or EVALUATING-ASYNC.
        rt::check!(
            Module::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module)
                == Module::kEvaluating
                || Module::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module)
                    == Module::kEvaluatingAsync,
            V8_Fatal,
            c"module->status() == kEvaluating || module->status() == kEvaluatingAsync"
        );
        // 2. Assert: module.[[HasTLA]] is true.
        // 3. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            Isolate::factory(isolate),
            DirectHandle::<Object>::new(),
        ));
        let execute_async_module_context = Factory::NewBuiltinContext(
            Isolate::factory(isolate),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            Self::kContextLength as i32,
        );
        crate::src::objects::contexts::Context::SetNoCell(
            execute_async_module_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::kModule as i32,
            Tagged_Object::new_TaggedImpl_1_usize(module.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // 4. Let fulfilledClosure be a new Abstract Closure with no parameters that
        //    captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionFulfilled(module).
        //   b. Return undefined.
        // 5. Let onFulfilled be CreateBuiltinFunction(fulfilledClosure, 0, "", « »).
        let on_fulfilled: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                    Factory::source_text_module_execute_async_module_fulfilled_sfi(Isolate::factory(isolate)),
                ),
                execute_async_module_context,
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_1))
        };
        // 6. Let rejectedClosure be a new Abstract Closure with parameters (error)
        //    that captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionRejected(module, error).
        //   b. Return undefined.
        // 7. Let onRejected be CreateBuiltinFunction(rejectedClosure, 0, "", « »).
        let on_rejected: DirectHandle<JSFunction> = {
            rt::local!(t_2, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_2,
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                    Factory::source_text_module_execute_async_module_rejected_sfi(Isolate::factory(isolate)),
                ),
                execute_async_module_context,
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(t_2))
        };
        // 8. Perform PerformPromiseThen(capability.[[Promise]],
        //                               onFulfilled, onRejected).
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::new_T_669::<JSFunction>(on_fulfilled),
            DirectHandle::<Object>::new_T_669::<JSFunction>(on_rejected),
        ];
        if Execution::CallBuiltin(
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::perform_promise_then(isolate)),
            DirectHandle::<Object>::new_T_669::<JSPromise>(capability),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .base
        .is_null()
        {
            // This may only fail with a termination exception.
            rt::check!(Isolate::is_execution_terminating(isolate), V8_Fatal, c"isolate->is_execution_terminating()");
            return v8_Nothing_135_9b137();
        }
        // 9. Perform ! module.ExecuteModule(capability).
        // Note: In V8 we have broken module.ExecuteModule into
        // ExecuteModule for synchronous module execution and
        // InnerExecuteAsyncModule for asynchronous execution.
        let ret_ = Self::InnerExecuteAsyncModule(isolate, module, capability);
        if ret_.is_null() {
            // The evaluation of async module cannot throw a JavaScript observable
            // exception.
            return v8_Nothing_135_9b137();
        }
        // 10. Return UNUSED.
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Implementation of spec ExecuteModule is broken up into
    /// InnerExecuteAsyncModule for asynchronous modules and ExecuteModule
    /// for synchronous modules.
    pub unsafe fn InnerExecuteAsyncModule(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_4_5>,
        capability: DirectHandle<JSPromise>,
    ) -> MaybeDirectHandle<Object> {
        // If we have an async module, then it has an associated
        // JSAsyncFunctionObject, which we then evaluate with the passed in promise
        // capability.
        let async_function_object = DirectHandle::<JSAsyncFunctionObject>::internal_new_T_Isolate_ptr_439a9(
            Module_InState_SourceTextModule_4_5::async_function_object(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        JSAsyncFunctionObject::set_promise(
            async_function_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            capability.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let resume = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            crate::src::objects::contexts::Context::async_module_evaluate_internal(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()
                    as *const crate::src::objects::contexts::Context,
            ),
            isolate,
        );
        Execution::TryCall(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(resume),
            DirectHandle::<Object>::new_T_669::<JSAsyncFunctionObject>(async_function_object),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
            execution_message_handling::kKeepPending,
            std::ptr::null_mut::<MaybeDirectHandle<Object>>(),
        )
    }

    pub unsafe fn ExecuteModule(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_4_5>,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> bool {
        // Synchronous modules have an associated JSGeneratorObject.
        let generator = DirectHandle::<JSGeneratorObject>::internal_new_T_Isolate_ptr_439a9(
            Module_InState_SourceTextModule_4_5::generator(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        let resume = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            crate::src::objects::contexts::Context::generator_next_internal(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow()
                    as *const crate::src::objects::contexts::Context,
            ),
            isolate,
        );
        let mut result = DirectHandle::<Object>::new();
        if !Execution::TryCall(
            isolate,
            DirectHandle::<Object>::new_T_669::<JSFunction>(resume),
            DirectHandle::<Object>::new_T_669::<JSGeneratorObject>(generator),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
            execution_message_handling::kKeepPending,
            exception_out,
        )
        .internal_ToHandle_T_const_282_87837(&raw mut result)
        {
            return false;
        }
        true
    }

    /// Implementation of spec abstract operation InnerModuleEvaluation. Sets
    /// |body_threw| to true if a module body threw.
    pub unsafe fn InnerModuleEvaluation(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_4>,
        mut dfs_index: *mut u32,
        mut body_threw: *mut bool,
    ) -> bool {
        // InnerModuleEvaluation(module, stack, index)
        // The spec returns the module index for proper numbering of dependencies;
        // we pass it by pointer instead and return a bool for success/failure.
        Module::MatchState_Handle_3a7a(
            module,
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_1393 { _empty: 0 },
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_1399 { isolate: &raw mut isolate },
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_1404 {
                dfs_index: &raw mut dfs_index,
                stack: &raw mut stack,
                isolate: &raw mut isolate,
                body_threw: &raw mut body_threw,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_1393 {
    pub _empty: u8,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_1393 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<Module_InState_SourceTextModule_5_4_6>) -> bool {
        // 2. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        //   a. If module.[[EvaluationError]] is undefined, return index.
        // 3. If module.[[Status]] is EVALUATING, return index.
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_1399 {
    ///   b. Otherwise return module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_1399 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored: DirectHandle_InState_SourceTextModule_7) -> bool {
        //   b. Otherwise return module.[[EvaluationError]].
        Isolate::Throw(
            *(*this).isolate,
            Module::exception(errored.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_1404 {
    pub dfs_index: *mut *mut u32,
    /// 10. Append module to stack.
    pub stack: *mut *mut ZoneForwardList<Handle_InState_SourceTextModule_4>,
    pub isolate: *mut *mut Isolate,
    pub body_threw: *mut *mut bool,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_1404 {
    #[inline]
    pub unsafe fn call(this: *const Self, linked_module: Handle_InState_SourceTextModule_3) -> bool {
        // 4. Assert: module.[[Status]] is LINKED.
        // 5. Set module.[[Status]] to EVALUATING.
        let mut evaluating_module =
            Module::internal_TransitionStatus_T_221_8309b::<SourceTextModule, 3, 4>(linked_module);
        // 6. Set module.[[DFSIndex]] to index.
        SourceTextModule::set_dfs_index(
            evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 7. Set module.[[DFSAncestorIndex]] to index.
        SourceTextModule::set_dfs_ancestor_index(
            evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 8. Set module.[[PendingAsyncDependencies]] to 0.
        // 9. Set index to index + 1.
        **(*this).dfs_index = (**(*this).dfs_index).wrapping_add(1);
        // 10. Append module to stack.
        forward_list_3a85::push_front(*(*this).stack as *mut forward_list_3a85, &raw const evaluating_module);
        // Check for stack overflow or interrupts after pushing
        // {evaluating_module} onto {stack} so that if STACK_CHECK throws and
        // returns false, {evaluating_module} is already on {stack} and will be
        // transitioned to kEvaluatedError by SourceTextModule::Evaluate.
        let mut stack_check = StackLimitCheck::new(*(*this).isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(
                    evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
                )
                .op_arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModule::requested_modules(
                evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
            ),
            *(*this).isolate,
        );
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(*(*this).isolate), c"operator()".as_ptr());
        let _zone = rt::guard(zone);
        // There's an evaluation set to perform optimized check if a module is
        // already in evaluation_list. It's necessary to keep evaluation order
        // as it's seen to be spec compliant.
        rt::local!(evaluation_set, UnorderedModuleSet);
        UnorderedModuleSet::ctor(evaluation_set, zone);
        let _evaluation_set = rt::guard(evaluation_set);
        let mut evaluation_list = ZoneVector::<Handle<Module>>::new(zone);
        rt::local!(seen_modules, UnorderedModuleSet);
        UnorderedModuleSet::ctor(seen_modules, zone);
        let _seen_modules = rt::guard(seen_modules);
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kSource
            {
                continue;
            }
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kDefer
            {
                let mut async_evaluation_list = ZoneVector::<Handle<SourceTextModule>>::new(zone);
                SourceTextModule::GatherAsynchronousTransitiveDependencies(
                    *(*this).isolate,
                    requested_module,
                    evaluation_set,
                    &raw mut async_evaluation_list,
                    seen_modules,
                );
                for async_module in rt::values(
                    ZoneVector::<Handle<SourceTextModule>>::begin(&raw mut async_evaluation_list),
                    ZoneVector::<Handle<SourceTextModule>>::end(&raw mut async_evaluation_list),
                ) {
                    ZoneVector::<Handle<Module>>::internal_push_back_T_ed28d(
                        &raw mut evaluation_list,
                        &mut Handle::<Module>::new_T_172::<SourceTextModule>(async_module),
                    );
                }
            } else if unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ec1d2(
                evaluation_set as *mut unordered_set_Handle_Module_a8af,
                &raw const requested_module,
            )
            .second
            {
                ZoneVector::<Handle<Module>>::internal_push_back_T_8c5cf(
                    &raw mut evaluation_list,
                    &raw const requested_module,
                );
            }
        }
        // 11. For each ModuleRequest Record required of
        //     module.[[RequestedModules]],
        let mut i: usize = 0;
        let length = ZoneVector::<Handle<Module>>::size(&raw const evaluation_list);
        while i < length {
            // b. If requiredModule.[[Phase]] is evaluation, then
            let requested_module = *ZoneVector::<Handle<Module>>::op_index(&raw mut evaluation_list, i);
            // c. If requiredModule is a Cyclic Module Record, then
            let mut required_source_module = Handle::<SourceTextModule>::new();
            if TryCast_SourceTextModule_Module_Handle(requested_module, &raw mut required_source_module) {
                // b. Set index to ? InnerModuleEvaluation(requiredModule, stack,
                //                                         index).
                // (Out of order because InnerModuleEvaluation is type-driven.)
                if !SourceTextModule::InnerModuleEvaluation(
                    *(*this).isolate,
                    required_source_module,
                    *(*this).stack,
                    *(*this).dfs_index,
                    *(*this).body_threw,
                ) {
                    return false;
                }
                // ii. Assert: requiredModule.[[Status]] is EVALUATING if and only
                //     if requiredModule is in stack.
                // i. Assert: requiredModule.[[Status]] is one of EVALUATING,
                //    EVALUATING-ASYNC, or EVALUATED.
                // (kEvaluatedError already returned false from
                // InnerModuleEvaluation above.)
                let ok = Module::MatchState_Handle_13a3(
                    required_source_module,
                    &mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498 {
                        evaluating_module: &raw mut evaluating_module,
                        isolate: (*this).isolate,
                    },
                    &mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516 {
                        isolate: (*this).isolate,
                        evaluating_module: &raw mut evaluating_module,
                    },
                );
                if !ok {
                    return false;
                }
            } else {
                // 1. If module is not a Cyclic Module Record, then
                //    a. Perform ? EvaluateModuleSync(module).
                // (Out of order because InnerModuleEvaluation is type-driven.)
                if !Module::EvaluateModuleSync(*(*this).isolate, requested_module) {
                    return false;
                }
            }
            i = i.wrapping_add(1);
        }
        // 12. If module.[[PendingAsyncDependencies]] > 0 or module.[[HasTLA]]
        //     is true, then
        if internal_Module_InState_25c13::<SourceTextModule, 4>::HasPendingAsyncDependencies(
            evaluating_module.internal_op_arrow_const_e867b().op_arrow(),
        ) || SourceTextModule::has_toplevel_await(
            evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
        ) {
            // a. Assert: module.[[AsyncEvaluation]] is false and was never
            //    previously set to true.
            // b. Set module.[[AsyncEvaluation]] to true.
            // c. NOTE: The order in which module records have their
            //    [[AsyncEvaluation]] fields transition to true is significant.
            SourceTextModule::set_async_evaluation_ordinal(
                evaluating_module.internal_op_arrow_const_e867b().op_arrow() as *mut SourceTextModule,
                Isolate::NextModuleAsyncEvaluationOrdinal(*(*this).isolate),
            );
            // d. If module.[[PendingAsyncDependencies]] = 0, perform
            //    ExecuteAsyncModule(module).
            // The execution may have been terminated and can not be resumed, so
            // just raise the exception.
            if !internal_Module_InState_25c13::<SourceTextModule, 4>::HasPendingAsyncDependencies(
                evaluating_module.internal_op_arrow_const_e867b().op_arrow(),
            ) {
                if SourceTextModule::ExecuteAsyncModule(
                    *(*this).isolate,
                    DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(evaluating_module),
                )
                .v8_IsEmpty_const_ccf13()
                {
                    return false;
                }
            }
        } else {
            // 13. Else,
            // a. Perform ? module.ExecuteModule().
            let mut exception = MaybeDirectHandle::<Object>::new();
            if !SourceTextModule::ExecuteModule(
                *(*this).isolate,
                DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                    internal_Module_InState_25c13<SourceTextModule, 4>,
                >(evaluating_module),
                &raw mut exception,
            ) {
                if !Isolate::is_execution_terminating(*(*this).isolate) {
                    **(*this).body_threw = true;
                    Isolate::Throw(
                        *(*this).isolate,
                        exception.ToHandleChecked().internal_op_deref_const_1a7e3(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                return false;
            }
        }
        SourceTextModule::TransitionComponentAfterEvaluation(
            DirectHandle_InState_SourceTextModule_4::internal_new_T_674_f08ef(evaluating_module),
            *(*this).stack,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498 {
    /// iii. If requiredModule.[[Status]] is EVALUATING, then
    ///   1. Set module.[[DFSAncestorIndex]] to
    ///      min(module.[[DFSAncestorIndex]],
    ///          requiredModule.[[DFSAncestorIndex]]).
    pub evaluating_module: *mut Handle_InState_SourceTextModule_4,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_req: DirectHandle_InState_SourceTextModule_4) -> bool {
        // iii. If requiredModule.[[Status]] is EVALUATING, then
        //   1. Set module.[[DFSAncestorIndex]] to
        //      min(module.[[DFSAncestorIndex]],
        //          requiredModule.[[DFSAncestorIndex]]).
        internal_Module_InState_25c13::<SourceTextModule, 4>::UpdateDfsAncestorIndex_DirectHandle_InState_SourceTextModule_4((*(*this).evaluating_module).internal_op_arrow_const_e867b().op_arrow(), evaluating_req);
        // v. If requiredModule.[[AsyncEvaluation]] is true, then
        if SourceTextModule::HasAsyncEvaluationOrdinal(
            evaluating_req.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule,
        ) {
            // 1. Set module.[[PendingAsyncDependencies]] to
            //    module.[[PendingAsyncDependencies]] + 1.
            internal_Module_InState_25c13::<SourceTextModule, 4>::IncrementPendingAsyncDependencies(
                (*(*this).evaluating_module).internal_op_arrow_const_e867b().op_arrow(),
            );
            // 2. Append module to
            //    requiredModule.[[AsyncParentModules]].
            SourceTextModule::AddAsyncParentModule(
                *(*this).isolate,
                DirectHandle::<Module_InState_SourceTextModule_4_5>::new_T_669::<
                    internal_Module_InState_25c13<SourceTextModule, 4>,
                >(evaluating_req),
                DirectHandle_InState_SourceTextModule_4::internal_new_T_674_f08ef(*(*this).evaluating_module),
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516 {
    pub isolate: *mut *mut Isolate,
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut Handle_InState_SourceTextModule_4,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516 {
    #[inline]
    pub unsafe fn call(this: *const Self, finished_req: DirectHandle<Module_InState_SourceTextModule_5_6>) -> bool {
        // iv. Else,
        //   1. Assert: requiredModule.[[CycleRoot]] is not empty.
        //   2. Set requiredModule to requiredModule.[[CycleRoot]].
        let cycle_root = DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(
            Module_InState_SourceTextModule_5_6::GetCycleRoot_Isolate_ptr(
                finished_req.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *(*this).isolate,
            ),
        );
        //   3. Assert: requiredModule.[[Status]] is either
        //      EVALUATING-ASYNC or EVALUATED.
        Module::MatchState_DirectHandle_45eb(
            cycle_root,
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531 {
                evaluating_module: (*this).evaluating_module,
                isolate: (*this).isolate,
            },
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544 { _empty: 0 },
            &mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548 {
                isolate: (*this).isolate,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531 {
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut Handle_InState_SourceTextModule_4,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531 {
    #[inline]
    pub unsafe fn call(this: *const Self, async_root: DirectHandle_InState_SourceTextModule_5) -> bool {
        // v. If requiredModule.[[AsyncEvaluation]] is true,
        //    then
        // 1. Set module.[[PendingAsyncDependencies]] to
        //    module.[[PendingAsyncDependencies]] + 1.
        internal_Module_InState_25c13::<SourceTextModule, 4>::IncrementPendingAsyncDependencies(
            (*(*this).evaluating_module).internal_op_arrow_const_e867b().op_arrow(),
        );
        // 2. Append module to
        //    requiredModule.[[AsyncParentModules]].
        SourceTextModule::AddAsyncParentModule(
            *(*this).isolate,
            DirectHandle::<Module_InState_SourceTextModule_4_5>::new_T_669::<
                internal_Module_InState_25c13<SourceTextModule, 5>,
            >(async_root),
            DirectHandle_InState_SourceTextModule_4::internal_new_T_674_f08ef(*(*this).evaluating_module),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544 {
    pub _empty: u8,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluated_root: DirectHandle_InState_SourceTextModule_6) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548 {
    /// 4. If requiredModule.[[EvaluationError]] is not
    ///    EMPTY, return ? module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored_root: DirectHandle_InState_SourceTextModule_7) -> bool {
        // 4. If requiredModule.[[EvaluationError]] is not
        //    EMPTY, return ? module.[[EvaluationError]].
        Isolate::Throw(
            *(*this).isolate,
            Module::exception(errored_root.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        false
    }
}

impl SourceTextModule {
    /// https://tc39.es/proposal-defer-import-eval/#sec-IsModuleSCCEvaluated
    /// This function checks if the Strongly Connected Component (SCC) that the
    /// module participates is evaluated.
    pub unsafe fn IsModuleSCCEvaluated(module: DirectHandle<Self>) -> bool {
        Module::MatchState_DirectHandle_85e5(
            module,
            &mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1609 { _empty: 0 },
            &mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1610 { _empty: 0 },
            &mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1615 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_IsModuleSCCEvaluated_Lambda_1609 {
    pub _empty: u8,
}

impl SourceTextModule_IsModuleSCCEvaluated_Lambda_1609 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<Module_InState_SourceTextModule_3_4>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_IsModuleSCCEvaluated_Lambda_1610 {
    pub _empty: u8,
}

impl SourceTextModule_IsModuleSCCEvaluated_Lambda_1610 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle<Module_InState_SourceTextModule_5_6>) -> bool {
        let cycle_root =
            Module_InState_SourceTextModule_5_6::GetCycleRoot(m.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Module::status(cycle_root.op_arrow() as *const Module) == Module::kEvaluated
            || Module::status(cycle_root.op_arrow() as *const Module) == Module::kEvaluatedError
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_IsModuleSCCEvaluated_Lambda_1615 {
    pub _empty: u8,
}

impl SourceTextModule_IsModuleSCCEvaluated_Lambda_1615 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_SourceTextModule_7) -> bool { true }
}

impl SourceTextModule {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GatherAsynchronousTransitiveDependencies
    pub unsafe fn GatherAsynchronousTransitiveDependencies(
        isolate: *mut Isolate,
        module: Handle<Module>,
        evaluation_set: *mut UnorderedModuleSet,
        evaluation_list: *mut ZoneVector<Handle<Self>>,
        seen_set: *mut UnorderedModuleSet,
    ) {
        if !unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ec1d2(
            seen_set as *mut unordered_set_Handle_Module_a8af,
            &raw const module,
        )
        .second
        {
            return;
        }
        if !IsSourceTextModule_Tagged_HeapObject(module.internal_op_deref_const_a21ff().base) {
            return;
        }
        let source_text_module =
            internal_Cast_T_SourceLocation_520_d4b93::<Module, Self>(module, SourceLocation::CurrentIfDebug());
        if Module::status(source_text_module.internal_op_arrow_const_e867b().op_arrow() as *const Module)
            == Module::kEvaluating
            || Self::IsModuleSCCEvaluated(DirectHandle::<Self>::internal_new_T_674_f08ef(source_text_module))
        {
            return;
        }
        if Self::has_toplevel_await(source_text_module.internal_op_arrow_const_e867b().op_arrow()) {
            if unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
                evaluation_set as *mut unordered_set_Handle_Module_a8af,
                &mut Handle::<Module>::new_T_172::<Self>(source_text_module),
            )
            .second
            {
                ZoneVector::<Handle<Self>>::internal_push_back_T_8c5cf(evaluation_list, &raw const source_text_module);
            }
            return;
        }
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::module_requests(
                Self::info(source_text_module.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::requested_modules(source_text_module.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Only process evaluation phase modules (skip source phase)
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kSource
            {
                continue;
            }
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            Self::GatherAsynchronousTransitiveDependencies(
                isolate,
                requested_module,
                evaluation_set,
                evaluation_list,
                seen_set,
            );
        }
    }

    /// https://tc39.es/proposal-defer-import-eval/#sec-ReadyForSyncExecution
    pub unsafe fn ReadyForSyncExecution(
        mut isolate: *mut Isolate,
        module: Handle<Module>,
        mut seen: *mut UnorderedModuleSet,
    ) -> bool {
        if !unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ec1d2(
            seen as *mut unordered_set_Handle_Module_a8af,
            &raw const module,
        )
        .second
        {
            return true;
        }
        if !IsSourceTextModule_Tagged_HeapObject(module.internal_op_deref_const_a21ff().base) {
            return Module::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_57b66(module, &mut SourceTextModule_ReadyForSyncExecution_Lambda_1677 { _empty: 0 }, &mut SourceTextModule_ReadyForSyncExecution_Lambda_1681 { _empty: 0 });
        }
        let source_text_module =
            internal_Cast_T_SourceLocation_520_d4b93::<Module, Self>(module, SourceLocation::CurrentIfDebug());
        if Self::IsModuleSCCEvaluated(DirectHandle::<Self>::internal_new_T_674_f08ef(source_text_module)) {
            return true;
        }
        Module::MatchState_Handle_a0f9(
            source_text_module,
            &mut SourceTextModule_ReadyForSyncExecution_Lambda_1693 { _empty: 0 },
            &mut SourceTextModule_ReadyForSyncExecution_Lambda_1696 { isolate: &raw mut isolate, seen: &raw mut seen },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_ReadyForSyncExecution_Lambda_1677 {
    pub _empty: u8,
}

impl SourceTextModule_ReadyForSyncExecution_Lambda_1677 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<Module_InState_Module_3_6_7>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_ReadyForSyncExecution_Lambda_1681 {
    pub _empty: u8,
}

impl SourceTextModule_ReadyForSyncExecution_Lambda_1681 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_Module_4) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_ReadyForSyncExecution_Lambda_1693 {
    pub _empty: u8,
}

impl SourceTextModule_ReadyForSyncExecution_Lambda_1693 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<Module_InState_SourceTextModule_4_5>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_ReadyForSyncExecution_Lambda_1696 {
    pub isolate: *mut *mut Isolate,
    pub seen: *mut *mut UnorderedModuleSet,
}

impl SourceTextModule_ReadyForSyncExecution_Lambda_1696 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle<Module_InState_SourceTextModule_3_6>) -> bool {
        if SourceTextModule::has_toplevel_await(
            m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
        ) {
            return false;
        }
        let module_requests = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(
                    m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
                )
                .op_arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModule::requested_modules(
                m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
            ),
            *(*this).isolate,
        );
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        module_requests.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == module_import_phase::kSource
            {
                continue;
            }
            let requested_module = Handle::<Module>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Module>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if !SourceTextModule::ReadyForSyncExecution(*(*this).isolate, requested_module, *(*this).seen) {
                return false;
            }
        }
        true
    }
}

impl SourceTextModule {
    pub unsafe fn Reset(isolate: *mut Isolate, module: DirectHandle<Module_InState_SourceTextModule_1_2>) {
        let factory = Isolate::factory(isolate);
        let regular_exports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    Self::regular_exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                        .op_arrow() as *const FixedArrayBase,
                )),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let regular_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    Self::regular_imports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                        .op_arrow() as *const FixedArrayBase,
                )),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                    Self::requested_modules(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                        .op_arrow() as *const FixedArrayBase,
                )),
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let raw_module = internal_Tagged_c3d49::<Self, Tagged_HeapObject>::internal_new_T_768_2b277::<
            Module_InState_SourceTextModule_1_2,
        >(module.internal_op_deref_const_6bcd5());
        if Module::status(raw_module.op_arrow() as *const Module) == Module::kLinking {
            Self::set_code(
                raw_module.op_arrow(),
                internal_Tagged_351e1::<Union_1fd9, Tagged_HeapObject>::internal_new_T_674_418ab::<SharedFunctionInfo>(
                    JSFunction::shared(
                        internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, JSFunction>(
                            Self::code(raw_module.op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_regular_exports(
            raw_module.op_arrow(),
            regular_exports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_regular_imports(
            raw_module.op_arrow(),
            regular_imports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_requested_modules(
            raw_module.op_arrow(),
            requested_modules.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dfs_index(raw_module.op_arrow(), -1);
        Self::set_dfs_ancestor_index(raw_module.op_arrow(), -1);
    }

    pub unsafe fn GetStalledTopLevelAwaitMessages(ret: *mut pair_5b45, this: *mut Self, mut isolate: *mut Isolate) {
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"GetStalledTopLevelAwaitMessages".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(visited, UnorderedModuleSet);
        UnorderedModuleSet::ctor(visited, zone);
        let _visited = rt::guard(visited);
        let mut stalled_modules = DirectHandleVector::<Self>::new_T::<Isolate>(isolate);
        let _stalled_modules = rt::guard(&raw mut stalled_modules);
        let mut messages = DirectHandleVector::<JSMessageObject>::new_T::<Isolate>(isolate);
        let _messages = rt::guard(&raw mut messages);
        Self::InnerGetStalledTopLevelAwaitModule(this, isolate, visited, &raw mut stalled_modules);
        let stalled_modules_size = DirectHandleVector::<Self>::size(&raw const stalled_modules);
        if stalled_modules_size == 0 {
            pair_5b45::ctor_664d(ret, &raw mut stalled_modules, &raw mut messages);
            return;
        }
        DirectHandleVector::<JSMessageObject>::reserve(&raw mut messages, stalled_modules_size);
        let mut begin_1 = DirectHandleVector::<Self>::begin(&raw mut stalled_modules);
        let end_1 = DirectHandleVector::<Self>::end(&raw mut stalled_modules);
        while !WrappedIterator_0165::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let found = *begin_1.internal_op_deref_const_f1dff();
            Module::MatchState_DirectHandle_e53f(
                found,
                &mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
                    isolate: &raw mut isolate,
                    messages: &raw mut messages,
                },
            );
            WrappedIterator_0165::internal_op_inc_44c09(&raw mut begin_1);
        }
        pair_5b45::ctor_664d(ret, &raw mut stalled_modules, &raw mut messages);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
    pub isolate: *mut *mut Isolate,
    pub messages: *mut DirectHandleVector<JSMessageObject>,
}

impl SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stalled: DirectHandle_InState_SourceTextModule_5) {
        let code = DirectHandle::<JSGeneratorObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Module_InState_25c13::<SourceTextModule, 5>::generator(
                stalled.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            *(*this).isolate,
        );
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            SourceTextModule::GetSharedFunctionInfo(
                stalled.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule
            ),
            *(*this).isolate,
        );
        let script = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(shared.internal_op_arrow_const_e867b().op_arrow()).base,
            ),
            *(*this).isolate,
        );
        rt::local!(location, MessageLocation);
        MessageLocation::ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
            location,
            internal_Cast_T_SourceLocation_520_d4b93::<Object, Script>(script, SourceLocation::CurrentIfDebug()),
            shared,
            JSGeneratorObject::code_offset(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let message = DirectHandle::<JSMessageObject>::internal_new_T_674_f08ef(MessageHandler::MakeMessageObject(
            *(*this).isolate,
            message_template::kTopLevelAwaitStalled,
            location,
            DirectHandle::<Object>::new(),
            DirectHandle::<StackTraceInfo>::null(),
        ));
        DirectHandleVector::<JSMessageObject>::push_back((*this).messages, message);
    }
}

impl SourceTextModule {
    pub unsafe fn InnerGetStalledTopLevelAwaitModule(
        this: *mut Self,
        isolate: *mut Isolate,
        visited: *mut UnorderedModuleSet,
        result: *mut DirectHandleVector<Self>,
    ) {
        // A module that is async-evaluating but not waiting for any dependency is
        // waiting on its own top-level await: it is what we are looking for.
        if Module::status(this as *const Module) == Module::kEvaluatingAsync && !Self::HasPendingAsyncDependencies(this)
        {
            if JSGeneratorObject::is_suspended(
                internal_Cast_T_SourceLocation_520_31341::<Union_1fd9, JSGeneratorObject>(
                    Self::code(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                DirectHandleVector::<Self>::push_back(
                    result,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Self>(
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        isolate,
                    ),
                );
            }
            return;
        }
        // The module isn't what we are looking for, continue looking in the graph.
        let requests = SourceTextModuleInfo::module_requests(Self::info(this).op_arrow());
        let requested = Self::requested_modules(this);
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            requested.op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..length {
            let request = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ModuleRequest>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    requests.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if ModuleRequest::phase(request.op_arrow()) != module_import_phase::kEvaluation {
                continue;
            }
            let requested_module = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Module>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    requested.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if IsSourceTextModule_Tagged_HeapObject(requested_module.base)
                && unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
                    visited as *mut unordered_set_Handle_Module_a8af,
                    &mut internal_handle_T_Isolate_ptr_72_3c72b::<Module>(requested_module, isolate),
                )
                .second
            {
                let source_text_module = internal_Cast_T_SourceLocation_520_d1ea1::<Module, Self>(
                    requested_module,
                    SourceLocation::CurrentIfDebug(),
                );
                Self::InnerGetStalledTopLevelAwaitModule(source_text_module.op_arrow(), isolate, visited, result);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule {
    pub base: Module,
    pub code_: TaggedMember_9752,
    /// Public for offsetof() in interpreter/baseline/compiler assemblers (some in
    /// anonymous namespaces that cannot be friended).
    pub regular_exports_: TaggedMember_FixedArray,
    pub regular_imports_: TaggedMember_FixedArray,
    pub requested_modules_: TaggedMember_FixedArray,
    pub import_meta_: TaggedMember_Union_TheHole_JSObject,
    pub cycle_root_: TaggedMember_Union_SourceTextModule_TheHole,
    pub async_parent_modules_: TaggedMember_ArrayList,
    pub dfs_index_: TaggedMember_Smi,
    pub dfs_ancestor_index_: TaggedMember_Smi,
    pub pending_async_dependencies_: TaggedMember_Smi,
    pub flags_: SmiBitFieldMember<SourceTextModule_Flags>,
}

impl SourceTextModule {
    pub const kFirstAsyncEvaluationOrdinal: u32 = 2;
}

pub type SourceTextModule_ExecuteAsyncModuleContextSlots = u32;
impl SourceTextModule {
    pub const kModule: SourceTextModule_ExecuteAsyncModuleContextSlots =
        crate::src::objects::contexts::Context::MIN_CONTEXT_SLOTS;
    pub const kContextLength: SourceTextModule_ExecuteAsyncModuleContextSlots = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_Flags {
    pub base: BitFieldGroup<SourceTextModule_Flags, u32>,
}

impl SourceTextModule_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

impl SourceTextModule {
    /// async_evaluation_ordinal, top_level_capability, pending_async_dependencies,
    /// and async_parent_modules are used exclusively during evaluation of async
    /// modules and the modules which depend on them.
    ///
    /// If >1, this module is async and evaluating or currently evaluating an async
    /// child. The integer is an ordinal for when this module first started async
    /// evaluation and is used for sorting async parent modules when determining
    /// which parent module can start executing after an async evaluation
    /// completes.
    ///
    /// If 1, this module has finished async evaluating.
    ///
    /// If 0, this module is not async or has not been async evaluated.
    pub const kNotAsyncEvaluated: u32 = 0;

    pub const kAsyncEvaluateDidFinish: u32 = 1;
}

/// SourceTextModuleInfo is to SourceTextModuleDescriptor what ScopeInfo is to
/// Scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfo {
    pub base: FixedArray,
}

pub type SourceTextModuleInfo_Enum_388 = u32;
impl SourceTextModuleInfo {
    pub const kModuleRequestsIndex: SourceTextModuleInfo_Enum_388 = 0;
    pub const kSpecialExportsIndex: SourceTextModuleInfo_Enum_388 = 1;
    pub const kRegularExportsIndex: SourceTextModuleInfo_Enum_388 = 2;
    pub const kNamespaceImportsIndex: SourceTextModuleInfo_Enum_388 = 3;
    pub const kRegularImportsIndex: SourceTextModuleInfo_Enum_388 = 4;
    pub const kLength: SourceTextModuleInfo_Enum_388 = 5;
}

pub type SourceTextModuleInfo_Enum_396 = u32;
impl SourceTextModuleInfo {
    pub const kRegularExportLocalNameOffset: SourceTextModuleInfo_Enum_396 = 0;
    pub const kRegularExportCellIndexOffset: SourceTextModuleInfo_Enum_396 = 1;
    pub const kRegularExportExportNamesOffset: SourceTextModuleInfo_Enum_396 = 2;
    pub const kRegularExportLength: SourceTextModuleInfo_Enum_396 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest {
    pub base: Struct,
    pub specifier_: TaggedMember_String_,
    pub import_attributes_: TaggedMember_FixedArray,
    pub flags_: SmiBitFieldMember<ModuleRequest_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest_Flags {
    pub base: BitFieldGroup<ModuleRequest_Flags, u32>,
}

impl ModuleRequest_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn phase(self) -> ModuleImportPhase {
        self.base.internal_get_const_64_83e79::<0, 2, { BitField_i32_0_2::base_kMask_ecef5 }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_phase(self, value: ModuleImportPhase) -> Self {
        self.base.with_BitField_ModuleImportPhase_0_2(value)
    }

    #[inline]
    pub unsafe fn position(self) -> u32 {
        self.base.internal_get_const_64_3de9d::<2, 29, { BitField_u32_2_29::base_kMask_80ef9 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_position(self, value: u32) -> Self {
        self.base.internal_with_BitField_u32_2_29_u32_const_70_c80c3(value)
    }
}

impl ModuleRequest {
    /// The number of entries in the import_attributes FixedArray that are used for
    /// a single attribute.
    pub const kAttributeEntrySize: usize = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfoEntry {
    pub base: Struct,
    pub export_name_: TaggedMember_Union_String__Undefined,
    pub local_name_: TaggedMember_Union_String__Undefined,
    pub import_name_: TaggedMember_Union_String__Undefined,
    pub module_request_: TaggedMember_Smi,
    pub cell_index_: TaggedMember_Smi,
    pub beg_pos_: TaggedMember_Smi,
    pub end_pos_: TaggedMember_Smi,
}
