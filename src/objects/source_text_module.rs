// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/source-text-module-inl.h, src/objects/source-text-module.cc, src/objects/source-text-module.h

use crate::include::{v8_object, v8_script};
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::forward_list::ne;
use crate::lib::set::SetSourceTextModule;
use crate::lib::stack::StackSourceTextModule;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::unordered_map::{UnorderedMapObjectString, UnorderedMapUnorderedStringSet, eq};
use crate::lib::unordered_set::UnorderedSetStringHandleEqual;
use crate::lib::utility::{make_pair, pair};
use crate::src::api::api::Utils;
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, RELEASE_STORE, ReleaseStoreTag,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_object_null;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::{Isolate, maybe_return, stack_check};
use crate::src::execution::messages::{MessageHandler, MessageLocation};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleModule, DirectHandleSmallVector, DirectHandleSourceTextModuleEvaluatingAsync,
    DirectHandleSourceTextModulePreLinking, DirectHandleVector, Handle, HandleLinking,
    HandlePreLinkingSourceTextModule, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::JSFunctionBuilder;
use crate::src::objects::contexts;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{
    CastTraitsImpl, cast, checked_cast, checked_cast_handle, checked_cast_union_2, try_cast_in_state,
    try_cast_module_handle,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray};
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_SIZE, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_cell, is_source_text_module_heap_object};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSMessageObject, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{
    InState, InState2, JSModuleNamespace, Module, ModuleHandleEqual, ModuleHandleHash, ModuleStatus,
    UnorderedModuleSet, UserResolveCallbacks,
};
use crate::src::objects::objects::{
    CastTraitsJSAsyncFunctionObject, CastTraitsJSFunction, CastTraitsJSGeneratorObject, CastTraitsModule,
    CastTraitsSharedFunctionInfo, Object, WriteBarrierMode,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedMember};
use crate::src::objects::union::{Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorStringPair};
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneSetSourceTextModule, ZoneStackSourceTextModule, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModule {
    pub base: Module,
    pub code: TaggedMember<Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>>,
    /// Public for offsetof() in interpreter/baseline/compiler assemblers (some in
    /// anonymous namespaces that cannot be friended).
    pub regular_exports: TaggedMember<FixedArray>,
    pub regular_imports: TaggedMember<FixedArray>,
    pub requested_modules: TaggedMember<FixedArray>,
    pub import_meta: TaggedMember<Union<TheHole, JSObject>>,
    pub cycle_root: TaggedMember<Union<SourceTextModule, TheHole>>,
    pub async_parent_modules: TaggedMember<ArrayList>,
    pub dfs_index: TaggedMember<Smi>,
    pub dfs_ancestor_index: TaggedMember<Smi>,
    pub pending_async_dependencies: TaggedMember<Smi>,
    pub flags: SmiBitFieldMember<SourceTextModuleFlags>,
}

rt::derives!(SourceTextModule, base: Module);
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

rt::derives!(SourceTextModuleFlags, base: BitFieldGroup<SourceTextModuleFlags, u32>);

impl SourceTextModule {
    pub const FIRST_ASYNC_EVALUATION_ORDINAL: u32 = 2;
}

impl SourceTextModuleFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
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

rt::forward!(SourceTextModuleFlags as New<u32>: new(p1: u32) -> Self = Self::new);

/// SourceTextModuleInfo is to SourceTextModuleDescriptor what ScopeInfo is to
/// Scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfo {
    pub base: FixedArray,
}

rt::derives!(SourceTextModuleInfo, base: FixedArray);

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

rt::derives!(ModuleRequest, base: Struct);
const _: () = assert!(
    BitField::<u32, 2, 29, u32>::MAX >= String::MAX_LENGTH,
    "String::kMaxLength should fit in PositionBits::kMax"
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleRequestFlags {
    pub base: BitFieldGroup<ModuleRequestFlags, u32>,
}

rt::derives!(ModuleRequestFlags, base: BitFieldGroup<ModuleRequestFlags, u32>);

impl ModuleRequestFlags {
    #[inline]
    pub unsafe fn phase(self) -> ModuleImportPhase { self.get::<ModuleImportPhase, 0, 2, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_phase(self, value: ModuleImportPhase) -> Self {
        self.with::<ModuleImportPhase, 0, 2, { <BitField<ModuleImportPhase, 0, 2>>::MASK_MODULE_IMPORT_PHASE }, 0, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn position(self) -> u32 {
        self.get::<u32, 2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_2 }, 0>()
    }

    #[inline]
    pub unsafe fn with_position(self, value: u32) -> Self {
        self.with::<u32, 2, 29, { BitField::<u32, 2, 29, u32>::MASK_U32 }, { BitField::<u32, 2, 29, u32>::MAX }, { BIT_FIELD_SHIFT_2 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

impl ModuleRequest {
    /// The number of entries in the import_attributes FixedArray that are used for
    /// a single attribute.
    pub const ATTRIBUTE_ENTRY_SIZE: usize = 3;
}

rt::forward!(ModuleRequestFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInfoEntry {
    pub base: Struct,
    pub export_name: TaggedMember<Union<String, Undefined>>,
    pub local_name: TaggedMember<Union<String, Undefined>>,
    pub import_name: TaggedMember<Union<String, Undefined>>,
    pub module_request: TaggedMember<Smi>,
    pub cell_index: TaggedMember<Smi>,
    pub beg_pos: TaggedMember<Smi>,
    pub end_pos: TaggedMember<Smi>,
}

rt::derives!(SourceTextModuleInfoEntry, base: Struct);

impl ModuleRequest {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        specifier: Tagged<String>,
        phase: ModuleImportPhase,
        import_attributes: Tagged<FixedArray>,
        position: i32,
    ) {
        Struct::construct(self, witness.roots().module_request_map());
        self.specifier.construct_with_witness(witness, specifier);
        self.import_attributes.construct_with_witness(witness, import_attributes);
        self.flags.construct(ModuleRequestFlags::new().with_phase(phase).with_position(position as u32));
        rt::dcheck!(position >= 0);
    }

    #[inline]
    pub unsafe fn specifier(&self) -> Tagged<String> { self.specifier.load() }

    #[inline]
    pub unsafe fn import_attributes(&self) -> Tagged<FixedArray> { self.import_attributes.load() }

    #[inline]
    pub unsafe fn flags(&self) -> ModuleRequestFlags { self.flags.load() }
}

impl SourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        export_name: TaggedUnion<Union<String, Undefined>>,
        local_name: TaggedUnion<Union<String, Undefined>>,
        import_name: TaggedUnion<Union<String, Undefined>>,
        module_request: i32,
        cell_index: i32,
        beg_pos: i32,
        end_pos: i32,
    ) {
        Struct::construct(self, witness.roots().module_info_entry_map());
        self.export_name.construct_with_witness(witness, export_name);
        self.local_name.construct_with_witness(witness, local_name);
        self.import_name.construct_with_witness(witness, import_name);
        self.module_request.construct_from_smi(Smi::from_int(module_request));
        self.cell_index.construct_from_smi(Smi::from_int(cell_index));
        self.beg_pos.construct_from_smi(Smi::from_int(beg_pos));
        self.end_pos.construct_from_smi(Smi::from_int(end_pos));
    }

    #[inline]
    pub unsafe fn export_name(&self) -> TaggedUnion<Union<String, Undefined>> { self.export_name.load_2() }

    #[inline]
    pub unsafe fn import_name(&self) -> TaggedUnion<Union<String, Undefined>> { self.import_name.load_2() }

    #[inline]
    pub unsafe fn module_request(&self) -> i32 { self.module_request.load_smi().value() }

    #[inline]
    pub unsafe fn cell_index(&self) -> i32 { self.cell_index.load_smi().value() }

    #[inline]
    pub unsafe fn beg_pos(&self) -> i32 { self.beg_pos.load_smi().value() }

    #[inline]
    pub unsafe fn end_pos(&self) -> i32 { self.end_pos.load_smi().value() }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn code(&self) -> TaggedUnion<Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>> {
        self.code.load_2()
    }

    #[inline]
    pub unsafe fn set_code(
        &self,
        value: TaggedUnion<Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>>,
        mode: WriteBarrierMode,
    ) {
        self.code.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn regular_exports(&self) -> Tagged<FixedArray> { self.regular_exports.load() }

    #[inline]
    pub unsafe fn set_regular_exports(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.regular_exports.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn regular_imports(&self) -> Tagged<FixedArray> { self.regular_imports.load() }

    #[inline]
    pub unsafe fn set_regular_imports(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.regular_imports.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn requested_modules(&self) -> Tagged<FixedArray> { self.requested_modules.load() }

    #[inline]
    pub unsafe fn set_requested_modules(&self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        self.requested_modules.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn import_meta(&self, tag: AcquireLoadTag) -> TaggedUnion<Union<TheHole, JSObject>> {
        self.import_meta.acquire_load::<TaggedUnion<Union<TheHole, JSObject>>>()
    }

    #[inline]
    pub unsafe fn set_import_meta(
        &self,
        value: TaggedUnion<Union<TheHole, JSObject>>,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.import_meta.release_store(self.p().cast(), value, mode);
    }

    /// [[CycleRoot]]: the root of this module's strongly connected component, set
    /// when the component transitions out of Evaluating. It stays TheHole if the
    /// component fails synchronously; a module that fails asynchronously keeps
    /// it, and its cycle root fails as well.
    #[inline]
    pub unsafe fn cycle_root(&self) -> TaggedUnion<Union<Self, TheHole>> { self.cycle_root.load_2() }

    #[inline]
    pub unsafe fn set_cycle_root(&self, value: TaggedUnion<Union<Self, TheHole>>, mode: WriteBarrierMode) {
        self.cycle_root.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn async_parent_modules(&self) -> Tagged<ArrayList> { self.async_parent_modules.load() }

    #[inline]
    pub unsafe fn set_async_parent_modules(&self, value: Tagged<ArrayList>, mode: WriteBarrierMode) {
        self.async_parent_modules.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn dfs_index(&self) -> i32 { self.dfs_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_dfs_index(&self, value: i32) {
        self.dfs_index.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn dfs_ancestor_index(&self) -> i32 { self.dfs_ancestor_index.load_smi().value() }

    #[inline]
    pub unsafe fn set_dfs_ancestor_index(&self, value: i32) {
        self.dfs_ancestor_index.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn pending_async_dependencies(&self) -> i32 { self.pending_async_dependencies.load_smi().value() }

    #[inline]
    pub unsafe fn set_pending_async_dependencies(&self, value: i32) {
        self.pending_async_dependencies.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn flags(&self) -> SourceTextModuleFlags { self.flags.load() }

    #[inline]
    pub unsafe fn set_flags(&self, value: SourceTextModuleFlags) { self.flags.store(value); }
}

impl InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn sfi(&self) -> Tagged<SharedFunctionInfo> {
        checked_cast_union_2::<SharedFunctionInfo, _, _, _, CastTraitsSharedFunctionInfo, _>(self.code())
    }
}

impl InState<SourceTextModule, { ModuleStatus::Linking as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn function(&self) -> Tagged<JSFunction> {
        checked_cast_union_2::<JSFunction, _, _, _, CastTraitsJSFunction, _>(self.code())
    }
}

impl InState2<SourceTextModule, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn generator(&self) -> Tagged<JSGeneratorObject> {
        checked_cast_union_2::<JSGeneratorObject, _, _, _, CastTraitsJSGeneratorObject, _>(self.code())
    }

    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    // DCHECK(this->has_toplevel_await());
    pub unsafe fn async_function_object(&self) -> Tagged<JSAsyncFunctionObject> {
        checked_cast_union_2::<JSAsyncFunctionObject, _, _, _, CastTraitsJSAsyncFunctionObject, _>(self.code())
    }
}

impl InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn generator(&self) -> Tagged<JSGeneratorObject> {
        checked_cast_union_2::<JSGeneratorObject, _, _, _, CastTraitsJSGeneratorObject, _>(self.code())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleHash {
    pub _empty: u8,
}

impl StringHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, string: DirectHandle<String>) -> usize { string.ensure_hash() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHandleEqual {
    pub _empty: u8,
}

impl StringHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle<String>, rhs: DirectHandle<String>) -> bool {
        lhs.arrow().arrow().arrow().equals(rhs.deref())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringSet {
    pub base: UnorderedSetStringHandleEqual,
}

rt::derives!(UnorderedStringSet, base: UnorderedSetStringHandleEqual);

impl UnorderedStringSet {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        UnorderedSetStringHandleEqual::construct_with_n_hf(
            self,
            2,
            Ptr::to(&mut rt::zeroed!(StringHandleHash)),
            Ptr::to(&mut rt::zeroed!(StringHandleEqual)),
            Ptr::to(&mut ZoneAllocator::<Handle_2<String>>::new(zone)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedStringMap {
    pub base: UnorderedMapObjectString,
}

rt::derives!(UnorderedStringMap, base: UnorderedMapObjectString);

impl UnorderedStringMap {
    #[inline]
    pub unsafe fn destroy(&self) { UnorderedMapObjectString::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        UnorderedMapObjectString::construct(
            self,
            2,
            rt::zeroed!(StringHandleHash),
            rt::zeroed!(StringHandleEqual),
            ZoneAllocatorStringPair::new(zone),
        );
    }
}

impl rt::Destroy for UnorderedStringMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedStringMap) { UnorderedStringMap::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveSet {
    pub base: UnorderedMapUnorderedStringSet,
    pub zone: Ptr<Zone>,
}

rt::derives!(ResolveSet, base: UnorderedMapUnorderedStringSet);

impl ResolveSet {
    #[inline]
    pub unsafe fn destroy(&self) { UnorderedMapUnorderedStringSet::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        UnorderedMapUnorderedStringSet::construct(
            self,
            2,
            rt::zeroed!(ModuleHandleHash),
            rt::zeroed!(ModuleHandleEqual),
            ZoneAllocator::<pair<Handle_2<Module>, Ptr<UnorderedStringSet>>>::new(zone),
        );
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

impl rt::Destroy for ResolveSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolveSet) { ResolveSet::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncEvaluationOrdinalCompare {
    pub _empty: u8,
}

impl AsyncEvaluationOrdinalCompare {
    #[inline]
    // DCHECK(lhs->has_async_evaluation_ordinal());
    // DCHECK(rhs->has_async_evaluation_ordinal());
    pub unsafe fn call(self, lhs: DirectHandle<SourceTextModule>, rhs: DirectHandle<SourceTextModule>) -> bool {
        lhs.async_evaluation_ordinal() < rhs.async_evaluation_ordinal()
    }
}

impl SourceTextModule {
    pub unsafe fn get_shared_function_info(&self) -> Tagged<SharedFunctionInfo> {
        match self.status() {
            ModuleStatus::Unlinked | ModuleStatus::PreLinking => cast::<
                SharedFunctionInfo,
                Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>,
                _,
                Tagged<SharedFunctionInfo>,
            >(self.code()),
            ModuleStatus::Linking => {
                cast::<JSFunction, Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>, _, Tagged<JSFunction>>(
                    self.code(),
                )
                .shared()
            }
            ModuleStatus::Linked
            | ModuleStatus::Evaluating
            | ModuleStatus::EvaluatingAsync
            | ModuleStatus::Evaluated => cast::<
                JSGeneratorObject,
                Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>,
                _,
                Tagged<JSGeneratorObject>,
            >(self.code())
            .function()
            .shared(),
            ModuleStatus::EvaluatedError => cast::<
                SharedFunctionInfo,
                Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>,
                _,
                Tagged<SharedFunctionInfo>,
            >(self.code()),
        }
    }

    pub unsafe fn get_script(&self) -> Tagged<Script> {
        cast::<Script, HeapObject, _, _>(self.get_shared_function_info().script())
    }

    // DCHECK_EQ(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), SourceTextModuleDescriptor::Export);
    pub unsafe fn export_index(cell_index: i32) -> i32 { cell_index.wrapping_sub(1) }

    // DCHECK_EQ(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), SourceTextModuleDescriptor::Import);
    pub unsafe fn import_index(cell_index: i32) -> i32 { cell_index.wrapping_neg().wrapping_sub(1) }

    pub unsafe fn create_indirect_export(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        name: DirectHandle<String>,
        entry: DirectHandle<SourceTextModuleInfoEntry>,
    ) {
        let mut exports = Handle_2::with_object(module.exports(), isolate);
        // DCHECK(is_the_hole(exports->lookup(name)));
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            exports,
            DirectHandle::from_direct_handle(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_source_text_module_info_entry(entry),
        );
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Helpers for Instantiate and Evaluate.
    pub unsafe fn create_export(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        cell_index: i32,
        names: DirectHandle<FixedArray>,
    ) {
        let names_len = *Ptr::to(&mut names.ulength()).value_move();
        rt::dcheck!(0 < names_len);
        let cell = <DirectHandle<Cell>>::from_handle(isolate.factory().new_cell());
        module.regular_exports().set_value(
            Self::export_index(cell_index) as u32,
            TaggedObject::from_tagged_impl(cell.deref().base.base),
            DEFAULT_MODE,
        );
        let mut exports = Handle_2::with_object(module.exports(), isolate);
        for i in 0..names_len {
            let name =
                <DirectHandle<String>>::with_object(cast::<String, Object, _, Tagged<String>>(names.get(i)), isolate);
            // DCHECK(is_the_hole(exports->lookup(name)));
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                isolate,
                exports,
                DirectHandle::from_direct_handle(name),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_cell(cell),
            );
        }
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn get_cell(&self, cell_index: i32) -> Tagged<Cell> {
        let cell: TaggedObject = match SourceTextModuleDescriptor::get_cell_index_kind(cell_index) {
            CellIndexKind::Import => self.regular_imports().get(Self::import_index(cell_index) as u32),
            CellIndexKind::Export => self.regular_exports().get(Self::export_index(cell_index) as u32),
            CellIndexKind::Invalid => unreachable!(),
        };
        cast::<Cell, Object, _, _>(cell)
    }

    pub unsafe fn load_variable(isolate: Ptr<Isolate>, module: DirectHandle<Self>, cell_index: i32) -> Handle<Object> {
        let value = module.get_cell(cell_index).value();
        rt::dcheck!(!is_the_hole_object(value));
        handle(value, isolate)
    }

    pub unsafe fn store_variable(
        module: DirectHandle<Self>,
        cell_index: i32,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        rt::dcheck!(matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Export));
        rt::dcheck!(!is_the_hole_object(value.deref_object()));
        module.get_cell(cell_index).set_value(value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn resolve_export(
        isolate: Ptr<Isolate>,
        module: HandlePreLinkingSourceTextModule,
        module_specifier: DirectHandle<String>,
        export_name: Handle_2<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: Ptr<ResolveSet>,
    ) -> MaybeHandle<Cell> {
        rt::dcheck!(!export_name.base.is_null());
        let object = Handle::<Object>::with_object_object(
            Module::exports(&module).lookup(DirectHandle::from_handle_string(export_name)),
            isolate,
        );
        if is_cell(object.deref_object()) {
            // Already resolved (e.g. because it's a local export).
            return MaybeHandle::from_handle(cast::<Cell, Object, _, Handle_2<Cell>>(object));
        }
        // Check for cycle before recursing.
        // Attempt insertion with a null string set.
        let result = resolve_set.insert_2(Ptr::to(
            &mut pair::<Handle_2<Module>, Ptr<UnorderedStringSet>>::with_u1_module(module, Ptr::to(&mut Ptr::null())),
        ));
        let name_set = result.first.second.p();
        if result.second {
            // |module| wasn't in the map previously, so allocate a new name set.
            let zone = resolve_set.zone();
            *name_set.m() = zone.make_unordered_string_set(zone);
        } else if (*name_set).count(export_name.p()) != 0 {
            // Cycle detected.
            if must_resolve {
                isolate.throw_at(
                    DirectHandle::from_handle(isolate.factory().new_syntax_error_with_2_args_handle(
                        MessageTemplate::CyclicModuleDependency,
                        export_name,
                        module_specifier,
                    )),
                    loc.p(),
                );
                return MaybeHandle::new();
            }
            return MaybeHandle::new();
        }
        (*name_set).insert_copy(export_name.p());
        if is_the_hole_object(object.deref_object()) {
            return Self::resolve_export_using_star_exports(
                isolate,
                DirectHandleSourceTextModulePreLinking::from_handle(module),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            );
        }
        let linking_module = checked_cast_handle::<
            InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
            _,
        >(module);
        // DCHECK(is_source_text_module_info_entry(*object));
        // Not yet resolved indirect export.
        let entry = cast::<SourceTextModuleInfoEntry, Object, _, Handle_2<SourceTextModuleInfoEntry>>(object);
        let import_name: MaybeHandle<String> = if is_undefined(entry.import_name().base) {
            MaybeHandle::<String>::new()
        } else {
            MaybeHandle::<String>::from_handle(handle::<_, Handle_2<String>>(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(entry.import_name()),
                isolate,
            ))
        };
        let script = Handle_2::with_object(linking_module.get_script(), isolate);
        rt::local!(new_loc = MessageLocation::construct_with_script(script, entry.beg_pos(), entry.end_pos()));
        let mut cell = Handle_2::<Cell>::new();
        if !Self::resolve_import(
            isolate,
            DirectHandleSourceTextModulePreLinking::from_handle_source_text_module_in_state_pre_linking_2(
                linking_module,
            ),
            import_name,
            entry.module_request(),
            *new_loc,
            must_resolve,
            resolve_set,
        )
        .to_handle(cell.p())
        {
            return MaybeHandle::new();
        }
        // The export table may have changed but the entry in question should be
        // unchanged.
        let mut exports = Handle_2::with_object(linking_module.exports(), isolate);
        // DCHECK(is_source_text_module_info_entry(exports->lookup(export_name)));
        exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            isolate,
            exports,
            DirectHandle::from_handle_string(export_name),
            DirectHandle::<Object, Handle<Object>>::from_handle_cell(cell),
        );
        linking_module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        MaybeHandle::from_handle(cell)
    }

    pub unsafe fn resolve_import(
        isolate: Ptr<Isolate>,
        module: DirectHandleSourceTextModulePreLinking,
        maybe_name: MaybeHandle<String>,
        module_request_index: i32,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: Ptr<ResolveSet>,
    ) -> MaybeHandle<Cell> {
        let module_request = <DirectHandle<ModuleRequest>>::with_object(
            cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(
                Self::info(&module).module_requests().get(module_request_index as u32),
            ),
            isolate,
        );
        let phase = module_request.phase();
        match phase {
            ModuleImportPhase::Source => {
                // DCHECK(v8_flags.js_source_phase_imports);
                // https://tc39.es/proposal-source-phase-imports/#sec-source-text-module-record-initialize-environment
                // InitializeEnvironment
                // 7.c. Else if in.[[import_name]] is source, then
                // 7.c.i. Let moduleSourceObject be ? importedModule.GetModuleSource().
                // 7.c.ii. Perform ! env.CreateImmutableBinding(in.[[LocalName]], true).
                // 7.c.iii. Perform ! env.InitializeBinding(in.[[LocalName]],
                //          moduleSourceObject).
                let cell = isolate.factory().new_cell();
                cell.set_value(
                    Self::requested_modules(&module).get(module_request_index as u32),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                MaybeHandle::<Cell>::from_handle(cell)
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                let requested_module = Handle_2::with_object(
                    checked_cast::<
                        Module,
                        Object,
                        _,
                        Tagged<Module>,
                        CastTraitsImpl<Module>,
                        CastTraitsModule,
                        (),
                        _,
                        CastTraitsModule,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(Self::requested_modules(&module).get(module_request_index as u32)),
                    isolate,
                );
                let module_specifier = <DirectHandle<String>>::with_object(
                    cast::<String, String, _, Tagged<String>>(module_request.specifier()),
                    isolate,
                );
                let mut name = Handle_2::<String>::new();
                if maybe_name.to_handle(name.p()) {
                    let result = Module::resolve_export(
                        isolate,
                        requested_module,
                        module_specifier,
                        name,
                        loc,
                        must_resolve,
                        resolve_set,
                    );
                    rt::dcheck!(!isolate.has_exception() || result.base.is_null());
                    result
                } else {
                    // This is to resolve an indirect include of the * as namespace.
                    // b. If in.[[ImportName]] is namespace-object, then
                    //   i. Let namespace be GetModuleNamespace(importedModule,
                    //   in.[[ModuleRequest]].[[Phase]]).
                    MaybeHandle::<Cell>::from_handle(Module::get_module_namespace_cell(
                        isolate,
                        requested_module,
                        phase,
                    ))
                }
            }
        }
    }

    pub unsafe fn resolve_export_using_star_exports(
        isolate: Ptr<Isolate>,
        module: DirectHandleSourceTextModulePreLinking,
        module_specifier: DirectHandle<String>,
        export_name: Handle_2<String>,
        mut loc: MessageLocation,
        must_resolve: bool,
        resolve_set: Ptr<ResolveSet>,
    ) -> MaybeHandle<Cell> {
        if !export_name
            .arrow()
            .arrow()
            .equals(Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).default_string()))
        {
            // Go through all star exports looking for the given name.  If multiple star
            // exports provide the name, make sure they all map it to the same cell.
            let mut unique_cell = Handle_2::<Cell>::new();
            let special_exports =
                <DirectHandle<FixedArray>>::with_object(Self::info(&module).special_exports(), isolate);
            let special_exports_len = *Ptr::to(&mut special_exports.ulength()).value_move();
            for i in 0..special_exports_len {
                let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                    cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(
                        special_exports.get(i),
                    ),
                    isolate,
                );
                if !is_undefined(entry.export_name().base) {
                    // Indirect export.
                    continue;
                }
                let script = Handle_2::with_object(Self::get_script(&module), isolate);
                rt::local!(new_loc = MessageLocation::construct_with_script(script, entry.beg_pos(), entry.end_pos()));
                let mut cell = Handle_2::<Cell>::new();
                if Self::resolve_import(
                    isolate,
                    module,
                    MaybeHandle::from_handle(export_name),
                    entry.module_request(),
                    *new_loc,
                    false,
                    resolve_set,
                )
                .to_handle(cell.p())
                {
                    if unique_cell.base.is_null() {
                        unique_cell = cell;
                    }
                    if unique_cell.deref().base.base.ne(cell.deref().base.base) {
                        isolate.throw_at(
                            DirectHandle::from_handle(
                                isolate.factory().new_syntax_error_with_2_args_direct_handle_handle(
                                    MessageTemplate::AmbiguousExport,
                                    module_specifier,
                                    export_name,
                                ),
                            ),
                            loc.p(),
                        );
                        return MaybeHandle::new();
                    }
                } else if isolate.has_exception() {
                    return MaybeHandle::new();
                }
            }
            if !unique_cell.base.is_null() {
                // Found a unique star export for this name.
                let mut linking_module = <DirectHandle<
                    InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
                >>::new();
                if try_cast_in_state(module, linking_module.p()) {
                    let mut exports = Handle_2::with_object(linking_module.exports(), isolate);
                    // DCHECK(is_the_hole(exports->lookup(export_name)));
                    exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                        isolate,
                        exports,
                        DirectHandle::from_handle_string(export_name),
                        DirectHandle::<Object, Handle<Object>>::from_handle_cell(unique_cell),
                    );
                    linking_module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
                return MaybeHandle::from_handle(unique_cell);
            }
        }
        // Unresolvable.
        if must_resolve {
            isolate.throw_at(
                DirectHandle::from_handle(isolate.factory().new_syntax_error_with_2_args_direct_handle_handle(
                    MessageTemplate::UnresolvableExport,
                    module_specifier,
                    export_name,
                )),
                loc.p(),
            );
            return MaybeHandle::new();
        }
        MaybeHandle::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn prepare_instantiate(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        context: Local<Context>,
        callbacks: Ptr<UserResolveCallbacks>,
    ) -> bool {
        // One of the callbacks must be set, otherwise we cannot resolve.
        rt::dcheck!(
            !callbacks.module_callback().read_unaligned().is_none()
                || callbacks.module_callback_by_index().read_unaligned().is_some()
        );
        // Obtain requested modules.
        let module_info = <DirectHandle<SourceTextModuleInfo>>::with_object(module.info(), isolate);
        let module_requests = <DirectHandle<FixedArray>>::with_object(module_info.module_requests(), isolate);
        let requested_modules = <DirectHandle<FixedArray>>::with_object(module.requested_modules(), isolate);
        let module_requests_len = *Ptr::to(&mut module_requests.ulength()).value_move();
        for i in 0..module_requests_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            let specifier = <DirectHandle<String>>::with_object(module_request.specifier(), isolate);
            let import_attributes =
                <DirectHandle<FixedArray>>::with_object(module_request.import_attributes(), isolate);
            match module_request.phase() {
                ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                    let mut api_requested_module = Local::<v8_script::Module>::new();
                    if callbacks.module_callback().read_unaligned().is_some() {
                        if !rt::known(callbacks.module_callback().read_unaligned())(
                            rt::same_bytes(context),
                            rt::same_bytes(Utils::to_local_string(specifier)),
                            rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                            rt::same_bytes(Utils::to_local_module(
                                <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        )
                        .to_local(api_requested_module.p())
                        {
                            return false;
                        }
                    } else if !rt::known(callbacks.module_callback_by_index().read_unaligned())(
                        rt::same_bytes(context),
                        i as usize,
                        rt::same_bytes(Utils::to_local_module(
                            <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                        )),
                    )
                    .to_local(api_requested_module.p())
                    {
                        return false;
                    }
                    let requested_module = Utils::open_direct_handle_module(api_requested_module.deref());
                    requested_modules.set_value(
                        i,
                        TaggedObject::from_tagged_impl(requested_module.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
                ModuleImportPhase::Source => {
                    // DCHECK(v8_flags.js_source_phase_imports);
                    let mut api_requested_module_source = Local::<v8_object::Object>::new();
                    if callbacks.source_callback().read_unaligned().is_some() {
                        if !rt::known(callbacks.source_callback().read_unaligned())(
                            rt::same_bytes(context),
                            rt::same_bytes(Utils::to_local_string(specifier)),
                            rt::same_bytes(Utils::fixed_array_to_local_direct_handle(import_attributes)),
                            rt::same_bytes(Utils::to_local_module(
                                <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                            )),
                        )
                        .to_local(api_requested_module_source.p())
                        {
                            return false;
                        }
                    } else if !rt::known(callbacks.source_callback_by_index().read_unaligned())(
                        rt::same_bytes(context),
                        i as usize,
                        rt::same_bytes(Utils::to_local_module(
                            <DirectHandle<Module>>::from_direct_handle_source_text_module_in_state_module(module),
                        )),
                    )
                    .to_local(api_requested_module_source.p())
                    {
                        return false;
                    }
                    let requested_module_source = Utils::open_direct_handle_object(api_requested_module_source.deref());
                    requested_modules.set_value(
                        i,
                        TaggedObject::from_tagged_impl(requested_module_source.deref().base.base),
                        DEFAULT_MODE,
                    );
                }
            }
        }
        // Recurse.
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module =
                Handle_2::with_object(cast::<Module, Object, _, Tagged<Module>>(requested_modules.get(i)), isolate);
            if !Module::prepare_instantiate(isolate, requested_module, context, callbacks) {
                return false;
            }
        }
        // Set up local exports.
        // TODO(neis): Create regular_exports array here instead of in factory method?
        let mut i: u32 = 0;
        let n = module_info.regular_export_count();
        while i < n {
            let cell_index = module_info.regular_export_cell_index(i as i32);
            let export_names =
                <DirectHandle<FixedArray>>::with_object(module_info.regular_export_export_names(i as i32), isolate);
            Self::create_export(isolate, module, cell_index, export_names);
            i += 1;
        }
        // Partially set up indirect exports.
        // For each indirect export, we create the appropriate slot in the export
        // table and store its SourceTextModuleInfoEntry there.  When we later find
        // the correct Cell in the module that actually provides the value, we replace
        // the SourceTextModuleInfoEntry by that Cell (see resolve_export).
        let special_exports = <DirectHandle<FixedArray>>::with_object(module_info.special_exports(), isolate);
        let special_exports_len = *Ptr::to(&mut special_exports.ulength()).value_move();
        for i in 0..special_exports_len {
            let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(special_exports.get(i)),
                isolate,
            );
            let export_name = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(entry.export_name().base.base),
                isolate,
            );
            if is_undefined_object(export_name.deref_object()) {
                // Star export.
                continue;
            }
            Self::create_indirect_export(isolate, module, cast::<String, Object, _, _>(export_name), entry);
        }
        rt::dcheck!(matches!(Module::status(&module), ModuleStatus::PreLinking));
        true
    }

    /// Atomic state transitions:
    pub unsafe fn transition_to_linking(
        isolate: Ptr<Isolate>,
        module: Handle_2<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>>>,
        dfs_index: Ptr<u32>,
    ) -> Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>> {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(module.sfi(), isolate);
        let function: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    shared,
                    <DirectHandle<contexts::Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        module.set_code(TaggedUnion::from_tagged(function.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let linking = Module::transition_status::<{ ModuleStatus::Linking as i32 }, _, _>(module);
        linking.set_dfs_index(*dfs_index as i32);
        linking.set_dfs_ancestor_index(*dfs_index as i32);
        *dfs_index.m() = (*dfs_index).wrapping_add(1);
        stack.push_front(linking.p());
        linking
    }

    pub unsafe fn run_initialization_code(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::Linking as i32 }>>,
    ) -> MaybeDirectHandle<JSGeneratorObject> {
        let function = <DirectHandle<JSFunction>>::with_object(module.function(), isolate);
        // DCHECK_EQ(MODULE_SCOPE, function->shared()->scope_info()->scope_type());
        let receiver =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value());
        let scope_info = <DirectHandle<ScopeInfo>>::with_object(function.shared().scope_info(), isolate);
        let context = isolate.factory().new_module_context(
            <DirectHandle<Self>>::from_direct_handle_source_text_module_in_state_source_text_module(module),
            DirectHandle::from_handle(isolate.native_context()),
            scope_info,
        );
        function.set_context(context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let maybe_generator = MaybeDirectHandle::from_maybe_handle(Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(function),
            receiver,
            Vector::new(),
        ));
        let mut generator = DirectHandle::<Object, Handle<Object>>::new();
        if !maybe_generator.to_handle_direct_handle_ptr(generator.p()) {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::new();
        }
        // DCHECK_EQ(*function, Cast<JSGeneratorObject>(generator)->function());
        MaybeDirectHandle::from_direct_handle(cast::<JSGeneratorObject, Object, _, DirectHandle<JSGeneratorObject>>(
            generator,
        ))
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking and
    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn transition_component_evaluating(
        module: DirectHandle<InState<Self, { ModuleStatus::Evaluating as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>>>,
        trace_status: ModuleStatus,
        transition_ancestor: impl Fn(Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>) + Copy,
    ) {
        // Below, N/M means step N in InnerModuleLinking and step M in
        // inner_module_evaluation.

        // 11/14. Assert: module occurs exactly once in stack.
        // 12/15. Assert: module.[[DFSAncestorIndex]] ≤ module.[[DFSIndex]].
        // DCHECK_LE(module->dfs_ancestor_index(), module->dfs_index());
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if module.dfs_ancestor_index() == module.dfs_index() {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *stack.front();
                // ii. Remove the last element of stack.
                stack.pop_front();
                // iii. Assert: requiredModule is a Cyclic Module Record.
                // DCHECK(is_source_text_module(*ancestor));
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor.deref().base.base.eq(module.deref().base.base);
                transition_ancestor(ancestor);
                if done {
                    break;
                }
            }
        }
    }

    pub unsafe fn transition_component_linking(
        module: DirectHandle<InState<Self, { ModuleStatus::Linking as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>>>,
        trace_status: ModuleStatus,
        transition_ancestor: impl Fn(Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>) + Copy,
    ) {
        // Below, N/M means step N in InnerModuleLinking and step M in
        // inner_module_evaluation.

        // 11/14. Assert: module occurs exactly once in stack.
        // 12/15. Assert: module.[[DFSAncestorIndex]] ≤ module.[[DFSIndex]].
        // DCHECK_LE(module->dfs_ancestor_index(), module->dfs_index());
        // 13/16. If module.[[DFSAncestorIndex]] = module.[[DFSIndex]], then
        if module.dfs_ancestor_index() == module.dfs_index() {
            // This is the root of its strongly connected component.
            // a. Let done be false.
            let mut done = false;
            // b. Repeat, while done is false,
            loop {
                // i. Let requiredModule be the last element of stack.
                let ancestor = *stack.front();
                // ii. Remove the last element of stack.
                stack.pop_front();
                // iii. Assert: requiredModule is a Cyclic Module Record.
                // DCHECK(is_source_text_module(*ancestor));
                // v/vii. If requiredModule and module are the same Module Record, set
                //        done to true.
                done = ancestor.deref().base.base.eq(module.deref().base.base);
                transition_ancestor(ancestor);
                if done {
                    break;
                }
            }
        }
    }

    /// https://tc39.es/ecma262/#sec-innermodulelinking
    pub unsafe fn transition_component_to_linked(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<Self, { ModuleStatus::Linking as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>>>,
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
        rt::object!(DirectHandleSmallVector<JSGeneratorObject, 4>, generators = <DirectHandleSmallVector<JSGeneratorObject, 4>>::construct::<Isolate>(isolate));
        if module.dfs_ancestor_index() == module.dfs_index() {
            let mut found = false;
            let begin = stack.begin_mut();
            let end = stack.end_mut();
            while ne(begin, end) {
                let required_module =
                    <DirectHandle<InState<Self, { ModuleStatus::Linking as i32 }>>>::from_handle(*begin.deref());
                let mut generator = <DirectHandle<JSGeneratorObject>>::new();
                if !Self::run_initialization_code(isolate, required_module).to_handle(generator.p()) {
                    return false;
                }
                generators.push_back(generator);
                if required_module.deref().base.base.eq(module.deref().base.base) {
                    found = true;
                    break;
                }
                begin.inc();
            }
            check!(found, c"found");
        }
        let mut gen_it = generators.begin();
        let gen_it = gen_it.p();
        Self::transition_component_linking(
            module,
            stack,
            ModuleStatus::Linked,
            move |ancestor: Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>| {
                // iv. Set requiredModule.[[Status]] to LINKED.
                ancestor.set_code(
                    TaggedUnion::from_tagged((*gen_it.post_inc(0).deref()).deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                Module::transition_status::<{ ModuleStatus::Linked as i32 }, _, _>(ancestor);
            },
        );
        // DCHECK_EQ(gen_it, generators.end());
        true
    }

    /// https://tc39.es/ecma262/#sec-innermoduleevaluation
    pub unsafe fn transition_component_after_evaluation(
        module: DirectHandle<InState<Self, { ModuleStatus::Evaluating as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>>>,
    ) {
        Self::transition_component_evaluating(
            module,
            stack,
            ModuleStatus::Evaluated,
            move |ancestor: Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>| {
                // iv. Assert: requiredModule.[[AsyncEvaluationOrder]] is either an
                //     integer or unset.
                rt::dcheck!(
                    Self::async_evaluation_ordinal(&ancestor) == Self::NOT_ASYNC_EVALUATED
                        || Self::has_async_evaluation_ordinal(&ancestor)
                );
                // viii. Assert: requiredModule.[[CycleRoot]] is empty.
                rt::dcheck!(is_the_hole_tagged(Self::cycle_root(&ancestor).base));
                // ix. Set requiredModule.[[CycleRoot]] to module.
                ancestor
                    .set_cycle_root(TaggedUnion::from_tagged(module.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                // v. If requiredModule.[[AsyncEvaluation]] is false, set
                //    requiredModule.[[Status]] to EVALUATED.
                // vi. Else, set requiredModule.[[Status]] to EVALUATING-ASYNC.
                if ancestor.has_async_evaluation_ordinal() {
                    Module::transition_status::<{ ModuleStatus::EvaluatingAsync as i32 }, _, _>(ancestor);
                } else {
                    Module::transition_status::<{ ModuleStatus::Evaluated as i32 }, _, _>(ancestor);
                }
            },
        );
    }

    pub unsafe fn finish_instantiate(
        isolate: Ptr<Isolate>,
        pre_linking_module: Handle_2<InState<Self, { ModuleStatus::PreLinking as i32 }>>,
        stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>>>,
        dfs_index: Ptr<u32>,
        zone: Ptr<Zone>,
        depth: u32,
        max_depth: Ptr<u32>,
    ) -> bool {
        // Instantiate SharedFunctionInfo and mark module as instantiating for
        // the recursion.
        let mut module = Self::transition_to_linking(isolate, pre_linking_module, stack, dfs_index);
        // Recurse.
        let module_requests = <DirectHandle<FixedArray>>::with_object(module.info().module_requests(), isolate);
        let requested_modules = <DirectHandle<FixedArray>>::with_object(module.requested_modules(), isolate);
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle_2::with_object(
                checked_cast::<
                    Module,
                    Object,
                    _,
                    Tagged<Module>,
                    CastTraitsImpl<Module>,
                    CastTraitsModule,
                    (),
                    _,
                    CastTraitsModule,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(requested_modules.get(i)),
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
                Ptr::to(&mut SourceTextModuleFinishInstantiateClosure { module: module.p() }),
                Ptr::to(&mut SourceTextModuleFinishInstantiateClosure_2 { _empty: 0 }),
            );
        }
        let script = Handle_2::with_object(module.get_script(), isolate);
        let module_info = <DirectHandle<SourceTextModuleInfo>>::with_object(module.info(), isolate);
        // Resolve imports (InitializeEnvironment step 7) and indirect exports
        // (InitializeEnvironment step 1).
        //
        // Note: Environment and namespace creation (InitializeEnvironment steps 5-6
        // and 7.b-26) is performed by run_initialization_code in
        // transition_component_to_linked once all imports and indirect exports in the
        // strongly connected component are resolved.
        let regular_imports = <DirectHandle<FixedArray>>::with_object(module_info.regular_imports(), isolate);
        let regular_imports_len = *Ptr::to(&mut regular_imports.ulength()).value_move();
        for i in 0..regular_imports_len {
            let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(regular_imports.get(i)),
                isolate,
            );
            let name = Handle_2::with_object(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(entry.import_name()),
                isolate,
            );
            rt::local!(loc = MessageLocation::construct_with_script(script, entry.beg_pos(), entry.end_pos()));
            rt::object!(resolve_set = ResolveSet::construct(zone));
            let mut cell = <DirectHandle<Cell>>::new();
            if !Self::resolve_import(
                isolate,
                DirectHandleSourceTextModulePreLinking::from_handle_source_text_module_in_state_pre_linking(module),
                MaybeHandle::from_handle(name),
                entry.module_request(),
                *loc,
                true,
                resolve_set,
            )
            .to_handle_direct_handle(cell.p())
            {
                return false;
            }
            module.regular_imports().set_value(
                Self::import_index(entry.cell_index()) as u32,
                TaggedObject::from_tagged_impl(cell.deref().base.base),
                DEFAULT_MODE,
            );
        }
        // Resolve indirect exports.
        let special_exports = <DirectHandle<FixedArray>>::with_object(module_info.special_exports(), isolate);
        let special_exports_len = *Ptr::to(&mut special_exports.ulength()).value_move();
        for i in 0..special_exports_len {
            let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(special_exports.get(i)),
                isolate,
            );
            let name = Handle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(entry.export_name().base.base),
                isolate,
            );
            if is_undefined_object(name.deref_object()) {
                // Star export.
                continue;
            }
            rt::local!(loc = MessageLocation::construct_with_script(script, entry.beg_pos(), entry.end_pos()));
            rt::object!(resolve_set = ResolveSet::construct(zone));
            if Self::resolve_export(
                isolate,
                HandlePreLinkingSourceTextModule::from_handle(module),
                DirectHandle::new(),
                cast::<String, Object, _, _>(name),
                *loc,
                true,
                resolve_set,
            )
            .is_null()
            {
                return false;
            }
        }
        Self::transition_component_to_linked(isolate, DirectHandle::from_handle(module), stack)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleFinishInstantiateClosure {
    /// SyntheticModules go straight to Linked so this must be a
    /// SourceTextModule.
    pub module: Ptr<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
}

impl SourceTextModuleFinishInstantiateClosure {
    #[inline]
    pub unsafe fn call(&self, m: DirectHandle<InState<Module, { ModuleStatus::Linking as i32 }>>) {
        // SyntheticModules go straight to Linked so this must be a
        // SourceTextModule.
        self.module.update_dfs_ancestor_index(cast::<
            InState<SourceTextModule, { ModuleStatus::Linking as i32 }>,
            InState<Module, { ModuleStatus::Linking as i32 }>,
            _,
            _,
        >(m));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleFinishInstantiateClosure_2 {
    pub _empty: u8,
}

impl SourceTextModule {
    pub unsafe fn fetch_star_exports(
        isolate: Ptr<Isolate>,
        module: HandleLinking,
        zone: Ptr<Zone>,
        visited: Ptr<UnorderedModuleSet>,
    ) {
        // Shortcut.
        if module.arrow().arrow().exports_finalized() {
            return;
        }
        let cycle = !visited.insert(Ptr::to(&mut Handle_2::<Module>::from_handle(module))).second;
        if cycle {
            return;
        }
        let mut exports = Handle_2::with_object(Module::exports(&module), isolate);
        rt::object!(more_exports = UnorderedStringMap::construct(zone));
        // TODO(neis): Only allocate more_exports if there are star exports.
        // Maybe split special_exports into indirect_exports and star_exports.

        let roots = ReadOnlyRoots::from_isolate(isolate);
        let special_exports = <DirectHandle<FixedArray>>::with_object(Self::info(&module).special_exports(), isolate);
        let special_exports_len = *Ptr::to(&mut special_exports.ulength()).value_move();
        for i in 0..special_exports_len {
            let entry = <DirectHandle<SourceTextModuleInfoEntry>>::with_object(
                cast::<SourceTextModuleInfoEntry, Object, _, Tagged<SourceTextModuleInfoEntry>>(special_exports.get(i)),
                isolate,
            );
            if !is_undefined(entry.export_name().base) {
                // Indirect export.
                continue;
            }
            // Source phase imports store a JSReceiver (not a Module) in
            // requested_modules. Guard against type confusion if a future change
            // breaks the invariant that star exports only reference evaluation-phase
            // imports.
            let _cmp = matches!(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(
                    Self::info(&module).module_requests().get(entry.module_request() as u32)
                )
                .phase(),
                ModuleImportPhase::Evaluation
            );
            rt::check!(_cmp, v8_fatal, c"Cast<ModuleRequest>(module->info()->module_requests()->get( entry->module_request())) ->phase() == ModuleImportPhase::kEvaluation");
            let requested_module = Handle_2::with_object(
                checked_cast::<
                    Module,
                    Object,
                    _,
                    Tagged<Module>,
                    CastTraitsImpl<Module>,
                    CastTraitsModule,
                    (),
                    _,
                    CastTraitsModule,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(Self::requested_modules(&module).get(entry.module_request() as u32)),
                isolate,
            );
            // Recurse.
            let mut requested_stm = Handle_2::<Self>::new();
            if try_cast_module_handle(requested_module, requested_stm.p()) {
                Self::fetch_star_exports(isolate, checked_cast_handle(requested_stm), zone, visited);
            }
            // Collect all of [requested_module]'s exports that must be added to
            // [module]'s exports (i.e. to [exports]).  We record these in
            // [more_exports].  Ambiguities (conflicting exports) are marked by mapping
            // the name to undefined instead of a Cell.
            let requested_exports = <DirectHandle<ObjectHashTable>>::with_object(requested_module.exports(), isolate);
            let range = requested_exports.iterate_entries();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let index = begin.deref();
                    let mut key = TaggedObject::new();
                    if !requested_exports.to_key_read_only_roots::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Object, Handle<Object>>>>(roots, index, key.p()) {
                        break 'next;
                    }
                    let name = Handle_2::with_object(cast::<String, Object, _, Tagged<String>>(key), isolate);
                    if name.arrow().arrow().equals(Tagged::from_tagged_internalized_string(roots.default_string())) {
                        break 'next;
                    }
                    if !is_the_hole_object(exports.lookup(DirectHandle::from_handle_string(name))) {
                        break 'next;
                    }
                    let cell = Handle_2::with_object(
                        cast::<Cell, Object, _, Tagged<Cell>>(requested_exports.value_at(index)),
                        isolate,
                    );
                    let insert_result = more_exports.insert_pair(Ptr::to(&mut make_pair::<
                        Ptr<Handle_2<String>>,
                        Ptr<Handle_2<Cell>>,
                        _,
                        _,
                        Handle_2<String>,
                        Handle_2<Cell>,
                    >(name, cell)));
                    if !insert_result.second {
                        let it = insert_result.first;
                        if it.second.deref_object().eq(cell.deref().base.base)
                            || is_undefined_object(it.second.deref_object())
                        {
                            // We already recorded this mapping before, or the name is already
                            // known to be ambiguous.  In either case, there's nothing to do.
                        } else {
                            // DCHECK(IsCell(*it->second));
                            // Different star exports provide different cells for this name, hence
                            // mark the name as ambiguous.
                            it.m().second = Handle::<Object>::from_handle(isolate.factory().undefined_value());
                        }
                    }
                }
                begin.inc();
            }
        }
        // Copy [more_exports] into [exports].
        let begin = more_exports.begin_mut();
        let end = more_exports.end_mut();
        while !eq(begin, end) {
            'next: {
                let elem = begin.deref();
                if is_undefined_object(elem.second.deref_object()) {
                    // Ambiguous export.
                    break 'next;
                }
                // DCHECK(!elem.first->Equals(ReadOnlyRoots(isolate).default_string()));
                rt::dcheck!(is_cell(elem.second.deref_object()));
                exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                    isolate,
                    exports,
                    DirectHandle::from_handle_string(elem.first),
                    DirectHandle::from_handle(elem.second),
                );
            }
            begin.inc();
        }
        module.arrow().arrow().set_star_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn gather_available_ancestors(
        mut isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        start: Handle_2<InState<Self, { ModuleStatus::Evaluated as i32 }>>,
        mut exec_list: Ptr<ZoneSetSourceTextModule>,
    ) {
        // The spec algorithm is recursive. It is transformed to an equivalent
        // iterative one here.
        rt::scoped!(ZoneStackSourceTextModule, worklist = ZoneStackSourceTextModule::new(zone));
        StackSourceTextModule::push(
            &worklist,
            Ptr::to(&mut Handle_2::<
                InState2<Self, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
            >::from_handle(start)),
        );
        while !StackSourceTextModule::empty(&worklist) {
            let module = *StackSourceTextModule::top_mut(&worklist);
            StackSourceTextModule::pop::<64>(&worklist);
            // 1. For each Cyclic Module Record m of module.[[AsyncParentModules]], do
            let module_count = module.async_parent_module_count();
            rt::dcheck!(module_count <= MAX_INT as u32);
            let mut i = module_count as i32;
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                let m = module.get_async_parent_module(isolate, i as u32);
                // a. If execList does not contain m and m.[[EvaluationError]] is empty,
                //    then
                Module::match_state_gather_available_ancestors_closure(
                    m,
                    Ptr::to(&mut SourceTextModuleGatherAvailableAncestorsClosure_2 { _empty: 0 }),
                    Ptr::to(&mut SourceTextModuleGatherAvailableAncestorsClosure {
                        exec_list: exec_list.p(),
                        isolate: isolate.p(),
                        worklist: worklist.p(),
                    }),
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
    pub exec_list: Ptr<Ptr<ZoneSetSourceTextModule>>,
    pub isolate: Ptr<Ptr<Isolate>>,
    pub worklist: Ptr<ZoneStackSourceTextModule>,
}

impl SourceTextModuleGatherAvailableAncestorsClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        evaluating_parent: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) {
        // i. Assert: m.[[Status]] is EVALUATING-ASYNC.
        rt::dcheck!(matches!(Module::status(&evaluating_parent), ModuleStatus::EvaluatingAsync));
        if ne_tree_const_iterator(
            SetSourceTextModule::find_mut(
                &*(*self.exec_list),
                Ptr::to(&mut Handle_2::<SourceTextModule>::from_handle(evaluating_parent)),
            ),
            SetSourceTextModule::end_mut(&*(*self.exec_list)),
        ) {
            return;
        }
        // ii. Assert: m.[[CycleRoot]] is not empty.
        rt::dcheck!(!is_the_hole_tagged(SourceTextModule::cycle_root(&evaluating_parent).base));
        // iii. If m.[[CycleRoot]].[[EvaluationError]] is empty, then
        if !matches!(
            evaluating_parent.get_cycle_root_with_isolate(*self.isolate).status(),
            ModuleStatus::EvaluatedError
        ) {
            // 1. Assert: m.[[AsyncEvaluation]] is true.
            rt::dcheck!(SourceTextModule::has_async_evaluation_ordinal(&evaluating_parent));
            // 2. Assert: m.[[PendingAsyncDependencies]] > 0.
            // DCHECK(evaluating_parent->has_pending_async_dependencies());
            // 3. Set m.[[PendingAsyncDependencies]] to
            //    m.[[PendingAsyncDependencies]] - 1.
            evaluating_parent.decrement_pending_async_dependencies();
            // 4. If m.[[PendingAsyncDependencies]] = 0, then
            if !evaluating_parent.has_pending_async_dependencies() {
                // a. Append m to execList.
                SetSourceTextModule::insert(
                    &*(*self.exec_list),
                    Ptr::to(&mut Handle_2::<SourceTextModule>::from_handle(evaluating_parent)),
                );
                // b. If m.[[HasTLA]] is false,
                //    perform ! GatherAvailableAncestors(m, execList).
                if !evaluating_parent.has_toplevel_await() {
                    StackSourceTextModule::push(
                        &*self.worklist,
                        Ptr::to(&mut Handle_2::<
                            InState2<
                                SourceTextModule,
                                { ModuleStatus::EvaluatingAsync as i32 },
                                { ModuleStatus::Evaluated as i32 },
                            >,
                        >::from_handle(evaluating_parent)),
                    );
                }
            }
        }
    }
}

impl SourceTextModule {
    /// Get the namespace object for [module_request] of [module].  If it doesn't
    /// exist yet, it is created.
    pub unsafe fn get_module_namespace(
        isolate: Ptr<Isolate>,
        module: DirectHandle<Self>,
        module_request_index: i32,
    ) -> DirectHandle<JSModuleNamespace> {
        let module_request = cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(
            module.info().module_requests().get(module_request_index as u32),
        );
        // Source phase imports store a JSReceiver (not a Module) in
        // requested_modules. Guard against type confusion if a future change
        // routes a source-phase request through get_module_namespace.
        let _cmp = !matches!(module_request.phase(), ModuleImportPhase::Source);
        rt::check!(_cmp, v8_fatal, c"module_request->phase() != ModuleImportPhase::kSource");
        let requested_module = Handle_2::with_object(
            checked_cast::<
                Module,
                Object,
                _,
                Tagged<Module>,
                CastTraitsImpl<Module>,
                CastTraitsModule,
                (),
                _,
                CastTraitsModule,
                (),
                _,
                _,
                _,
                _,
            >(module.requested_modules().get(module_request_index as u32)),
            isolate,
        );
        Module::get_module_namespace(isolate, requested_module, module_request.phase())
    }

    pub unsafe fn get_import_meta(isolate: Ptr<Isolate>, module: DirectHandle<Self>) -> MaybeHandle<JSObject> {
        let mut import_meta = Handle::with_object_tagged(
            <TaggedUnion<Union<JSObject, TheHole>>>::from_tagged_union(module.import_meta(ACQUIRE_LOAD)),
            isolate,
        );
        if is_the_hole_tagged(import_meta.deref_2().base) {
            if !isolate
                .run_host_initialize_import_meta_object_callback(module)
                .to_handle_3::<_, Handle_2<JSObject>>(import_meta.p())
            {
                return MaybeHandle::new();
            }
            module.set_import_meta(
                TaggedUnion::from_tagged_union(import_meta.deref_2()),
                RELEASE_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        MaybeHandle::from_handle(cast::<JSObject, Union<JSObject, TheHole>, _, Handle_2<JSObject>>(import_meta))
    }

    /// https://tc39.es/ecma262/#sec-async-module-execution-fulfilled
    /// Steps 2-7 (for the fulfilled module itself) and steps 12.c.iii.1-3 (for each
    /// available synchronous ancestor whose execution succeeded).
    pub unsafe fn transition_async_to_evaluated(
        isolate: Ptr<Isolate>,
        module: Handle_2<InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Handle_2<InState<Self, { ModuleStatus::Evaluated as i32 }>> {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        rt::dcheck!(matches!(Module::status(&module), ModuleStatus::EvaluatingAsync));
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        rt::dcheck!(Self::has_async_evaluation_ordinal(&module));
        // DCHECK(!module->has_pending_async_dependencies());
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        rt::dcheck!(is_the_hole_object(Module::exception(&module)));
        // 5. (12.c.iii.1.) Set module.[[AsyncEvaluationOrder]] to DONE.
        module.set_async_evaluation_ordinal(Self::ASYNC_EVALUATE_DID_FINISH);
        // 6. (12.c.iii.2.) Set module.[[Status]] to EVALUATED.
        let evaluated = Module::transition_status::<{ ModuleStatus::Evaluated as i32 }, _, _>(module);
        // 7. (12.c.iii.3.) If module.[[TopLevelCapability]] is not EMPTY, then
        if !is_undefined(evaluated.top_level_capability().base) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module Record.
            // DCHECK_EQ(*evaluated->get_cycle_root(isolate), *evaluated);
            // b. Perform ! Call(module.[[TopLevelCapability]].[[Resolve]],
            //                   undefined, « undefined »).
            let capability = <DirectHandle<JSPromise>>::with_object(
                cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(evaluated.top_level_capability()),
                isolate,
            );
            if JSPromise::resolve(capability, DirectHandle::from_handle_undefined(isolate.factory().undefined_value()))
                .is_null()
            {
                evaluated.set_top_level_capability(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        evaluated
    }

    /// Implementation of spec concrete method Evaluate.
    /// https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn evaluate(
        mut isolate: Ptr<Isolate>,
        module: Handle_2<InState<Self, { ModuleStatus::Linked as i32 }>>,
        debug_event: bool,
        mut body_threw: Ptr<bool>,
    ) -> MaybeDirectHandle<JSPromise> {
        rt::dcheck!(is_undefined(Module::top_level_capability(&module).base));
        let mut unused_body_threw = false;
        if body_threw.is_null() {
            body_threw = unused_body_threw.p();
        }
        // 5. Let stack be a new empty List.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"Evaluate".p()));
        rt::scoped!(
            ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>>,
            stack = ZoneForwardList::<Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>>::new(zone)
        );
        let mut dfs_index: u32 = 0;
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let mut capability =
            <DirectHandle<JSPromise>>::from_handle(isolate.factory().new_js_promise(DirectHandle::new()));
        // 7. Set module.[[TopLevelCapability]] to capability.
        module.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. Let result be InnerModuleEvaluation(module, stack, 0).
        // 9. If result is an abrupt completion, then
        rt::object!(try_catch = TryCatch::construct(isolate.cast()));
        try_catch.set_verbose(false);
        try_catch.set_capture_message(false);
        if !Self::inner_module_evaluation(isolate, Handle_2::from_handle(module), stack.p(), dfs_index.p(), body_threw)
        {
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(isolate.exception(), isolate);
            // a. For each Cyclic Module Record m in stack, do
            let mut errored_module = <DirectHandle<InState<Self, { ModuleStatus::EvaluatedError as i32 }>>>::new();
            let begin = stack.begin_mut();
            let end = stack.end_mut();
            while ne(begin, end) {
                let m = <DirectHandle<InState<Self, { ModuleStatus::Evaluating as i32 }>>>::from_handle(*begin.deref());
                //   i. Assert: m.[[Status]] is EVALUATING.
                rt::dcheck!(matches!(Module::status(&m), ModuleStatus::Evaluating));
                //  ii. Set m.[[Status]] to EVALUATED.
                // iii. Set m.[[EvaluationError]] to result.
                let is_root = m.deref().base.base.eq(module.deref().base.base);
                let errored = Module::record_error(isolate, m, exception);
                if is_root {
                    errored_module = errored;
                }
                begin.inc();
            }
            // b. Assert: module.[[Status]] is EVALUATED.
            check!(!errored_module.is_null(), c"!errored_module.is_null()");
            rt::dcheck!(matches!(Module::status(&errored_module), ModuleStatus::EvaluatedError));
            // A termination exception cannot reject the capability: that would run
            // embedder code (see Isolate::report_promise_reject). Drop the capability
            // instead; Module::evaluate materializes a rejected one for an errored
            // module.
            if isolate.is_execution_terminating() {
                let _cmp = cmp_eq_impl_lhs_object_null(
                    errored_module.exception(),
                    ReadOnlyRoots::from_isolate(isolate).null_value(),
                );
                rt::check!(_cmp, v8_fatal, c"errored_module->exception() == ReadOnlyRoots(isolate).null_value()");
                errored_module.set_top_level_capability(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::new();
            }
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            // We are clearing the internal exception here because JSPromise::reject can
            // call Isolate::report_promise_reject that will trap to a host defined hook
            // and given we are already registering this exception on promise
            // capability, we shouldn't keep it as pending on isolate. This is important
            // because host might have paths that call `Isolate::report_pending_messages`
            // while `AllowExceptions::is_allowed` is `false` and leaving such exception
            // pending will cause a DCHECK failure.
            isolate.clear_internal_exception();
            // d. Perform ! Call(capability.[[Reject]], undefined,
            //                   «result.[[Value]]»).
            if JSPromise::reject(capability, exception, debug_event).is_null() {
                errored_module.set_top_level_capability(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                return MaybeDirectHandle::new();
            }
        } else {
            // 10. Else,
            // a. Assert: module.[[Status]] is either EVALUATING-ASYNC or EVALUATED.
            rt::dcheck!(
                matches!(Module::status(&module), ModuleStatus::EvaluatingAsync)
                    || matches!(Module::status(&module), ModuleStatus::Evaluated)
            );
            let resolved = Module::match_state_with_2_handlers(
                Handle_2::from_handle(module),
                Ptr::to(&mut SourceTextModuleEvaluateClosure_2 { _empty: 0 }),
                Ptr::to(&mut SourceTextModuleEvaluateClosure { capability: capability.p(), isolate: isolate.p() }),
            );
            // d. Assert: stack is empty.
            // DCHECK(stack.empty());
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
    // DCHECK(m->has_async_evaluation_ordinal());
    pub unsafe fn call(
        &self,
        m: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> bool {
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleEvaluateClosure {
    pub capability: Ptr<DirectHandle<JSPromise>>,
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleEvaluateClosure {
    #[inline]
    pub unsafe fn call(&self, m: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>) -> bool {
        // c. If module.[[AsyncEvaluation]] is false, then
        rt::dcheck!(!SourceTextModule::has_async_evaluation_ordinal(&m));
        // ii. Perform ! Call(capability.[[Resolve]], undefined,
        //                    «undefined»).
        if JSPromise::resolve(
            *self.capability,
            DirectHandle::from_handle_undefined((*self.isolate).factory().undefined_value()),
        )
        .is_null()
        {
            m.set_top_level_capability(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(*self.isolate).undefined_value()),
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
    pub unsafe fn async_module_execution_fulfilled(mut isolate: Ptr<Isolate>, module: Handle_2<Self>) -> Maybe<bool> {
        Module::match_state_async_module_execution_fulfilled_closure(
            module,
            Ptr::to(&mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleAsyncModuleExecutionFulfilledClosure { isolate: isolate.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 {
    pub _empty: u8,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure_3 {
    #[inline]
    pub unsafe fn call(
        &self,
        errored: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Maybe<bool> {
        // 1. If module.[[Status]] is EVALUATED, then
        //   a. Assert: module.[[EvaluationError]] is not EMPTY.
        rt::dcheck!(!is_the_hole_object(Module::exception(&errored)));
        //   b. Return UNUSED.
        just(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        evaluating_async: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> Maybe<bool> {
        // Steps 2-7.
        let evaluated_module = SourceTextModule::transition_async_to_evaluated(*self.isolate, evaluating_async);
        // 8. Let execList be a new empty List.
        rt::object!(zone = Zone::construct((*self.isolate).allocator(), c"operator()".p()));
        rt::object!(exec_set = ZoneSetSourceTextModule::construct(zone));
        // 9. Perform GatherAvailableAncestors(module, execList).
        SourceTextModule::gather_available_ancestors(*self.isolate, zone, evaluated_module, exec_set);
        // 12. For each Module m of sortedExecList, do
        let begin = SetSourceTextModule::begin_mut(&*exec_set);
        let end = SetSourceTextModule::end_mut(&*exec_set);
        while ne_tree_const_iterator(begin, end) {
            let m = *begin.deref();
            Module::match_state_async_module_execution_fulfilled_closure_2(
                m,
                Ptr::to(&mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_4 { _empty: 0 }),
                Ptr::to(&mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 { isolate: self.isolate }),
            );
            begin.inc();
        }
        if (*self.isolate).is_execution_terminating() {
            return nothing::<bool>();
        }
        // Return UNUSED.
        just(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleAsyncModuleExecutionFulfilledClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        evaluating_m: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) {
        if !(*self.isolate).is_execution_terminating() {
            // b. Else if m.[[HasTLA]] is true, then
            if evaluating_m.has_toplevel_await() {
                // i. Perform ExecuteAsyncModule(m).
                use_!(Use::new(Ptr::to(&mut SourceTextModule::execute_async_module(
                    *self.isolate,
                    DirectHandle::from_handle_source_text_module_handle(evaluating_m)
                ))));
            } else {
                // c. Else,
                // i. Let result be m.ExecuteModule().
                let mut exception = MaybeDirectHandle::<Object>::new();
                // ii. If result is an abrupt completion, then
                if SourceTextModule::execute_module(
                    *self.isolate,
                    DirectHandle::from_handle_source_text_module_handle(evaluating_m),
                    exception.p(),
                ) {
                    // iii. Else, steps 12.c.iii.1-3.
                    SourceTextModule::transition_async_to_evaluated(*self.isolate, evaluating_m);
                    return;
                } else if !(*self.isolate).is_execution_terminating() {
                    // 1. Perform AsyncModuleExecutionRejected(
                    //        m, result.[[Value]]).
                    SourceTextModule::async_module_execution_rejected(
                        *self.isolate,
                        <DirectHandle<SourceTextModule>>::from_handle_source_text_module(evaluating_m),
                        exception.to_handle_checked_2(),
                    );
                }
            }
        }
        if (*self.isolate).is_execution_terminating() {
            SourceTextModule::async_module_execution_rejected(
                *self.isolate,
                <DirectHandle<SourceTextModule>>::from_handle_source_text_module(evaluating_m),
                DirectHandle::<Object, Handle<Object>>::from_handle_termination_exception(
                    (*self.isolate).factory().termination_exception(),
                ),
            );
        }
    }
}

impl SourceTextModule {
    /// https://tc39.es/ecma262/#sec-async-module-execution-rejected
    pub unsafe fn async_module_execution_rejected(
        mut isolate: Ptr<Isolate>,
        module: DirectHandle<Self>,
        mut exception: DirectHandle<Object, Handle<Object>>,
    ) {
        Module::match_state_async_module_execution_rejected_closure(
            module,
            Ptr::to(&mut SourceTextModuleAsyncModuleExecutionRejectedClosure_2 { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleAsyncModuleExecutionRejectedClosure {
                isolate: isolate.p(),
                exception: exception.p(),
            }),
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
    pub isolate: Ptr<Ptr<Isolate>>,
    pub exception: Ptr<DirectHandle<Object, Handle<Object>>>,
}

impl SourceTextModuleAsyncModuleExecutionRejectedClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        evaluating_module: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) {
        // 2. Assert: module.[[Status]] is EVALUATING-ASYNC.
        rt::dcheck!(matches!(Module::status(&evaluating_module), ModuleStatus::EvaluatingAsync));
        // 3. Assert: module.[[AsyncEvaluationOrder]] is an integer.
        rt::dcheck!(SourceTextModule::has_async_evaluation_ordinal(&evaluating_module));
        // 4. Assert: module.[[EvaluationError]] is EMPTY.
        rt::dcheck!(is_the_hole_object(Module::exception(&evaluating_module)));
        // 7. Set module.[[AsyncEvaluationOrder]] to DONE.
        evaluating_module.set_async_evaluation_ordinal(SourceTextModule::ASYNC_EVALUATE_DID_FINISH);
        // 5. Set module.[[EvaluationError]] to ThrowCompletion(error).
        // 6. Set module.[[Status]] to EVALUATED.
        let errored_module = Module::record_error(*self.isolate, evaluating_module, *self.exception);
        // 8. If module.[[TopLevelCapability]] is not EMPTY, then
        if !is_undefined(errored_module.top_level_capability().base) {
            // a. Assert: module.[[CycleRoot]] and module are the same Module
            //    Record.
            // DCHECK_EQ(errored_module->cycle_root(), *errored_module);
            // Even if `exception` itself is catchable, an earlier
            // `JSPromise::reject` in this recursive walk may have triggered
            // termination; drop `top_level_capability` without returning early so
            // step 9 still records `exception` on all `AsyncParentModules`.
            if (*self.isolate).is_catchable_by_javascript((*self.exception).deref_object())
                && !(*self.isolate).is_execution_terminating()
            {
                // b. Perform ! Call(module.[[TopLevelCapability]].[[Reject]],
                //                   undefined, «error»).
                let capability = <DirectHandle<JSPromise>>::with_object(
                    cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(
                        errored_module.top_level_capability(),
                    ),
                    *self.isolate,
                );
                if JSPromise::reject(capability, *self.exception, true).is_null() {
                    errored_module.set_top_level_capability(
                        TaggedUnion::from_tagged_read_only(
                            ReadOnlyRoots::from_isolate(*self.isolate).undefined_value(),
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                errored_module.set_top_level_capability(
                    TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(*self.isolate).undefined_value()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // 9. For each Cyclic Module Record m of module.[[AsyncParentModules]],
        //    do
        let module_count = errored_module.async_parent_module_count();
        for i in 0..module_count {
            // a. Perform AsyncModuleExecutionRejected(m, error).
            let m =
                <DirectHandle<SourceTextModule>>::from_handle(errored_module.get_async_parent_module(*self.isolate, i));
            SourceTextModule::async_module_execution_rejected(*self.isolate, m, *self.exception);
        }
        // 10. Return UNUSED.
    }
}

impl SourceTextModule {
    /// Implementation of spec execute_async_module. Return Nothing if the execution
    /// is been terminated.
    pub unsafe fn execute_async_module(
        isolate: Ptr<Isolate>,
        module: DirectHandle<
            InState2<Self, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
    ) -> Maybe<bool> {
        // 1. Assert: module.[[Status]] is either EVALUATING or EVALUATING-ASYNC.
        check!(
            matches!(module.status(), ModuleStatus::Evaluating)
                || matches!(module.status(), ModuleStatus::EvaluatingAsync),
            c"module->status() == kEvaluating || module->status() == kEvaluatingAsync"
        );
        // 2. Assert: module.[[HasTLA]] is true.
        rt::dcheck!(Self::has_toplevel_await(&module));
        // 3. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = <DirectHandle<JSPromise>>::from_handle(isolate.factory().new_js_promise(DirectHandle::new()));
        let execute_async_module_context = isolate
            .factory()
            .new_builtin_context(DirectHandle::from_handle(isolate.native_context()), Self::CONTEXT_LENGTH as i32);
        execute_async_module_context.set_no_cell(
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
                    DirectHandle::from_handle(
                        isolate.factory().source_text_module_execute_async_module_fulfilled_sfi()
                    ),
                    execute_async_module_context
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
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
                    DirectHandle::from_handle(isolate.factory().source_text_module_execute_async_module_rejected_sfi()),
                    execute_async_module_context
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        // 8. Perform PerformPromiseThen(capability.[[Promise]],
        //                               onFulfilled, onRejected).
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(on_fulfilled),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(on_rejected),
        ];
        if Execution::call_builtin(
            isolate,
            DirectHandle::from_handle(isolate.perform_promise_then()),
            DirectHandle::from_direct_handle_js_promise(capability),
            vector_of_2(args.p()).to_vector(),
        )
        .is_null()
        {
            // This may only fail with a termination exception.
            check!(isolate.is_execution_terminating(), c"isolate->is_execution_terminating()");
            return nothing::<bool>();
        }
        // 9. Perform ! module.ExecuteModule(capability).
        // Note: In V8 we have broken module.execute_module into
        // execute_module for synchronous module execution and
        // inner_execute_async_module for asynchronous execution.
        let ret_ = Self::inner_execute_async_module(isolate, module, capability);
        if ret_.is_null() {
            // The evaluation of async module cannot throw a JavaScript observable
            // exception.
            // DCHECK_IMPLIES(v8_flags.strict_termination_checks, isolate->is_execution_terminating());
            return nothing::<bool>();
        }
        // 10. Return UNUSED.
        just(true)
    }

    /// Implementation of spec execute_module is broken up into
    /// inner_execute_async_module for asynchronous modules and execute_module
    /// for synchronous modules.
    pub unsafe fn inner_execute_async_module(
        isolate: Ptr<Isolate>,
        module: DirectHandle<
            InState2<Self, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
        capability: DirectHandle<JSPromise>,
    ) -> MaybeDirectHandle<Object> {
        // If we have an async module, then it has an associated
        // JSAsyncFunctionObject, which we then evaluate with the passed in promise
        // capability.
        let async_function_object =
            <DirectHandle<JSAsyncFunctionObject>>::with_object(module.async_function_object(), isolate);
        async_function_object.set_promise(capability.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let resume =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().async_module_evaluate_internal(), isolate);
        Execution::try_call(
            isolate,
            DirectHandle::from_direct_handle_js_function(resume),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_async_function_object(async_function_object),
            Vector::new(),
            MessageHandling::KeepPending,
            Ptr::null(),
        )
    }

    pub unsafe fn execute_module(
        isolate: Ptr<Isolate>,
        module: DirectHandle<
            InState2<Self, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
        exception_out: Ptr<MaybeDirectHandle<Object>>,
    ) -> bool {
        // Synchronous modules have an associated JSGeneratorObject.
        let generator = <DirectHandle<JSGeneratorObject>>::with_object(module.generator(), isolate);
        let resume =
            <DirectHandle<JSFunction>>::with_object(isolate.native_context().generator_next_internal(), isolate);
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !Execution::try_call(
            isolate,
            DirectHandle::from_direct_handle_js_function(resume),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_generator_object(generator),
            Vector::new(),
            MessageHandling::KeepPending,
            exception_out,
        )
        .to_handle_direct_handle_ptr(result.p())
        {
            return false;
        }
        // DCHECK(Object::boolean_value(Cast<JSIteratorResult>(*result)->done(), isolate));
        true
    }

    /// Implementation of spec abstract operation inner_module_evaluation. Sets
    /// |body_threw| to true if a module body threw.
    pub unsafe fn inner_module_evaluation(
        mut isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        mut stack: Ptr<ZoneForwardList<Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>>>,
        mut dfs_index: Ptr<u32>,
        mut body_threw: Ptr<bool>,
    ) -> bool {
        // inner_module_evaluation(module, stack, index)
        // The spec returns the module index for proper numbering of dependencies;
        // we pass it by pointer instead and return a bool for success/failure.
        Module::match_state_source_text_module_handle(
            module,
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_3 { isolate: isolate.p() }),
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_4 {
                dfs_index: dfs_index.p(),
                stack: stack.p(),
                isolate: isolate.p(),
                body_threw: body_threw.p(),
            }),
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
    pub unsafe fn call(&self, p1: DirectHandleSourceTextModuleEvaluatingAsync) -> bool {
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
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_3 {
    #[inline]
    pub unsafe fn call(
        &self,
        errored: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> bool {
        //   b. Otherwise return module.[[EvaluationError]].
        (*self.isolate).throw(errored.exception(), Ptr::null(), false);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_4 {
    pub dfs_index: Ptr<Ptr<u32>>,
    /// 10. Append module to stack.
    pub stack: Ptr<Ptr<ZoneForwardList<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>>>,
    pub isolate: Ptr<Ptr<Isolate>>,
    pub body_threw: Ptr<Ptr<bool>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_4 {
    #[inline]
    pub unsafe fn call(
        &self,
        linked_module: Handle_2<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> bool {
        // 4. Assert: module.[[Status]] is LINKED.
        rt::dcheck!(matches!(Module::status(&linked_module), ModuleStatus::Linked));
        // 5. Set module.[[Status]] to EVALUATING.
        let mut evaluating_module =
            Module::transition_status::<{ ModuleStatus::Evaluating as i32 }, _, _>(linked_module);
        // 6. Set module.[[DFSIndex]] to index.
        evaluating_module.set_dfs_index(**self.dfs_index as i32);
        // 7. Set module.[[DFSAncestorIndex]] to index.
        evaluating_module.set_dfs_ancestor_index(**self.dfs_index as i32);
        // 8. Set module.[[PendingAsyncDependencies]] to 0.
        // DCHECK(!evaluating_module->has_pending_async_dependencies());
        // 9. Set index to index + 1.
        *(*self.dfs_index).m() = (**self.dfs_index).wrapping_add(1);
        // 10. Append module to stack.
        (*self.stack).push_front(evaluating_module.p());
        // Check for stack overflow or interrupts after pushing
        // {evaluating_module} onto {stack} so that if STACK_CHECK throws and
        // returns false, {evaluating_module} is already on {stack} and will be
        // transitioned to EvaluatedError by SourceTextModule::evaluate.
        stack_check!(*self.isolate, false);
        let module_requests =
            <DirectHandle<FixedArray>>::with_object(evaluating_module.info().module_requests(), *self.isolate);
        let requested_modules =
            <DirectHandle<FixedArray>>::with_object(evaluating_module.requested_modules(), *self.isolate);
        rt::object!(zone = Zone::construct((*self.isolate).allocator(), c"operator()".p()));
        // There's an evaluation set to perform optimized check if a module is
        // already in evaluation_list. It's necessary to keep evaluation order
        // as it's seen to be spec compliant.
        rt::object!(evaluation_set = UnorderedModuleSet::construct(zone));
        let evaluation_list = ZoneVector::<Handle_2<Module>>::new(zone);
        rt::object!(seen_modules = UnorderedModuleSet::construct(zone));
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                *self.isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle_2::with_object(
                checked_cast::<
                    Module,
                    Object,
                    _,
                    Tagged<Module>,
                    CastTraitsImpl<Module>,
                    CastTraitsModule,
                    (),
                    _,
                    CastTraitsModule,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(requested_modules.get(i)),
                *self.isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Defer) {
                let mut async_evaluation_list = ZoneVector::<Handle_2<SourceTextModule>>::new(zone);
                SourceTextModule::gather_asynchronous_transitive_dependencies(
                    *self.isolate,
                    requested_module,
                    evaluation_set,
                    async_evaluation_list.p(),
                    seen_modules,
                );
                for async_module in rt::values(async_evaluation_list.begin_mut(), async_evaluation_list.end_mut()) {
                    evaluation_list.push_back(Ptr::to(&mut Handle_2::<Module>::from_handle(async_module)));
                }
            } else if evaluation_set.insert_copy(requested_module.p()).second {
                evaluation_list.push_back_copy(requested_module.p());
            }
        }
        // 11. For each ModuleRequest Record required of
        //     module.[[RequestedModules]],
        let mut i: usize = 0;
        let length = evaluation_list.size();
        while i < length {
            // b. If requiredModule.[[Phase]] is evaluation, then
            let requested_module = *evaluation_list.index_mut(i);
            // c. If requiredModule is a Cyclic Module Record, then
            let mut required_source_module = Handle_2::<SourceTextModule>::new();
            if try_cast_module_handle(requested_module, required_source_module.p()) {
                // b. Set index to ? InnerModuleEvaluation(requiredModule, stack,
                //                                         index).
                // (Out of order because inner_module_evaluation is type-driven.)
                if !SourceTextModule::inner_module_evaluation(
                    *self.isolate,
                    required_source_module,
                    *self.stack,
                    *self.dfs_index,
                    *self.body_threw,
                ) {
                    return false;
                }
                // ii. Assert: requiredModule.[[Status]] is EVALUATING if and only
                //     if requiredModule is in stack.
                // i. Assert: requiredModule.[[Status]] is one of EVALUATING,
                //    EVALUATING-ASYNC, or EVALUATED.
                // (EvaluatedError already returned false from
                // inner_module_evaluation above.)
                rt::dcheck!(
                    matches!(Module::status(&required_source_module), ModuleStatus::Evaluating)
                        || matches!(Module::status(&required_source_module), ModuleStatus::EvaluatingAsync)
                        || matches!(Module::status(&required_source_module), ModuleStatus::Evaluated)
                );
                let ok = Module::match_state_inner_module_evaluation_closure(
                    required_source_module,
                    Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_5 {
                        evaluating_module: evaluating_module.p(),
                        isolate: self.isolate,
                    }),
                    Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_2 {
                        isolate: self.isolate,
                        evaluating_module: evaluating_module.p(),
                    }),
                );
                if !ok {
                    return false;
                }
            } else {
                // 1. If module is not a Cyclic Module Record, then
                //    a. Perform ? EvaluateModuleSync(module).
                // (Out of order because inner_module_evaluation is type-driven.)
                if !Module::evaluate_module_sync(*self.isolate, requested_module) {
                    return false;
                }
            }
            i += 1;
        }
        // 12. If module.[[PendingAsyncDependencies]] > 0 or module.[[HasTLA]]
        //     is true, then
        if evaluating_module.has_pending_async_dependencies() || evaluating_module.has_toplevel_await() {
            // a. Assert: module.[[AsyncEvaluation]] is false and was never
            //    previously set to true.
            rt::dcheck!(
                SourceTextModule::async_evaluation_ordinal(&evaluating_module) == SourceTextModule::NOT_ASYNC_EVALUATED
            );
            // b. Set module.[[AsyncEvaluation]] to true.
            // c. NOTE: The order in which module records have their
            //    [[AsyncEvaluation]] fields transition to true is significant.
            evaluating_module.set_async_evaluation_ordinal((*self.isolate).next_module_async_evaluation_ordinal());
            // d. If module.[[PendingAsyncDependencies]] = 0, perform
            //    execute_async_module(module).
            // The execution may have been terminated and can not be resumed, so
            // just raise the exception.
            if !evaluating_module.has_pending_async_dependencies() {
                maybe_return!(
                    SourceTextModule::execute_async_module(
                        *self.isolate,
                        DirectHandle::from_handle_source_text_module_handle_3(evaluating_module)
                    ),
                    false
                );
            }
        } else {
            // 13. Else,
            // a. Perform ? module.ExecuteModule().
            let mut exception = MaybeDirectHandle::<Object>::new();
            if !SourceTextModule::execute_module(
                *self.isolate,
                DirectHandle::from_handle_source_text_module_handle_3(evaluating_module),
                exception.p(),
            ) {
                if !(*self.isolate).is_execution_terminating() {
                    *(*self.body_threw).m() = true;
                    (*self.isolate).throw(exception.to_handle_checked_2().deref_object(), Ptr::null(), false);
                }
                return false;
            }
        }
        SourceTextModule::transition_component_after_evaluation(
            DirectHandle::from_handle(evaluating_module),
            *self.stack,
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
    pub evaluating_module: Ptr<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_5 {
    #[inline]
    pub unsafe fn call(
        &self,
        evaluating_req: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) -> bool {
        // iii. If requiredModule.[[Status]] is EVALUATING, then
        //   1. Set module.[[DFSAncestorIndex]] to
        //      min(module.[[DFSAncestorIndex]],
        //          requiredModule.[[DFSAncestorIndex]]).
        self.evaluating_module.update_dfs_ancestor_index_2(evaluating_req);
        // v. If requiredModule.[[AsyncEvaluation]] is true, then
        if evaluating_req.has_async_evaluation_ordinal() {
            // 1. Set module.[[PendingAsyncDependencies]] to
            //    module.[[PendingAsyncDependencies]] + 1.
            self.evaluating_module.increment_pending_async_dependencies();
            // 2. Append module to
            //    requiredModule.[[AsyncParentModules]].
            SourceTextModule::add_async_parent_module(
                *self.isolate,
                DirectHandle::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
                    evaluating_req,
                ),
                DirectHandle::from_handle(*self.evaluating_module),
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: Ptr<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        finished_req: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
        >,
    ) -> bool {
        // iv. Else,
        //   1. Assert: requiredModule.[[CycleRoot]] is not empty.
        rt::dcheck!(!is_the_hole_tagged(SourceTextModule::cycle_root(&finished_req).base));
        //   2. Set requiredModule to requiredModule.[[CycleRoot]].
        let cycle_root =
            <DirectHandle<SourceTextModule>>::from_handle(finished_req.get_cycle_root_with_isolate(*self.isolate));
        //   3. Assert: requiredModule.[[Status]] is either
        //      EVALUATING-ASYNC or EVALUATED.
        rt::dcheck!(
            matches!(Module::status(&cycle_root), ModuleStatus::EvaluatingAsync)
                || matches!(Module::status(&cycle_root), ModuleStatus::Evaluated)
                || matches!(Module::status(&cycle_root), ModuleStatus::EvaluatedError)
        );
        Module::match_state_source_text_module_direct_handle_inner_module_evaluation_closure(
            cycle_root,
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_6 {
                evaluating_module: self.evaluating_module,
                isolate: self.isolate,
            }),
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_8 { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleInnerModuleEvaluationClosure_7 { isolate: self.isolate }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_6 {
    /// 1. Set module.[[PendingAsyncDependencies]] to
    ///    module.[[PendingAsyncDependencies]] + 1.
    pub evaluating_module: Ptr<Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>,
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_6 {
    #[inline]
    pub unsafe fn call(
        &self,
        async_root: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> bool {
        // v. If requiredModule.[[AsyncEvaluation]] is true,
        //    then
        rt::dcheck!(SourceTextModule::has_async_evaluation_ordinal(&async_root));
        // 1. Set module.[[PendingAsyncDependencies]] to
        //    module.[[PendingAsyncDependencies]] + 1.
        self.evaluating_module.increment_pending_async_dependencies();
        // 2. Append module to
        //    requiredModule.[[AsyncParentModules]].
        SourceTextModule::add_async_parent_module(
            *self.isolate,
            DirectHandle::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(async_root),
            DirectHandle::from_handle(*self.evaluating_module),
        );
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
    // DCHECK(!evaluated_root->has_async_evaluation_ordinal());
    pub unsafe fn call(
        &self,
        evaluated_root: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
    ) -> bool {
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleInnerModuleEvaluationClosure_7 {
    /// 4. If requiredModule.[[EvaluationError]] is not
    ///    EMPTY, return ? module.[[EvaluationError]].
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl SourceTextModuleInnerModuleEvaluationClosure_7 {
    #[inline]
    pub unsafe fn call(
        &self,
        errored_root: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> bool {
        // 4. If requiredModule.[[EvaluationError]] is not
        //    EMPTY, return ? module.[[EvaluationError]].
        (*self.isolate).throw(errored_root.exception(), Ptr::null(), false);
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
            Ptr::to(&mut SourceTextModuleIsModuleSCCEvaluatedClosure_2 { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleIsModuleSCCEvaluatedClosure { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleIsModuleSCCEvaluatedClosure_3 { _empty: 0 }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure_2 {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        p1: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluating as i32 }>,
        >,
    ) -> bool {
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
        >,
    ) -> bool {
        let cycle_root = m.get_cycle_root();
        matches!(cycle_root.status(), ModuleStatus::Evaluated)
            || matches!(cycle_root.status(), ModuleStatus::EvaluatedError)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleIsModuleSCCEvaluatedClosure_3 {
    pub _empty: u8,
}

impl SourceTextModuleIsModuleSCCEvaluatedClosure_3 {
    #[inline]
    pub unsafe fn call(
        &self,
        p1: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> bool {
        true
    }
}

impl SourceTextModule {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GatherAsynchronousTransitiveDependencies
    pub unsafe fn gather_asynchronous_transitive_dependencies(
        isolate: Ptr<Isolate>,
        module: Handle_2<Module>,
        evaluation_set: Ptr<UnorderedModuleSet>,
        evaluation_list: Ptr<ZoneVector<Handle_2<Self>>>,
        seen_set: Ptr<UnorderedModuleSet>,
    ) {
        if !seen_set.insert_copy(module.p()).second {
            return;
        }
        if !is_source_text_module_heap_object(module.deref().base) {
            return;
        }
        let source_text_module = cast::<Self, Module, _, Handle_2<Self>>(module);
        if matches!(source_text_module.status(), ModuleStatus::Evaluating)
            || Self::is_module_scc_evaluated(DirectHandle::from_handle(source_text_module))
        {
            return;
        }
        if source_text_module.has_toplevel_await() {
            if evaluation_set.insert(Ptr::to(&mut Handle_2::<Module>::from_handle(source_text_module))).second {
                evaluation_list.push_back_copy(source_text_module.p());
            }
            return;
        }
        let module_requests =
            <DirectHandle<FixedArray>>::with_object(source_text_module.info().module_requests(), isolate);
        let requested_modules =
            <DirectHandle<FixedArray>>::with_object(source_text_module.requested_modules(), isolate);
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                isolate,
            );
            // Only process evaluation phase modules (skip source phase)
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle_2::with_object(
                checked_cast::<
                    Module,
                    Object,
                    _,
                    Tagged<Module>,
                    CastTraitsImpl<Module>,
                    CastTraitsModule,
                    (),
                    _,
                    CastTraitsModule,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(requested_modules.get(i)),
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
        mut isolate: Ptr<Isolate>,
        module: Handle_2<Module>,
        mut seen: Ptr<UnorderedModuleSet>,
    ) -> bool {
        if !seen.insert_copy(module.p()).second {
            return true;
        }
        if !is_source_text_module_heap_object(module.deref().base) {
            return Module::match_state_ready_for_sync_execution_closure_module(
                module,
                Ptr::to(&mut SourceTextModuleReadyForSyncExecutionClosure_3 { _empty: 0 }),
                Ptr::to(&mut SourceTextModuleReadyForSyncExecutionClosure_4 { _empty: 0 }),
            );
        }
        let source_text_module = cast::<Self, Module, _, Handle_2<Self>>(module);
        if Self::is_module_scc_evaluated(DirectHandle::from_handle(source_text_module)) {
            return true;
        }
        Module::match_state_ready_for_sync_execution_closure_source_text_module(
            source_text_module,
            Ptr::to(&mut SourceTextModuleReadyForSyncExecutionClosure { _empty: 0 }),
            Ptr::to(&mut SourceTextModuleReadyForSyncExecutionClosure_2 { isolate: isolate.p(), seen: seen.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_3 {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure_3 {
    #[inline]
    pub unsafe fn call(&self, p1: DirectHandleModule) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_4 {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure_4 {
    #[inline]
    pub unsafe fn call(&self, p1: DirectHandle<InState<Module, { ModuleStatus::Evaluating as i32 }>>) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure {
    pub _empty: u8,
}

impl SourceTextModuleReadyForSyncExecutionClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        p1: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
    ) -> bool {
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceTextModuleReadyForSyncExecutionClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub seen: Ptr<Ptr<UnorderedModuleSet>>,
}

impl SourceTextModuleReadyForSyncExecutionClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>,
        >,
    ) -> bool {
        if m.has_toplevel_await() {
            return false;
        }
        let module_requests = <DirectHandle<FixedArray>>::with_object(m.info().module_requests(), *self.isolate);
        let requested_modules = <DirectHandle<FixedArray>>::with_object(m.requested_modules(), *self.isolate);
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let module_request = <DirectHandle<ModuleRequest>>::with_object(
                cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(module_requests.get(i)),
                *self.isolate,
            );
            if matches!(module_request.phase(), ModuleImportPhase::Source) {
                continue;
            }
            let requested_module = Handle_2::with_object(
                cast::<Module, Object, _, Tagged<Module>>(requested_modules.get(i)),
                *self.isolate,
            );
            if !SourceTextModule::ready_for_sync_execution(*self.isolate, requested_module, *self.seen) {
                return false;
            }
        }
        true
    }
}

impl SourceTextModule {
    pub unsafe fn reset(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) {
        let factory = isolate.factory();
        rt::dcheck!(is_the_hole_tagged(Self::import_meta(&module, ACQUIRE_LOAD).base));
        let regular_exports = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            *Ptr::to(&mut module.regular_exports().length()).value_move(),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let regular_imports = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            *Ptr::to(&mut module.regular_imports().length()).value_move(),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let requested_modules = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            *Ptr::to(&mut module.requested_modules().length()).value_move(),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw_module = <Tagged<Self>>::from_tagged(module.deref());
        if matches!(raw_module.status(), ModuleStatus::Linking) {
            raw_module.set_code(TaggedUnion::from_tagged(cast::<JSFunction, Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>, _, Tagged<JSFunction>>(raw_module.code()).shared()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        raw_module.set_regular_exports(regular_exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw_module.set_regular_imports(regular_imports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw_module.set_requested_modules(requested_modules.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        raw_module.set_dfs_index(-1);
        raw_module.set_dfs_ancestor_index(-1);
    }

    pub unsafe fn get_stalled_top_level_await_messages(
        &self,
        ret: Ptr<pair<DirectHandleVector<Self>, DirectHandleVector<JSMessageObject>>>,
        mut isolate: Ptr<Isolate>,
    ) {
        rt::object!(zone = Zone::construct(isolate.allocator(), c"GetStalledTopLevelAwaitMessages".p()));
        rt::object!(visited = UnorderedModuleSet::construct(zone));
        rt::scoped!(DirectHandleVector<Self>, stalled_modules = <DirectHandleVector<Self>>::new(isolate));
        rt::scoped!(
            DirectHandleVector<JSMessageObject>,
            messages = <DirectHandleVector<JSMessageObject>>::new(isolate)
        );
        self.inner_get_stalled_top_level_await_module(isolate, visited, stalled_modules.p());
        let stalled_modules_size = stalled_modules.size();
        if stalled_modules_size == 0 {
            *ret.m() = pair::with_u1_6(stalled_modules.p(), messages.p());
            return;
        }
        messages.reserve(stalled_modules_size);
        let begin = stalled_modules.begin();
        let end = stalled_modules.end();
        while !begin.eq(end.p()) {
            let found = *begin.deref();
            Module::match_state(
                found,
                Ptr::to(&mut GetStalledTopLevelAwaitMessagesClosure { isolate: isolate.p(), messages: messages.p() }),
            );
            begin.inc();
        }
        *ret.m() = pair::with_u1_6(stalled_modules.p(), messages.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetStalledTopLevelAwaitMessagesClosure {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub messages: Ptr<DirectHandleVector<JSMessageObject>>,
}

impl GetStalledTopLevelAwaitMessagesClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        stalled: DirectHandle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) {
        let code = <DirectHandle<JSGeneratorObject>>::with_object(stalled.generator(), *self.isolate);
        let shared = Handle_2::with_object(stalled.get_shared_function_info(), *self.isolate);
        let script =
            Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(shared.script().base), *self.isolate);
        rt::local!(
            location = MessageLocation::construct_with_script_and_shared(
                cast::<Script, Object, _, _>(script),
                shared,
                code.code_offset()
            )
        );
        let message = <DirectHandle<JSMessageObject>>::from_handle(MessageHandler::make_message_object(
            *self.isolate,
            MessageTemplate::TopLevelAwaitStalled,
            location,
            DirectHandle::new(),
            DirectHandle::null(),
        ));
        self.messages.push_back(message);
    }
}

impl SourceTextModule {
    pub unsafe fn inner_get_stalled_top_level_await_module(
        &self,
        isolate: Ptr<Isolate>,
        visited: Ptr<UnorderedModuleSet>,
        result: Ptr<DirectHandleVector<Self>>,
    ) {
        // A module that is async-evaluating but not waiting for any dependency is
        // waiting on its own top-level await: it is what we are looking for.
        if matches!(self.status(), ModuleStatus::EvaluatingAsync) && !self.has_pending_async_dependencies() {
            rt::dcheck!(self.has_async_evaluation_ordinal());
            if cast::<
                JSGeneratorObject,
                Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>,
                _,
                Tagged<JSGeneratorObject>,
            >(self.code())
            .is_suspended()
            {
                result.push_back(direct_handle_tagged::<Self, _, Handle_2<Self>>(Tagged::from_ptr(self.p()), isolate));
            }
            return;
        }
        // The module isn't what we are looking for, continue looking in the graph.
        let requests = self.info().module_requests();
        let requested = self.requested_modules();
        let length = *Ptr::to(&mut requested.ulength()).value_move();
        for i in 0..length {
            let request = cast::<ModuleRequest, Object, _, Tagged<ModuleRequest>>(requests.get(i));
            if !matches!(request.phase(), ModuleImportPhase::Evaluation) {
                continue;
            }
            let requested_module = cast::<Module, Object, _, Tagged<Module>>(requested.get(i));
            if is_source_text_module_heap_object(requested_module.base)
                && visited.insert(Ptr::to(&mut handle::<_, Handle_2<Module>>(requested_module, isolate))).second
            {
                let source_text_module = cast::<Self, Module, _, Tagged<Self>>(requested_module);
                source_text_module.inner_get_stalled_top_level_await_module(isolate, visited, result);
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/source_text_module.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
