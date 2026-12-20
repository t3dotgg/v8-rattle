// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h

use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local_Context, Local_Module, Local_Object, MaybeLocal_Module, MaybeLocal_Object};
use crate::include::v8_maybe::{Just_bool_148, Maybe_bool, Nothing_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::forward_list::{
    __forward_list_iterator_0bb5, __forward_list_iterator_c1cd, forward_list_3a85, forward_list_7333, op_ne,
    op_ne___forward_list_iterator_c1cd_ref,
};
use crate::src::api::api::Utils;
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{
    Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b,
};
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, ReleaseStoreTag, allocation_type, kAcquireLoad, kReleaseStore,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::{CmpEQImpl_917f, CmpEQImpl_c72d, CmpNEImpl_83cf};
use crate::src::copies::include::v8_internal::{WrappedIterator_0165, WrappedIterator_ec79};
use crate::src::copies::lib::__tree::{__tree_const_iterator_6317, op_ne___tree_const_iterator_6317_ref};
use crate::src::copies::lib::__utility::pair::{make_pair_2f4a, pair_0776, pair_1640, pair_5b45};
use crate::src::copies::lib::set::set_bdbb;
use crate::src::copies::lib::stack::stack_f0ba;
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_4139, op_eq___hash_map_iterator_4139_ref, unordered_map_Handle_Module_0548,
    unordered_map_Handle_String__9318,
};
use crate::src::copies::lib::unordered_set::{unordered_set_Handle_Module_a8af, unordered_set_Handle_String__a37c};
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::handles::handles::{
    DirectHandleSmallVector_JSGeneratorObject_4, DirectHandleVector_JSMessageObject,
    DirectHandleVector_SourceTextModule, DirectHandle_Cell, DirectHandle_Context, DirectHandle_FixedArray,
    DirectHandle_InState_Module_2, DirectHandle_InState_Module_3_6_7, DirectHandle_InState_Module_4,
    DirectHandle_InState_SourceTextModule_1, DirectHandle_InState_SourceTextModule_1_2,
    DirectHandle_InState_SourceTextModule_2, DirectHandle_InState_SourceTextModule_3_4,
    DirectHandle_InState_SourceTextModule_3_6, DirectHandle_InState_SourceTextModule_4,
    DirectHandle_InState_SourceTextModule_4_5, DirectHandle_InState_SourceTextModule_5,
    DirectHandle_InState_SourceTextModule_5_4_6, DirectHandle_InState_SourceTextModule_5_6,
    DirectHandle_InState_SourceTextModule_6, DirectHandle_InState_SourceTextModule_7,
    DirectHandle_JSAsyncFunctionObject, DirectHandle_JSFunction, DirectHandle_JSGeneratorObject,
    DirectHandle_JSMessageObject, DirectHandle_JSModuleNamespace, DirectHandle_JSObject, DirectHandle_JSPromise,
    DirectHandle_Module, DirectHandle_ModuleRequest, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ObjectHashTable, DirectHandle_ScopeInfo, DirectHandle_SharedFunctionInfo,
    DirectHandle_SourceTextModule, DirectHandle_SourceTextModuleInfo, DirectHandle_SourceTextModuleInfoEntry,
    DirectHandle_StackTraceInfo, DirectHandle_String_, DirectHandle_a0a7, Handle_338b, Handle_8116, Handle_Cell,
    Handle_InState_SourceTextModule_1, Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_3,
    Handle_InState_SourceTextModule_4, Handle_InState_SourceTextModule_5, Handle_InState_SourceTextModule_5_6,
    Handle_InState_SourceTextModule_6, Handle_Module, Handle_Object, Handle_ObjectHashTable, Handle_Script,
    Handle_SharedFunctionInfo, Handle_SourceTextModule, Handle_String_, Handle_Union_JSObject_TheHole,
    direct_handle_SourceTextModule, handle_Module, handle_Object, handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSGeneratorObject, MaybeDirectHandle_JSPromise, MaybeDirectHandle_Object, MaybeHandle_Cell,
    MaybeHandle_JSObject, MaybeHandle_String_,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bit_field_group::{internal_BitFieldGroup_Flags_u32_09366, internal_BitFieldGroup_Flags_u32_acff5};
use crate::src::objects::casting::{
    Cast_4cfd, Cast_Cell_Object_Handle, Cast_Cell_Object_Tagged, Cast_JSFunction_6ab4, Cast_JSObject_50b8,
    Cast_JSPromise_9add, Cast_ModuleRequest_Object_Tagged, Cast_Module_Object_Tagged, Cast_Script_HeapObject_Tagged,
    Cast_Script_Object_Handle, Cast_SourceTextModule_Module_Handle, Cast_SourceTextModule_Module_Tagged,
    Cast_String__Object_DirectHandle, Cast_String__Object_Handle, Cast_String__Object_Tagged,
    Cast_String__String__Tagged, Cast_String__c240, Cast_ae00, Cast_b90c, Cast_d0ba, Cast_e874, Cast_f86f,
    CheckedCast_299e, CheckedCast_383a, CheckedCast_96ac, CheckedCast_JSFunction_398e,
    CheckedCast_Module_Object_Tagged, CheckedCast_c281, CheckedCast_c651, TryCast_SourceTextModule_Module_Handle,
    TryCast_ae07,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_ObjectHashTable_132a, ObjectHashTableBase_ObjectHashTable_cadf,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, IsCell, IsSourceTextModule_Tagged_HeapObject};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{
    Module, ModuleHandleEqual, ModuleHandleHash, Module_InState_SourceTextModule_1,
    Module_InState_SourceTextModule_1_2, Module_InState_SourceTextModule_2,
    Module_InState_SourceTextModule_2_3_4_5_6_7, Module_InState_SourceTextModule_4,
    Module_InState_SourceTextModule_4_5, Module_InState_SourceTextModule_5, Module_InState_SourceTextModule_5_6,
    Module_Status, Module_UserResolveCallbacks, UnorderedModuleSet,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_0e25, Tagged_ArrayList, Tagged_Cell, Tagged_FixedArray, Tagged_JSAsyncFunctionObject, Tagged_JSFunction,
    Tagged_JSGeneratorObject, Tagged_Object, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_SourceTextModule,
    Tagged_String_, Tagged_Union_JSObject_TheHole, Tagged_Union_JSPromise_Undefined,
    Tagged_Union_SourceTextModule_TheHole, Tagged_Union_String__Undefined, Tagged_Union_TheHole_JSObject,
};
use crate::src::objects::tagged_field::{
    TaggedMember_9752, TaggedMember_ArrayList, TaggedMember_FixedArray, TaggedMember_Smi, TaggedMember_String_,
    TaggedMember_Union_SourceTextModule_TheHole, TaggedMember_Union_String__Undefined,
    TaggedMember_Union_TheHole_JSObject, internal_SmiBitFieldMember_Flags_9889c,
    internal_SmiBitFieldMember_Flags_bf934,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{ZoneAllocator_3298, ZoneAllocator_Handle_String_, ZoneAllocator_da50};
use crate::src::zone::zone_containers::{
    ZoneForwardList_2181, ZoneForwardList_4c22, ZoneSet_8e61, ZoneStack_1ce8, ZoneVector_Handle_Module,
    ZoneVector_Handle_SourceTextModule,
};

impl ModuleRequest {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        specifier: Tagged_String_,
        phase: ModuleImportPhase,
        import_attributes: Tagged_FixedArray,
        position: i32,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).module_request_map());
        TaggedMember_String_::ctor(&raw mut (*this).specifier_, witness, specifier);
        TaggedMember_FixedArray::ctor(&raw mut (*this).import_attributes_, witness, import_attributes);
        internal_SmiBitFieldMember_Flags_9889c::ctor(
            &raw mut (*this).flags_,
            ModuleRequest_Flags::new().with_phase(phase).with_position(position as u32),
        );
    }

    #[inline]
    pub unsafe fn specifier(this: *const Self) -> Tagged_String_ { (*this).specifier_.load() }

    #[inline]
    pub unsafe fn import_attributes(this: *const Self) -> Tagged_FixedArray { (*this).import_attributes_.load() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> ModuleRequest_Flags { (*this).flags_.load() }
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
        TaggedMember_Union_String__Undefined::ctor(&raw mut (*this).export_name_, witness, export_name);
        TaggedMember_Union_String__Undefined::ctor(&raw mut (*this).local_name_, witness, local_name);
        TaggedMember_Union_String__Undefined::ctor(&raw mut (*this).import_name_, witness, import_name);
        TaggedMember_Smi::ctor(&raw mut (*this).module_request_, Smi::FromInt(module_request));
        TaggedMember_Smi::ctor(&raw mut (*this).cell_index_, Smi::FromInt(cell_index));
        TaggedMember_Smi::ctor(&raw mut (*this).beg_pos_, Smi::FromInt(beg_pos));
        TaggedMember_Smi::ctor(&raw mut (*this).end_pos_, Smi::FromInt(end_pos));
    }

    #[inline]
    pub unsafe fn export_name(this: *const Self) -> Tagged_Union_String__Undefined { (*this).export_name_.load() }

    #[inline]
    pub unsafe fn import_name(this: *const Self) -> Tagged_Union_String__Undefined { (*this).import_name_.load() }

    #[inline]
    pub unsafe fn module_request(this: *const Self) -> i32 { (*this).module_request_.load().value() }

    #[inline]
    pub unsafe fn cell_index(this: *const Self) -> i32 { (*this).cell_index_.load().value() }

    #[inline]
    pub unsafe fn beg_pos(this: *const Self) -> i32 { (*this).beg_pos_.load().value() }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos_.load().value() }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn code(this: *const Self) -> Tagged_0e25 { (*this).code_.load() }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, value: Tagged_0e25, mode: WriteBarrierMode) {
        TaggedMember_9752::store(&raw mut (*this).code_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> Tagged_FixedArray { (*this).regular_exports_.load() }

    #[inline]
    pub unsafe fn set_regular_exports(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).regular_exports_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> Tagged_FixedArray { (*this).regular_imports_.load() }

    #[inline]
    pub unsafe fn set_regular_imports(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).regular_imports_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn requested_modules(this: *const Self) -> Tagged_FixedArray { (*this).requested_modules_.load() }

    #[inline]
    pub unsafe fn set_requested_modules(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).requested_modules_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn import_meta(this: *const Self, tag: AcquireLoadTag) -> Tagged_Union_TheHole_JSObject {
        TaggedMember_Union_TheHole_JSObject::Acquire_Load(&raw const (*this).import_meta_)
    }

    #[inline]
    pub unsafe fn set_import_meta(
        this: *mut Self,
        value: Tagged_Union_TheHole_JSObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_TheHole_JSObject::Release_Store(
            &raw mut (*this).import_meta_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cycle_root(this: *const Self) -> Tagged_Union_SourceTextModule_TheHole { (*this).cycle_root_.load() }

    #[inline]
    pub unsafe fn set_cycle_root(
        this: *mut Self,
        value: Tagged_Union_SourceTextModule_TheHole,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_SourceTextModule_TheHole::store(
            &raw mut (*this).cycle_root_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn async_parent_modules(this: *const Self) -> Tagged_ArrayList { (*this).async_parent_modules_.load() }

    #[inline]
    pub unsafe fn set_async_parent_modules(this: *mut Self, value: Tagged_ArrayList, mode: WriteBarrierMode) {
        TaggedMember_ArrayList::store(&raw mut (*this).async_parent_modules_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { (*this).dfs_index_.load().value() }

    #[inline]
    pub unsafe fn set_dfs_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).dfs_index_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 { (*this).dfs_ancestor_index_.load().value() }

    #[inline]
    pub unsafe fn set_dfs_ancestor_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).dfs_ancestor_index_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn pending_async_dependencies(this: *const Self) -> i32 {
        (*this).pending_async_dependencies_.load().value()
    }

    #[inline]
    pub unsafe fn set_pending_async_dependencies(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).pending_async_dependencies_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> SourceTextModule_Flags { (*this).flags_.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SourceTextModule_Flags) {
        internal_SmiBitFieldMember_Flags_bf934::store(&raw mut (*this).flags_, value);
    }
}

impl Module_InState_SourceTextModule_1 {
    #[inline]
    pub unsafe fn sfi(this: *const Self) -> Tagged_SharedFunctionInfo {
        CheckedCast_c281(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

impl Module_InState_SourceTextModule_2 {
    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged_JSFunction {
        CheckedCast_JSFunction_398e(
            SourceTextModule::code(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl Module_InState_SourceTextModule_4_5 {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged_JSGeneratorObject {
        CheckedCast_c651(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

impl Module_InState_SourceTextModule_5 {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged_JSGeneratorObject {
        CheckedCast_c651(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

impl Module_InState_SourceTextModule_4_5 {
    #[inline]
    pub unsafe fn async_function_object(this: *const Self) -> Tagged_JSAsyncFunctionObject {
        CheckedCast_383a(SourceTextModule::code(this as *const SourceTextModule), SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleHash {
    pub _empty: u8,
}

impl StringHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, string: DirectHandle_String_) -> usize {
        Name::EnsureHash(string.op_arrow().op_arrow().op_arrow() as *mut Name) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleEqual {
    pub _empty: u8,
}

impl StringHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle_String_, rhs: DirectHandle_String_) -> bool {
        String_::Equals(lhs.op_arrow().op_arrow().op_arrow(), rhs.op_deref())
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
        unordered_set_Handle_String__a37c::ctor(
            this as *mut unordered_set_Handle_String__a37c,
            2,
            &rt::zeroed!(StringHandleHash),
            &rt::zeroed!(StringHandleEqual),
            &ZoneAllocator_Handle_String_::new(zone),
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
        unordered_map_Handle_String__9318::dtor(this as *mut unordered_map_Handle_String__9318);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_map_Handle_String__9318::ctor(
            this as *mut unordered_map_Handle_String__9318,
            2,
            rt::zeroed!(StringHandleHash),
            rt::zeroed!(StringHandleEqual),
            ZoneAllocator_3298::new(zone),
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
        unordered_map_Handle_Module_0548::dtor(this as *mut unordered_map_Handle_Module_0548);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_map_Handle_Module_0548::ctor(
            this as *mut unordered_map_Handle_Module_0548,
            2,
            rt::zeroed!(ModuleHandleHash),
            rt::zeroed!(ModuleHandleEqual),
            ZoneAllocator_da50::new(zone),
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
    pub unsafe fn call(self, lhs: DirectHandle_SourceTextModule, rhs: DirectHandle_SourceTextModule) -> bool {
        SourceTextModule::async_evaluation_ordinal(lhs.op_arrow().op_arrow().op_arrow())
            < SourceTextModule::async_evaluation_ordinal(rhs.op_arrow().op_arrow().op_arrow())
    }
}

impl SourceTextModule {
    pub unsafe fn GetSharedFunctionInfo(this: *const Self) -> Tagged_SharedFunctionInfo {
        match Module::status(this as *const Module) {
            Module::kUnlinked | Module::kPreLinking => {
                return Cast_ae00(Self::code(this), SourceLocation::CurrentIfDebug());
            }
            Module::kLinking => {
                return JSFunction::shared(
                    Cast_JSFunction_6ab4(Self::code(this), SourceLocation::CurrentIfDebug()).op_arrow(),
                );
            }
            Module::kLinked | Module::kEvaluating | Module::kEvaluatingAsync | Module::kEvaluated => {
                return JSFunction::shared(
                    JSGeneratorObject::function(
                        Cast_d0ba(Self::code(this), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .op_arrow(),
                );
            }
            Module::kEvaluatedError => return Cast_ae00(Self::code(this), SourceLocation::CurrentIfDebug()),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetScript(this: *const Self) -> Tagged_Script {
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(Self::GetSharedFunctionInfo(this).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ExportIndex(cell_index: i32) -> i32 { cell_index.wrapping_sub(1) }

    pub unsafe fn ImportIndex(cell_index: i32) -> i32 { cell_index.wrapping_neg().wrapping_sub(1) }

    pub unsafe fn CreateIndirectExport(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        name: DirectHandle_String_,
        entry: DirectHandle_SourceTextModuleInfoEntry,
    ) {
        let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(module.op_arrow().op_arrow().op_arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
            isolate,
            exports,
            DirectHandle_Object::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_SourceTextModuleInfoEntry(entry),
        );
        Module_InState_SourceTextModule_1::set_exports(
            module.op_arrow().op_arrow().op_arrow(),
            exports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CreateExport(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        cell_index: i32,
        names: DirectHandle_FixedArray,
    ) {
        let names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let cell = DirectHandle_Cell::new_Cell(Factory::NewCell(Isolate::factory(isolate)));
        TaggedArrayBase_FixedArray_Object::set(
            Self::regular_exports(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            Self::ExportIndex(cell_index) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(cell.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(module.op_arrow().op_arrow().op_arrow() as *const Module),
            isolate,
        );
        for i in 0..names_len {
            let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
                isolate,
                exports,
                DirectHandle_Object::new_String__DirectHandle_String_(name),
                DirectHandle_Object::new_Cell_DirectHandle_Cell(cell),
            );
        }
        Module_InState_SourceTextModule_1::set_exports(
            module.op_arrow().op_arrow().op_arrow(),
            exports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn GetCell(this: *mut Self, cell_index: i32) -> Tagged_Cell {
        let mut cell = Tagged_Object::new();
        match SourceTextModuleDescriptor::GetCellIndexKind(cell_index) {
            SourceTextModuleDescriptor::kImport => {
                cell = TaggedArrayBase_FixedArray_Object::get(
                    Self::regular_imports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    Self::ImportIndex(cell_index) as u32,
                );
            }
            SourceTextModuleDescriptor::kExport => {
                cell = TaggedArrayBase_FixedArray_Object::get(
                    Self::regular_exports(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    Self::ExportIndex(cell_index) as u32,
                );
            }
            SourceTextModuleDescriptor::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        Cast_Cell_Object_Tagged(cell, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn LoadVariable(
        isolate: *mut Isolate,
        module: DirectHandle_SourceTextModule,
        cell_index: i32,
    ) -> Handle_Object {
        let value = Cell::value(Self::GetCell(module.op_arrow().op_arrow().op_arrow(), cell_index).op_arrow());
        handle_Object(value, isolate)
    }

    pub unsafe fn StoreVariable(module: DirectHandle_SourceTextModule, cell_index: i32, value: DirectHandle_Object) {
        Cell::set_value(
            Self::GetCell(module.op_arrow().op_arrow().op_arrow(), cell_index).op_arrow(),
            value.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: Handle_338b,
        module_specifier: DirectHandle_String_,
        export_name: Handle_String_,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle_Cell {
        let object = Handle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                Module::exports(module.op_arrow().op_arrow() as *const Module).op_arrow()
                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String_(export_name),
            ),
            isolate,
        );
        if IsCell(object.op_deref()) {
            // Already resolved (e.g. because it's a local export).
            return MaybeHandle_Cell::new_Cell(Cast_Cell_Object_Handle(object, SourceLocation::CurrentIfDebug()));
        }
        // Check for cycle before recursing.
        // Attempt insertion with a null string set.
        let result = unordered_map_Handle_Module_0548::insert(
            resolve_set as *mut unordered_map_Handle_Module_0548,
            &mut pair_0776::new_ead8(module, &mut std::ptr::null_mut::<rt::c_void>()),
        );
        let name_set: *mut *mut UnorderedStringSet = &raw mut (*result.first.op_arrow()).second;
        if result.second {
            // |module| wasn't in the map previously, so allocate a new name set.
            let mut zone = Module_ResolveSet::zone(resolve_set);
            *name_set = Zone::New_UnorderedStringSet_Zone_ptr_ref(zone, &raw mut zone);
        } else if unordered_set_Handle_String__a37c::count(
            *name_set as *const unordered_set_Handle_String__a37c,
            &raw const export_name,
        ) != 0
        {
            // Cycle detected.
            if must_resolve {
                Isolate::ThrowAt(
                    isolate,
                    DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_Handle_String__cee4(
                        Isolate::factory(isolate),
                        message_template::kCyclicModuleDependency,
                        export_name,
                        module_specifier,
                    )),
                    &raw mut loc,
                );
                return MaybeHandle_Cell::new();
            }
            return MaybeHandle_Cell::new();
        }
        unordered_set_Handle_String__a37c::insert(
            *name_set as *mut unordered_set_Handle_String__a37c,
            &raw const export_name,
        );
        if IsTheHole(object.op_deref()) {
            return Self::ResolveExportUsingStarExports(
                isolate,
                DirectHandle_a0a7::new_4102(module),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            );
        }
        let linking_module = CheckedCast_96ac(module, SourceLocation::CurrentIfDebug());
        // Not yet resolved indirect export.
        let entry = Cast_b90c(object, SourceLocation::CurrentIfDebug());
        let import_name: MaybeHandle_String_ = if IsUndefined_Tagged_HeapObject(
            SourceTextModuleInfoEntry::import_name(entry.op_arrow().op_arrow()).base,
        ) {
            MaybeHandle_String_::new()
        } else {
            MaybeHandle_String_::new_String_(handle_String_(
                Cast_String__c240(
                    SourceTextModuleInfoEntry::import_name(entry.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ))
        };
        let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Self::GetScript(linking_module.op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let mut new_loc = rt::room!(MessageLocation);
        MessageLocation::ctor_Handle_Script_i32_i32(
            &raw mut new_loc,
            script,
            SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().op_arrow()),
            SourceTextModuleInfoEntry::end_pos(entry.op_arrow().op_arrow()),
        );
        let mut cell = Handle_Cell::new();
        if !Self::ResolveImport(
            isolate,
            DirectHandle_a0a7::new_InState_SourceTextModule_1_2(linking_module),
            import_name,
            SourceTextModuleInfoEntry::module_request(entry.op_arrow().op_arrow()),
            new_loc,
            must_resolve,
            resolve_set,
        )
        .ToHandle_Cell(&raw mut cell)
        {
            return MaybeHandle_Cell::new();
        }
        // The export table may have changed but the entry in question should be
        // unchanged.
        let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(linking_module.op_arrow().op_arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
            isolate,
            exports,
            DirectHandle_Object::new_String_(export_name),
            DirectHandle_Object::new_Cell(cell),
        );
        Module_InState_SourceTextModule_1_2::set_exports(
            linking_module.op_arrow().op_arrow(),
            exports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeHandle_Cell::new_Cell(cell)
    }

    pub unsafe fn ResolveImport(
        isolate: *mut Isolate,
        module: DirectHandle_a0a7,
        maybe_name: MaybeHandle_String_,
        module_request_index: i32,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle_Cell {
        let module_request = DirectHandle_ModuleRequest::new(
            Cast_ModuleRequest_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    SourceTextModuleInfo::module_requests(
                        Self::info(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    module_request_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let phase = ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow());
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
                    cell.op_arrow().op_arrow(),
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::requested_modules(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        module_request_index as u32,
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                MaybeHandle_Cell::new_Cell(cell)
            }
            module_import_phase::kDefer | module_import_phase::kEvaluation => {
                let requested_module = Handle_Module::new_Tagged_Module(
                    CheckedCast_Module_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            Self::requested_modules(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            module_request_index as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let module_specifier = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                    Cast_String__String__Tagged(
                        ModuleRequest::specifier(module_request.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                let mut name = Handle_String_::new();
                if maybe_name.ToHandle_String_(&raw mut name) {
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
                    MaybeHandle_Cell::new_Cell(Module::GetModuleNamespaceCell(isolate, requested_module, phase))
                }
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ResolveExportUsingStarExports(
        isolate: *mut Isolate,
        module: DirectHandle_a0a7,
        module_specifier: DirectHandle_String_,
        export_name: Handle_String_,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle_Cell {
        if !String_::Equals(
            export_name.op_arrow().op_arrow(),
            Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).default_string()),
        ) {
            // Go through all star exports looking for the given name.  If multiple star
            // exports provide the name, make sure they all map it to the same cell.
            let mut unique_cell = Handle_Cell::new();
            let special_exports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                SourceTextModuleInfo::special_exports(
                    Self::info(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow(),
                ),
                isolate,
            );
            let special_exports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*special_exports.op_arrow().op_arrow().op_arrow()).base.base,
            ));
            for i in 0..special_exports_len {
                let entry = DirectHandle_SourceTextModuleInfoEntry::new(
                    Cast_e874(
                        TaggedArrayBase_FixedArray_Object::get(
                            special_exports.op_arrow().op_arrow().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                if !IsUndefined_Tagged_HeapObject(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().op_arrow().op_arrow()).base,
                ) {
                    continue;
                }
                let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
                    Self::GetScript(module.op_arrow().op_arrow().op_arrow() as *const Self),
                    isolate,
                );
                let mut new_loc = rt::room!(MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32(
                    &raw mut new_loc,
                    script,
                    SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().op_arrow().op_arrow()),
                    SourceTextModuleInfoEntry::end_pos(entry.op_arrow().op_arrow().op_arrow()),
                );
                let mut cell = Handle_Cell::new();
                if Self::ResolveImport(
                    isolate,
                    module,
                    MaybeHandle_String_::new_String_(export_name),
                    SourceTextModuleInfoEntry::module_request(entry.op_arrow().op_arrow().op_arrow()),
                    new_loc,
                    false,
                    resolve_set,
                )
                .ToHandle_Cell(&raw mut cell)
                {
                    if unique_cell.base.is_null() {
                        unique_cell = cell;
                    }
                    if unique_cell.op_deref().base.base.op_ne_1_usize(cell.op_deref().base.base) {
                        Isolate::ThrowAt(
                            isolate,
                            DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_cd22(
                                Isolate::factory(isolate),
                                message_template::kAmbiguousExport,
                                module_specifier,
                                export_name,
                            )),
                            &raw mut loc,
                        );
                        return MaybeHandle_Cell::new();
                    }
                } else if Isolate::has_exception(isolate) {
                    return MaybeHandle_Cell::new();
                }
            }
            if !unique_cell.base.is_null() {
                // Found a unique star export for this name.
                let mut linking_module = DirectHandle_InState_SourceTextModule_1_2::new();
                if TryCast_ae07(module, &raw mut linking_module) {
                    let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
                        Module::exports(linking_module.op_arrow().op_arrow().op_arrow() as *const Module),
                        isolate,
                    );
                    exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
                        isolate,
                        exports,
                        DirectHandle_Object::new_String_(export_name),
                        DirectHandle_Object::new_Cell(unique_cell),
                    );
                    Module_InState_SourceTextModule_1_2::set_exports(
                        linking_module.op_arrow().op_arrow().op_arrow(),
                        exports.op_deref(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                return MaybeHandle_Cell::new_Cell(unique_cell);
            }
        }
        // Unresolvable.
        if must_resolve {
            Isolate::ThrowAt(
                isolate,
                DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_cd22(
                    Isolate::factory(isolate),
                    message_template::kUnresolvableExport,
                    module_specifier,
                    export_name,
                )),
                &raw mut loc,
            );
            return MaybeHandle_Cell::new();
        }
        MaybeHandle_Cell::new()
    }

    pub unsafe fn PrepareInstantiate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_1,
        context: Local_Context,
        callbacks: *const Module_UserResolveCallbacks,
    ) -> bool {
        // Obtain requested modules.
        let module_info = DirectHandle_SourceTextModuleInfo::new_Tagged_SourceTextModuleInfo(
            Self::info(module.op_arrow().op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let module_requests = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::module_requests(module_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::requested_modules(module.op_arrow().op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let module_requests_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*module_requests.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..module_requests_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let specifier = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                ModuleRequest::specifier(module_request.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let import_attributes = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                ModuleRequest::import_attributes(module_request.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            match ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) {
                module_import_phase::kDefer | module_import_phase::kEvaluation => {
                    let mut api_requested_module = Local_Module::new();
                    if !(*callbacks).module_callback().read_unaligned().is_none() {
                        if !MaybeLocal_Module::ToLocal_Module(
                            &rt::known((*callbacks).module_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier)),
                                rt::same_bytes(Utils::FixedArrayToLocal(import_attributes)),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                    DirectHandle_Module::new_InState_SourceTextModule_1(module),
                                )),
                            ),
                            &raw mut api_requested_module,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal_Module::ToLocal_Module(
                        &rt::known((*callbacks).module_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                DirectHandle_Module::new_InState_SourceTextModule_1(module),
                            )),
                        ),
                        &raw mut api_requested_module,
                    ) {
                        return false;
                    }
                    let requested_module = Utils::OpenDirectHandle_Module_ptr(
                        Local_Module::op_deref(&raw const api_requested_module),
                        false,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(requested_module.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                module_import_phase::kSource => {
                    let mut api_requested_module_source = Local_Object::new();
                    if !(*callbacks).source_callback().read_unaligned().is_none() {
                        if !MaybeLocal_Object::ToLocal_Object(
                            &rt::known((*callbacks).source_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_String_(specifier)),
                                rt::same_bytes(Utils::FixedArrayToLocal(import_attributes)),
                                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                    DirectHandle_Module::new_InState_SourceTextModule_1(module),
                                )),
                            ),
                            &raw mut api_requested_module_source,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal_Object::ToLocal_Object(
                        &rt::known((*callbacks).source_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::ToLocal_DirectHandle_Module(
                                DirectHandle_Module::new_InState_SourceTextModule_1(module),
                            )),
                        ),
                        &raw mut api_requested_module_source,
                    ) {
                        return false;
                    }
                    let requested_module_source = Utils::OpenDirectHandle_Object_ptr(
                        Local_Object::op_deref(&raw const api_requested_module_source),
                        false,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i,
                        Tagged_Object::new_TaggedImpl_1_usize(requested_module_source.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Recurse.
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kSource {
                continue;
            }
            let requested_module = Handle_Module::new_Tagged_Module(
                Cast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
        let n = SourceTextModuleInfo::RegularExportCount(module_info.op_arrow().op_arrow().op_arrow());
        while i < n {
            let cell_index =
                SourceTextModuleInfo::RegularExportCellIndex(module_info.op_arrow().op_arrow().op_arrow(), i as i32);
            let export_names = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                SourceTextModuleInfo::RegularExportExportNames(module_info.op_arrow().op_arrow().op_arrow(), i as i32),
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
        let special_exports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::special_exports(module_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let special_exports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*special_exports.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle_SourceTextModuleInfoEntry::new(
                Cast_e874(
                    TaggedArrayBase_FixedArray_Object::get(
                        special_exports.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let export_name = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                isolate,
            );
            if IsUndefined(export_name.op_deref()) {
                continue;
            }
            Self::CreateIndirectExport(
                isolate,
                module,
                Cast_String__Object_DirectHandle(export_name, SourceLocation::CurrentIfDebug()),
                entry,
            );
        }
        true
    }

    pub unsafe fn TransitionToLinking(
        isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_1,
        stack: *mut ZoneForwardList_4c22,
        dfs_index: *mut u32,
    ) -> Handle_InState_SourceTextModule_2 {
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            Module_InState_SourceTextModule_1::sfi(module.op_arrow().op_arrow()),
            isolate,
        );
        let function: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                shared,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
        };
        Self::set_code(
            module.op_arrow().op_arrow() as *mut Self,
            Tagged_0e25::new_JSFunction(function.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        let linking = Module::TransitionStatus_2_Handle_SourceTextModule_1(module);
        Self::set_dfs_index(linking.op_arrow().op_arrow() as *mut Self, *dfs_index as i32);
        Self::set_dfs_ancestor_index(linking.op_arrow().op_arrow() as *mut Self, *dfs_index as i32);
        *dfs_index = (*dfs_index).wrapping_add(1);
        forward_list_7333::push_front(stack as *mut forward_list_7333, &raw const linking);
        linking
    }

    pub unsafe fn RunInitializationCode(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_2,
    ) -> MaybeDirectHandle_JSGeneratorObject {
        let function = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Module_InState_SourceTextModule_2::function(module.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        let scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
            SharedFunctionInfo::scope_info(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        let context = Factory::NewModuleContext(
            Isolate::factory(isolate),
            DirectHandle_SourceTextModule::new_InState_SourceTextModule_2(module),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            scope_info,
        );
        JSFunction::set_context(function.op_arrow().op_arrow().op_arrow(), context.op_deref(), UPDATE_WRITE_BARRIER);
        let maybe_generator = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
            receiver,
            Vector_const_DirectHandle_Object::new(),
        ));
        let mut generator = DirectHandle_Object::new();
        if !maybe_generator.ToHandle_Object(&raw mut generator) {
            return MaybeDirectHandle_JSGeneratorObject::new();
        }
        MaybeDirectHandle_JSGeneratorObject::new_JSGeneratorObject(Cast_4cfd(
            generator,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    // https://tc39.es/ecma262/#sec-innermodulelinking and
    // https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn TransitionComponent_4_Lambda(
        module: DirectHandle_InState_SourceTextModule_4,
        stack: *mut ZoneForwardList_2181,
        trace_status: Module_Status,
        transition_ancestor: *mut SourceTextModule_TransitionComponentAfterEvaluation_Lambda,
    ) {
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if Module_InState_SourceTextModule_4::dfs_ancestor_index(module.op_arrow().op_arrow().op_arrow())
            == Module_InState_SourceTextModule_4::dfs_index(module.op_arrow().op_arrow().op_arrow())
        {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *forward_list_3a85::front(stack as *mut forward_list_3a85);
                // ii. Remove the last element of stack.
                forward_list_3a85::pop_front(stack as *mut forward_list_3a85);
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor.op_deref().base.base.op_eq_1_usize(module.op_deref().base.base);
                SourceTextModule_TransitionComponentAfterEvaluation_Lambda::call(transition_ancestor, ancestor);
                if done {
                    break;
                }
            }
        }
    }

    pub unsafe fn TransitionComponent_2_Lambda(
        module: DirectHandle_InState_SourceTextModule_2,
        stack: *mut ZoneForwardList_4c22,
        trace_status: Module_Status,
        transition_ancestor: *mut SourceTextModule_TransitionComponentToLinked_Lambda,
    ) {
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if Module_InState_SourceTextModule_2::dfs_ancestor_index(module.op_arrow().op_arrow().op_arrow())
            == Module_InState_SourceTextModule_2::dfs_index(module.op_arrow().op_arrow().op_arrow())
        {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *forward_list_7333::front(stack as *mut forward_list_7333);
                // ii. Remove the last element of stack.
                forward_list_7333::pop_front(stack as *mut forward_list_7333);
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor.op_deref().base.base.op_eq_1_usize(module.op_deref().base.base);
                SourceTextModule_TransitionComponentToLinked_Lambda::call(transition_ancestor, ancestor);
                if done {
                    break;
                }
            }
        }
    }

    // https://tc39.es/ecma262/#sec-innermodulelinking
    pub unsafe fn TransitionComponentToLinked(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_2,
        stack: *mut ZoneForwardList_4c22,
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
        rt::large!(generators, DirectHandleSmallVector_JSGeneratorObject_4);
        DirectHandleSmallVector_JSGeneratorObject_4::ctor_Isolate(generators, isolate);
        let _generators = rt::guard(generators);
        if Module_InState_SourceTextModule_2::dfs_ancestor_index(module.op_arrow().op_arrow().op_arrow())
            == Module_InState_SourceTextModule_2::dfs_index(module.op_arrow().op_arrow().op_arrow())
        {
            let mut found: bool = false;
            let range_1: *mut ZoneForwardList_4c22 = stack;
            let mut begin_1 = forward_list_7333::begin(range_1 as *mut forward_list_7333);
            let end_1 = forward_list_7333::end(range_1 as *mut forward_list_7333);
            while op_ne___forward_list_iterator_c1cd_ref(begin_1, end_1) {
                let required_module = DirectHandle_InState_SourceTextModule_2::new_InState_SourceTextModule_2(
                    *__forward_list_iterator_c1cd::op_deref(&raw const begin_1),
                );
                let mut generator = DirectHandle_JSGeneratorObject::new();
                if !Self::RunInitializationCode(isolate, required_module).ToHandle_JSGeneratorObject(&raw mut generator)
                {
                    return false;
                }
                DirectHandleSmallVector_JSGeneratorObject_4::push_back(generators, generator);
                if required_module.op_deref().base.base.op_eq_1_usize(module.op_deref().base.base) {
                    found = true;
                    break;
                }
                __forward_list_iterator_c1cd::op_inc(&raw mut begin_1);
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
            ancestor.op_arrow().op_arrow() as *mut SourceTextModule,
            Tagged_0e25::new_JSGeneratorObject(
                (*WrappedIterator_ec79::op_post_inc((*this).gen_it, 0).op_deref()).op_deref(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Module::TransitionStatus_3_Handle_SourceTextModule_2(ancestor);
    }
}

impl SourceTextModule {
    // https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn TransitionComponentAfterEvaluation(
        mut module: DirectHandle_InState_SourceTextModule_4,
        stack: *mut ZoneForwardList_2181,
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
        // ix. Set requiredModule.[[CycleRoot]] to module.
        SourceTextModule::set_cycle_root(
            ancestor.op_arrow().op_arrow() as *mut SourceTextModule,
            Tagged_Union_SourceTextModule_TheHole::new_InState_SourceTextModule_4((*(*this).module).op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // v. If requiredModule.[[AsyncEvaluation]] is false, set
        //    requiredModule.[[Status]] to EVALUATED.
        // vi. Else, set requiredModule.[[Status]] to EVALUATING-ASYNC.
        if SourceTextModule::HasAsyncEvaluationOrdinal(ancestor.op_arrow().op_arrow() as *const SourceTextModule) {
            Module::TransitionStatus_5_Handle_SourceTextModule_4(ancestor);
        } else {
            Module::TransitionStatus_6_Handle_SourceTextModule_4(ancestor);
        }
    }
}

impl SourceTextModule {
    pub unsafe fn FinishInstantiate(
        isolate: *mut Isolate,
        pre_linking_module: Handle_InState_SourceTextModule_1,
        stack: *mut ZoneForwardList_4c22,
        dfs_index: *mut u32,
        zone: *mut Zone,
        depth: u32,
        max_depth: *mut u32,
    ) -> bool {
        // Instantiate SharedFunctionInfo and mark module as instantiating for
        // the recursion.
        let mut module = Self::TransitionToLinking(isolate, pre_linking_module, stack, dfs_index);
        // Recurse.
        let module_requests = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::module_requests(Self::info(module.op_arrow().op_arrow() as *const Self).op_arrow()),
            isolate,
        );
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::requested_modules(module.op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kSource {
                continue;
            }
            let requested_module = Handle_Module::new_Tagged_Module(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
        let script = Handle_Script::new_Tagged_Script_Isolate_ptr(
            Self::GetScript(module.op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let module_info = DirectHandle_SourceTextModuleInfo::new_Tagged_SourceTextModuleInfo(
            Self::info(module.op_arrow().op_arrow() as *const Self),
            isolate,
        );
        // Resolve imports (InitializeEnvironment step 7) and indirect exports
        // (InitializeEnvironment step 1).
        //
        // Note: Environment and namespace creation (InitializeEnvironment steps 5-6
        // and 7.b-26) is performed by RunInitializationCode in
        // TransitionComponentToLinked once all imports and indirect exports in the
        // strongly connected component are resolved.
        let regular_imports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::regular_imports(module_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let regular_imports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*regular_imports.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..regular_imports_len {
            let entry = DirectHandle_SourceTextModuleInfoEntry::new(
                Cast_e874(
                    TaggedArrayBase_FixedArray_Object::get(
                        regular_imports.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = Handle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__c240(
                    SourceTextModuleInfoEntry::import_name(entry.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let mut loc = rt::room!(MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(
                &raw mut loc,
                script,
                SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().op_arrow().op_arrow()),
                SourceTextModuleInfoEntry::end_pos(entry.op_arrow().op_arrow().op_arrow()),
            );
            let mut resolve_set = rt::room!(Module_ResolveSet);
            Module_ResolveSet::ctor(&raw mut resolve_set, zone);
            let _resolve_set = rt::guard(&raw mut resolve_set);
            let mut cell = DirectHandle_Cell::new();
            if !Self::ResolveImport(
                isolate,
                DirectHandle_a0a7::new_InState_SourceTextModule_2(module),
                MaybeHandle_String_::new_String_(name),
                SourceTextModuleInfoEntry::module_request(entry.op_arrow().op_arrow().op_arrow()),
                loc,
                true,
                &raw mut resolve_set,
            )
            .ToHandle_Cell_DirectHandle_Cell_ptr(&raw mut cell)
            {
                return false;
            }
            TaggedArrayBase_FixedArray_Object::set(
                Self::regular_imports(module.op_arrow().op_arrow() as *const Self).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                Self::ImportIndex(SourceTextModuleInfoEntry::cell_index(entry.op_arrow().op_arrow().op_arrow())) as u32,
                Tagged_Object::new_TaggedImpl_1_usize(cell.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        // Resolve indirect exports.
        let special_exports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::special_exports(module_info.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let special_exports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*special_exports.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle_SourceTextModuleInfoEntry::new(
                Cast_e874(
                    TaggedArrayBase_FixedArray_Object::get(
                        special_exports.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let name = Handle_Object::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    SourceTextModuleInfoEntry::export_name(entry.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                isolate,
            );
            if IsUndefined(name.op_deref()) {
                continue;
            }
            let mut loc = rt::room!(MessageLocation);
            MessageLocation::ctor_Handle_Script_i32_i32(
                &raw mut loc,
                script,
                SourceTextModuleInfoEntry::beg_pos(entry.op_arrow().op_arrow().op_arrow()),
                SourceTextModuleInfoEntry::end_pos(entry.op_arrow().op_arrow().op_arrow()),
            );
            let mut resolve_set = rt::room!(Module_ResolveSet);
            Module_ResolveSet::ctor(&raw mut resolve_set, zone);
            let _resolve_set_2 = rt::guard(&raw mut resolve_set);
            if Self::ResolveExport(
                isolate,
                Handle_338b::new_InState_SourceTextModule_2(module),
                DirectHandle_String_::new(),
                Cast_String__Object_Handle(name, SourceLocation::CurrentIfDebug()),
                loc,
                true,
                &raw mut resolve_set,
            )
            .base
            .is_null()
            {
                return false;
            }
        }
        Self::TransitionComponentToLinked(
            isolate,
            DirectHandle_InState_SourceTextModule_2::new_InState_SourceTextModule_2(module),
            stack,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_FinishInstantiate_Lambda_737 {
    // SyntheticModules go straight to kLinked so this must be a
    // SourceTextModule.
    pub module: *mut Handle_InState_SourceTextModule_2,
}

impl SourceTextModule_FinishInstantiate_Lambda_737 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_2) {
        // SyntheticModules go straight to kLinked so this must be a
        // SourceTextModule.
        Module_InState_SourceTextModule_2::UpdateDfsAncestorIndex(
            (*(*this).module).op_arrow().op_arrow(),
            Cast_f86f(m, SourceLocation::CurrentIfDebug()),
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
        module: Handle_8116,
        zone: *mut Zone,
        visited: *mut UnorderedModuleSet,
    ) {
        // Shortcut.
        if Module_InState_SourceTextModule_2_3_4_5_6_7::ExportsFinalized(module.op_arrow().op_arrow()) {
            return;
        }
        let cycle: bool = !unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
            visited as *mut unordered_set_Handle_Module_a8af,
            &mut Handle_Module::new_1c5a(module),
        )
        .second;
        if cycle {
            return;
        }
        let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(module.op_arrow().op_arrow() as *const Module),
            isolate,
        );
        let mut more_exports = rt::room!(UnorderedStringMap);
        UnorderedStringMap::ctor(&raw mut more_exports, zone);
        let _more_exports = rt::guard(&raw mut more_exports);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let special_exports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::special_exports(Self::info(module.op_arrow().op_arrow() as *const Self).op_arrow()),
            isolate,
        );
        let special_exports_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*special_exports.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle_SourceTextModuleInfoEntry::new(
                Cast_e874(
                    TaggedArrayBase_FixedArray_Object::get(
                        special_exports.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if !IsUndefined_Tagged_HeapObject(
                SourceTextModuleInfoEntry::export_name(entry.op_arrow().op_arrow().op_arrow()).base,
            ) {
                continue;
            }
            let _cmp = CmpEQImpl_c72d(
                ModuleRequest::phase(
                    Cast_ModuleRequest_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            SourceTextModuleInfo::module_requests(
                                Self::info(module.op_arrow().op_arrow() as *const Self).op_arrow(),
                            )
                            .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            SourceTextModuleInfoEntry::module_request(entry.op_arrow().op_arrow().op_arrow()) as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                module_import_phase::kEvaluation,
            );
            rt::check!(_cmp, V8_Fatal, c"Cast<ModuleRequest>(module->info()->module_requests()->get( entry->module_request())) ->phase() == ModuleImportPhase::kEvaluation");
            let requested_module = Handle_Module::new_Tagged_Module(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        Self::requested_modules(module.op_arrow().op_arrow() as *const Self).op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        SourceTextModuleInfoEntry::module_request(entry.op_arrow().op_arrow().op_arrow()) as u32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Recurse.
            let mut requested_stm = Handle_SourceTextModule::new();
            if TryCast_SourceTextModule_Module_Handle(requested_module, &raw mut requested_stm) {
                Self::FetchStarExports(
                    isolate,
                    CheckedCast_299e(requested_stm, SourceLocation::CurrentIfDebug()),
                    zone,
                    visited,
                );
            }
            // Collect all of [requested_module]'s exports that must be added to
            // [module]'s exports (i.e. to [exports]).  We record these in
            // [more_exports].  Ambiguities (conflicting exports) are marked by mapping
            // the name to undefined instead of a Cell.
            let requested_exports = DirectHandle_ObjectHashTable::new_Tagged_ObjectHashTable(
                Module::exports(requested_module.op_arrow().op_arrow()),
                isolate,
            );
            let mut range_1 = HashTableBase::IterateEntries(
                &raw const (*requested_exports.op_arrow().op_arrow().op_arrow()).base.base.base,
            );
            let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
            let end_1 = InternalIndex_Range::end(&raw mut range_1);
            while begin_1.op_ne(end_1) {
                'next: {
                    let index = InternalIndex::op_deref(&raw mut begin_1);
                    let mut key = Tagged_Object::new();
                    if !HashTable_ObjectHashTable_132a::ToKey_ReadOnlyRoots(
                        &raw mut (*requested_exports.op_arrow().op_arrow().op_arrow()).base.base,
                        roots,
                        index,
                        &raw mut key,
                    ) {
                        break 'next;
                    }
                    let name = Handle_String_::new_Tagged_String__Isolate_ptr(
                        Cast_String__Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                    if String_::Equals(
                        name.op_arrow().op_arrow(),
                        Tagged_String_::new_ReadOnly_InternalizedString(roots.default_string()),
                    ) {
                        break 'next;
                    }
                    if !IsTheHole(ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                        exports.op_arrow().op_arrow() as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                        DirectHandle_Object::new_String_(name),
                    )) {
                        break 'next;
                    }
                    let cell = Handle_Cell::new_Tagged_Cell(
                        Cast_Cell_Object_Tagged(
                            ObjectHashTableBase_ObjectHashTable_cadf::ValueAt(
                                requested_exports.op_arrow().op_arrow().op_arrow()
                                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                                index,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    let insert_result = unordered_map_Handle_String__9318::insert_5e2d(
                        &raw mut more_exports.base,
                        &mut make_pair_2f4a(name, cell),
                    );
                    if !insert_result.second {
                        let it = insert_result.first;
                        if !((*it.op_arrow()).second.op_deref().base.op_eq_1_usize(cell.op_deref().base.base)
                            || IsUndefined((*it.op_arrow()).second.op_deref()))
                        {
                            // Different star exports provide different cells for this name, hence
                            // mark the name as ambiguous.
                            (*it.op_arrow()).second = Handle_Object::new_Undefined(
                                FactoryBase_Factory::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                                ),
                            );
                        }
                    }
                }
                InternalIndex::op_inc(&raw mut begin_1);
            }
        }
        // Copy [more_exports] into [exports].
        let mut begin_2 = unordered_map_Handle_String__9318::begin(&raw mut more_exports.base);
        let end_2 = unordered_map_Handle_String__9318::end(&raw mut more_exports.base);
        while !op_eq___hash_map_iterator_4139_ref(begin_2, end_2) {
            'next: {
                let elem: *const pair_1640 = begin_2.op_deref();
                if IsUndefined((*elem).second.op_deref()) {
                    break 'next;
                }
                exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
                    isolate,
                    exports,
                    DirectHandle_Object::new_String_((*elem).first),
                    DirectHandle_Object::new_Object((*elem).second),
                );
            }
            __hash_map_iterator_4139::op_inc(&raw mut begin_2);
        }
        Module_InState_SourceTextModule_2_3_4_5_6_7::set_star_exports(
            module.op_arrow().op_arrow(),
            exports.op_deref(),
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
        let mut worklist = ZoneStack_1ce8::new(zone);
        let _worklist = rt::guard(&raw mut worklist);
        stack_f0ba::push(
            &raw mut worklist.base,
            &mut Handle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_6(start),
        );
        while !stack_f0ba::empty(&raw const worklist.base) {
            let module = *stack_f0ba::top(&raw mut worklist.base);
            stack_f0ba::pop(&raw mut worklist.base);
            // 1. For each Cyclic Module Record m of module.[[AsyncParentModules]], do
            let module_count = Self::AsyncParentModuleCount(module.op_arrow().op_arrow() as *mut Self);
            let mut i = module_count as i32;
            while {
                let v_1 = i;
                i = v_1.wrapping_sub(1);
                v_1
            } > 0
            {
                let m = Self::GetAsyncParentModule(module.op_arrow().op_arrow() as *mut Self, isolate, i as u32);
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
    pub worklist: *mut ZoneStack_1ce8,
}

impl SourceTextModule_GatherAvailableAncestors_Lambda_910 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_parent: Handle_InState_SourceTextModule_5) {
        if op_ne___tree_const_iterator_6317_ref(
            set_bdbb::find(
                *(*this).exec_list as *mut set_bdbb,
                &Handle_SourceTextModule::new_InState_SourceTextModule_5(evaluating_parent),
            ),
            set_bdbb::end(*(*this).exec_list as *mut set_bdbb),
        ) {
            return;
        }
        // iii. If m.[[CycleRoot]].[[EvaluationError]] is empty, then
        if Module::status(
            Module_InState_SourceTextModule_5::GetCycleRoot_Isolate_ptr(
                evaluating_parent.op_arrow().op_arrow(),
                *(*this).isolate,
            )
            .op_arrow()
            .op_arrow() as *const Module,
        ) != Module::kEvaluatedError
        {
            // 3. Set m.[[PendingAsyncDependencies]] to
            //    m.[[PendingAsyncDependencies]] - 1.
            Module_InState_SourceTextModule_5::DecrementPendingAsyncDependencies(
                evaluating_parent.op_arrow().op_arrow(),
            );
            // 4. If m.[[PendingAsyncDependencies]] = 0, then
            if !Module_InState_SourceTextModule_5::HasPendingAsyncDependencies(evaluating_parent.op_arrow().op_arrow())
            {
                // a. Append m to execList.
                set_bdbb::insert(
                    *(*this).exec_list as *mut set_bdbb,
                    &mut Handle_SourceTextModule::new_InState_SourceTextModule_5(evaluating_parent),
                );
                // b. If m.[[HasTLA]] is false,
                //    perform ! GatherAvailableAncestors(m, execList).
                if !SourceTextModule::has_toplevel_await(
                    evaluating_parent.op_arrow().op_arrow() as *const SourceTextModule
                ) {
                    stack_f0ba::push(
                        (*this).worklist as *mut stack_f0ba,
                        &mut Handle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_5(evaluating_parent),
                    );
                }
            }
        }
    }
}

impl SourceTextModule {
    pub unsafe fn GetModuleNamespace(
        isolate: *mut Isolate,
        module: DirectHandle_SourceTextModule,
        module_request_index: i32,
    ) -> DirectHandle_JSModuleNamespace {
        let module_request = Cast_ModuleRequest_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                SourceTextModuleInfo::module_requests(Self::info(module.op_arrow().op_arrow().op_arrow()).op_arrow())
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                module_request_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpNEImpl_83cf(ModuleRequest::phase(module_request.op_arrow()), module_import_phase::kSource);
        rt::check!(_cmp, V8_Fatal, c"module_request->phase() != ModuleImportPhase::kSource");
        let requested_module = Handle_Module::new_Tagged_Module(
            CheckedCast_Module_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::requested_modules(module.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    module_request_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Module::GetModuleNamespace(isolate, requested_module, ModuleRequest::phase(module_request.op_arrow()))
    }

    pub unsafe fn GetImportMeta(isolate: *mut Isolate, module: DirectHandle_SourceTextModule) -> MaybeHandle_JSObject {
        let mut import_meta = Handle_Union_JSObject_TheHole::new(
            Tagged_Union_JSObject_TheHole::new_Union_TheHole_JSObject(Self::import_meta(
                module.op_arrow().op_arrow().op_arrow(),
                kAcquireLoad,
            )),
            isolate,
        );
        if IsTheHole_Tagged_HeapObject(import_meta.op_deref().base) {
            if !Isolate::RunHostInitializeImportMetaObjectCallback(isolate, module)
                .ToHandle_Union_JSObject_TheHole(&raw mut import_meta)
            {
                return MaybeHandle_JSObject::new();
            }
            Self::set_import_meta(
                module.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_TheHole_JSObject::new_Union_JSObject_TheHole(import_meta.op_deref()),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
        MaybeHandle_JSObject::new_JSObject(Cast_JSObject_50b8(import_meta, SourceLocation::CurrentIfDebug()))
    }

    // https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    // Steps 2-7 (for the fulfilled module itself) and steps 12.c.iii.1-3 (for each
    // available synchronous ancestor whose execution succeeded).
    pub unsafe fn TransitionAsyncToEvaluated(
        isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_5,
    ) -> Handle_InState_SourceTextModule_6 {
        // 5. (12.c.iii.1.) Set module.[[AsyncEvaluationOrder]] to DONE.
        Self::set_async_evaluation_ordinal(module.op_arrow().op_arrow() as *mut Self, Self::kAsyncEvaluateDidFinish);
        // 6. (12.c.iii.2.) Set module.[[Status]] to EVALUATED.
        let evaluated = Module::TransitionStatus_6_Handle_SourceTextModule_5(module);
        // 7. (12.c.iii.3.) If module.[[TopLevelCapability]] is not EMPTY, then
        if !IsUndefined_Tagged_HeapObject(
            Module::top_level_capability(evaluated.op_arrow().op_arrow() as *const Module).base,
        ) {
            // b. Perform ! Call(module.[[TopLevelCapability]].[[Resolve]],
            //                   undefined, « undefined »).
            let capability = DirectHandle_JSPromise::new_Tagged_JSPromise(
                Cast_JSPromise_9add(
                    Module::top_level_capability(evaluated.op_arrow().op_arrow() as *const Module),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if JSPromise::Resolve(
                capability,
                DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory
                )),
            )
            .base
            .is_null()
            {
                Module::set_top_level_capability(
                    evaluated.op_arrow().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        evaluated
    }

    // https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn Evaluate(
        mut isolate: *mut Isolate,
        module: Handle_InState_SourceTextModule_3,
        debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle_JSPromise {
        let mut unused_body_threw: bool = false;
        if body_threw.is_null() {
            body_threw = &raw mut unused_body_threw;
        }
        // 5. Let stack be a new empty List.
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"Evaluate".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut stack = ZoneForwardList_2181::new(&raw mut zone);
        let _stack = rt::guard(&raw mut stack);
        let mut dfs_index: u32 = 0;
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let mut capability = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
            Isolate::factory(isolate),
            DirectHandle_Object::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            module.op_arrow().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_JSPromise(capability.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // 8. Let result be InnerModuleEvaluation(module, stack, 0).
        // 9. If result is an abrupt completion, then
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        TryCatch::SetVerbose(&raw mut try_catch, false);
        TryCatch::SetCaptureMessage(&raw mut try_catch, false);
        if !Self::InnerModuleEvaluation(
            isolate,
            Handle_SourceTextModule::new_InState_SourceTextModule_3(module),
            &raw mut stack,
            &raw mut dfs_index,
            body_threw,
        ) {
            let exception = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
            // a. For each Cyclic Module Record m in stack, do
            let mut errored_module = DirectHandle_InState_SourceTextModule_7::new();
            let mut begin_1 = forward_list_3a85::begin(&raw mut stack.base);
            let end_1 = forward_list_3a85::end(&raw mut stack.base);
            while op_ne(begin_1, end_1) {
                let m = DirectHandle_InState_SourceTextModule_4::new_InState_SourceTextModule_4(
                    *__forward_list_iterator_0bb5::op_deref(&raw const begin_1),
                );
                //  ii. Set m.[[Status]] to EVALUATED.
                // iii. Set m.[[EvaluationError]] to result.
                let is_root: bool = m.op_deref().base.base.op_eq_1_usize(module.op_deref().base.base);
                let errored = Module::RecordError_DirectHandle_SourceTextModule_4(isolate, m, exception);
                if is_root {
                    errored_module = errored;
                }
                __forward_list_iterator_0bb5::op_inc(&raw mut begin_1);
            }
            rt::check!(!errored_module.is_null(), V8_Fatal, c"!errored_module.is_null()");
            // A termination exception cannot reject the capability: that would run
            // embedder code (see Isolate::ReportPromiseReject). Drop the capability
            // instead; Module::Evaluate materializes a rejected one for an errored
            // module.
            if Isolate::is_execution_terminating(isolate) {
                let _cmp = CmpEQImpl_917f(
                    Module::exception(errored_module.op_arrow().op_arrow().op_arrow() as *const Module),
                    ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
                );
                rt::check!(_cmp, V8_Fatal, c"errored_module->exception() == ReadOnlyRoots(isolate).null_value()");
                Module::set_top_level_capability(
                    errored_module.op_arrow().op_arrow().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle_JSPromise::new();
            }
            rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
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
                    errored_module.op_arrow().op_arrow().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle_JSPromise::new();
            }
        } else {
            let resolved = Module::MatchState_Handle_68c6(
                Handle_SourceTextModule::new_InState_SourceTextModule_3(module),
                &mut SourceTextModule_Evaluate_Lambda_1088 { _empty: 0 },
                &mut SourceTextModule_Evaluate_Lambda_1092 {
                    capability: &raw mut capability,
                    isolate: &raw mut isolate,
                },
            );
            if !resolved {
                return MaybeDirectHandle_JSPromise::new();
            }
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle_JSPromise::new_JSPromise(capability)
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
    pub capability: *mut DirectHandle_JSPromise,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_Evaluate_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_6) -> bool {
        // ii. Perform ! Call(capability.[[Resolve]], undefined,
        //                    «undefined»).
        if JSPromise::Resolve(
            *(*this).capability,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            )),
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().op_arrow().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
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
    // https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    pub unsafe fn AsyncModuleExecutionFulfilled(
        mut isolate: *mut Isolate,
        module: Handle_SourceTextModule,
    ) -> Maybe_bool {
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
    pub unsafe fn call(this: *const Self, errored: DirectHandle_InState_SourceTextModule_7) -> Maybe_bool {
        //   b. Return UNUSED.
        Just_bool_148(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128 {
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_async: Handle_InState_SourceTextModule_5) -> Maybe_bool {
        // Steps 2-7.
        let evaluated_module = SourceTextModule::TransitionAsyncToEvaluated(*(*this).isolate, evaluating_async);
        // 8. Let execList be a new empty List.
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(*(*this).isolate), c"operator()".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut exec_set = rt::room!(ZoneSet_8e61);
        ZoneSet_8e61::ctor(&raw mut exec_set, &raw mut zone);
        let _exec_set = rt::guard(&raw mut exec_set);
        // 9. Perform GatherAvailableAncestors(module, execList).
        SourceTextModule::GatherAvailableAncestors(
            *(*this).isolate,
            &raw mut zone,
            evaluated_module,
            &raw mut exec_set,
        );
        // 12. For each Module m of sortedExecList, do
        let mut begin_1 = set_bdbb::begin(&raw mut exec_set.base);
        let end_1 = set_bdbb::end(&raw mut exec_set.base);
        while op_ne___tree_const_iterator_6317_ref(begin_1, end_1) {
            let m = *__tree_const_iterator_6317::op_deref(&raw const begin_1);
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
            return Nothing_bool();
        }
        // Return UNUSED.
        Just_bool_148(true)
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
            if SourceTextModule::has_toplevel_await(evaluating_m.op_arrow().op_arrow() as *const SourceTextModule) {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new_Maybe_bool(&mut SourceTextModule::ExecuteAsyncModule(
                        *(*this).isolate,
                        DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_5(evaluating_m),
                    ))];
            } else {
                // i. Let result be m.ExecuteModule().
                let mut exception = MaybeDirectHandle_Object::new();
                // ii. If result is an abrupt completion, then
                if SourceTextModule::ExecuteModule(
                    *(*this).isolate,
                    DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_5(evaluating_m),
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
                        DirectHandle_SourceTextModule::new_InState_SourceTextModule_5(evaluating_m),
                        exception.ToHandleChecked(),
                    );
                }
            }
        }
        if Isolate::is_execution_terminating(*(*this).isolate) {
            SourceTextModule::AsyncModuleExecutionRejected(
                *(*this).isolate,
                DirectHandle_SourceTextModule::new_InState_SourceTextModule_5(evaluating_m),
                DirectHandle_Object::new_TerminationException(FactoryBase_Factory::termination_exception(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
                )),
            );
        }
    }
}

impl SourceTextModule {
    // https://tc39.es/ecma262/#sec-async-module-execution-rejected
    pub unsafe fn AsyncModuleExecutionRejected(
        mut isolate: *mut Isolate,
        module: DirectHandle_SourceTextModule,
        mut exception: DirectHandle_Object,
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
    pub exception: *mut DirectHandle_Object,
}

impl SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_module: DirectHandle_InState_SourceTextModule_5) {
        // 7. Set module.[[AsyncEvaluationOrder]] to DONE.
        SourceTextModule::set_async_evaluation_ordinal(
            evaluating_module.op_arrow().op_arrow().op_arrow() as *mut SourceTextModule,
            SourceTextModule::kAsyncEvaluateDidFinish,
        );
        // 5. Set module.[[EvaluationError]] to ThrowCompletion(error).
        // 6. Set module.[[Status]] to EVALUATED.
        let errored_module = Module::RecordError_DirectHandle_SourceTextModule_5(
            *(*this).isolate,
            evaluating_module,
            *(*this).exception,
        );
        // 8. If module.[[TopLevelCapability]] is not EMPTY, then
        if !IsUndefined_Tagged_HeapObject(
            Module::top_level_capability(errored_module.op_arrow().op_arrow().op_arrow() as *const Module).base,
        ) {
            // Even if `exception` itself is catchable, an earlier
            // `JSPromise::Reject` in this recursive walk may have triggered
            // termination; drop `top_level_capability` without returning early so
            // step 9 still records `exception` on all `AsyncParentModules`.
            if Isolate::is_catchable_by_javascript(*(*this).isolate, (*(*this).exception).op_deref())
                && !Isolate::is_execution_terminating(*(*this).isolate)
            {
                // b. Perform ! Call(module.[[TopLevelCapability]].[[Reject]],
                //                   undefined, «error»).
                let capability = DirectHandle_JSPromise::new_Tagged_JSPromise(
                    Cast_JSPromise_9add(
                        Module::top_level_capability(errored_module.op_arrow().op_arrow().op_arrow() as *const Module),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    *(*this).isolate,
                );
                if JSPromise::Reject(capability, *(*this).exception, true).base.is_null() {
                    Module::set_top_level_capability(
                        errored_module.op_arrow().op_arrow().op_arrow() as *mut Module,
                        Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                            ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                        ),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                Module::set_top_level_capability(
                    errored_module.op_arrow().op_arrow().op_arrow() as *mut Module,
                    Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                        ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        // 9. For each Cyclic Module Record m of module.[[AsyncParentModules]],
        //    do
        let module_count = SourceTextModule::AsyncParentModuleCount(
            errored_module.op_arrow().op_arrow().op_arrow() as *mut SourceTextModule
        );
        for i in 0..module_count {
            // a. Perform AsyncModuleExecutionRejected(m, error).
            let m = DirectHandle_SourceTextModule::new_SourceTextModule(SourceTextModule::GetAsyncParentModule(
                errored_module.op_arrow().op_arrow().op_arrow() as *mut SourceTextModule,
                *(*this).isolate,
                i,
            ));
            SourceTextModule::AsyncModuleExecutionRejected(*(*this).isolate, m, *(*this).exception);
        }
    }
}

impl SourceTextModule {
    // static
    pub unsafe fn ExecuteAsyncModule(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_4_5,
    ) -> Maybe_bool {
        rt::check!(
            Module::status(module.op_arrow().op_arrow().op_arrow() as *const Module) == Module::kEvaluating
                || Module::status(module.op_arrow().op_arrow().op_arrow() as *const Module) == Module::kEvaluatingAsync,
            V8_Fatal,
            c"module->status() == kEvaluating || module->status() == kEvaluatingAsync"
        );
        // 3. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
            Isolate::factory(isolate),
            DirectHandle_Object::new(),
        ));
        let execute_async_module_context = Factory::NewBuiltinContext(
            Isolate::factory(isolate),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            Self::kContextLength as i32,
        );
        Context::SetNoCell(
            execute_async_module_context.op_arrow().op_arrow().op_arrow(),
            Self::kModule as i32,
            Tagged_Object::new_TaggedImpl_1_usize(module.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // 4. Let fulfilledClosure be a new Abstract Closure with no parameters that
        //    captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionFulfilled(module).
        //   b. Return undefined.
        // 5. Let onFulfilled be CreateBuiltinFunction(fulfilledClosure, 0, "", « »).
        let on_fulfilled: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                    Factory::source_text_module_execute_async_module_fulfilled_sfi(Isolate::factory(isolate)),
                ),
                execute_async_module_context,
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_1))
        };
        // 6. Let rejectedClosure be a new Abstract Closure with parameters (error)
        //    that captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionRejected(module, error).
        //   b. Return undefined.
        // 7. Let onRejected be CreateBuiltinFunction(rejectedClosure, 0, "", « »).
        let on_rejected: DirectHandle_JSFunction = {
            let mut t_2 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_2,
                isolate,
                DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                    Factory::source_text_module_execute_async_module_rejected_sfi(Isolate::factory(isolate)),
                ),
                execute_async_module_context,
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(&raw mut t_2))
        };
        // 8. Perform PerformPromiseThen(capability.[[Promise]],
        //                               onFulfilled, onRejected).
        let mut args: [DirectHandle_Object; 2] = [
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(on_fulfilled),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(on_rejected),
        ];
        if Execution::CallBuiltin(
            isolate,
            DirectHandle_JSFunction::new_JSFunction(Isolate::perform_promise_then(isolate)),
            DirectHandle_Object::new_JSPromise_DirectHandle_JSPromise(capability),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .base
        .is_null()
        {
            rt::check!(Isolate::is_execution_terminating(isolate), V8_Fatal, c"isolate->is_execution_terminating()");
            return Nothing_bool();
        }
        // 9. Perform ! module.ExecuteModule(capability).
        // Note: In V8 we have broken module.ExecuteModule into
        // ExecuteModule for synchronous module execution and
        // InnerExecuteAsyncModule for asynchronous execution.
        let ret_ = Self::InnerExecuteAsyncModule(isolate, module, capability);
        if ret_.is_null() {
            return Nothing_bool();
        }
        // 10. Return UNUSED.
        Just_bool_148(true)
    }

    pub unsafe fn InnerExecuteAsyncModule(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_4_5,
        capability: DirectHandle_JSPromise,
    ) -> MaybeDirectHandle_Object {
        // If we have an async module, then it has an associated
        // JSAsyncFunctionObject, which we then evaluate with the passed in promise
        // capability.
        let async_function_object = DirectHandle_JSAsyncFunctionObject::new(
            Module_InState_SourceTextModule_4_5::async_function_object(module.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        JSAsyncFunctionObject::set_promise(
            async_function_object.op_arrow().op_arrow().op_arrow(),
            capability.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let resume = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::async_module_evaluate_internal(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
            ),
            isolate,
        );
        Execution::TryCall(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(resume),
            DirectHandle_Object::new_JSAsyncFunctionObject(async_function_object),
            Vector_const_DirectHandle_Object::new(),
            execution_message_handling::kKeepPending,
            std::ptr::null_mut::<MaybeDirectHandle_Object>(),
        )
    }

    pub unsafe fn ExecuteModule(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_4_5,
        exception_out: *mut MaybeDirectHandle_Object,
    ) -> bool {
        // Synchronous modules have an associated JSGeneratorObject.
        let generator = DirectHandle_JSGeneratorObject::new_Tagged_JSGeneratorObject(
            Module_InState_SourceTextModule_4_5::generator(module.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let resume = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::generator_next_internal(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let mut result = DirectHandle_Object::new();
        if !Execution::TryCall(
            isolate,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(resume),
            DirectHandle_Object::new_JSGeneratorObject(generator),
            Vector_const_DirectHandle_Object::new(),
            execution_message_handling::kKeepPending,
            exception_out,
        )
        .ToHandle_Object(&raw mut result)
        {
            return false;
        }
        true
    }

    pub unsafe fn InnerModuleEvaluation(
        mut isolate: *mut Isolate,
        module: Handle_SourceTextModule,
        mut stack: *mut ZoneForwardList_2181,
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_SourceTextModule_5_4_6) -> bool {
        // 2. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        //   a. If module.[[EvaluationError]] is undefined, return index.
        // 3. If module.[[Status]] is EVALUATING, return index.
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_1399 {
    //   b. Otherwise return module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_1399 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored: DirectHandle_InState_SourceTextModule_7) -> bool {
        //   b. Otherwise return module.[[EvaluationError]].
        Isolate::Throw(
            *(*this).isolate,
            Module::exception(errored.op_arrow().op_arrow().op_arrow() as *const Module),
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
    // 10. Append module to stack.
    pub stack: *mut *mut ZoneForwardList_2181,
    pub isolate: *mut *mut Isolate,
    pub body_threw: *mut *mut bool,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_1404 {
    #[inline]
    pub unsafe fn call(this: *const Self, linked_module: Handle_InState_SourceTextModule_3) -> bool {
        // 5. Set module.[[Status]] to EVALUATING.
        let mut evaluating_module = Module::TransitionStatus_4_Handle_SourceTextModule_3(linked_module);
        // 6. Set module.[[DFSIndex]] to index.
        SourceTextModule::set_dfs_index(
            evaluating_module.op_arrow().op_arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 7. Set module.[[DFSAncestorIndex]] to index.
        SourceTextModule::set_dfs_ancestor_index(
            evaluating_module.op_arrow().op_arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 9. Set index to index + 1.
        **(*this).dfs_index = (**(*this).dfs_index).wrapping_add(1);
        // 10. Append module to stack.
        forward_list_3a85::push_front(*(*this).stack as *mut forward_list_3a85, &raw const evaluating_module);
        let mut stack_check = StackLimitCheck::new(*(*this).isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let module_requests = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(evaluating_module.op_arrow().op_arrow() as *const SourceTextModule).op_arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModule::requested_modules(evaluating_module.op_arrow().op_arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(*(*this).isolate), c"operator()".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        // There's an evaluation set to perform optimized check if a module is
        // already in evaluation_list. It's necessary to keep evaluation order
        // as it's seen to be spec compliant.
        let mut evaluation_set = rt::room!(UnorderedModuleSet);
        UnorderedModuleSet::ctor(&raw mut evaluation_set, &raw mut zone);
        let _evaluation_set = rt::guard(&raw mut evaluation_set);
        let mut evaluation_list = ZoneVector_Handle_Module::new(&raw mut zone);
        let mut seen_modules = rt::room!(UnorderedModuleSet);
        UnorderedModuleSet::ctor(&raw mut seen_modules, &raw mut zone);
        let _seen_modules = rt::guard(&raw mut seen_modules);
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kSource {
                continue;
            }
            let requested_module = Handle_Module::new_Tagged_Module(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kDefer {
                let mut async_evaluation_list = ZoneVector_Handle_SourceTextModule::new(&raw mut zone);
                SourceTextModule::GatherAsynchronousTransitiveDependencies(
                    *(*this).isolate,
                    requested_module,
                    &raw mut evaluation_set,
                    &raw mut async_evaluation_list,
                    &raw mut seen_modules,
                );
                for async_module in rt::values(
                    ZoneVector_Handle_SourceTextModule::begin(&raw mut async_evaluation_list),
                    ZoneVector_Handle_SourceTextModule::end(&raw mut async_evaluation_list),
                ) {
                    ZoneVector_Handle_Module::internal_push_back_Handle_Module_ref_96632(
                        &raw mut evaluation_list,
                        &mut Handle_Module::new_SourceTextModule(async_module),
                    );
                }
            } else if unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ec1d2(
                &raw mut evaluation_set.base,
                &raw const requested_module,
            )
            .second
            {
                ZoneVector_Handle_Module::internal_push_back_Handle_Module_ref_e0d5c(
                    &raw mut evaluation_list,
                    &raw const requested_module,
                );
            }
        }
        // 11. For each ModuleRequest Record required of
        //     module.[[RequestedModules]],
        let mut i: usize = 0;
        let length = ZoneVector_Handle_Module::size(&raw const evaluation_list);
        while i < length {
            // b. If requiredModule.[[Phase]] is evaluation, then
            let requested_module = *ZoneVector_Handle_Module::op_index(&raw mut evaluation_list, i);
            // c. If requiredModule is a Cyclic Module Record, then
            let mut required_source_module = Handle_SourceTextModule::new();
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
        if Module_InState_SourceTextModule_4::HasPendingAsyncDependencies(evaluating_module.op_arrow().op_arrow())
            || SourceTextModule::has_toplevel_await(evaluating_module.op_arrow().op_arrow() as *const SourceTextModule)
        {
            // b. Set module.[[AsyncEvaluation]] to true.
            // c. NOTE: The order in which module records have their
            //    [[AsyncEvaluation]] fields transition to true is significant.
            SourceTextModule::set_async_evaluation_ordinal(
                evaluating_module.op_arrow().op_arrow() as *mut SourceTextModule,
                Isolate::NextModuleAsyncEvaluationOrdinal(*(*this).isolate),
            );
            // d. If module.[[PendingAsyncDependencies]] = 0, perform
            //    ExecuteAsyncModule(module).
            // The execution may have been terminated and can not be resumed, so
            // just raise the exception.
            if !Module_InState_SourceTextModule_4::HasPendingAsyncDependencies(evaluating_module.op_arrow().op_arrow())
            {
                if SourceTextModule::ExecuteAsyncModule(
                    *(*this).isolate,
                    DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_4(evaluating_module),
                )
                .IsEmpty()
                {
                    return false;
                }
            }
        } else {
            // a. Perform ? module.ExecuteModule().
            let mut exception = MaybeDirectHandle_Object::new();
            if !SourceTextModule::ExecuteModule(
                *(*this).isolate,
                DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_4(evaluating_module),
                &raw mut exception,
            ) {
                if !Isolate::is_execution_terminating(*(*this).isolate) {
                    **(*this).body_threw = true;
                    Isolate::Throw(
                        *(*this).isolate,
                        exception.ToHandleChecked().op_deref(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                }
                return false;
            }
        }
        SourceTextModule::TransitionComponentAfterEvaluation(
            DirectHandle_InState_SourceTextModule_4::new_InState_SourceTextModule_4(evaluating_module),
            *(*this).stack,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498 {
    // iii. If requiredModule.[[Status]] is EVALUATING, then
    //   1. Set module.[[DFSAncestorIndex]] to
    //      min(module.[[DFSAncestorIndex]],
    //          requiredModule.[[DFSAncestorIndex]]).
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
        Module_InState_SourceTextModule_4::UpdateDfsAncestorIndex(
            (*(*this).evaluating_module).op_arrow().op_arrow(),
            evaluating_req,
        );
        // v. If requiredModule.[[AsyncEvaluation]] is true, then
        if SourceTextModule::HasAsyncEvaluationOrdinal(
            evaluating_req.op_arrow().op_arrow().op_arrow() as *const SourceTextModule
        ) {
            // 1. Set module.[[PendingAsyncDependencies]] to
            //    module.[[PendingAsyncDependencies]] + 1.
            Module_InState_SourceTextModule_4::IncrementPendingAsyncDependencies(
                (*(*this).evaluating_module).op_arrow().op_arrow(),
            );
            // 2. Append module to
            //    requiredModule.[[AsyncParentModules]].
            SourceTextModule::AddAsyncParentModule(*(*this).isolate, DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_4_DirectHandle_InState_SourceTextModule_4(evaluating_req), DirectHandle_InState_SourceTextModule_4::new_InState_SourceTextModule_4(*(*this).evaluating_module));
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516 {
    pub isolate: *mut *mut Isolate,
    // 1. Set module.[[PendingAsyncDependencies]] to
    //    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut Handle_InState_SourceTextModule_4,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516 {
    #[inline]
    pub unsafe fn call(this: *const Self, finished_req: DirectHandle_InState_SourceTextModule_5_6) -> bool {
        //   2. Set requiredModule to requiredModule.[[CycleRoot]].
        let cycle_root = DirectHandle_SourceTextModule::new_SourceTextModule(
            Module_InState_SourceTextModule_5_6::GetCycleRoot_Isolate_ptr(
                finished_req.op_arrow().op_arrow().op_arrow(),
                *(*this).isolate,
            ),
        );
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
    // 1. Set module.[[PendingAsyncDependencies]] to
    //    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut Handle_InState_SourceTextModule_4,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531 {
    #[inline]
    pub unsafe fn call(this: *const Self, async_root: DirectHandle_InState_SourceTextModule_5) -> bool {
        // 1. Set module.[[PendingAsyncDependencies]] to
        //    module.[[PendingAsyncDependencies]] + 1.
        Module_InState_SourceTextModule_4::IncrementPendingAsyncDependencies(
            (*(*this).evaluating_module).op_arrow().op_arrow(),
        );
        // 2. Append module to
        //    requiredModule.[[AsyncParentModules]].
        SourceTextModule::AddAsyncParentModule(*(*this).isolate, DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_5_DirectHandle_InState_SourceTextModule_5(async_root), DirectHandle_InState_SourceTextModule_4::new_InState_SourceTextModule_4(*(*this).evaluating_module));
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
    // 4. If requiredModule.[[EvaluationError]] is not
    //    EMPTY, return ? module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored_root: DirectHandle_InState_SourceTextModule_7) -> bool {
        // 4. If requiredModule.[[EvaluationError]] is not
        //    EMPTY, return ? module.[[EvaluationError]].
        Isolate::Throw(
            *(*this).isolate,
            Module::exception(errored_root.op_arrow().op_arrow().op_arrow() as *const Module),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        false
    }
}

impl SourceTextModule {
    pub unsafe fn IsModuleSCCEvaluated(module: DirectHandle_SourceTextModule) -> bool {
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_SourceTextModule_3_4) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_IsModuleSCCEvaluated_Lambda_1610 {
    pub _empty: u8,
}

impl SourceTextModule_IsModuleSCCEvaluated_Lambda_1610 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_5_6) -> bool {
        let cycle_root = Module_InState_SourceTextModule_5_6::GetCycleRoot(m.op_arrow().op_arrow().op_arrow());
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
    // https://tc39.es/proposal-defer-import-eval/#sec-GatherAsynchronousTransitiveDependencies
    pub unsafe fn GatherAsynchronousTransitiveDependencies(
        isolate: *mut Isolate,
        module: Handle_Module,
        evaluation_set: *mut UnorderedModuleSet,
        evaluation_list: *mut ZoneVector_Handle_SourceTextModule,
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
        if !IsSourceTextModule_Tagged_HeapObject(module.op_deref().base) {
            return;
        }
        let source_text_module = Cast_SourceTextModule_Module_Handle(module, SourceLocation::CurrentIfDebug());
        if Module::status(source_text_module.op_arrow().op_arrow() as *const Module) == Module::kEvaluating
            || Self::IsModuleSCCEvaluated(DirectHandle_SourceTextModule::new_SourceTextModule(source_text_module))
        {
            return;
        }
        if Self::has_toplevel_await(source_text_module.op_arrow().op_arrow()) {
            if unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
                evaluation_set as *mut unordered_set_Handle_Module_a8af,
                &mut Handle_Module::new_SourceTextModule(source_text_module),
            )
            .second
            {
                ZoneVector_Handle_SourceTextModule::push_back(evaluation_list, &raw const source_text_module);
            }
            return;
        }
        let module_requests = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::module_requests(Self::info(source_text_module.op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::requested_modules(source_text_module.op_arrow().op_arrow()),
            isolate,
        );
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Only process evaluation phase modules (skip source phase)
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kSource {
                continue;
            }
            let requested_module = Handle_Module::new_Tagged_Module(
                CheckedCast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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

    // https://tc39.es/proposal-defer-import-eval/#sec-ReadyForSyncExecution
    pub unsafe fn ReadyForSyncExecution(
        mut isolate: *mut Isolate,
        module: Handle_Module,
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
        if !IsSourceTextModule_Tagged_HeapObject(module.op_deref().base) {
            return Module::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_57b66(module, &mut SourceTextModule_ReadyForSyncExecution_Lambda_1677 { _empty: 0 }, &mut SourceTextModule_ReadyForSyncExecution_Lambda_1681 { _empty: 0 });
        }
        let source_text_module = Cast_SourceTextModule_Module_Handle(module, SourceLocation::CurrentIfDebug());
        if Self::IsModuleSCCEvaluated(DirectHandle_SourceTextModule::new_SourceTextModule(source_text_module)) {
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_Module_3_6_7) -> bool { true }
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_SourceTextModule_4_5) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_ReadyForSyncExecution_Lambda_1696 {
    pub isolate: *mut *mut Isolate,
    pub seen: *mut *mut UnorderedModuleSet,
}

impl SourceTextModule_ReadyForSyncExecution_Lambda_1696 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_3_6) -> bool {
        if SourceTextModule::has_toplevel_await(m.op_arrow().op_arrow().op_arrow() as *const SourceTextModule) {
            return false;
        }
        let module_requests = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(m.op_arrow().op_arrow().op_arrow() as *const SourceTextModule).op_arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModule::requested_modules(m.op_arrow().op_arrow().op_arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle_ModuleRequest::new(
                Cast_ModuleRequest_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        module_requests.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                *(*this).isolate,
            );
            if ModuleRequest::phase(module_request.op_arrow().op_arrow().op_arrow()) == module_import_phase::kSource {
                continue;
            }
            let requested_module = Handle_Module::new_Tagged_Module(
                Cast_Module_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
    pub unsafe fn Reset(isolate: *mut Isolate, module: DirectHandle_InState_SourceTextModule_1_2) {
        let factory = Isolate::factory(isolate);
        let regular_exports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*Self::regular_exports(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow())
                    .base
                    .base,
            )),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let regular_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*Self::regular_imports(module.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow())
                    .base
                    .base,
            )),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let requested_modules = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::length(
                &raw const (*Self::requested_modules(module.op_arrow().op_arrow().op_arrow() as *const Self)
                    .op_arrow())
                .base
                .base,
            )),
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let raw_module = Tagged_SourceTextModule::new_InState_SourceTextModule_1_2(module.op_deref());
        if Module::status(raw_module.op_arrow() as *const Module) == Module::kLinking {
            Self::set_code(
                raw_module.op_arrow(),
                Tagged_0e25::new_SharedFunctionInfo(JSFunction::shared(
                    Cast_JSFunction_6ab4(Self::code(raw_module.op_arrow()), SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                )),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_regular_exports(raw_module.op_arrow(), regular_exports.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_regular_imports(raw_module.op_arrow(), regular_imports.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_requested_modules(raw_module.op_arrow(), requested_modules.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_dfs_index(raw_module.op_arrow(), -1);
        Self::set_dfs_ancestor_index(raw_module.op_arrow(), -1);
    }

    pub unsafe fn GetStalledTopLevelAwaitMessages(ret: *mut pair_5b45, this: *mut Self, mut isolate: *mut Isolate) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"GetStalledTopLevelAwaitMessages".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut visited = rt::room!(UnorderedModuleSet);
        UnorderedModuleSet::ctor(&raw mut visited, &raw mut zone);
        let _visited = rt::guard(&raw mut visited);
        let mut stalled_modules = DirectHandleVector_SourceTextModule::new_Isolate(isolate);
        let _stalled_modules = rt::guard(&raw mut stalled_modules);
        let mut messages = DirectHandleVector_JSMessageObject::new_Isolate(isolate);
        let _messages = rt::guard(&raw mut messages);
        Self::InnerGetStalledTopLevelAwaitModule(this, isolate, &raw mut visited, &raw mut stalled_modules);
        let stalled_modules_size = DirectHandleVector_SourceTextModule::size(&raw const stalled_modules);
        if stalled_modules_size == 0 {
            pair_5b45::ctor_664d(ret, &raw mut stalled_modules, &raw mut messages);
            return;
        }
        DirectHandleVector_JSMessageObject::reserve(&raw mut messages, stalled_modules_size);
        let mut begin_1 = DirectHandleVector_SourceTextModule::begin(&raw mut stalled_modules);
        let end_1 = DirectHandleVector_SourceTextModule::end(&raw mut stalled_modules);
        while !WrappedIterator_0165::op_eq_0aaf(&raw const begin_1, &raw const end_1) {
            let found = *begin_1.op_deref();
            Module::MatchState_DirectHandle_e53f(
                found,
                &mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
                    isolate: &raw mut isolate,
                    messages: &raw mut messages,
                },
            );
            WrappedIterator_0165::op_inc(&raw mut begin_1);
        }
        pair_5b45::ctor_664d(ret, &raw mut stalled_modules, &raw mut messages);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
    pub isolate: *mut *mut Isolate,
    pub messages: *mut DirectHandleVector_JSMessageObject,
}

impl SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, stalled: DirectHandle_InState_SourceTextModule_5) {
        let code = DirectHandle_JSGeneratorObject::new_Tagged_JSGeneratorObject(
            Module_InState_SourceTextModule_5::generator(stalled.op_arrow().op_arrow().op_arrow()),
            *(*this).isolate,
        );
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            SourceTextModule::GetSharedFunctionInfo(stalled.op_arrow().op_arrow().op_arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        let script = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(SharedFunctionInfo::script(shared.op_arrow().op_arrow()).base),
            *(*this).isolate,
        );
        let mut location = rt::room!(MessageLocation);
        MessageLocation::ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
            &raw mut location,
            Cast_Script_Object_Handle(script, SourceLocation::CurrentIfDebug()),
            shared,
            JSGeneratorObject::code_offset(code.op_arrow().op_arrow().op_arrow()),
        );
        let message = DirectHandle_JSMessageObject::new_JSMessageObject(MessageHandler::MakeMessageObject(
            *(*this).isolate,
            message_template::kTopLevelAwaitStalled,
            &raw const location,
            DirectHandle_Object::new(),
            DirectHandle_StackTraceInfo::null(),
        ));
        DirectHandleVector_JSMessageObject::push_back((*this).messages, message);
    }
}

impl SourceTextModule {
    pub unsafe fn InnerGetStalledTopLevelAwaitModule(
        this: *mut Self,
        isolate: *mut Isolate,
        visited: *mut UnorderedModuleSet,
        result: *mut DirectHandleVector_SourceTextModule,
    ) {
        // A module that is async-evaluating but not waiting for any dependency is
        // waiting on its own top-level await: it is what we are looking for.
        if Module::status(this as *const Module) == Module::kEvaluatingAsync && !Self::HasPendingAsyncDependencies(this)
        {
            if JSGeneratorObject::is_suspended(Cast_d0ba(Self::code(this), SourceLocation::CurrentIfDebug()).op_arrow())
            {
                DirectHandleVector_SourceTextModule::push_back(
                    result,
                    direct_handle_SourceTextModule(Tagged_SourceTextModule::new_SourceTextModule_ptr(this), isolate),
                );
            }
            return;
        }
        // The module isn't what we are looking for, continue looking in the graph.
        let requests = SourceTextModuleInfo::module_requests(Self::info(this).op_arrow());
        let requested = Self::requested_modules(this);
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested.op_arrow()).base.base,
        ));
        for i in 0..length {
            let request = Cast_ModuleRequest_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    requests.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if ModuleRequest::phase(request.op_arrow()) != module_import_phase::kEvaluation {
                continue;
            }
            let requested_module = Cast_Module_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    requested.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            if IsSourceTextModule_Tagged_HeapObject(requested_module.base)
                && unordered_set_Handle_Module_a8af::__Cr_insert_Handle_Module_ref_ef3af(
                    visited as *mut unordered_set_Handle_Module_a8af,
                    &mut handle_Module(requested_module, isolate),
                )
                .second
            {
                let source_text_module =
                    Cast_SourceTextModule_Module_Tagged(requested_module, SourceLocation::CurrentIfDebug());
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
    // Public for offsetof() in interpreter/baseline/compiler assemblers (some in
    // anonymous namespaces that cannot be friended).
    pub regular_exports_: TaggedMember_FixedArray,
    pub regular_imports_: TaggedMember_FixedArray,
    pub requested_modules_: TaggedMember_FixedArray,
    pub import_meta_: TaggedMember_Union_TheHole_JSObject,
    pub cycle_root_: TaggedMember_Union_SourceTextModule_TheHole,
    pub async_parent_modules_: TaggedMember_ArrayList,
    pub dfs_index_: TaggedMember_Smi,
    pub dfs_ancestor_index_: TaggedMember_Smi,
    pub pending_async_dependencies_: TaggedMember_Smi,
    pub flags_: internal_SmiBitFieldMember_Flags_bf934,
}

impl SourceTextModule {
    pub const kFirstAsyncEvaluationOrdinal: u32 = 2;
}

pub type SourceTextModule_ExecuteAsyncModuleContextSlots = u32;
impl SourceTextModule {
    pub const kModule: SourceTextModule_ExecuteAsyncModuleContextSlots = Context::MIN_CONTEXT_SLOTS;
    pub const kContextLength: SourceTextModule_ExecuteAsyncModuleContextSlots = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_09366,
}

impl SourceTextModule_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_09366::new(p1) } }
}

impl SourceTextModule {
    // async_evaluation_ordinal, top_level_capability, pending_async_dependencies,
    // and async_parent_modules are used exclusively during evaluation of async
    // modules and the modules which depend on them.
    //
    // If >1, this module is async and evaluating or currently evaluating an async
    // child. The integer is an ordinal for when this module first started async
    // evaluation and is used for sorting async parent modules when determining
    // which parent module can start executing after an async evaluation
    // completes.
    //
    // If 1, this module has finished async evaluating.
    //
    // If 0, this module is not async or has not been async evaluated.
    pub const kNotAsyncEvaluated: u32 = 0;

    pub const kAsyncEvaluateDidFinish: u32 = 1;
}

// SourceTextModuleInfo is to SourceTextModuleDescriptor what ScopeInfo is to
// Scope.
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
    pub flags_: internal_SmiBitFieldMember_Flags_9889c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_acff5,
}

impl ModuleRequest_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_acff5::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_acff5::new() } }

    #[inline]
    pub unsafe fn phase(self) -> ModuleImportPhase { self.base.get_BitField_ModuleImportPhase_0_2() }

    #[inline]
    pub unsafe fn with_phase(self, value: ModuleImportPhase) -> Self {
        self.base.with_BitField_ModuleImportPhase_0_2(value)
    }

    #[inline]
    pub unsafe fn position(self) -> u32 { self.base.get_BitField_u32_2_29() }

    #[inline]
    pub unsafe fn with_position(self, value: u32) -> Self { self.base.with_BitField_u32_2_29(value) }
}

impl ModuleRequest {
    // The number of entries in the import_attributes FixedArray that are used for
    // a single attribute.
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
