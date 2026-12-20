// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h

use crate::include::{v8_isolate, v8_object, v8_script};
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{WrappedIteratorJSGeneratorObject, WrappedIteratorSourceTextModule};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just_move, nothing_bool};
use crate::lib::forward_list::{
    ForwardListSourceTextModuleEvaluating, ForwardListSourceTextModuleLinking, __forward_list_base,
    __forward_list_iterator, __forward_list_node, forward_list, ne,
};
use crate::lib::hash_table::HashIteratorString_17;
use crate::lib::set::SetSourceTextModule;
use crate::lib::stack::StackSourceTextModule;
use crate::lib::tree::{TreeConstIteratorSourceTextModule, TreeNodeSourceTextModule, ne_tree_const_iterator};
use crate::lib::unordered_map::{UnorderedMapObjectString, UnorderedMapUnorderedStringSet, __hash_map_iterator, eq};
use crate::lib::unordered_set::{UnorderedSetModuleHandleEqual, UnorderedSetStringHandleEqual};
use crate::lib::utility::{PairModuleHandleConst, PairSourceTextModuleDirectHandleVector, PairStringHandleConst, make_pair};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::ast::ast_source_ranges::Construct;
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitFieldModuleImportPhase, BitFieldU32_2_29};
use crate::src::base::logging::{check, cmp_eq_impl_object_read_only_tagged, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, RELEASE_STORE, ReleaseStoreTag,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::{cmp_eq_impl_module_import_phase, cmp_ne_impl_module_import_phase};
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{Isolate, maybe_return, stack_check};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleEvaluatedErrorSourceTextModule, DirectHandleEvaluatedSourceTextModule,
    DirectHandleEvaluatingAsyncSourceTextModule, DirectHandleEvaluatingModule, DirectHandleEvaluatingSourceTextModule,
    DirectHandleLinkingModule, DirectHandleLinkingSourceTextModule, DirectHandlePreLinkingSourceTextModule,
    DirectHandleSmallVector, DirectHandleVector, Handle, HandleEvaluatedSourceTextModule,
    HandleEvaluatingAsyncSourceTextModule, HandleEvaluatingSourceTextModule, HandleLinkedSourceTextModule,
    HandleLinkingSourceTextModule, HandlePreLinkingSourceTextModule, HandleTheHole, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    cast, checked_cast, checked_cast_handle, checked_cast_union_tagged, try_cast_in_state_direct_handle,
    try_cast_module_handle,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::debug_objects::{Construct_3, StackTraceInfo};
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    BaseShape, HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_cell, is_source_text_module_heap_object};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{
    JSModuleNamespace, Module, ModuleHandleEqual, ModuleHandleHash, ModuleInState, ModuleInStateEvaluatedModule,
    ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync, ModuleInStateEvaluatedSourceTextModuleLinked,
    ModuleInStateEvaluatingAsync_2, ModuleInStateEvaluatingEvaluatingAsync, ModuleInStateEvaluatingLinked,
    ModuleInStateLinkedSourceTextModule, ModuleInStateLinkingSourceTextModule,
    ModuleInStateLinkingSourceTextModuleLinked, ModuleOverloaded, ModuleOverloadedGatherAvailableAncestorsClosure,
    ModuleStatus, UnorderedModuleSet, UserResolveCallbacks,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsJSAsyncFunctionObject, CastTraitsJSFunction, CastTraitsJSGeneratorObject, CastTraitsSharedFunctionInfo,
    Object, WriteBarrierMode,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSObjectTheHole, TaggedJSPromise, TaggedObject, TaggedSourceTextModuleUnion,
    TaggedStringUnion, TaggedTheHoleUnionJSObject, TaggedUnion,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember, TaggedMemberSourceTextModule, TaggedMemberString, TaggedMemberTheHole,
};
use crate::src::objects::union::{Union, UnionJSFunctionSharedFunctionInfo};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneSetSourceTextModule, ZoneStack, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule {
    pub base: Module,
    pub code: TaggedMember<UnionJSFunctionSharedFunctionInfo>,
    /// Public for offsetof() in interpreter/baseline/compiler assemblers (some in
    /// anonymous namespaces that cannot be friended).
    pub regular_exports: TaggedMember<FixedArray>,
    pub regular_imports: TaggedMember<FixedArray>,
    pub requested_modules: TaggedMember<FixedArray>,
    pub import_meta: TaggedMemberTheHole,
    pub cycle_root: TaggedMemberSourceTextModule,
    pub async_parent_modules: TaggedMember<ArrayList>,
    pub dfs_index: TaggedMember<Smi>,
    pub dfs_ancestor_index: TaggedMember<Smi>,
    pub pending_async_dependencies: TaggedMember<Smi>,
    pub flags: SmiBitFieldMember<SourceTextModuleFlags>,
}
const _: () = assert!(SourceTextModule::NOT_ASYNC_EVALUATED < SourceTextModule::ASYNC_EVALUATE_DID_FINISH);
const _: () = assert!(SourceTextModule::ASYNC_EVALUATE_DID_FINISH < SourceTextModule::FIRST_ASYNC_EVALUATION_ORDINAL);

pub type ExecuteAsyncModuleContextSlots = u32;
impl SourceTextModule {
    pub const MODULE: ExecuteAsyncModuleContextSlots = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const CONTEXT_LENGTH: ExecuteAsyncModuleContextSlots = Self::MODULE + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleFlags {
    pub base: BitFieldGroup<SourceTextModuleFlags, u32>,
}

impl SourceTextModule {
    pub const FIRST_ASYNC_EVALUATION_ORDINAL: u32 = 2;
}

impl SourceTextModuleFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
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
    pub const NOT_ASYNC_EVALUATED: u32 = 0;

    pub const ASYNC_EVALUATE_DID_FINISH: u32 = 1;
}

impl New<u32> for SourceTextModuleFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { SourceTextModuleFlags::new(p1) }
}

/// SourceTextModuleInfo is to SourceTextModuleDescriptor what ScopeInfo is to
/// Scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfo {
    pub base: FixedArray,
}

pub type SourceTextModuleInfoEnum_2 = u32;
impl SourceTextModuleInfo {
    pub const MODULE_REQUESTS_INDEX: SourceTextModuleInfoEnum_2 = 0;
    pub const SPECIAL_EXPORTS_INDEX: SourceTextModuleInfoEnum_2 = 1;
    pub const REGULAR_EXPORTS_INDEX: SourceTextModuleInfoEnum_2 = 2;
    pub const NAMESPACE_IMPORTS_INDEX: SourceTextModuleInfoEnum_2 = 3;
    pub const REGULAR_IMPORTS_INDEX: SourceTextModuleInfoEnum_2 = 4;
    pub const LENGTH: SourceTextModuleInfoEnum_2 = 5;
}

pub type SourceTextModuleInfoEnum = u32;
impl SourceTextModuleInfo {
    pub const REGULAR_EXPORT_LOCAL_NAME_OFFSET: SourceTextModuleInfoEnum = 0;
    pub const REGULAR_EXPORT_CELL_INDEX_OFFSET: SourceTextModuleInfoEnum = 1;
    pub const REGULAR_EXPORT_EXPORT_NAMES_OFFSET: SourceTextModuleInfoEnum = 2;
    pub const REGULAR_EXPORT_LENGTH: SourceTextModuleInfoEnum = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequest {
    pub base: Struct,
    pub specifier: TaggedMember<String>,
    pub import_attributes: TaggedMember<FixedArray>,
    pub flags: SmiBitFieldMember<ModuleRequestFlags>,
}
const _: () =
    assert!(BitFieldU32_2_29::MAX >= String::MAX_LENGTH, "String::kMaxLength should fit in PositionBits::kMax");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestFlags {
    pub base: BitFieldGroup<ModuleRequestFlags, u32>,
}

impl ModuleRequestFlags {
    #[inline]
    pub unsafe fn phase(self) -> ModuleImportPhase { self.base.get::<ModuleImportPhase, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_phase(self, value: ModuleImportPhase) -> Self {
        self.base
            .with::<ModuleImportPhase, 0, 2, { BitFieldModuleImportPhase::MASK_MODULE_IMPORT_PHASE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn position(self) -> u32 {
        self.base.get::<u32, 2, 29, { BitFieldU32_2_29::MASK_U32 }, { BIT_FIELD_SHIFT_2 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn with_position(self, value: u32) -> Self {
        self.base
            .with_u32::<2, 29, { BitFieldU32_2_29::MASK_U32 }, { BitFieldU32_2_29::MAX }, { BIT_FIELD_SHIFT_2 }>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl ModuleRequest {
    /// The number of entries in the import_attributes FixedArray that are used for
    /// a single attribute.
    pub const ATTRIBUTE_ENTRY_SIZE: usize = 3;
}

impl New<u32> for ModuleRequestFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { ModuleRequestFlags::from_u32(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfoEntry {
    pub base: Struct,
    pub export_name: TaggedMemberString,
    pub local_name: TaggedMemberString,
    pub import_name: TaggedMemberString,
    pub module_request: TaggedMember<Smi>,
    pub cell_index: TaggedMember<Smi>,
    pub beg_pos: TaggedMember<Smi>,
    pub end_pos: TaggedMember<Smi>,
}

impl ModuleRequest {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        specifier: Tagged<String>,
        phase: ModuleImportPhase,
        import_attributes: Tagged<FixedArray>,
        position: i32,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).module_request_map());
        <TaggedMember<String>>::construct_with_witness::<Tagged<String>>(
            &raw mut (*this).specifier,
            witness,
            specifier,
        );
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).import_attributes,
            witness,
            import_attributes,
        );
        SmiBitFieldMember::<ModuleRequestFlags>::construct(
            &raw mut (*this).flags,
            ModuleRequestFlags::new().with_phase(phase).with_position(position as u32),
        );
    }
}

impl Construct_3<Tagged<String>, ModuleImportPhase, FixedArray, i32> for ModuleRequest {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        specifier: Tagged<String>,
        phase: ModuleImportPhase,
        import_attributes: Tagged<FixedArray>,
        position: i32,
    ) {
        ModuleRequest::construct(this, witness, specifier, phase, import_attributes, position)
    }
}

impl ModuleRequest {
    #[inline]
    pub unsafe fn specifier(this: *const Self) -> Tagged<String> { (*this).specifier.load() }

    #[inline]
    pub unsafe fn import_attributes(this: *const Self) -> Tagged<FixedArray> { (*this).import_attributes.load() }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> ModuleRequestFlags { (*this).flags.load() }
}

impl SourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        export_name: TaggedStringUnion,
        local_name: TaggedStringUnion,
        import_name: TaggedStringUnion,
        module_request: i32,
        cell_index: i32,
        beg_pos: i32,
        end_pos: i32,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).module_info_entry_map());
        TaggedMemberString::construct_with_witness::<TaggedStringUnion>(
            &raw mut (*this).export_name,
            witness,
            export_name,
        );
        TaggedMemberString::construct_with_witness::<TaggedStringUnion>(
            &raw mut (*this).local_name,
            witness,
            local_name,
        );
        TaggedMemberString::construct_with_witness::<TaggedStringUnion>(
            &raw mut (*this).import_name,
            witness,
            import_name,
        );
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).module_request, Smi::from_int(module_request));
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).cell_index, Smi::from_int(cell_index));
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).beg_pos, Smi::from_int(beg_pos));
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).end_pos, Smi::from_int(end_pos));
    }

    #[inline]
    pub unsafe fn export_name(this: *const Self) -> TaggedStringUnion { (*this).export_name.load_2() }

    #[inline]
    pub unsafe fn import_name(this: *const Self) -> TaggedStringUnion { (*this).import_name.load_2() }

    #[inline]
    pub unsafe fn module_request(this: *const Self) -> i32 { (*this).module_request.load_smi().value() }

    #[inline]
    pub unsafe fn cell_index(this: *const Self) -> i32 { (*this).cell_index.load_smi().value() }

    #[inline]
    pub unsafe fn beg_pos(this: *const Self) -> i32 { (*this).beg_pos.load_smi().value() }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos.load_smi().value() }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn code(this: *const Self) -> TaggedUnion<UnionJSFunctionSharedFunctionInfo> { (*this).code.load_2() }

    #[inline]
    pub unsafe fn set_code(
        this: *mut Self,
        value: TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<UnionJSFunctionSharedFunctionInfo>>::store_heap_object_ptr(
            &raw mut (*this).code,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> Tagged<FixedArray> { (*this).regular_exports.load() }

    #[inline]
    pub unsafe fn set_regular_exports(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).regular_exports, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> Tagged<FixedArray> { (*this).regular_imports.load() }

    #[inline]
    pub unsafe fn set_regular_imports(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).regular_imports, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn requested_modules(this: *const Self) -> Tagged<FixedArray> { (*this).requested_modules.load() }

    #[inline]
    pub unsafe fn set_requested_modules(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).requested_modules, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn import_meta(this: *const Self, tag: AcquireLoadTag) -> TaggedTheHoleUnionJSObject {
        TaggedMemberTheHole::acquire_load::<TaggedTheHoleUnionJSObject>(&raw const (*this).import_meta)
    }

    #[inline]
    pub unsafe fn set_import_meta(
        this: *mut Self,
        value: TaggedTheHoleUnionJSObject,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMemberTheHole::release_store::<TaggedTheHoleUnionJSObject>(
            &raw mut (*this).import_meta,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// [[CycleRoot]]: the root of this module's strongly connected component, set
    /// when the component transitions out of Evaluating. It stays TheHole if the
    /// component fails synchronously; a module that fails asynchronously keeps
    /// it, and its cycle root fails as well.
    #[inline]
    pub unsafe fn cycle_root(this: *const Self) -> TaggedSourceTextModuleUnion { (*this).cycle_root.load_2() }

    #[inline]
    pub unsafe fn set_cycle_root(this: *mut Self, value: TaggedSourceTextModuleUnion, mode: WriteBarrierMode) {
        TaggedMemberSourceTextModule::store_heap_object_ptr(
            &raw mut (*this).cycle_root,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn async_parent_modules(this: *const Self) -> Tagged<ArrayList> { (*this).async_parent_modules.load() }

    #[inline]
    pub unsafe fn set_async_parent_modules(this: *mut Self, value: Tagged<ArrayList>, mode: WriteBarrierMode) {
        <TaggedMember<ArrayList>>::store(&raw mut (*this).async_parent_modules, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { (*this).dfs_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_dfs_index(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).dfs_index,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 { (*this).dfs_ancestor_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_dfs_ancestor_index(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).dfs_ancestor_index,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn pending_async_dependencies(this: *const Self) -> i32 {
        (*this).pending_async_dependencies.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_pending_async_dependencies(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).pending_async_dependencies,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> SourceTextModuleFlags { (*this).flags.load() }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: SourceTextModuleFlags) {
        SmiBitFieldMember::<SourceTextModuleFlags>::store(&raw mut (*this).flags, value);
    }
}

impl ModuleInState<SourceTextModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    pub unsafe fn sfi(this: *const Self) -> Tagged<SharedFunctionInfo> {
        checked_cast_union_tagged::<
            UnionJSFunctionSharedFunctionInfo,
            TaggedHeapObject,
            Tagged<SharedFunctionInfo>,
            SharedFunctionInfo,
            CastTraitsSharedFunctionInfo,
            (),
        >(SourceTextModule::code(this as *const SourceTextModule))
    }
}

impl ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }> {
    #[inline]
    pub unsafe fn function(this: *const Self) -> Tagged<JSFunction> {
        checked_cast_union_tagged::<
            UnionJSFunctionSharedFunctionInfo,
            TaggedHeapObject,
            Tagged<JSFunction>,
            JSFunction,
            CastTraitsJSFunction,
            (),
        >(SourceTextModule::code(this as *const SourceTextModule))
    }
}

impl ModuleInStateEvaluatingAsync_2 {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged<JSGeneratorObject> {
        checked_cast_union_tagged::<
            UnionJSFunctionSharedFunctionInfo,
            TaggedHeapObject,
            Tagged<JSGeneratorObject>,
            JSGeneratorObject,
            CastTraitsJSGeneratorObject,
            (),
        >(SourceTextModule::code(this as *const SourceTextModule))
    }

    #[inline]
    pub unsafe fn async_function_object(this: *const Self) -> Tagged<JSAsyncFunctionObject> {
        checked_cast_union_tagged::<
            UnionJSFunctionSharedFunctionInfo,
            TaggedHeapObject,
            Tagged<JSAsyncFunctionObject>,
            JSAsyncFunctionObject,
            CastTraitsJSAsyncFunctionObject,
            (),
        >(SourceTextModule::code(this as *const SourceTextModule))
    }
}

impl ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }> {
    #[inline]
    pub unsafe fn generator(this: *const Self) -> Tagged<JSGeneratorObject> {
        checked_cast_union_tagged::<
            UnionJSFunctionSharedFunctionInfo,
            TaggedHeapObject,
            Tagged<JSGeneratorObject>,
            JSGeneratorObject,
            CastTraitsJSGeneratorObject,
            (),
        >(SourceTextModule::code(this as *const SourceTextModule))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleHash {
    pub _empty: u8,
}

impl StringHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, string: DirectHandle<String>) -> usize {
        Name::ensure_hash(string.arrow().arrow().arrow() as *mut Name) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleEqual {
    pub _empty: u8,
}

impl StringHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle<String>, rhs: DirectHandle<String>) -> bool {
        String::equals(lhs.arrow().arrow().arrow(), rhs.deref())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringSet {
    pub base: UnorderedSetStringHandleEqual,
}

impl UnorderedStringSet {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        UnorderedSetStringHandleEqual::construct_with_n_hf(
            this as *mut UnorderedSetStringHandleEqual,
            2,
            &rt::zeroed!(StringHandleHash),
            &rt::zeroed!(StringHandleEqual),
            &ZoneAllocator::<Handle<String>>::new(zone),
        );
    }
}

impl Construct for UnorderedStringSet {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { UnorderedStringSet::construct(this, zone) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringMap {
    pub base: UnorderedMapObjectString,
}

impl UnorderedStringMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapObjectString::destroy(this as *mut UnorderedMapObjectString); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        UnorderedMapObjectString::construct(
            this as *mut UnorderedMapObjectString,
            2,
            rt::zeroed!(StringHandleHash),
            rt::zeroed!(StringHandleEqual),
            ZoneAllocator::<PairStringHandleConst>::new(zone),
        );
    }
}

impl rt::Destroy for UnorderedStringMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedStringMap) { UnorderedStringMap::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveSet {
    pub base: UnorderedMapUnorderedStringSet,
    pub zone: *mut Zone,
}

impl ResolveSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapUnorderedStringSet::destroy(this as *mut UnorderedMapUnorderedStringSet);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        UnorderedMapUnorderedStringSet::construct(
            this as *mut UnorderedMapUnorderedStringSet,
            2,
            rt::zeroed!(ModuleHandleHash),
            rt::zeroed!(ModuleHandleEqual),
            ZoneAllocator::<PairModuleHandleConst>::new(zone),
        );
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

impl rt::Destroy for ResolveSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolveSet) { ResolveSet::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEvaluationOrdinalCompare {
    pub _empty: u8,
}

impl AsyncEvaluationOrdinalCompare {
    #[inline]
    pub unsafe fn call(self, lhs: DirectHandle<SourceTextModule>, rhs: DirectHandle<SourceTextModule>) -> bool {
        SourceTextModule::async_evaluation_ordinal(lhs.arrow().arrow().arrow())
            < SourceTextModule::async_evaluation_ordinal(rhs.arrow().arrow().arrow())
    }
}

impl SourceTextModule {
    pub unsafe fn get_shared_function_info(this: *const Self) -> Tagged<SharedFunctionInfo> {
        match Module::status(this as *const Module) {
            ModuleStatus::Unlinked | ModuleStatus::PreLinking => cast::<
                TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
                UnionJSFunctionSharedFunctionInfo,
            >(Self::code(this)),
            ModuleStatus::Linking => JSFunction::shared(
                cast::<
                    TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSFunctionSharedFunctionInfo,
                >(Self::code(this))
                .arrow(),
            ),
            ModuleStatus::Linked
            | ModuleStatus::Evaluating
            | ModuleStatus::EvaluatingAsync
            | ModuleStatus::Evaluated => JSFunction::shared(
                JSGeneratorObject::function(
                    cast::<
                        TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                        Tagged<JSGeneratorObject>,
                        JSGeneratorObject,
                        UnionJSFunctionSharedFunctionInfo,
                    >(Self::code(this))
                    .arrow(),
                )
                .arrow(),
            ),
            ModuleStatus::EvaluatedError => cast::<
                TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
                UnionJSFunctionSharedFunctionInfo,
            >(Self::code(this)),
        }
    }

    pub unsafe fn get_script(this: *const Self) -> Tagged<Script> {
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            Self::get_shared_function_info(this).arrow(),
        ))
    }

    pub unsafe fn export_index(cell_index: i32) -> i32 { cell_index.wrapping_sub(1) }

    pub unsafe fn import_index(cell_index: i32) -> i32 { cell_index.wrapping_neg().wrapping_sub(1) }

    pub unsafe fn create_indirect_export(
        isolate: *mut Isolate,
        module: DirectHandlePreLinkingSourceTextModule,
        name: DirectHandle<String>,
        entry: DirectHandle<SourceTextModuleInfoEntry>,
    ) {
        let mut exports = Handle::<ObjectHashTable>::with_object(
            Module::exports(module.arrow().arrow().arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            exports,
            DirectHandle::<Object>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_source_text_module_info_entry(entry),
        );
        ModuleInState::<Self, { ModuleStatus::PreLinking as i32 }>::set_exports(
            module.arrow().arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Helpers for Instantiate and Evaluate.
    pub unsafe fn create_export(
        isolate: *mut Isolate,
        module: DirectHandlePreLinkingSourceTextModule,
        cell_index: i32,
        names: DirectHandle<FixedArray>,
    ) {
        let names_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let cell = DirectHandle::<Cell>::from_handle(Factory::new_cell(Isolate::factory(isolate)));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            Self::regular_exports(module.arrow().arrow().arrow() as *const Self).arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            Self::export_index(cell_index) as u32,
            TaggedObject::from_tagged_impl(cell.deref().base.base),
            DEFAULT_MODE,
        );
        let mut exports = Handle::<ObjectHashTable>::with_object(
            Module::exports(module.arrow().arrow().arrow() as *const Module),
            isolate,
        );
        for i in 0..names_len {
            let name = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    names.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                isolate,
            );
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                isolate,
                exports,
                DirectHandle::<Object>::from_direct_handle(name),
                DirectHandle::<Object>::from_direct_handle_cell(cell),
            );
        }
        ModuleInState::<Self, { ModuleStatus::PreLinking as i32 }>::set_exports(
            module.arrow().arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn get_cell(this: *mut Self, cell_index: i32) -> Tagged<Cell> {
        let cell: TaggedObject = match SourceTextModuleDescriptor::get_cell_index_kind(cell_index) {
            CellIndexKind::Import => <TaggedArrayBase<FixedArray, Object>>::get(
                Self::regular_imports(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                Self::import_index(cell_index) as u32,
            ),
            CellIndexKind::Export => <TaggedArrayBase<FixedArray, Object>>::get(
                Self::regular_exports(this).arrow() as *const TaggedArrayBase<FixedArray, Object>,
                Self::export_index(cell_index) as u32,
            ),
            CellIndexKind::Invalid => unreachable!(),
        };
        cast::<TaggedObject, Tagged<Cell>, Cell, Object>(cell)
    }

    pub unsafe fn load_variable(isolate: *mut Isolate, module: DirectHandle<Self>, cell_index: i32) -> Handle<Object> {
        let value = Cell::value(Self::get_cell(module.arrow().arrow().arrow(), cell_index).arrow());
        handle::<TaggedObject, Object>(value, isolate)
    }

    pub unsafe fn store_variable(module: DirectHandle<Self>, cell_index: i32, value: DirectHandle<Object>) {
        Cell::set_value(
            Self::get_cell(module.arrow().arrow().arrow(), cell_index).arrow(),
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn resolve_export(
        isolate: *mut Isolate,
        module: Handle<ModuleInStateLinkingSourceTextModuleLinked>,
        module_specifier: DirectHandle<String>,
        export_name: Handle<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut ResolveSet,
    ) -> MaybeHandle<Cell> {
        let object = Handle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                Module::exports(module.arrow().arrow() as *const Module).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_handle_string(export_name),
            ),
            isolate,
        );
        if is_cell(object.deref_object()) {
            // Already resolved (e.g. because it's a local export).
            return MaybeHandle::from_handle::<Cell>(cast::<Handle<Object>, Handle<Cell>, Cell, Object>(object));
        }
        // Check for cycle before recursing.
        // Attempt insertion with a null string set.
        let result = UnorderedMapUnorderedStringSet::insert(
            resolve_set as *mut UnorderedMapUnorderedStringSet,
            &mut PairModuleHandleConst::with_u1_source_text_module(module, &mut std::ptr::null_mut::<rt::c_void>()),
        );
        let name_set = &raw mut (*result.first.arrow()).second;
        if result.second {
            // |module| wasn't in the map previously, so allocate a new name set.
            let zone = ResolveSet::zone(resolve_set);
            *name_set = Zone::make_zone::<UnorderedStringSet>(zone, zone);
        } else if UnorderedSetStringHandleEqual::count(
            *name_set as *const UnorderedSetStringHandleEqual,
            &raw const export_name,
        ) != 0
        {
            // Cycle detected.
            if must_resolve {
                Isolate::throw_at(
                    isolate,
                    DirectHandle::<JSObject>::from_handle(Factory::new_syntax_error_with_args_and_args_string_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::CyclicModuleDependency,
                        export_name,
                        module_specifier,
                    )),
                    &raw mut loc,
                );
                return MaybeHandle::new();
            }
            return MaybeHandle::new();
        }
        UnorderedSetStringHandleEqual::insert_x(
            *name_set as *mut UnorderedSetStringHandleEqual,
            &raw const export_name,
        );
        if is_the_hole_object(object.deref_object()) {
            return Self::resolve_export_using_star_exports(
                isolate,
                DirectHandle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle(module),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            );
        }
        let linking_module = checked_cast_handle::<
            ModuleInStateLinkingSourceTextModuleLinked,
            ModuleInStateLinkingSourceTextModule,
        >(module);
        // Not yet resolved indirect export.
        let entry =
            cast::<Handle<Object>, Handle<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(object);
        let import_name: MaybeHandle<String> =
            if is_undefined(SourceTextModuleInfoEntry::import_name(entry.arrow().arrow()).base) {
                MaybeHandle::<String>::new()
            } else {
                MaybeHandle::<String>::from_handle::<String>(handle::<Tagged<String>, String>(
                    cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                        SourceTextModuleInfoEntry::import_name(entry.arrow().arrow()),
                    ),
                    isolate,
                ))
            };
        let script =
            Handle::<Script>::with_object(Self::get_script(linking_module.arrow().arrow() as *const Self), isolate);
        rt::local!(
            new_loc = MessageLocation::construct_with_script(
                script,
                SourceTextModuleInfoEntry::beg_pos(entry.arrow().arrow()),
                SourceTextModuleInfoEntry::end_pos(entry.arrow().arrow())
            )
        );
        let mut cell = Handle::<Cell>::new();
        if !Self::resolve_import(isolate, DirectHandle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle_source_text_module_source_text_module_in_state_pre_linking_2(linking_module), import_name, SourceTextModuleInfoEntry::module_request(entry.arrow().arrow()), *new_loc, must_resolve, resolve_set).to_handle(&raw mut cell) {
            return MaybeHandle::new();
        }
        // The export table may have changed but the entry in question should be
        // unchanged.
        let mut exports = Handle::<ObjectHashTable>::with_object(
            Module::exports(linking_module.arrow().arrow() as *const Module),
            isolate,
        );
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            exports,
            DirectHandle::<Object>::from_handle_string(export_name),
            DirectHandle::<Object>::from_handle_cell(cell),
        );
        ModuleInStateLinkingSourceTextModule::set_exports(
            linking_module.arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeHandle::from_handle::<Cell>(cell)
    }

    pub unsafe fn resolve_import(
        isolate: *mut Isolate,
        module: DirectHandle<ModuleInStateLinkingSourceTextModuleLinked>,
        maybe_name: MaybeHandle<String>,
        module_request_index: i32,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut ResolveSet,
    ) -> MaybeHandle<Cell> {
        let module_request = DirectHandle::<ModuleRequest>::with_object(
            cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    SourceTextModuleInfo::module_requests(
                        Self::info(module.arrow().arrow().arrow() as *const Self).arrow(),
                    )
                    .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    module_request_index as u32,
                ),
            ),
            isolate,
        );
        let phase = ModuleRequest::phase(module_request.arrow().arrow().arrow());
        match phase {
            ModuleImportPhase::Source => {
                // https://tc39.es/proposal-source-phase-imports/#sec-source-text-module-record-initialize-environment
                // InitializeEnvironment
                // 7.c. Else if in.[[import_name]] is source, then
                // 7.c.i. Let moduleSourceObject be ? importedModule.GetModuleSource().
                // 7.c.ii. Perform ! env.CreateImmutableBinding(in.[[LocalName]], true).
                // 7.c.iii. Perform ! env.InitializeBinding(in.[[LocalName]],
                //          moduleSourceObject).
                let cell = Factory::new_cell(Isolate::factory(isolate));
                Cell::set_value(
                    cell.arrow().arrow(),
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        Self::requested_modules(module.arrow().arrow().arrow() as *const Self).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        module_request_index as u32,
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                MaybeHandle::<Cell>::from_handle::<Cell>(cell)
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                let requested_module = Handle::<Module>::with_object(
                    checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            Self::requested_modules(module.arrow().arrow().arrow() as *const Self).arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            module_request_index as u32,
                        ),
                    ),
                    isolate,
                );
                let module_specifier = DirectHandle::<String>::with_object(
                    cast::<Tagged<String>, Tagged<String>, String, String>(ModuleRequest::specifier(
                        module_request.arrow().arrow().arrow(),
                    )),
                    isolate,
                );
                let mut name = Handle::<String>::new();
                if maybe_name.to_handle(&raw mut name) {
                    let result = Module::resolve_export(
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
                    MaybeHandle::<Cell>::from_handle::<Cell>(Module::get_module_namespace_cell(
                        isolate,
                        requested_module,
                        phase,
                    ))
                }
            }
        }
    }

    pub unsafe fn resolve_export_using_star_exports(
        isolate: *mut Isolate,
        module: DirectHandle<ModuleInStateLinkingSourceTextModuleLinked>,
        module_specifier: DirectHandle<String>,
        export_name: Handle<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut ResolveSet,
    ) -> MaybeHandle<Cell> {
        if !String::equals(
            export_name.arrow().arrow(),
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).default_string()),
        ) {
            // Go through all star exports looking for the given name.  If multiple star
            // exports provide the name, make sure they all map it to the same cell.
            let mut unique_cell = Handle::<Cell>::new();
            let special_exports = DirectHandle::<FixedArray>::with_object(
                SourceTextModuleInfo::special_exports(
                    Self::info(module.arrow().arrow().arrow() as *const Self).arrow(),
                ),
                isolate,
            );
            let special_exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                special_exports.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..special_exports_len {
                let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                    cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            special_exports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        ),
                    ),
                    isolate,
                );
                if !is_undefined(SourceTextModuleInfoEntry::export_name(entry.arrow().arrow().arrow()).base) {
                    // Indirect export.
                    continue;
                }
                let script = Handle::<Script>::with_object(
                    Self::get_script(module.arrow().arrow().arrow() as *const Self),
                    isolate,
                );
                rt::local!(
                    new_loc = MessageLocation::construct_with_script(
                        script,
                        SourceTextModuleInfoEntry::beg_pos(entry.arrow().arrow().arrow()),
                        SourceTextModuleInfoEntry::end_pos(entry.arrow().arrow().arrow())
                    )
                );
                let mut cell = Handle::<Cell>::new();
                if Self::resolve_import(
                    isolate,
                    module,
                    MaybeHandle::<String>::from_handle::<String>(export_name),
                    SourceTextModuleInfoEntry::module_request(entry.arrow().arrow().arrow()),
                    *new_loc,
                    false,
                    resolve_set,
                )
                .to_handle(&raw mut cell)
                {
                    if unique_cell.base.is_null() {
                        unique_cell = cell;
                    }
                    if unique_cell.deref().base.base.ne(cell.deref().base.base) {
                        Isolate::throw_at(
                            isolate,
                            DirectHandle::<JSObject>::from_handle(
                                Factory::new_syntax_error_with_args_and_args_string_direct_handle_string_handle(
                                    Isolate::factory(isolate),
                                    MessageTemplate::AmbiguousExport,
                                    module_specifier,
                                    export_name,
                                ),
                            ),
                            &raw mut loc,
                        );
                        return MaybeHandle::new();
                    }
                } else if Isolate::has_exception(isolate) {
                    return MaybeHandle::new();
                }
            }
            if !unique_cell.base.is_null() {
                // Found a unique star export for this name.
                let mut linking_module = DirectHandle::<ModuleInStateLinkingSourceTextModule>::new();
                if try_cast_in_state_direct_handle::<ModuleInStateLinkingSourceTextModuleLinked>(
                    module,
                    &raw mut linking_module,
                ) {
                    let mut exports = Handle::<ObjectHashTable>::with_object(
                        Module::exports(linking_module.arrow().arrow().arrow() as *const Module),
                        isolate,
                    );
                    exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                        isolate,
                        exports,
                        DirectHandle::<Object>::from_handle_string(export_name),
                        DirectHandle::<Object>::from_handle_cell(unique_cell),
                    );
                    ModuleInStateLinkingSourceTextModule::set_exports(
                        linking_module.arrow().arrow().arrow(),
                        exports.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                return MaybeHandle::from_handle::<Cell>(unique_cell);
            }
        }
        // Unresolvable.
        if must_resolve {
            Isolate::throw_at(
                isolate,
                DirectHandle::<JSObject>::from_handle(
                    Factory::new_syntax_error_with_args_and_args_string_direct_handle_string_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::UnresolvableExport,
                        module_specifier,
                        export_name,
                    ),
                ),
                &raw mut loc,
            );
            return MaybeHandle::new();
        }
        MaybeHandle::new()
    }

    pub unsafe fn prepare_instantiate(
        isolate: *mut Isolate,
        module: DirectHandlePreLinkingSourceTextModule,
        context: Local<Context>,
        callbacks: *const UserResolveCallbacks,
    ) -> bool {
        // One of the callbacks must be set, otherwise we cannot resolve.
        // Obtain requested modules.
        let module_info = DirectHandle::<SourceTextModuleInfo>::with_object(
            Self::info(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            Self::requested_modules(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        let module_requests_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            module_requests.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..module_requests_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let specifier = DirectHandle::<String>::with_object(
                ModuleRequest::specifier(module_request.arrow().arrow().arrow()),
                isolate,
            );
            let import_attributes = DirectHandle::<FixedArray>::with_object(
                ModuleRequest::import_attributes(module_request.arrow().arrow().arrow()),
                isolate,
            );
            match ModuleRequest::phase(module_request.arrow().arrow().arrow()) {
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                    let mut api_requested_module = Local::<v8_script::Module>::new();
                    if !(*callbacks).module_callback().read_unaligned().is_none() {
                        if !MaybeLocal::<v8_script::Module>::to_local(
                            &rt::known((*callbacks).module_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::to_local_string(specifier)),
                                rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                                rt::same_bytes(Utils::to_local_module(
                                    DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(
                                        module,
                                    ),
                                )),
                            ),
                            &raw mut api_requested_module,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<v8_script::Module>::to_local(
                        &rt::known((*callbacks).module_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::to_local_module(
                                DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        ),
                        &raw mut api_requested_module,
                    ) {
                        return false;
                    }
                    let requested_module = Utils::open_direct_handle_module(Local::<v8_script::Module>::deref(
                        &raw const api_requested_module,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        requested_modules.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(requested_module.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                ModuleImportPhase::Source => {
                    let mut api_requested_module_source = Local::<v8_object::Object>::new();
                    if !(*callbacks).source_callback().read_unaligned().is_none() {
                        if !MaybeLocal::<v8_object::Object>::to_local(
                            &rt::known((*callbacks).source_callback().read_unaligned())(
                                rt::same_bytes(context),
                                rt::same_bytes(Utils::to_local_string(specifier)),
                                rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                                rt::same_bytes(Utils::to_local_module(
                                    DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(
                                        module,
                                    ),
                                )),
                            ),
                            &raw mut api_requested_module_source,
                        ) {
                            return false;
                        }
                    } else if !MaybeLocal::<v8_object::Object>::to_local(
                        &rt::known((*callbacks).source_callback_by_index().read_unaligned())(
                            rt::same_bytes(context),
                            i as usize,
                            rt::same_bytes(Utils::to_local_module(
                                DirectHandle::<Module>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        ),
                        &raw mut api_requested_module_source,
                    ) {
                        return false;
                    }
                    let requested_module_source = Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(
                        &raw const api_requested_module_source,
                    ));
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        requested_modules.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(requested_module_source.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
        // Recurse.
        let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                cast::<TaggedObject, Tagged<Module>, Module, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                isolate,
            );
            if !Module::prepare_instantiate(isolate, requested_module, context, callbacks) {
                return false;
            }
        }
        // Set up local exports.
        // TODO(neis): Create regular_exports array here instead of in factory method?
        let mut i: u32 = 0;
        let n = SourceTextModuleInfo::regular_export_count(module_info.arrow().arrow().arrow());
        while i < n {
            let cell_index =
                SourceTextModuleInfo::regular_export_cell_index(module_info.arrow().arrow().arrow(), i as i32);
            let export_names = DirectHandle::<FixedArray>::with_object(
                SourceTextModuleInfo::regular_export_export_names(module_info.arrow().arrow().arrow(), i as i32),
                isolate,
            );
            Self::create_export(isolate, module, cell_index, export_names);
            i += 1;
        }
        // Partially set up indirect exports.
        // For each indirect export, we create the appropriate slot in the export
        // table and store its SourceTextModuleInfoEntry there.  When we later find
        // the correct Cell in the module that actually provides the value, we replace
        // the SourceTextModuleInfoEntry by that Cell (see resolve_export).
        let special_exports = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::special_exports(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let special_exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            special_exports.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        special_exports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let export_name = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    SourceTextModuleInfoEntry::export_name(entry.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_undefined_object(export_name.deref_object()) {
                // Star export.
                continue;
            }
            Self::create_indirect_export(
                isolate,
                module,
                cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(export_name),
                entry,
            );
        }
        true
    }

    /// Atomic state transitions:
    pub unsafe fn transition_to_linking(
        isolate: *mut Isolate,
        module: HandlePreLinkingSourceTextModule,
        stack: *mut ZoneForwardList<HandleLinkingSourceTextModule>,
        dfs_index: *mut u32,
    ) -> HandleLinkingSourceTextModule {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            ModuleInState::<Self, { ModuleStatus::PreLinking as i32 }>::sfi(module.arrow().arrow()),
            isolate,
        );
        let function: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    DirectHandle::<contexts::Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        Self::set_code(
            module.arrow().arrow() as *mut Self,
            <TaggedUnion<UnionJSFunctionSharedFunctionInfo>>::from_tagged::<JSFunction>(function.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let linking =
            Module::transition_status::<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>(
                module,
            );
        Self::set_dfs_index(linking.arrow().arrow() as *mut Self, *dfs_index as i32);
        Self::set_dfs_ancestor_index(linking.arrow().arrow() as *mut Self, *dfs_index as i32);
        *dfs_index = (*dfs_index).wrapping_add(1);
        ForwardListSourceTextModuleLinking::push_front(
            stack as *mut ForwardListSourceTextModuleLinking,
            &raw const linking,
        );
        linking
    }

    pub unsafe fn run_initialization_code(
        isolate: *mut Isolate,
        module: DirectHandleLinkingSourceTextModule,
    ) -> MaybeDirectHandle<JSGeneratorObject> {
        let function = DirectHandle::<JSFunction>::with_object(
            ModuleInState::<Self, { ModuleStatus::Linking as i32 }>::function(module.arrow().arrow().arrow()),
            isolate,
        );
        let receiver = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let scope_info = DirectHandle::<ScopeInfo>::with_object(
            SharedFunctionInfo::scope_info(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
            isolate,
        );
        let context = Factory::new_module_context(
            Isolate::factory(isolate),
            DirectHandle::<Self>::from_direct_handle_source_text_module_in_state_source_text_module(module),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            scope_info,
        );
        JSFunction::set_context(
            function.arrow().arrow().arrow(),
            context.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let maybe_generator = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(function),
            receiver,
            ConstVector::<DirectHandle<Object>>::new(),
        ));
        let mut generator = DirectHandle::<Object>::new();
        if !maybe_generator.to_handle(&raw mut generator) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<Object>,
            DirectHandle<JSGeneratorObject>,
            JSGeneratorObject,
            Object,
        >(generator))
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking and
    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn transition_component<const FROM_STATE: i32, TransitionFn: Copy>(
        module: DirectHandle<ModuleInState<Self, FROM_STATE>>,
        stack: *mut ZoneForwardList<Handle<ModuleInState<Self, FROM_STATE>>>,
        trace_status: ModuleStatus,
        transition_ancestor: *mut TransitionFn,
    ) where
        TransitionFn: Call<FROM_STATE>,
    {
        // Below, N/M means step N in InnerModuleLinking and step M in
        // inner_module_evaluation.

        // 11/14. Assert: module occurs exactly once in stack.
        // 12/15. Assert: module.[[DFSAncestorIndex]] ≤ module.[[DFSIndex]].
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if ModuleInState::<Self, FROM_STATE>::dfs_ancestor_index(module.arrow().arrow().arrow())
            == ModuleInState::<Self, FROM_STATE>::dfs_index(module.arrow().arrow().arrow())
        {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *forward_list::<
                    Handle<ModuleInState<Self, FROM_STATE>>,
                    ZoneAllocator<Handle<ModuleInState<Self, FROM_STATE>>>,
                    __forward_list_base<Handle<ModuleInState<Self, FROM_STATE>>>,
                >::front(
                    stack
                        as *mut forward_list<
                            Handle<ModuleInState<Self, FROM_STATE>>,
                            ZoneAllocator<Handle<ModuleInState<Self, FROM_STATE>>>,
                            __forward_list_base<Handle<ModuleInState<Self, FROM_STATE>>>,
                        >,
                );
                // ii. Remove the last element of stack.
                forward_list::<
                    Handle<ModuleInState<Self, FROM_STATE>>,
                    ZoneAllocator<Handle<ModuleInState<Self, FROM_STATE>>>,
                    __forward_list_base<Handle<ModuleInState<Self, FROM_STATE>>>,
                >::pop_front(
                    stack
                        as *mut forward_list<
                            Handle<ModuleInState<Self, FROM_STATE>>,
                            ZoneAllocator<Handle<ModuleInState<Self, FROM_STATE>>>,
                            __forward_list_base<Handle<ModuleInState<Self, FROM_STATE>>>,
                        >,
                );
                // iii. Assert: requiredModule is a Cyclic Module Record.
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor.deref().base.base.eq(module.deref().base.base);
                <TransitionFn as Call<FROM_STATE>>::call(transition_ancestor, ancestor);
                if done {
                    break;
                }
            }
        }
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking
    pub unsafe fn transition_component_to_linked(
        isolate: *mut Isolate,
        module: DirectHandleLinkingSourceTextModule,
        stack: *mut ZoneForwardList<HandleLinkingSourceTextModule>,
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
        // finish_instantiate, while environment and namespace instantiation
        // (run_initialization_code) is deferred until all imports and indirect
        // exports across the SCC have been resolved. Because
        // run_initialization_code can fail (e.g. stack overflow or termination), it
        // must complete for every module in the SCC before any module in the SCC
        // transitions to Linked below.
        rt::object!(DirectHandleSmallVector<JSGeneratorObject, 4>, generators = DirectHandleSmallVector::<JSGeneratorObject, 4>::construct::<Isolate>(isolate));
        if ModuleInState::<Self, { ModuleStatus::Linking as i32 }>::dfs_ancestor_index(module.arrow().arrow().arrow())
            == ModuleInState::<Self, { ModuleStatus::Linking as i32 }>::dfs_index(module.arrow().arrow().arrow())
        {
            let mut found = false;
            let mut begin = ForwardListSourceTextModuleLinking::begin(stack as *mut ForwardListSourceTextModuleLinking);
            let end = ForwardListSourceTextModuleLinking::end(stack as *mut ForwardListSourceTextModuleLinking);
            while ne::<HandleLinkingSourceTextModule>(begin, end) {
                let required_module =
                    DirectHandleLinkingSourceTextModule::from_handle(*__forward_list_iterator::<
                        *mut __forward_list_node<HandleLinkingSourceTextModule>,
                    >::deref(&raw const begin));
                let mut generator = DirectHandle::<JSGeneratorObject>::new();
                if !Self::run_initialization_code(isolate, required_module).to_handle(&raw mut generator) {
                    return false;
                }
                DirectHandleSmallVector::<JSGeneratorObject, 4>::push_back(generators, generator);
                if required_module.deref().base.base.eq(module.deref().base.base) {
                    found = true;
                    break;
                }
                __forward_list_iterator::<*mut __forward_list_node<HandleLinkingSourceTextModule>>::inc(&raw mut begin);
            }
            check!(found, c"found");
        }
        let mut gen_it = DirectHandleSmallVector::<JSGeneratorObject, 4>::begin(generators);
        Self::transition_component::<{ ModuleStatus::Linking as i32 }, TransitionComponentToLinkedClosure>(
            module,
            stack,
            ModuleStatus::Linked,
            &mut TransitionComponentToLinkedClosure { gen_it: &raw mut gen_it },
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionComponentToLinkedClosure {
    pub gen_it: *mut WrappedIteratorJSGeneratorObject,
}

impl TransitionComponentToLinkedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ancestor: HandleLinkingSourceTextModule) {
        // iv. Set requiredModule.[[Status]] to LINKED.
        SourceTextModule::set_code(
            ancestor.arrow().arrow() as *mut SourceTextModule,
            <TaggedUnion<UnionJSFunctionSharedFunctionInfo>>::from_tagged::<JSGeneratorObject>(
                (*WrappedIteratorJSGeneratorObject::post_inc((*this).gen_it, 0).deref_2()).deref(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Module::transition_status::<SourceTextModule, { ModuleStatus::Linking as i32 }, { ModuleStatus::Linked as i32 }>(
            ancestor,
        );
    }
}

pub trait Call<const N: i32>: Sized {
    unsafe fn call(this: *const Self, ancestor: Handle<ModuleInState<SourceTextModule, N>>);
}

impl Call<{ ModuleStatus::Linking as i32 }> for TransitionComponentToLinkedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ancestor: HandleLinkingSourceTextModule) {
        TransitionComponentToLinkedClosure::call(this, ancestor)
    }
}

impl SourceTextModule {
    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn transition_component_after_evaluation(
        mut module: DirectHandleEvaluatingSourceTextModule,
        stack: *mut ZoneForwardList<HandleEvaluatingSourceTextModule>,
    ) {
        Self::transition_component::<{ ModuleStatus::Evaluating as i32 }, TransitionComponentAfterEvaluationClosure>(
            module,
            stack,
            ModuleStatus::Evaluated,
            &mut TransitionComponentAfterEvaluationClosure { module: &raw mut module },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionComponentAfterEvaluationClosure {
    pub module: *mut DirectHandleEvaluatingSourceTextModule,
}

impl TransitionComponentAfterEvaluationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ancestor: HandleEvaluatingSourceTextModule) {
        // iv. Assert: requiredModule.[[AsyncEvaluationOrder]] is either an
        //     integer or unset.
        // viii. Assert: requiredModule.[[CycleRoot]] is empty.
        // ix. Set requiredModule.[[CycleRoot]] to module.
        SourceTextModule::set_cycle_root(
            ancestor.arrow().arrow() as *mut SourceTextModule,
            TaggedSourceTextModuleUnion::from_tagged::<
                ModuleInState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
            >((*(*this).module).deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // v. If requiredModule.[[AsyncEvaluation]] is false, set
        //    requiredModule.[[Status]] to EVALUATED.
        // vi. Else, set requiredModule.[[Status]] to EVALUATING-ASYNC.
        if SourceTextModule::has_async_evaluation_ordinal(ancestor.arrow().arrow() as *const SourceTextModule) {
            Module::transition_status::<
                SourceTextModule,
                { ModuleStatus::Evaluating as i32 },
                { ModuleStatus::EvaluatingAsync as i32 },
            >(ancestor);
        } else {
            Module::transition_status::<
                SourceTextModule,
                { ModuleStatus::Evaluating as i32 },
                { ModuleStatus::Evaluated as i32 },
            >(ancestor);
        }
    }
}

impl Call<{ ModuleStatus::Evaluating as i32 }> for TransitionComponentAfterEvaluationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ancestor: HandleEvaluatingSourceTextModule) {
        TransitionComponentAfterEvaluationClosure::call(this, ancestor)
    }
}

impl SourceTextModule {
    pub unsafe fn finish_instantiate(
        isolate: *mut Isolate,
        pre_linking_module: HandlePreLinkingSourceTextModule,
        stack: *mut ZoneForwardList<HandleLinkingSourceTextModule>,
        dfs_index: *mut u32,
        zone: *mut Zone,
        depth: u32,
        max_depth: *mut u32,
    ) -> bool {
        // Instantiate SharedFunctionInfo and mark module as instantiating for
        // the recursion.
        let mut module = Self::transition_to_linking(isolate, pre_linking_module, stack, dfs_index);
        // Recurse.
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(Self::info(module.arrow().arrow() as *const Self).arrow()),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            Self::requested_modules(module.arrow().arrow() as *const Self),
            isolate,
        );
        let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if !Module::finish_instantiate(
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
            Module::match_state_finish_instantiate_closure_2(
                requested_module,
                &mut SourceTextModuleFinishInstantiateClosure { module: &raw mut module },
                &mut SourceTextModuleFinishInstantiateClosure_2 { _empty: 0 },
            );
        }
        let script = Handle::<Script>::with_object(Self::get_script(module.arrow().arrow() as *const Self), isolate);
        let module_info = DirectHandle::<SourceTextModuleInfo>::with_object(
            Self::info(module.arrow().arrow() as *const Self),
            isolate,
        );
        // Resolve imports (InitializeEnvironment step 7) and indirect exports
        // (InitializeEnvironment step 1).
        //
        // Note: Environment and namespace creation (InitializeEnvironment steps 5-6
        // and 7.b-26) is performed by run_initialization_code in
        // transition_component_to_linked once all imports and indirect exports in the
        // strongly connected component are resolved.
        let regular_imports = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::regular_imports(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let regular_imports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            regular_imports.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..regular_imports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        regular_imports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let name = Handle::<String>::with_object(
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(
                    SourceTextModuleInfoEntry::import_name(entry.arrow().arrow().arrow()),
                ),
                isolate,
            );
            rt::local!(
                loc = MessageLocation::construct_with_script(
                    script,
                    SourceTextModuleInfoEntry::beg_pos(entry.arrow().arrow().arrow()),
                    SourceTextModuleInfoEntry::end_pos(entry.arrow().arrow().arrow())
                )
            );
            rt::object!(resolve_set = ResolveSet::construct(zone));
            let mut cell = DirectHandle::<Cell>::new();
            if !Self::resolve_import(isolate, DirectHandle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle_source_text_module_source_text_module_in_state_pre_linking(module), MaybeHandle::<String>::from_handle::<String>(name), SourceTextModuleInfoEntry::module_request(entry.arrow().arrow().arrow()), *loc, true, resolve_set).to_handle_direct_handle(&raw mut cell) {
                return false;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                Self::regular_imports(module.arrow().arrow() as *const Self).arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                Self::import_index(SourceTextModuleInfoEntry::cell_index(entry.arrow().arrow().arrow())) as u32,
                TaggedObject::from_tagged_impl(cell.deref().base.base),
                DEFAULT_MODE,
            );
        }
        // Resolve indirect exports.
        let special_exports = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::special_exports(module_info.arrow().arrow().arrow()),
            isolate,
        );
        let special_exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            special_exports.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        special_exports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            let name = Handle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(
                    SourceTextModuleInfoEntry::export_name(entry.arrow().arrow().arrow()).base.base,
                ),
                isolate,
            );
            if is_undefined_object(name.deref_object()) {
                // Star export.
                continue;
            }
            rt::local!(
                loc = MessageLocation::construct_with_script(
                    script,
                    SourceTextModuleInfoEntry::beg_pos(entry.arrow().arrow().arrow()),
                    SourceTextModuleInfoEntry::end_pos(entry.arrow().arrow().arrow())
                )
            );
            rt::object!(resolve_set = ResolveSet::construct(zone));
            if Self::resolve_export(
                isolate,
                Handle::<ModuleInStateLinkingSourceTextModuleLinked>::from_handle::<
                    ModuleInState<Self, { ModuleStatus::Linking as i32 }>,
                >(module),
                DirectHandle::<String>::new(),
                cast::<Handle<Object>, Handle<String>, String, Object>(name),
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
        Self::transition_component_to_linked(isolate, DirectHandleLinkingSourceTextModule::from_handle(module), stack)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleFinishInstantiateClosure {
    /// SyntheticModules go straight to Linked so this must be a
    /// SourceTextModule.
    pub module: *mut HandleLinkingSourceTextModule,
}

impl SourceTextModuleFinishInstantiateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandleLinkingModule) {
        // SyntheticModules go straight to Linked so this must be a
        // SourceTextModule.
        ModuleInState::<SourceTextModule, { ModuleStatus::Linking as i32 }>::update_dfs_ancestor_index(
            (*(*this).module).arrow().arrow(),
            cast::<
                DirectHandleLinkingModule,
                DirectHandleLinkingSourceTextModule,
                ModuleInState<SourceTextModule, { ModuleStatus::Linking as i32 }>,
                ModuleInState<Module, { ModuleStatus::Linking as i32 }>,
            >(m),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleFinishInstantiateClosure_2 {
    pub _empty: u8,
}

impl SourceTextModule {
    pub unsafe fn fetch_star_exports(
        isolate: *mut Isolate,
        module: Handle<ModuleInStateLinkedSourceTextModule>,
        zone: *mut Zone,
        visited: *mut UnorderedModuleSet,
    ) {
        // Shortcut.
        if ModuleInStateLinkedSourceTextModule::exports_finalized(module.arrow().arrow()) {
            return;
        }
        let cycle = !UnorderedSetModuleHandleEqual::insert(
            visited as *mut UnorderedSetModuleHandleEqual,
            &mut Handle::<Module>::from_handle::<ModuleInStateLinkedSourceTextModule>(module),
        )
        .second;
        if cycle {
            return;
        }
        let mut exports =
            Handle::<ObjectHashTable>::with_object(Module::exports(module.arrow().arrow() as *const Module), isolate);
        rt::object!(more_exports = UnorderedStringMap::construct(zone));
        // TODO(neis): Only allocate more_exports if there are star exports.
        // Maybe split special_exports into indirect_exports and star_exports.

        let roots = ReadOnlyRoots::from_isolate(isolate);
        let special_exports = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::special_exports(Self::info(module.arrow().arrow() as *const Self).arrow()),
            isolate,
        );
        let special_exports_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            special_exports.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..special_exports_len {
            let entry = DirectHandle::<SourceTextModuleInfoEntry>::with_object(
                cast::<TaggedObject, Tagged<SourceTextModuleInfoEntry>, SourceTextModuleInfoEntry, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        special_exports.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            if !is_undefined(SourceTextModuleInfoEntry::export_name(entry.arrow().arrow().arrow()).base) {
                // Indirect export.
                continue;
            }
            // Source phase imports store a JSReceiver (not a Module) in
            // requested_modules. Guard against type confusion if a future change
            // breaks the invariant that star exports only reference evaluation-phase
            // imports.
            let _cmp = cmp_eq_impl_module_import_phase(
                ModuleRequest::phase(
                    cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        SourceTextModuleInfo::module_requests(Self::info(module.arrow().arrow() as *const Self).arrow())
                            .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        SourceTextModuleInfoEntry::module_request(entry.arrow().arrow().arrow()) as u32,
                    ))
                    .arrow(),
                ),
                ModuleImportPhase::Evaluation,
            );
            rt::check!(_cmp, v8_fatal, c"Cast<ModuleRequest>(module->info()->module_requests()->get( entry->module_request())) ->phase() == ModuleImportPhase::kEvaluation");
            let requested_module = Handle::<Module>::with_object(
                checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        Self::requested_modules(module.arrow().arrow() as *const Self).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        SourceTextModuleInfoEntry::module_request(entry.arrow().arrow().arrow()) as u32,
                    ),
                ),
                isolate,
            );
            // Recurse.
            let mut requested_stm = Handle::<Self>::new();
            if try_cast_module_handle(requested_module, &raw mut requested_stm) {
                Self::fetch_star_exports(
                    isolate,
                    checked_cast_handle::<Self, ModuleInStateLinkedSourceTextModule>(requested_stm),
                    zone,
                    visited,
                );
            }
            // Collect all of [requested_module]'s exports that must be added to
            // [module]'s exports (i.e. to [exports]).  We record these in
            // [more_exports].  Ambiguities (conflicting exports) are marked by mapping
            // the name to undefined instead of a Cell.
            let requested_exports = DirectHandle::<ObjectHashTable>::with_object(
                Module::exports(requested_module.arrow().arrow()),
                isolate,
            );
            let mut range =
                HashTableBase::iterate_entries(requested_exports.arrow().arrow().arrow() as *const HashTableBase);
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                'next: {
                    let index = InternalIndex::deref(&raw mut begin);
                    let mut key = TaggedObject::new();
                    if !HashTable::<ObjectHashTable, ObjectHashTableShape>::to_key_read_only_roots::<
                        BaseShape<DirectHandle<Object>>,
                    >(
                        requested_exports.arrow().arrow().arrow()
                            as *mut HashTable<ObjectHashTable, ObjectHashTableShape>,
                        roots,
                        index,
                        &raw mut key,
                    ) {
                        break 'next;
                    }
                    let name = Handle::<String>::with_object(
                        cast::<TaggedObject, Tagged<String>, String, Object>(key),
                        isolate,
                    );
                    if String::equals(
                        name.arrow().arrow(),
                        <Tagged<String>>::from_tagged_internalized_string(roots.default_string()),
                    ) {
                        break 'next;
                    }
                    if !is_the_hole_object(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                        exports.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                        DirectHandle::<Object>::from_handle_string(name),
                    )) {
                        break 'next;
                    }
                    let cell = Handle::<Cell>::with_object(
                        cast::<TaggedObject, Tagged<Cell>, Cell, Object>(ObjectHashTableBase::<
                            ObjectHashTable,
                            ObjectHashTableShape,
                        >::value_at(
                            requested_exports.arrow().arrow().arrow()
                                as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                            index,
                        )),
                        isolate,
                    );
                    let insert_result = UnorderedMapObjectString::insert_pair::<Handle<Cell>>(
                        more_exports as *mut UnorderedMapObjectString,
                        &mut make_pair::<Handle<String>, Handle<Cell>>(name, cell),
                    );
                    if !insert_result.second {
                        let it = insert_result.first;
                        if (*it.arrow()).second.deref_object().base.eq(cell.deref().base.base)
                            || is_undefined_object((*it.arrow()).second.deref_object())
                        {
                            // We already recorded this mapping before, or the name is already
                            // known to be ambiguous.  In either case, there's nothing to do.
                        } else {
                            // Different star exports provide different cells for this name, hence
                            // mark the name as ambiguous.
                            (*it.arrow()).second =
                                Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                ));
                        }
                    }
                }
                InternalIndex::inc(&raw mut begin);
            }
        }
        // Copy [more_exports] into [exports].
        let mut begin = UnorderedMapObjectString::begin(more_exports as *mut UnorderedMapObjectString);
        let end = UnorderedMapObjectString::end(more_exports as *mut UnorderedMapObjectString);
        while !eq::<Handle<String>, Handle<Object>>(begin, end) {
            'next: {
                let elem = begin.deref() as *const PairStringHandleConst;
                if is_undefined_object((*elem).second.deref_object()) {
                    // Ambiguous export.
                    break 'next;
                }
                exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                    isolate,
                    exports,
                    DirectHandle::<Object>::from_handle_string((*elem).first),
                    DirectHandle::<Object>::from_handle((*elem).second),
                );
            }
            __hash_map_iterator::<HashIteratorString_17>::inc(&raw mut begin);
        }
        ModuleInStateLinkedSourceTextModule::set_star_exports(
            module.arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn gather_available_ancestors(
        mut isolate: *mut Isolate,
        zone: *mut Zone,
        start: HandleEvaluatedSourceTextModule,
        mut exec_list: *mut ZoneSetSourceTextModule,
    ) {
        // The spec algorithm is recursive. It is transformed to an equivalent
        // iterative one here.
        rt::scoped!(
            ZoneStack<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>,
            worklist = ZoneStack::<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>::new(zone)
        );
        StackSourceTextModule::push_move::<64>(
            &raw mut worklist.base,
            &mut Handle::<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>::from_handle::<
                ModuleInState<Self, { ModuleStatus::Evaluated as i32 }>,
            >(start),
        );
        while !StackSourceTextModule::empty_2(&raw const worklist.base) {
            let module = *StackSourceTextModule::top_2::<64>(&raw mut worklist.base);
            StackSourceTextModule::pop::<64>(&raw mut worklist.base);
            // 1. For each Cyclic Module Record m of module.[[AsyncParentModules]], do
            let module_count = Self::async_parent_module_count(module.arrow().arrow() as *mut Self);
            let mut i = module_count as i32;
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                let m = Self::get_async_parent_module(module.arrow().arrow() as *mut Self, isolate, i as u32);
                // a. If execList does not contain m and m.[[EvaluationError]] is empty,
                //    then
                Module::match_state::<
                    SourceTextModuleGatherAvailableAncestorsClosure_2,
                    SourceTextModuleGatherAvailableAncestorsClosure,
                    ModuleOverloadedGatherAvailableAncestorsClosure,
                >(
                    m,
                    &mut SourceTextModuleGatherAvailableAncestorsClosure_2 { _empty: 0 },
                    &mut SourceTextModuleGatherAvailableAncestorsClosure {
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
pub struct SourceTextModuleGatherAvailableAncestorsClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleGatherAvailableAncestorsClosure {
    pub exec_list: *mut *mut ZoneSetSourceTextModule,
    pub isolate: *mut *mut Isolate,
    pub worklist: *mut ZoneStack<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>,
}

impl SourceTextModuleGatherAvailableAncestorsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_parent: HandleEvaluatingAsyncSourceTextModule) {
        // i. Assert: m.[[Status]] is EVALUATING-ASYNC.
        if ne_tree_const_iterator::<Handle<SourceTextModule>, TreeNodeSourceTextModule>(
            SetSourceTextModule::find::<TreeNodeSourceTextModule, (), ()>(
                *(*this).exec_list as *mut SetSourceTextModule,
                &Handle::<SourceTextModule>::from_handle::<
                    ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                >(evaluating_parent),
            ),
            SetSourceTextModule::end(*(*this).exec_list as *mut SetSourceTextModule),
        ) {
            return;
        }
        // ii. Assert: m.[[CycleRoot]] is not empty.
        // iii. If m.[[CycleRoot]].[[EvaluationError]] is empty, then
        if !matches!(Module::status(ModuleInState::<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>::get_cycle_root_with_isolate(evaluating_parent.arrow().arrow(), *(*this).isolate).arrow().arrow() as *const Module), ModuleStatus::EvaluatedError) {
            // 1. Assert: m.[[AsyncEvaluation]] is true.
            // 2. Assert: m.[[PendingAsyncDependencies]] > 0.
            // 3. Set m.[[PendingAsyncDependencies]] to
            //    m.[[PendingAsyncDependencies]] - 1.
            ModuleInState::<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>::decrement_pending_async_dependencies(evaluating_parent.arrow().arrow());
            // 4. If m.[[PendingAsyncDependencies]] = 0, then
            if !ModuleInState::<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>::has_pending_async_dependencies(evaluating_parent.arrow().arrow()) {
                // a. Append m to execList.
                SetSourceTextModule::insert_move_move_2::<TreeNodeSourceTextModule, (), (), ()>(*(*this).exec_list as *mut SetSourceTextModule, &mut Handle::<SourceTextModule>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>(evaluating_parent));
                // b. If m.[[HasTLA]] is false,
                //    perform ! GatherAvailableAncestors(m, execList).
                if !SourceTextModule::has_toplevel_await(evaluating_parent.arrow().arrow() as *const SourceTextModule) {
                    StackSourceTextModule::push_move::<64>((*this).worklist as *mut StackSourceTextModule, &mut Handle::<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>::from_handle::<ModuleInState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>(evaluating_parent));
                }
            }
        }
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, evaluating_m: HandleEvaluatingAsyncSourceTextModule);
}

impl Call_2 for SourceTextModuleGatherAvailableAncestorsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, evaluating_parent: HandleEvaluatingAsyncSourceTextModule) {
        SourceTextModuleGatherAvailableAncestorsClosure::call(this, evaluating_parent)
    }
}

impl SourceTextModule {
    /// Get the namespace object for [module_request] of [module].  If it doesn't
    /// exist yet, it is created.
    pub unsafe fn get_module_namespace(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        module_request_index: i32,
    ) -> DirectHandle<JSModuleNamespace> {
        let module_request = cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(<TaggedArrayBase<
            FixedArray,
            Object,
        >>::get(
            SourceTextModuleInfo::module_requests(Self::info(module.arrow().arrow().arrow()).arrow()).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
            module_request_index as u32,
        ));
        // Source phase imports store a JSReceiver (not a Module) in
        // requested_modules. Guard against type confusion if a future change
        // routes a source-phase request through get_module_namespace.
        let _cmp =
            cmp_ne_impl_module_import_phase(ModuleRequest::phase(module_request.arrow()), ModuleImportPhase::Source);
        rt::check!(_cmp, v8_fatal, c"module_request->phase() != ModuleImportPhase::kSource");
        let requested_module = Handle::<Module>::with_object(
            checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    Self::requested_modules(module.arrow().arrow().arrow()).arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    module_request_index as u32,
                ),
            ),
            isolate,
        );
        Module::get_module_namespace(isolate, requested_module, ModuleRequest::phase(module_request.arrow()))
    }

    pub unsafe fn get_import_meta(isolate: *mut Isolate, module: DirectHandle<Self>) -> MaybeHandle<JSObject> {
        let mut import_meta = HandleTheHole::with_object_tagged(
            TaggedJSObjectTheHole::from_tagged_union::<Union<TheHole, JSObject>>(Self::import_meta(
                module.arrow().arrow().arrow(),
                ACQUIRE_LOAD,
            )),
            isolate,
        );
        if is_the_hole_tagged(import_meta.deref_2().base) {
            if !Isolate::run_host_initialize_import_meta_object_callback(isolate, module)
                .to_handle_2::<Union<JSObject, TheHole>>(&raw mut import_meta)
            {
                return MaybeHandle::new();
            }
            Self::set_import_meta(
                module.arrow().arrow().arrow(),
                TaggedTheHoleUnionJSObject::from_tagged_union::<Union<JSObject, TheHole>>(import_meta.deref_2()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        MaybeHandle::from_handle::<JSObject>(
            cast::<HandleTheHole, Handle<JSObject>, JSObject, Union<JSObject, TheHole>>(import_meta),
        )
    }

    /// https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    /// Steps 2-7 (for the fulfilled module itself) and steps 12.c.iii.1-3 (for each
    /// available synchronous ancestor whose execution succeeded).
    pub unsafe fn transition_async_to_evaluated(
        isolate: *mut Isolate,
        module: HandleEvaluatingAsyncSourceTextModule,
    ) -> HandleEvaluatedSourceTextModule {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        // 5. (12.c.iii.1.) Set module.[[AsyncEvaluationOrder]] to DONE.
        Self::set_async_evaluation_ordinal(module.arrow().arrow() as *mut Self, Self::ASYNC_EVALUATE_DID_FINISH);
        // 6. (12.c.iii.2.) Set module.[[Status]] to EVALUATED.
        let evaluated = Module::transition_status::<
            Self,
            { ModuleStatus::EvaluatingAsync as i32 },
            { ModuleStatus::Evaluated as i32 },
        >(module);
        // 7. (12.c.iii.3.) If module.[[TopLevelCapability]] is not EMPTY, then
        if !is_undefined(Module::top_level_capability(evaluated.arrow().arrow() as *const Module).base) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module Record.
            // b. Perform ! Call(module.[[TopLevelCapability]].[[Resolve]],
            //                   undefined, « undefined »).
            let capability = DirectHandle::<JSPromise>::with_object(
                cast::<TaggedJSPromise, Tagged<JSPromise>, JSPromise, Union<JSPromise, Undefined>>(
                    Module::top_level_capability(evaluated.arrow().arrow() as *const Module),
                ),
                isolate,
            );
            if JSPromise::resolve(
                capability,
                DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            )
            .base
            .is_null()
            {
                Module::set_top_level_capability(
                    evaluated.arrow().arrow() as *mut Module,
                    TaggedJSPromise::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        evaluated
    }

    /// Implementation of spec concrete method Evaluate.
    /// https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn evaluate(
        mut isolate: *mut Isolate,
        module: HandleLinkedSourceTextModule,
        debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle<JSPromise> {
        let mut unused_body_threw = false;
        if body_threw.is_null() {
            body_threw = &raw mut unused_body_threw;
        }
        // 5. Let stack be a new empty List.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Evaluate".as_ptr()));
        rt::scoped!(
            ZoneForwardList<HandleEvaluatingSourceTextModule>,
            stack = ZoneForwardList::<HandleEvaluatingSourceTextModule>::new(zone)
        );
        let mut dfs_index: u32 = 0;
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let mut capability = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
            Isolate::factory(isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            module.arrow().arrow() as *mut Module,
            TaggedJSPromise::from_tagged::<JSPromise>(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. Let result be InnerModuleEvaluation(module, stack, 0).
        // 9. If result is an abrupt completion, then
        rt::object!(try_catch = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
        TryCatch::set_verbose(try_catch, false);
        TryCatch::set_capture_message(try_catch, false);
        if !Self::inner_module_evaluation(
            isolate,
            Handle::<Self>::from_handle::<ModuleInState<Self, { ModuleStatus::Linked as i32 }>>(module),
            &raw mut stack,
            &raw mut dfs_index,
            body_threw,
        ) {
            let exception = DirectHandle::<Object>::with_object_object(Isolate::exception(isolate), isolate);
            // a. For each Cyclic Module Record m in stack, do
            let mut errored_module = DirectHandleEvaluatedErrorSourceTextModule::new();
            let mut begin = ForwardListSourceTextModuleEvaluating::begin(&raw mut stack.base);
            let end = ForwardListSourceTextModuleEvaluating::end(&raw mut stack.base);
            while ne::<HandleEvaluatingSourceTextModule>(begin, end) {
                let m = DirectHandleEvaluatingSourceTextModule::from_handle(*__forward_list_iterator::<
                    *mut __forward_list_node<HandleEvaluatingSourceTextModule>,
                >::deref(&raw const begin));
                //   i. Assert: m.[[Status]] is EVALUATING.
                //  ii. Set m.[[Status]] to EVALUATED.
                // iii. Set m.[[EvaluationError]] to result.
                let is_root = m.deref().base.base.eq(module.deref().base.base);
                let errored = Module::record_error::<Self, { ModuleStatus::Evaluating as i32 }>(isolate, m, exception);
                if is_root {
                    errored_module = errored;
                }
                __forward_list_iterator::<*mut __forward_list_node<HandleEvaluatingSourceTextModule>>::inc(
                    &raw mut begin,
                );
            }
            // b. Assert: module.[[Status]] is EVALUATED.
            check!(!errored_module.is_null(), c"!errored_module.is_null()");
            // A termination exception cannot reject the capability: that would run
            // embedder code (see Isolate::report_promise_reject). Drop the capability
            // instead; Module::evaluate materializes a rejected one for an errored
            // module.
            if Isolate::is_execution_terminating(isolate) {
                let _cmp = cmp_eq_impl_object_read_only_tagged::<Null>(
                    Module::exception(errored_module.arrow().arrow().arrow() as *const Module),
                    ReadOnlyRoots::from_isolate(isolate).null_value(),
                );
                rt::check!(_cmp, v8_fatal, c"errored_module->exception() == ReadOnlyRoots(isolate).null_value()");
                Module::set_top_level_capability(
                    errored_module.arrow().arrow().arrow() as *mut Module,
                    TaggedJSPromise::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::new();
            }
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            // We are clearing the internal exception here because JSPromise::reject can
            // call Isolate::report_promise_reject that will trap to a host defined hook
            // and given we are already registering this exception on promise
            // capability, we shouldn't keep it as pending on isolate. This is important
            // because host might have paths that call `Isolate::report_pending_messages`
            // while `AllowExceptions::is_allowed` is `false` and leaving such exception
            // pending will cause a DCHECK failure.
            Isolate::clear_internal_exception(isolate);
            // d. Perform ! Call(capability.[[Reject]], undefined,
            //                   «result.[[Value]]»).
            if JSPromise::reject(capability, exception, debug_event).base.is_null() {
                Module::set_top_level_capability(
                    errored_module.arrow().arrow().arrow() as *mut Module,
                    TaggedJSPromise::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::new();
            }
        } else {
            // 10. Else,
            // a. Assert: module.[[Status]] is either EVALUATING-ASYNC or EVALUATED.
            let resolved = Module::match_state_evaluate_closure_move(
                Handle::<Self>::from_handle::<ModuleInState<Self, { ModuleStatus::Linked as i32 }>>(module),
                &mut SourceTextModuleEvaluateClosure_2 { _empty: 0 },
                &mut SourceTextModuleEvaluateClosure { capability: &raw mut capability, isolate: &raw mut isolate },
            );
            // d. Assert: stack is empty.
            if !resolved {
                return MaybeDirectHandle::new();
            }
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::from_direct_handle(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleEvaluateClosure_2 {
    pub _empty: u8,
}

impl SourceTextModuleEvaluateClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandleEvaluatingAsyncSourceTextModule) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleEvaluateClosure {
    pub capability: *mut DirectHandle<JSPromise>,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleEvaluateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandleEvaluatedSourceTextModule) -> bool {
        // c. If module.[[AsyncEvaluation]] is false, then
        // ii. Perform ! Call(capability.[[Resolve]], undefined,
        //                    «undefined»).
        if JSPromise::resolve(
            *(*this).capability,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                *(*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.arrow().arrow().arrow() as *mut Module,
                TaggedJSPromise::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(*(*this).isolate).undefined_value(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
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
    pub unsafe fn async_module_execution_fulfilled(mut isolate: *mut Isolate, module: Handle<Self>) -> Maybe<bool> {
        Module::match_state_async_module_execution_fulfilled_closure(
            module,
            &mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 { _empty: 0 },
            &mut SourceTextModuleAsyncModuleExecutionFulfilledClosure { isolate: &raw mut isolate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 {
    pub _empty: u8,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored: DirectHandleEvaluatedErrorSourceTextModule) -> Maybe<bool> {
        // 1. If module.[[Status]] is EVALUATED, then
        //   a. Assert: module.[[EvaluationError]] is not EMPTY.
        //   b. Return UNUSED.
        just_move::<bool>(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure {
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_async: HandleEvaluatingAsyncSourceTextModule) -> Maybe<bool> {
        // Steps 2-7.
        let evaluated_module = SourceTextModule::transition_async_to_evaluated(*(*this).isolate, evaluating_async);
        // 8. Let execList be a new empty List.
        rt::object!(zone = Zone::construct(Isolate::allocator(*(*this).isolate), c"operator()".as_ptr()));
        rt::object!(exec_set = ZoneSetSourceTextModule::construct(zone));
        // 9. Perform GatherAvailableAncestors(module, execList).
        SourceTextModule::gather_available_ancestors(*(*this).isolate, zone, evaluated_module, exec_set);
        // 12. For each Module m of sortedExecList, do
        let mut begin = SetSourceTextModule::begin(exec_set as *mut SetSourceTextModule);
        let end = SetSourceTextModule::end(exec_set as *mut SetSourceTextModule);
        while ne_tree_const_iterator::<Handle<SourceTextModule>, TreeNodeSourceTextModule>(begin, end) {
            let m = *TreeConstIteratorSourceTextModule::deref::<Handle<SourceTextModule>>(&raw const begin);
            Module::match_state::<
                SourceTextModuleAsyncModuleExecutionFulfilledClosure_4,
                SourceTextModuleAsyncModuleExecutionFulfilledClosure_3,
                ModuleOverloaded<
                    SourceTextModuleAsyncModuleExecutionFulfilledClosure_4,
                    SourceTextModuleAsyncModuleExecutionFulfilledClosure_3,
                >,
            >(
                m,
                &mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_4 { _empty: 0 },
                &mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 { isolate: (*this).isolate },
            );
            TreeConstIteratorSourceTextModule::inc(&raw mut begin);
        }
        if Isolate::is_execution_terminating(*(*this).isolate) {
            return nothing_bool();
        }
        // Return UNUSED.
        just_move::<bool>(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 {
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_m: HandleEvaluatingAsyncSourceTextModule) {
        if !Isolate::is_execution_terminating(*(*this).isolate) {
            // b. Else if m.[[HasTLA]] is true, then
            if SourceTextModule::has_toplevel_await(evaluating_m.arrow().arrow() as *const SourceTextModule) {
                // i. Perform ExecuteAsyncModule(m).
                use_2!(Use::new::<Maybe<bool>>(&mut SourceTextModule::execute_async_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_handle_source_text_module_source_text_module_in_state_handle_2(evaluating_m))));
            } else {
                // c. Else,
                // i. Let result be m.ExecuteModule().
                let mut exception = MaybeDirectHandle::<Object>::new();
                // ii. If result is an abrupt completion, then
                if SourceTextModule::execute_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_handle_source_text_module_source_text_module_in_state_handle_2(evaluating_m), &raw mut exception) {
                    // iii. Else, steps 12.c.iii.1-3.
                    SourceTextModule::transition_async_to_evaluated(*(*this).isolate, evaluating_m);
                    return;
                } else if !Isolate::is_execution_terminating(*(*this).isolate) {
                    // 1. Perform AsyncModuleExecutionRejected(
                    //        m, result.[[Value]]).
                    SourceTextModule::async_module_execution_rejected(*(*this).isolate, DirectHandle::<SourceTextModule>::from_handle_source_text_module_source_text_module(evaluating_m), exception.to_handle_checked());
                }
            }
        }
        if Isolate::is_execution_terminating(*(*this).isolate) {
            SourceTextModule::async_module_execution_rejected(
                *(*this).isolate,
                DirectHandle::<SourceTextModule>::from_handle_source_text_module_source_text_module(evaluating_m),
                DirectHandle::<Object>::from_handle_termination_exception(
                    FactoryBase::<Factory>::termination_exception::<Isolate>(
                        Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            );
        }
    }
}

impl Call_2 for SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, evaluating_m: HandleEvaluatingAsyncSourceTextModule) {
        SourceTextModuleAsyncModuleExecutionFulfilledClosure_3::call(this, evaluating_m)
    }
}

impl SourceTextModule {
    /// https://tc39.es/ecma262/#sec-async-module-execution-rejected
    pub unsafe fn async_module_execution_rejected(
        mut isolate: *mut Isolate,
        module: DirectHandle<Self>,
        mut exception: DirectHandle<Object>,
    ) {
        Module::match_state_async_module_execution_rejected_closure(
            module,
            &mut SourceTextModuleAsyncModuleExecutionRejectedClosure_2 { _empty: 0 },
            &mut SourceTextModuleAsyncModuleExecutionRejectedClosure {
                isolate: &raw mut isolate,
                exception: &raw mut exception,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionRejectedClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionRejectedClosure {
    pub isolate: *mut *mut Isolate,
    pub exception: *mut DirectHandle<Object>,
}

impl SourceTextModuleAsyncModuleExecutionRejectedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_module: DirectHandleEvaluatingAsyncSourceTextModule) {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        // 7. Set module.[[AsyncEvaluationOrder]] to DONE.
        SourceTextModule::set_async_evaluation_ordinal(
            evaluating_module.arrow().arrow().arrow() as *mut SourceTextModule,
            SourceTextModule::ASYNC_EVALUATE_DID_FINISH,
        );
        // 5. Set module.[[EvaluationError]] to ThrowCompletion(error).
        // 6. Set module.[[Status]] to EVALUATED.
        let errored_module = Module::record_error::<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>(
            *(*this).isolate,
            evaluating_module,
            *(*this).exception,
        );
        // 8. If module.[[TopLevelCapability]] is not EMPTY, then
        if !is_undefined(Module::top_level_capability(errored_module.arrow().arrow().arrow() as *const Module).base) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module
            //    Record.
            // Even if `exception` itself is catchable, an earlier
            // `JSPromise::reject` in this recursive walk may have triggered
            // termination; drop `top_level_capability` without returning early so
            // step 9 still records `exception` on all `AsyncParentModules`.
            if Isolate::is_catchable_by_javascript(*(*this).isolate, (*(*this).exception).deref_object())
                && !Isolate::is_execution_terminating(*(*this).isolate)
            {
                // b. Perform ! Call(module.[[TopLevelCapability]].[[Reject]],
                //                   undefined, «error»).
                let capability = DirectHandle::<JSPromise>::with_object(
                    cast::<TaggedJSPromise, Tagged<JSPromise>, JSPromise, Union<JSPromise, Undefined>>(
                        Module::top_level_capability(errored_module.arrow().arrow().arrow() as *const Module),
                    ),
                    *(*this).isolate,
                );
                if JSPromise::reject(capability, *(*this).exception, true).base.is_null() {
                    Module::set_top_level_capability(
                        errored_module.arrow().arrow().arrow() as *mut Module,
                        TaggedJSPromise::from_tagged_read_only::<Undefined>(
                            ReadOnlyRoots::from_isolate(*(*this).isolate).undefined_value(),
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                Module::set_top_level_capability(
                    errored_module.arrow().arrow().arrow() as *mut Module,
                    TaggedJSPromise::from_tagged_read_only::<Undefined>(
                        ReadOnlyRoots::from_isolate(*(*this).isolate).undefined_value(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // 9. For each Cyclic Module Record m of module.[[AsyncParentModules]],
        //    do
        let module_count = SourceTextModule::async_parent_module_count(
            errored_module.arrow().arrow().arrow() as *mut SourceTextModule
        );
        for i in 0..module_count {
            // a. Perform AsyncModuleExecutionRejected(m, error).
            let m = DirectHandle::<SourceTextModule>::from_handle(SourceTextModule::get_async_parent_module(
                errored_module.arrow().arrow().arrow() as *mut SourceTextModule,
                *(*this).isolate,
                i,
            ));
            SourceTextModule::async_module_execution_rejected(*(*this).isolate, m, *(*this).exception);
        }
        // 10. Return UNUSED.
    }
}

impl SourceTextModule {
    /// Implementation of spec execute_async_module. Return Nothing if the execution
    /// is been terminated.
    pub unsafe fn execute_async_module(
        isolate: *mut Isolate,
        module: DirectHandle<ModuleInStateEvaluatingAsync_2>,
    ) -> Maybe<bool> {
        // 1. Assert: module.[[Status]] is either EVALUATING or EVALUATING-ASYNC.
        check!(
            matches!(Module::status(module.arrow().arrow().arrow() as *const Module), ModuleStatus::Evaluating)
                || matches!(
                    Module::status(module.arrow().arrow().arrow() as *const Module),
                    ModuleStatus::EvaluatingAsync
                ),
            c"module->status() == kEvaluating || module->status() == kEvaluatingAsync"
        );
        // 2. Assert: module.[[HasTLA]] is true.
        // 3. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
            Isolate::factory(isolate),
            DirectHandle::<Object>::new(),
        ));
        let execute_async_module_context = Factory::new_builtin_context(
            Isolate::factory(isolate),
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            Self::CONTEXT_LENGTH as i32,
        );
        contexts::Context::set_no_cell(
            execute_async_module_context.arrow().arrow().arrow(),
            Self::MODULE as i32,
            TaggedObject::from_tagged_impl(module.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 4. Let fulfilledClosure be a new Abstract Closure with no parameters that
        //    captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionFulfilled(module).
        //   b. Return undefined.
        // 5. Let onFulfilled be CreateBuiltinFunction(fulfilledClosure, 0, "", « »).
        let on_fulfilled: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::from_handle(
                        Factory::source_text_module_execute_async_module_fulfilled_sfi(Isolate::factory(isolate))
                    ),
                    execute_async_module_context
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        // 6. Let rejectedClosure be a new Abstract Closure with parameters (error)
        //    that captures module and performs the following steps when called:
        //   a. Perform AsyncModuleExecutionRejected(module, error).
        //   b. Return undefined.
        // 7. Let onRejected be CreateBuiltinFunction(rejectedClosure, 0, "", « »).
        let on_rejected: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::from_handle(
                        Factory::source_text_module_execute_async_module_rejected_sfi(Isolate::factory(isolate))
                    ),
                    execute_async_module_context
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        // 8. Perform PerformPromiseThen(capability.[[Promise]],
        //                               onFulfilled, onRejected).
        let mut args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_js_function(on_fulfilled),
            DirectHandle::<Object>::from_direct_handle_js_function(on_rejected),
        ];
        if Execution::call_builtin(
            isolate,
            DirectHandle::<JSFunction>::from_handle(Isolate::perform_promise_then(isolate)),
            DirectHandle::<Object>::from_direct_handle_js_promise(capability),
            vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector(),
        )
        .base
        .is_null()
        {
            // This may only fail with a termination exception.
            check!(Isolate::is_execution_terminating(isolate), c"isolate->is_execution_terminating()");
            return nothing_bool();
        }
        // 9. Perform ! module.ExecuteModule(capability).
        // Note: In V8 we have broken module.execute_module into
        // execute_module for synchronous module execution and
        // inner_execute_async_module for asynchronous execution.
        let ret_ = Self::inner_execute_async_module(isolate, module, capability);
        if ret_.is_null() {
            // The evaluation of async module cannot throw a JavaScript observable
            // exception.
            return nothing_bool();
        }
        // 10. Return UNUSED.
        just_move::<bool>(true)
    }

    /// Implementation of spec execute_module is broken up into
    /// inner_execute_async_module for asynchronous modules and execute_module
    /// for synchronous modules.
    pub unsafe fn inner_execute_async_module(
        isolate: *mut Isolate,
        module: DirectHandle<ModuleInStateEvaluatingAsync_2>,
        capability: DirectHandle<JSPromise>,
    ) -> MaybeDirectHandle<Object> {
        // If we have an async module, then it has an associated
        // JSAsyncFunctionObject, which we then evaluate with the passed in promise
        // capability.
        let async_function_object = DirectHandle::<JSAsyncFunctionObject>::with_object(
            ModuleInStateEvaluatingAsync_2::async_function_object(module.arrow().arrow().arrow()),
            isolate,
        );
        JSAsyncFunctionObject::set_promise(
            async_function_object.arrow().arrow().arrow(),
            capability.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let resume = DirectHandle::<JSFunction>::with_object(
            contexts::Context::async_module_evaluate_internal(
                Isolate::native_context(isolate).arrow().arrow() as *const contexts::Context
            ),
            isolate,
        );
        Execution::try_call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(resume),
            DirectHandle::<Object>::from_direct_handle_js_async_function_object(async_function_object),
            ConstVector::<DirectHandle<Object>>::new(),
            MessageHandling::KeepPending,
            std::ptr::null_mut::<MaybeDirectHandle<Object>>(),
        )
    }

    pub unsafe fn execute_module(
        isolate: *mut Isolate,
        module: DirectHandle<ModuleInStateEvaluatingAsync_2>,
        exception_out: *mut MaybeDirectHandle<Object>,
    ) -> bool {
        // Synchronous modules have an associated JSGeneratorObject.
        let generator = DirectHandle::<JSGeneratorObject>::with_object(
            ModuleInStateEvaluatingAsync_2::generator(module.arrow().arrow().arrow()),
            isolate,
        );
        let resume = DirectHandle::<JSFunction>::with_object(
            contexts::Context::generator_next_internal(
                Isolate::native_context(isolate).arrow().arrow() as *const contexts::Context
            ),
            isolate,
        );
        let mut result = DirectHandle::<Object>::new();
        if !Execution::try_call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(resume),
            DirectHandle::<Object>::from_direct_handle_js_generator_object(generator),
            ConstVector::<DirectHandle<Object>>::new(),
            MessageHandling::KeepPending,
            exception_out,
        )
        .to_handle(&raw mut result)
        {
            return false;
        }
        true
    }

    /// Implementation of spec abstract operation inner_module_evaluation. Sets
    /// |body_threw| to true if a module body threw.
    pub unsafe fn inner_module_evaluation(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut stack: *mut ZoneForwardList<HandleEvaluatingSourceTextModule>,
        mut dfs_index: *mut u32,
        mut body_threw: *mut bool,
    ) -> bool {
        // inner_module_evaluation(module, stack, index)
        // The spec returns the module index for proper numbering of dependencies;
        // we pass it by pointer instead and return a bool for success/failure.
        Module::match_state_source_text_module_handle_inner_module_evaluation_closure(
            module,
            &mut SourceTextModuleInnerModuleEvaluationClosure { _empty: 0 },
            &mut SourceTextModuleInnerModuleEvaluationClosure_3 { isolate: &raw mut isolate },
            &mut SourceTextModuleInnerModuleEvaluationClosure_4 {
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
pub struct SourceTextModuleInnerModuleEvaluationClosure {
    pub _empty: u8,
}

impl SourceTextModuleInnerModuleEvaluationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<ModuleInStateEvaluatingEvaluatingAsync>) -> bool {
        // 2. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        //   a. If module.[[EvaluationError]] is undefined, return index.
        // 3. If module.[[Status]] is EVALUATING, return index.
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_3 {
    ///   b. Otherwise return module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleInnerModuleEvaluationClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored: DirectHandleEvaluatedErrorSourceTextModule) -> bool {
        //   b. Otherwise return module.[[EvaluationError]].
        Isolate::throw(
            *(*this).isolate,
            Module::exception(errored.arrow().arrow().arrow() as *const Module),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_4 {
    pub dfs_index: *mut *mut u32,
    /// 10. Append module to stack.
    pub stack: *mut *mut ZoneForwardList<HandleEvaluatingSourceTextModule>,
    pub isolate: *mut *mut Isolate,
    pub body_threw: *mut *mut bool,
}

impl SourceTextModuleInnerModuleEvaluationClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, linked_module: HandleLinkedSourceTextModule) -> bool {
        // 4. Assert: module.[[Status]] is LINKED.
        // 5. Set module.[[Status]] to EVALUATING.
        let mut evaluating_module = Module::transition_status::<
            SourceTextModule,
            { ModuleStatus::Linked as i32 },
            { ModuleStatus::Evaluating as i32 },
        >(linked_module);
        // 6. Set module.[[DFSIndex]] to index.
        SourceTextModule::set_dfs_index(
            evaluating_module.arrow().arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 7. Set module.[[DFSAncestorIndex]] to index.
        SourceTextModule::set_dfs_ancestor_index(
            evaluating_module.arrow().arrow() as *mut SourceTextModule,
            **(*this).dfs_index as i32,
        );
        // 8. Set module.[[PendingAsyncDependencies]] to 0.
        // 9. Set index to index + 1.
        **(*this).dfs_index = (**(*this).dfs_index).wrapping_add(1);
        // 10. Append module to stack.
        ForwardListSourceTextModuleEvaluating::push_front(
            *(*this).stack as *mut ForwardListSourceTextModuleEvaluating,
            &raw const evaluating_module,
        );
        // Check for stack overflow or interrupts after pushing
        // {evaluating_module} onto {stack} so that if STACK_CHECK throws and
        // returns false, {evaluating_module} is already on {stack} and will be
        // transitioned to EvaluatedError by SourceTextModule::evaluate.
        stack_check!(*(*this).isolate, false);
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(evaluating_module.arrow().arrow() as *const SourceTextModule).arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            SourceTextModule::requested_modules(evaluating_module.arrow().arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        rt::object!(zone = Zone::construct(Isolate::allocator(*(*this).isolate), c"operator()".as_ptr()));
        // There's an evaluation set to perform optimized check if a module is
        // already in evaluation_list. It's necessary to keep evaluation order
        // as it's seen to be spec compliant.
        rt::object!(evaluation_set = UnorderedModuleSet::construct(zone));
        let mut evaluation_list = ZoneVector::<Handle<Module>>::new(zone);
        rt::object!(seen_modules = UnorderedModuleSet::construct(zone));
        let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                *(*this).isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                *(*this).isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Defer) {
                let mut async_evaluation_list = ZoneVector::<Handle<SourceTextModule>>::new(zone);
                SourceTextModule::gather_asynchronous_transitive_dependencies(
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
                    ZoneVector::<Handle<Module>>::push_back_move(
                        &raw mut evaluation_list,
                        &mut Handle::<Module>::from_handle::<SourceTextModule>(async_module),
                    );
                }
            } else if UnorderedSetModuleHandleEqual::insert_x(
                evaluation_set as *mut UnorderedSetModuleHandleEqual,
                &raw const requested_module,
            )
            .second
            {
                ZoneVector::<Handle<Module>>::push_back(&raw mut evaluation_list, &raw const requested_module);
            }
        }
        // 11. For each ModuleRequest Record required of
        //     module.[[RequestedModules]],
        let mut i: usize = 0;
        let length = ZoneVector::<Handle<Module>>::size(&raw const evaluation_list);
        while i < length {
            // b. If requiredModule.[[Phase]] is evaluation, then
            let requested_module = *ZoneVector::<Handle<Module>>::index(&raw mut evaluation_list, i);
            // c. If requiredModule is a Cyclic Module Record, then
            let mut required_source_module = Handle::<SourceTextModule>::new();
            if try_cast_module_handle(requested_module, &raw mut required_source_module) {
                // b. Set index to ? InnerModuleEvaluation(requiredModule, stack,
                //                                         index).
                // (Out of order because inner_module_evaluation is type-driven.)
                if !SourceTextModule::inner_module_evaluation(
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
                // (EvaluatedError already returned false from
                // inner_module_evaluation above.)
                let ok = Module::match_state_inner_module_evaluation_closure(
                    required_source_module,
                    &mut SourceTextModuleInnerModuleEvaluationClosure_5 {
                        evaluating_module: &raw mut evaluating_module,
                        isolate: (*this).isolate,
                    },
                    &mut SourceTextModuleInnerModuleEvaluationClosure_2 {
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
                // (Out of order because inner_module_evaluation is type-driven.)
                if !Module::evaluate_module_sync(*(*this).isolate, requested_module) {
                    return false;
                }
            }
            i += 1;
        }
        // 12. If module.[[PendingAsyncDependencies]] > 0 or module.[[HasTLA]]
        //     is true, then
        if ModuleInState::<SourceTextModule, { ModuleStatus::Evaluating as i32 }>::has_pending_async_dependencies(
            evaluating_module.arrow().arrow(),
        ) || SourceTextModule::has_toplevel_await(evaluating_module.arrow().arrow() as *const SourceTextModule)
        {
            // a. Assert: module.[[AsyncEvaluation]] is false and was never
            //    previously set to true.
            // b. Set module.[[AsyncEvaluation]] to true.
            // c. NOTE: The order in which module records have their
            //    [[AsyncEvaluation]] fields transition to true is significant.
            SourceTextModule::set_async_evaluation_ordinal(
                evaluating_module.arrow().arrow() as *mut SourceTextModule,
                Isolate::next_module_async_evaluation_ordinal(*(*this).isolate),
            );
            // d. If module.[[PendingAsyncDependencies]] = 0, perform
            //    execute_async_module(module).
            // The execution may have been terminated and can not be resumed, so
            // just raise the exception.
            if !ModuleInState::<SourceTextModule, { ModuleStatus::Evaluating as i32 }>::has_pending_async_dependencies(
                evaluating_module.arrow().arrow(),
            ) {
                maybe_return!(SourceTextModule::execute_async_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_handle_source_text_module_source_text_module_in_state_handle(evaluating_module)), false);
            }
        } else {
            // 13. Else,
            // a. Perform ? module.ExecuteModule().
            let mut exception = MaybeDirectHandle::<Object>::new();
            if !SourceTextModule::execute_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_handle_source_text_module_source_text_module_in_state_handle(evaluating_module), &raw mut exception) {
                if !Isolate::is_execution_terminating(*(*this).isolate) {
                    **(*this).body_threw = true;
                    Isolate::throw(*(*this).isolate, exception.to_handle_checked().deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
                }
                return false;
            }
        }
        SourceTextModule::transition_component_after_evaluation(
            DirectHandleEvaluatingSourceTextModule::from_handle(evaluating_module),
            *(*this).stack,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_5 {
    /// iii. If requiredModule.[[Status]] is EVALUATING, then
    ///   1. Set module.[[DFSAncestorIndex]] to
    ///      min(module.[[DFSAncestorIndex]],
    ///          requiredModule.[[DFSAncestorIndex]]).
    pub evaluating_module: *mut HandleEvaluatingSourceTextModule,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleInnerModuleEvaluationClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluating_req: DirectHandleEvaluatingSourceTextModule) -> bool {
        // iii. If requiredModule.[[Status]] is EVALUATING, then
        //   1. Set module.[[DFSAncestorIndex]] to
        //      min(module.[[DFSAncestorIndex]],
        //          requiredModule.[[DFSAncestorIndex]]).
        ModuleInState::<SourceTextModule, { ModuleStatus::Evaluating as i32 }>::update_dfs_ancestor_index(
            (*(*this).evaluating_module).arrow().arrow(),
            evaluating_req,
        );
        // v. If requiredModule.[[AsyncEvaluation]] is true, then
        if SourceTextModule::has_async_evaluation_ordinal(
            evaluating_req.arrow().arrow().arrow() as *const SourceTextModule
        ) {
            // 1. Set module.[[PendingAsyncDependencies]] to
            //    module.[[PendingAsyncDependencies]] + 1.
            ModuleInState::<SourceTextModule, { ModuleStatus::Evaluating as i32 }>::increment_pending_async_dependencies((*(*this).evaluating_module).arrow().arrow());
            // 2. Append module to
            //    requiredModule.[[AsyncParentModules]].
            SourceTextModule::add_async_parent_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_direct_handle_source_text_module_in_state_source_text_module_in_state_direct_handle(evaluating_req), DirectHandleEvaluatingSourceTextModule::from_handle(*(*this).evaluating_module));
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_2 {
    pub isolate: *mut *mut Isolate,
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut HandleEvaluatingSourceTextModule,
}

impl SourceTextModuleInnerModuleEvaluationClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        finished_req: DirectHandle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    ) -> bool {
        // iv. Else,
        //   1. Assert: requiredModule.[[CycleRoot]] is not empty.
        //   2. Set requiredModule to requiredModule.[[CycleRoot]].
        let cycle_root = DirectHandle::<SourceTextModule>::from_handle(
            ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync::get_cycle_root_with_isolate(
                finished_req.arrow().arrow().arrow(),
                *(*this).isolate,
            ),
        );
        //   3. Assert: requiredModule.[[Status]] is either
        //      EVALUATING-ASYNC or EVALUATED.
        Module::match_state_source_text_module_direct_handle_inner_module_evaluation_closure(
            cycle_root,
            &mut SourceTextModuleInnerModuleEvaluationClosure_6 {
                evaluating_module: (*this).evaluating_module,
                isolate: (*this).isolate,
            },
            &mut SourceTextModuleInnerModuleEvaluationClosure_8 { _empty: 0 },
            &mut SourceTextModuleInnerModuleEvaluationClosure_7 { isolate: (*this).isolate },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_6 {
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: *mut HandleEvaluatingSourceTextModule,
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleInnerModuleEvaluationClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, async_root: DirectHandleEvaluatingAsyncSourceTextModule) -> bool {
        // v. If requiredModule.[[AsyncEvaluation]] is true,
        //    then
        // 1. Set module.[[PendingAsyncDependencies]] to
        //    module.[[PendingAsyncDependencies]] + 1.
        ModuleInState::<SourceTextModule, { ModuleStatus::Evaluating as i32 }>::increment_pending_async_dependencies(
            (*(*this).evaluating_module).arrow().arrow(),
        );
        // 2. Append module to
        //    requiredModule.[[AsyncParentModules]].
        SourceTextModule::add_async_parent_module(*(*this).isolate, DirectHandle::<ModuleInStateEvaluatingAsync_2>::from_direct_handle_source_text_module_in_state_source_text_module_in_state_direct_handle_2(async_root), DirectHandleEvaluatingSourceTextModule::from_handle(*(*this).evaluating_module));
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_8 {
    pub _empty: u8,
}

impl SourceTextModuleInnerModuleEvaluationClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, evaluated_root: DirectHandleEvaluatedSourceTextModule) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_7 {
    /// 4. If requiredModule.[[EvaluationError]] is not
    ///    EMPTY, return ? module.[[EvaluationError]].
    pub isolate: *mut *mut Isolate,
}

impl SourceTextModuleInnerModuleEvaluationClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, errored_root: DirectHandleEvaluatedErrorSourceTextModule) -> bool {
        // 4. If requiredModule.[[EvaluationError]] is not
        //    EMPTY, return ? module.[[EvaluationError]].
        Isolate::throw(
            *(*this).isolate,
            Module::exception(errored_root.arrow().arrow().arrow() as *const Module),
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
    pub unsafe fn is_module_scc_evaluated(module: DirectHandle<Self>) -> bool {
        Module::match_state_source_text_module_direct_handle_is_module_scc_evaluated_closure(
            module,
            &mut SourceTextModuleIsModuleSCCEvaluatedClosure { _empty: 0 },
            &mut SourceTextModuleIsModuleSCCEvaluatedClosure_2 { _empty: 0 },
            &mut SourceTextModuleIsModuleSCCEvaluatedClosure_3 { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<ModuleInStateEvaluatingLinked>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure_2 {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    ) -> bool {
        let cycle_root =
            ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync::get_cycle_root(m.arrow().arrow().arrow());
        matches!(Module::status(cycle_root.arrow() as *const Module), ModuleStatus::Evaluated)
            || matches!(Module::status(cycle_root.arrow() as *const Module), ModuleStatus::EvaluatedError)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure_3 {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandleEvaluatedErrorSourceTextModule) -> bool { true }
}

impl SourceTextModule {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GatherAsynchronousTransitiveDependencies
    pub unsafe fn gather_asynchronous_transitive_dependencies(
        isolate: *mut Isolate,
        module: Handle<Module>,
        evaluation_set: *mut UnorderedModuleSet,
        evaluation_list: *mut ZoneVector<Handle<Self>>,
        seen_set: *mut UnorderedModuleSet,
    ) {
        if !UnorderedSetModuleHandleEqual::insert_x(seen_set as *mut UnorderedSetModuleHandleEqual, &raw const module)
            .second
        {
            return;
        }
        if !is_source_text_module_heap_object(module.deref().base) {
            return;
        }
        let source_text_module = cast::<Handle<Module>, Handle<Self>, Self, Module>(module);
        if matches!(Module::status(source_text_module.arrow().arrow() as *const Module), ModuleStatus::Evaluating)
            || Self::is_module_scc_evaluated(DirectHandle::<Self>::from_handle(source_text_module))
        {
            return;
        }
        if Self::has_toplevel_await(source_text_module.arrow().arrow()) {
            if UnorderedSetModuleHandleEqual::insert(
                evaluation_set as *mut UnorderedSetModuleHandleEqual,
                &mut Handle::<Module>::from_handle::<Self>(source_text_module),
            )
            .second
            {
                ZoneVector::<Handle<Self>>::push_back(evaluation_list, &raw const source_text_module);
            }
            return;
        }
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(Self::info(source_text_module.arrow().arrow()).arrow()),
            isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            Self::requested_modules(source_text_module.arrow().arrow()),
            isolate,
        );
        let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            // Only process evaluation phase modules (skip source phase)
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                checked_cast::<TaggedObject, Tagged<Module>, Module, Object, (), (), (), (), (), (), false>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                isolate,
            );
            Self::gather_asynchronous_transitive_dependencies(
                isolate,
                requested_module,
                evaluation_set,
                evaluation_list,
                seen_set,
            );
        }
    }

    /// https://tc39.es/proposal-defer-import-eval/#sec-ReadyForSyncExecution
    pub unsafe fn ready_for_sync_execution(
        mut isolate: *mut Isolate,
        module: Handle<Module>,
        mut seen: *mut UnorderedModuleSet,
    ) -> bool {
        if !UnorderedSetModuleHandleEqual::insert_x(seen as *mut UnorderedSetModuleHandleEqual, &raw const module)
            .second
        {
            return true;
        }
        if !is_source_text_module_heap_object(module.deref().base) {
            return Module::match_state_ready_for_sync_execution_closure_module(
                module,
                &mut SourceTextModuleReadyForSyncExecutionClosure { _empty: 0 },
                &mut SourceTextModuleReadyForSyncExecutionClosure_4 { _empty: 0 },
            );
        }
        let source_text_module = cast::<Handle<Module>, Handle<Self>, Self, Module>(module);
        if Self::is_module_scc_evaluated(DirectHandle::<Self>::from_handle(source_text_module)) {
            return true;
        }
        Module::match_state_ready_for_sync_execution_closure_source_text_module(
            source_text_module,
            &mut SourceTextModuleReadyForSyncExecutionClosure_3 { _empty: 0 },
            &mut SourceTextModuleReadyForSyncExecutionClosure_2 { isolate: &raw mut isolate, seen: &raw mut seen },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<ModuleInStateEvaluatedModule>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_4 {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandleEvaluatingModule) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_3 {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<ModuleInStateEvaluatingAsync_2>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_2 {
    pub isolate: *mut *mut Isolate,
    pub seen: *mut *mut UnorderedModuleSet,
}

impl SourceTextModuleReadyForSyncExecutionClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle<ModuleInStateEvaluatedSourceTextModuleLinked>) -> bool {
        if SourceTextModule::has_toplevel_await(m.arrow().arrow().arrow() as *const SourceTextModule) {
            return false;
        }
        let module_requests = DirectHandle::<FixedArray>::with_object(
            SourceTextModuleInfo::module_requests(
                SourceTextModule::info(m.arrow().arrow().arrow() as *const SourceTextModule).arrow(),
            ),
            *(*this).isolate,
        );
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            SourceTextModule::requested_modules(m.arrow().arrow().arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let module_request = DirectHandle::<ModuleRequest>::with_object(
                cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        module_requests.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                *(*this).isolate,
            );
            if matches!(ModuleRequest::phase(module_request.arrow().arrow().arrow()), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle::<Module>::with_object(
                cast::<TaggedObject, Tagged<Module>, Module, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                *(*this).isolate,
            );
            if !SourceTextModule::ready_for_sync_execution(*(*this).isolate, requested_module, *(*this).seen) {
                return false;
            }
        }
        true
    }
}

impl SourceTextModule {
    pub unsafe fn reset(isolate: *mut Isolate, module: DirectHandle<ModuleInStateLinkingSourceTextModule>) {
        let factory = Isolate::factory(isolate);
        let regular_exports = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                Self::regular_exports(module.arrow().arrow().arrow() as *const Self).arrow() as *const FixedArrayBase,
            )),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let regular_imports = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                Self::regular_imports(module.arrow().arrow().arrow() as *const Self).arrow() as *const FixedArrayBase,
            )),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let requested_modules = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
                Self::requested_modules(module.arrow().arrow().arrow() as *const Self).arrow() as *const FixedArrayBase,
            )),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_module = <Tagged<Self>>::from_tagged::<ModuleInStateLinkingSourceTextModule>(module.deref());
        if matches!(Module::status(raw_module.arrow() as *const Module), ModuleStatus::Linking) {
            Self::set_code(
                raw_module.arrow(),
                <TaggedUnion<UnionJSFunctionSharedFunctionInfo>>::from_tagged::<SharedFunctionInfo>(
                    JSFunction::shared(
                        cast::<
                            TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                            Tagged<JSFunction>,
                            JSFunction,
                            UnionJSFunctionSharedFunctionInfo,
                        >(Self::code(raw_module.arrow()))
                        .arrow(),
                    ),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_regular_exports(raw_module.arrow(), regular_exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_regular_imports(raw_module.arrow(), regular_imports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_requested_modules(
            raw_module.arrow(),
            requested_modules.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_dfs_index(raw_module.arrow(), -1);
        Self::set_dfs_ancestor_index(raw_module.arrow(), -1);
    }

    pub unsafe fn get_stalled_top_level_await_messages(
        ret: *mut PairSourceTextModuleDirectHandleVector,
        this: *mut Self,
        mut isolate: *mut Isolate,
    ) {
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"GetStalledTopLevelAwaitMessages".as_ptr()));
        rt::object!(visited = UnorderedModuleSet::construct(zone));
        rt::scoped!(DirectHandleVector<Self>, stalled_modules = DirectHandleVector::<Self>::new(isolate));
        rt::scoped!(
            DirectHandleVector<JSMessageObject>,
            messages = DirectHandleVector::<JSMessageObject>::new(isolate)
        );
        Self::inner_get_stalled_top_level_await_module(this, isolate, visited, &raw mut stalled_modules);
        let stalled_modules_size = DirectHandleVector::<Self>::size(&raw const stalled_modules);
        if stalled_modules_size == 0 {
            PairSourceTextModuleDirectHandleVector::construct_with_u1_ref_3(
                ret,
                &raw mut stalled_modules,
                &raw mut messages,
            );
            return;
        }
        DirectHandleVector::<JSMessageObject>::reserve(&raw mut messages, stalled_modules_size);
        let mut begin = DirectHandleVector::<Self>::begin(&raw mut stalled_modules);
        let end = DirectHandleVector::<Self>::end(&raw mut stalled_modules);
        while !WrappedIteratorSourceTextModule::eq(&raw const begin, &raw const end) {
            let found = *begin.deref();
            Module::match_state_2(
                found,
                &mut GetStalledTopLevelAwaitMessagesClosure { isolate: &raw mut isolate, messages: &raw mut messages },
            );
            WrappedIteratorSourceTextModule::inc(&raw mut begin);
        }
        PairSourceTextModuleDirectHandleVector::construct_with_u1_ref_3(
            ret,
            &raw mut stalled_modules,
            &raw mut messages,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetStalledTopLevelAwaitMessagesClosure {
    pub isolate: *mut *mut Isolate,
    pub messages: *mut DirectHandleVector<JSMessageObject>,
}

impl GetStalledTopLevelAwaitMessagesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, stalled: DirectHandleEvaluatingAsyncSourceTextModule) {
        let code = DirectHandle::<JSGeneratorObject>::with_object(
            ModuleInState::<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>::generator(
                stalled.arrow().arrow().arrow(),
            ),
            *(*this).isolate,
        );
        let shared = Handle::<SharedFunctionInfo>::with_object(
            SourceTextModule::get_shared_function_info(stalled.arrow().arrow().arrow() as *const SourceTextModule),
            *(*this).isolate,
        );
        let script = Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(SharedFunctionInfo::script(shared.arrow().arrow()).base),
            *(*this).isolate,
        );
        rt::local!(
            location = MessageLocation::construct_with_script_and_shared(
                cast::<Handle<Object>, Handle<Script>, Script, Object>(script),
                shared,
                JSGeneratorObject::code_offset(code.arrow().arrow().arrow())
            )
        );
        let message = DirectHandle::<JSMessageObject>::from_handle(MessageHandler::make_message_object(
            *(*this).isolate,
            MessageTemplate::TopLevelAwaitStalled,
            location,
            DirectHandle::<Object>::new(),
            DirectHandle::<StackTraceInfo>::null(),
        ));
        DirectHandleVector::<JSMessageObject>::push_back((*this).messages, message);
    }
}

impl SourceTextModule {
    pub unsafe fn inner_get_stalled_top_level_await_module(
        this: *mut Self,
        isolate: *mut Isolate,
        visited: *mut UnorderedModuleSet,
        result: *mut DirectHandleVector<Self>,
    ) {
        // A module that is async-evaluating but not waiting for any dependency is
        // waiting on its own top-level await: it is what we are looking for.
        if matches!(Module::status(this as *const Module), ModuleStatus::EvaluatingAsync)
            && !Self::has_pending_async_dependencies(this)
        {
            if JSGeneratorObject::is_suspended(
                cast::<
                    TaggedUnion<UnionJSFunctionSharedFunctionInfo>,
                    Tagged<JSGeneratorObject>,
                    JSGeneratorObject,
                    UnionJSFunctionSharedFunctionInfo,
                >(Self::code(this))
                .arrow(),
            ) {
                DirectHandleVector::<Self>::push_back(
                    result,
                    direct_handle_tagged::<Tagged<Self>, Self>(<Tagged<Self>>::from_ptr(this), isolate),
                );
            }
            return;
        }
        // The module isn't what we are looking for, continue looking in the graph.
        let requests = SourceTextModuleInfo::module_requests(Self::info(this).arrow());
        let requested = Self::requested_modules(this);
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            requested.arrow() as *const FixedArrayBase
        ));
        for i in 0..length {
            let request = cast::<TaggedObject, Tagged<ModuleRequest>, ModuleRequest, Object>(<TaggedArrayBase<
                FixedArray,
                Object,
            >>::get(
                requests.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ));
            if !matches!(ModuleRequest::phase(request.arrow()), ModuleImportPhase::Evaluation) {
                continue;
            }
            let requested_module =
                cast::<TaggedObject, Tagged<Module>, Module, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    requested.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ));
            if is_source_text_module_heap_object(requested_module.base)
                && UnorderedSetModuleHandleEqual::insert(
                    visited as *mut UnorderedSetModuleHandleEqual,
                    &mut handle::<Tagged<Module>, Module>(requested_module, isolate),
                )
                .second
            {
                let source_text_module = cast::<Tagged<Module>, Tagged<Self>, Self, Module>(requested_module);
                Self::inner_get_stalled_top_level_await_module(source_text_module.arrow(), isolate, visited, result);
            }
        }
    }
}
