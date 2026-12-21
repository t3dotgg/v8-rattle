// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/module-inl.h, src/objects/module.cc, src/objects/module.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::include::v8_promise::{PromiseRejectEvent, PromiseState};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::sort_with_comp_ptr_2;
use crate::lib::optional::OptionalSuppressDebug;
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::{UnorderedSetModuleHandleEqual, UnorderedSetSourceTextModule};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::common::globals::{AllocationType, MinimumCapacity, ShouldThrow, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, maybe_return, return_failure, stack_check, throw_new_error};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleModule, DirectHandleSourceTextModuleEvaluatingAsync, DirectHandleSyntheticModule, Handle,
    Handle_2, direct_handle_tagged, handle, unchecked_cast, unchecked_cast_direct_handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::objects;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    AllowFromModule, CastTraitsImpl, cast, cast_ptr, checked_cast_handle, checked_cast_union_2, is_2, is_heap_object,
    try_cast_direct_handle_2, try_cast_in_state, try_cast_module_handle, try_cast_module_in_state, try_cast_object,
    try_cast_tagged,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::debug_objects::ExecutionMode;
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_SIZE, HashTable, ObjectHashTable, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{
    HeapObject, is_js_deferred_module_namespace_heap_object, is_js_module_namespace, is_js_promise_heap_object,
    is_js_receiver, is_source_text_module, is_source_text_module_heap_object, is_symbol, is_symbol_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsModule, CastTraitsSourceTextModule, ComparisonResult, Object, PropertyNormalizationMode,
    WriteBarrierMode, get_should_throw,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_tdz_hole_object, is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, DONT_DELETE, PropertyAttributes, PropertyCellType, PropertyDetails, PropertyKind,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{
    GetStalledTopLevelAwaitMessagesClosure, ModuleRequest, ResolveSet, SourceTextModule,
    SourceTextModuleAsyncModuleExecutionFulfilledClosure, SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
    SourceTextModuleAsyncModuleExecutionFulfilledClosure_3, SourceTextModuleAsyncModuleExecutionFulfilledClosure_4,
    SourceTextModuleAsyncModuleExecutionRejectedClosure, SourceTextModuleAsyncModuleExecutionRejectedClosure_2,
    SourceTextModuleEvaluateClosure, SourceTextModuleEvaluateClosure_2, SourceTextModuleFinishInstantiateClosure,
    SourceTextModuleFinishInstantiateClosure_2, SourceTextModuleGatherAvailableAncestorsClosure,
    SourceTextModuleGatherAvailableAncestorsClosure_2, SourceTextModuleInfo,
    SourceTextModuleInnerModuleEvaluationClosure, SourceTextModuleInnerModuleEvaluationClosure_2,
    SourceTextModuleInnerModuleEvaluationClosure_3, SourceTextModuleInnerModuleEvaluationClosure_4,
    SourceTextModuleInnerModuleEvaluationClosure_5, SourceTextModuleInnerModuleEvaluationClosure_6,
    SourceTextModuleInnerModuleEvaluationClosure_7, SourceTextModuleInnerModuleEvaluationClosure_8,
    SourceTextModuleIsModuleSCCEvaluatedClosure, SourceTextModuleIsModuleSCCEvaluatedClosure_2,
    SourceTextModuleIsModuleSCCEvaluatedClosure_3, SourceTextModuleReadyForSyncExecutionClosure,
    SourceTextModuleReadyForSyncExecutionClosure_2, SourceTextModuleReadyForSyncExecutionClosure_3,
    SourceTextModuleReadyForSyncExecutionClosure_4,
};
use crate::src::objects::string::String;
use crate::src::objects::struct_::Struct;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSourceTextModulePreLinking, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneUnorderedSetSourceTextModule, ZoneVector};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_object, v8_script};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::MaybeLocal;
#[cfg(feature = "dchecks")]
use crate::{src::objects::lookup::LookupIteratorState};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub base: HeapObject,
    pub exports: TaggedMember<ObjectHashTable>,
    pub hash: TaggedMember<Smi>,
    pub status: TaggedMember<Smi>,
    pub module_namespace: TaggedMember<Union<Cell, Undefined>>,
    pub deferred_module_namespace: TaggedMember<Union<Cell, Undefined>>,
    pub exception: TaggedMember<Object>,
    pub top_level_capability: TaggedMember<Union<JSPromise, Undefined>>,
}

rt::derives!(Module, base: HeapObject);

/// A module only ever moves forward through these states (see
/// IsValidTransition, transition_status, and record_error):
///
///   Unlinked -> PreLinking -> Linking -> Linked -> Evaluating
///
///   PreLinking -> Linked            (synthetic modules skip Linking)
///   PreLinking -> Unlinked          (failed link resets the graph)
///   Linking    -> Unlinked          (failed link resets the graph)
///
///   Evaluating -> EvaluatingAsync -> Evaluated
///   Evaluating -> Evaluated
///   Evaluating -> EvaluatedError
///   EvaluatingAsync -> EvaluatedError
///
/// Evaluating means the module is on the DFS stack of an in-progress
/// evaluate() call. EvaluatedError is the spec's EVALUATED with a non-empty
/// [[EvaluationError]]: {exception} holds the error, or null if a termination
/// exception aborted evaluation. When evaluate() fails, every module on its
/// DFS stack becomes EvaluatedError.
///
/// {top_level_capability} is the promise returned by evaluate(). evaluate()
/// redirects to the cycle root of an already evaluated strongly connected
/// component, so the capability lives on cycle roots (and on synthetic
/// modules) and mirrors their status: pending while Evaluating or
/// EvaluatingAsync, fulfilled when Evaluated, and rejected with {exception}
/// when EvaluatedError (dropped to undefined if termination prevented
/// rejecting it, in which case a later evaluate() materializes a fresh
/// capability rejected with null). These are steady-state invariants:
/// JSPromise resolution runs embedder hooks before the promise changes state,
/// so they are asserted where the capability is used, not in the heap
/// verifier.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleStatus {
    /// Order matters!
    Unlinked,
    PreLinking,
    Linking,
    Linked,
    Evaluating,
    EvaluatingAsync,
    Evaluated,
    EvaluatedError,
}

impl ModuleStatus {
    pub const FIRST: Self = Self::Unlinked;

    pub const LAST: Self = Self::EvaluatedError;
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UserResolveCallbacks {
    pub module_callback_bytes: [u8; 8],
    pub source_callback_bytes: [u8; 8],
    pub module_callback_by_index_bytes: [u8; 8],
    pub source_callback_by_index_bytes: [u8; 8],
}

#[cfg(not(feature = "libv8.so"))]
impl UserResolveCallbacks {
    #[inline(always)]
    pub unsafe fn module_callback(
        &self,
    ) -> Ptr<Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_script::Module>>> {
        Ptr::new(
            &raw const self.module_callback_bytes
                as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_script::Module>>,
        )
    }

    #[inline(always)]
    pub unsafe fn source_callback(
        &self,
    ) -> Ptr<Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_object::Object>>> {
        Ptr::new(
            &raw const self.source_callback_bytes
                as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_object::Object>>,
        )
    }

    #[inline(always)]
    pub unsafe fn module_callback_by_index(
        &self,
    ) -> Ptr<Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_script::Module>>> {
        Ptr::new(
            &raw const self.module_callback_by_index_bytes
                as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_script::Module>>,
        )
    }

    #[inline(always)]
    pub unsafe fn source_callback_by_index(
        &self,
    ) -> Ptr<Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_object::Object>>> {
        Ptr::new(
            &raw const self.source_callback_by_index_bytes
                as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_object::Object>>,
        )
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloaded<Ts0, Ts1> {
    pub isolate_bytes: [u8; 8],
    pub _of: PhantomData<(Ts0, Ts1)>,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedPrepareInstantiateClosure {
    pub isolate_bytes: [u8; 8],
    pub context_bytes: [u8; 8],
    pub callbacks_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedFinishInstantiateClosure {
    pub isolate_bytes: [u8; 8],
    pub stack_bytes: [u8; 8],
    pub dfs_index_bytes: [u8; 8],
    pub zone_bytes: [u8; 8],
    pub depth_bytes: [u8; 8],
    pub max_depth_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedEvaluateClosureEvaluateClosure {
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure {
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub isolate_bytes__: [u8; 8],
    pub debug_event_bytes: [u8; 8],
    pub isolate_bytes___: [u8; 8],
    pub debug_event_bytes_: [u8; 8],
    pub body_threw_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedEvaluateClosure {
    pub capability_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedAsyncModuleExecutionRejectedClosure {
    pub isolate_bytes: [u8; 8],
    pub exception_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure {
    pub isolate_bytes: [u8; 8],
    pub dfs_index_bytes: [u8; 8],
    pub stack_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub body_threw_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedInnerModuleEvaluationClosure {
    pub evaluating_module_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub evaluating_module_bytes_: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2 {
    pub evaluating_module_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedIsModuleSCCEvaluatedClosure {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedReadyForSyncExecutionClosure_2 {
    pub _empty: u8,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedReadyForSyncExecutionClosure {
    pub isolate_bytes: [u8; 8],
    pub seen_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure {
    pub isolate_bytes: [u8; 8],
    pub messages_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedFinishInstantiateClosure_2 {
    pub module_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloadedGatherAvailableAncestorsClosure {
    pub exec_list_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub worklist_bytes: [u8; 8],
}

rt::derives!(ModuleOverloaded<ModuleResetGraphClosure_2, ModuleResetGraphClosure> as ModuleResetGraphClosure);

rt::derives!(ModuleOverloadedPrepareInstantiateClosure as ModulePrepareInstantiateClosure_2);

rt::derives!(ModuleOverloadedFinishInstantiateClosure as ModuleFinishInstantiateClosure_2);

rt::derives!(ModuleOverloadedEvaluateClosureEvaluateClosure as ModuleEvaluateClosure);

rt::derives!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure as ModuleEvaluateClosure_3);

rt::derives!(ModuleOverloadedEvaluateClosure as SourceTextModuleEvaluateClosure);

rt::derives!(ModuleOverloaded<SourceTextModuleAsyncModuleExecutionFulfilledClosure_3, SourceTextModuleAsyncModuleExecutionFulfilledClosure> as SourceTextModuleAsyncModuleExecutionFulfilledClosure);

rt::derives!(ModuleOverloaded<SourceTextModuleAsyncModuleExecutionFulfilledClosure_4, SourceTextModuleAsyncModuleExecutionFulfilledClosure_2> as SourceTextModuleAsyncModuleExecutionFulfilledClosure_2);

rt::derives!(
    ModuleOverloadedAsyncModuleExecutionRejectedClosure as SourceTextModuleAsyncModuleExecutionRejectedClosure
);

rt::derives!(
    ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure
        as SourceTextModuleInnerModuleEvaluationClosure_3
);

rt::derives!(ModuleOverloadedInnerModuleEvaluationClosure as SourceTextModuleInnerModuleEvaluationClosure_5);

rt::derives!(
    ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2
        as SourceTextModuleInnerModuleEvaluationClosure_6
);

rt::derives!(ModuleOverloadedIsModuleSCCEvaluatedClosure as SourceTextModuleIsModuleSCCEvaluatedClosure_2);

rt::derives!(ModuleOverloadedReadyForSyncExecutionClosure_2 as SourceTextModuleReadyForSyncExecutionClosure_3);

rt::derives!(ModuleOverloadedReadyForSyncExecutionClosure as SourceTextModuleReadyForSyncExecutionClosure_2);

rt::derives!(ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure as GetStalledTopLevelAwaitMessagesClosure);

rt::derives!(ModuleOverloadedFinishInstantiateClosure_2 as SourceTextModuleFinishInstantiateClosure);

rt::derives!(ModuleOverloadedGatherAvailableAncestorsClosure as SourceTextModuleGatherAvailableAncestorsClosure);

impl ModuleStatus {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::FIRST as i32 || number > Self::LAST as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Module {
    #[inline]
    pub unsafe fn is_state_in<const ALLOWED0: i32>(s: ModuleStatus) -> bool { s as i32 == ALLOWED0 }

    #[inline]
    pub unsafe fn is_state_in_2<const ALLOWED0: i32, const ALLOWED1: i32, const ALLOWED2: i32>(
        s: ModuleStatus,
    ) -> bool {
        s as i32 == ALLOWED0
            || (s as i32 == ALLOWED1
                || (s as i32 == ALLOWED2
                    || (matches!(s, ModuleStatus::EvaluatingAsync)
                        || (matches!(s, ModuleStatus::Evaluated) || matches!(s, ModuleStatus::EvaluatedError)))))
    }

    /// Checked state transitions; the allowed edges are statically verified
    /// against IsValidTransition.
    #[inline]
    pub unsafe fn transition_status_synthetic_module<const TO: i32, const STATES0: i32>(
        module: DirectHandle<InState<SyntheticModule, STATES0>>,
    ) -> DirectHandle<InState<SyntheticModule, TO>> {
        rt::check!(
            (module.arrow().arrow().arrow().cast::<Self>().status()) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        module.arrow().arrow().arrow().cast::<Self>().set_status_internal(ModuleStatus::from_raw(TO));
        unchecked_cast_direct_handle(module)
    }

    #[inline]
    pub unsafe fn transition_status<const TO: i32, ModuleT: Copy, const STATES0: i32>(
        module: Handle_2<InState<ModuleT, STATES0>>,
    ) -> Handle_2<InState<ModuleT, TO>> {
        rt::check!(
            (module.arrow().arrow().cast::<Self>().status()) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        module.arrow().arrow().cast::<Self>().set_status_internal(ModuleStatus::from_raw(TO));
        unchecked_cast(module)
    }

    /// Transitions from Evaluating or EvaluatingAsync to EvaluatedError.
    /// Records [error] as {exception} (null for a termination exception) and, for
    /// source text modules, drops the generator and ends async evaluation.
    #[inline]
    pub unsafe fn record_error<ModuleT: Copy, const STATES0: i32>(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState<ModuleT, STATES0>>,
        error: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<InState<ModuleT, { ModuleStatus::EvaluatedError as i32 }>> {
        rt::check!(
            (module.arrow().arrow().arrow().cast::<Self>().status()) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        module.arrow().arrow().arrow().cast::<Self>().record_error_internal(isolate, error.deref_object());
        unchecked_cast_direct_handle(module)
    }

    #[inline]
    pub unsafe fn is_state_in_linking(s: ModuleStatus) -> bool {
        matches!(s, ModuleStatus::PreLinking) || matches!(s, ModuleStatus::Linking)
    }
}

impl UserResolveCallbacks {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            module_callback_bytes: [0; 8],
            source_callback_bytes: [0; 8],
            module_callback_by_index_bytes: [0; 8],
            source_callback_by_index_bytes: [0; 8],
        };
        *this.module_callback().m() = None;
        *this.source_callback().m() = None;
        *this.module_callback_by_index().m() = None;
        *this.source_callback_by_index().m() = None;
        this
    }
}

impl Module {
    #[inline]
    pub unsafe fn transition_status_module(
        module: DirectHandle<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) -> DirectHandle<InState<Self, { ModuleStatus::Unlinked as i32 }>> {
        rt::check!(
            matches!(module.status(), ModuleStatus::PreLinking) || matches!(module.status(), ModuleStatus::Linking),
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        module.set_status_internal(ModuleStatus::Unlinked);
        unchecked_cast_direct_handle(module)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState<ModuleT, const STATES0: i32> {
    pub base: ModuleT,
}

rt::derives!([ModuleT: Copy, const STATES0: i32] InState<ModuleT, STATES0>, base: ModuleT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState3<ModuleT, const STATES0: i32, const STATES1: i32, const STATES2: i32> {
    pub base: ModuleT,
}

rt::derives!([ModuleT: Copy, const STATES0: i32, const STATES1: i32, const STATES2: i32] InState3<ModuleT, STATES0, STATES1, STATES2>, base: ModuleT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InStateLinked<const STATES0: i32> {
    pub base: Module,
}

rt::derives!([const STATES0: i32] InStateLinked<STATES0>, base: Module);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState2<ModuleT, const STATES0: i32, const STATES1: i32> {
    pub base: ModuleT,
}

rt::derives!([ModuleT: Copy, const STATES0: i32, const STATES1: i32] InState2<ModuleT, STATES0, STATES1>, base: ModuleT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState_2<ModuleT, const STATES0: i32, const STATES1: i32, const STATES2: i32> {
    pub base: ModuleT,
}

rt::derives!([ModuleT: Copy, const STATES0: i32, const STATES1: i32, const STATES2: i32] InState_2<ModuleT, STATES0, STATES1, STATES2>, base: ModuleT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInState<To> {
    pub _empty: u8,
    pub _of: PhantomData<To>,
}

pub type CastTraitsSourceTextModuleLinking = CastTraitsInState<
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >,
>;

pub type CastTraitsSourceTextModulePreLinking = CastTraitsInState<
    InState_2<
        SourceTextModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

pub type CastTraitsSyntheticModule = CastTraitsInState<
    InState_2<
        SyntheticModule,
        { ModuleStatus::PreLinking as i32 },
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
    >,
>;

impl<const N: i32> CastTraitsInState<InState<SourceTextModule, N>> {
    #[inline]
    pub unsafe fn allow_from(value: Tagged<InState<Module, N>>) -> bool {
        if !Module::is_state_in::<N>(value.status()) {
            return false;
        }
        is_2::<SourceTextModule, _, _, CastTraitsSourceTextModule, _>(value)
    }
}

impl<const N: i32, const M: i32, const K: i32> CastTraitsInState<InState_2<SourceTextModule, N, M, K>> {
    #[inline]
    pub unsafe fn allow_from(value: Tagged<SourceTextModule>) -> bool {
        if !Module::is_state_in_2::<N, M, K>(value.status()) {
            return false;
        }
        true
    }
}

impl
    CastTraitsInState<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>
{
    #[inline]
    pub unsafe fn allow_from(
        value: Tagged<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) -> bool {
        if !Module::is_state_in_linking(value.status()) {
            return false;
        }
        is_2::<SourceTextModule, _, _, CastTraitsSourceTextModule, _>(value)
    }

    #[inline]
    pub unsafe fn allow_from_source_text_module(value: TaggedSourceTextModulePreLinking) -> bool {
        if !Module::is_state_in_linking(Module::status(&value)) {
            return false;
        }
        true
    }
}

impl CastTraitsSyntheticModule {
    #[inline]
    pub unsafe fn allow_from(value: Tagged<Module>) -> bool {
        if !Module::is_state_in_2::<
            { ModuleStatus::PreLinking as i32 },
            { ModuleStatus::Linking as i32 },
            { ModuleStatus::Linked as i32 },
        >(value.status())
        {
            return false;
        }
        is_2::<SyntheticModule, _, _, objects::CastTraitsSyntheticModule, _>(value)
    }
}

impl<const N: i32> AllowFromModule<InState<Module, N>> for CastTraitsInState<InState<SourceTextModule, N>> {
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<InState<Module, N>>) -> bool {
        CastTraitsInState::<InState<SourceTextModule, N>>::allow_from(value)
    }
}

impl<const N: i32, const M: i32, const K: i32> AllowFromModule<SourceTextModule>
    for CastTraitsInState<InState_2<SourceTextModule, N, M, K>>
{
    #[inline(always)]
    unsafe fn allow_from(value: Tagged<SourceTextModule>) -> bool {
        CastTraitsInState::<InState_2<SourceTextModule, N, M, K>>::allow_from(value)
    }
}

rt::forward!(CastTraitsInState<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> as AllowFromModule<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>: allow_from(value: Tagged<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>) -> bool = Self::allow_from);
rt::forward!(CastTraitsInState<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> as AllowFromModule<InState_2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }, { ModuleStatus::Linked as i32 }>>: allow_from(value: TaggedSourceTextModulePreLinking) -> bool = Self::allow_from_source_text_module);
rt::forward!(CastTraitsSyntheticModule as AllowFromModule<Module>: allow_from(value: Tagged<Module>) -> bool = Self::allow_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSModuleNamespace {
    pub base: JSSpecialObject,
    pub module: TaggedMember<Module>,
}

rt::derives!(JSModuleNamespace, base: JSSpecialObject);

/// In-object fields. These indices represent both the in-object field index,
/// as well as the descriptor index.
pub type JSModuleNamespaceEnum = u32;
impl JSModuleNamespace {
    pub const TO_STRING_TAG_INDEX: JSModuleNamespaceEnum = 0;
    pub const IN_OBJECT_FIELD_COUNT: JSModuleNamespaceEnum = 1;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE: i32 = Self::HEADER_SIZE + TAGGED_SIZE * Self::IN_OBJECT_FIELD_COUNT as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDeferredModuleNamespace {
    pub base: JSModuleNamespace,
}

rt::derives!(JSDeferredModuleNamespace, base: JSModuleNamespace);

impl JSDeferredModuleNamespace {
    pub const SIZE: i32 =
        (size_of::<Self>() as i32).wrapping_add(TAGGED_SIZE * JSModuleNamespace::IN_OBJECT_FIELD_COUNT as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrModule {
    pub base: Struct,
    pub resource_name: TaggedMember<Object>,
    pub host_defined_options: TaggedMember<FixedArray>,
}

rt::derives!(ScriptOrModule, base: Struct);

impl ScriptOrModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn resource_name(&self) -> TaggedObject { self.resource_name.load_object() }

    #[inline]
    pub unsafe fn host_defined_options(&self) -> Tagged<FixedArray> { self.host_defined_options.load() }
}

impl SourceTextModule {
    /// Whether or not this module contains a toplevel await. Set during module
    /// creation and does not change afterwards.
    #[inline]
    pub unsafe fn has_toplevel_await(&self) -> bool {
        self.flags().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_toplevel_await(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn async_evaluation_ordinal(&self) -> u32 {
        self.flags().get::<u32, 1, 30, { BitField::<u32, 1, 30, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_1 }, 0>()
    }

    #[inline]
    pub unsafe fn set_async_evaluation_ordinal(&self, value: u32) {
        self.set_flags(self.flags().with::<u32, 1, 30, { BitField::<u32, 1, 30, u32>::MASK_U32 }, { BitField::<u32, 1, 30, u32>::MAX }, { BIT_FIELD_SHIFT_1 }, 0, 0>(value));
    }
}

impl ModuleRequest {
    #[inline]
    pub unsafe fn position(&self) -> u32 { self.flags().position() }

    #[inline]
    pub unsafe fn phase(&self) -> ModuleImportPhase {
        let value = self.flags().phase();
        rt::dcheck!(matches!(
            value,
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation | ModuleImportPhase::Source
        ));
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHash {
    pub _empty: u8,
}

impl ModuleHash {
    #[inline(always)]
    pub unsafe fn call(self, module: Tagged<Module>) -> usize { module.hash() as usize }
}

impl SourceTextModule {
    /// Get the SourceTextModuleInfo associated with the code.
    #[inline]
    pub unsafe fn info(&self) -> Tagged<SourceTextModuleInfo> {
        self.get_shared_function_info().scope_info().module_descriptor_info()
    }
}

impl SourceTextModuleInfo {
    #[inline]
    pub unsafe fn module_requests(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(Self::MODULE_REQUESTS_INDEX))
    }

    #[inline]
    pub unsafe fn special_exports(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(Self::SPECIAL_EXPORTS_INDEX))
    }

    #[inline]
    pub unsafe fn regular_exports(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(Self::REGULAR_EXPORTS_INDEX))
    }

    #[inline]
    pub unsafe fn regular_imports(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(Self::REGULAR_IMPORTS_INDEX))
    }

    #[inline]
    pub unsafe fn namespace_imports(&self) -> Tagged<FixedArray> {
        cast::<FixedArray, Object, _, _>(self.get(Self::NAMESPACE_IMPORTS_INDEX))
    }

    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    #[inline]
    pub unsafe fn equals(&self, other: Tagged<Self>) -> bool {
        self.regular_exports().base.base.eq(other.regular_exports().base.base)
            && self.regular_imports().base.base.eq(other.regular_imports().base.base)
            && self.special_exports().base.base.eq(other.special_exports().base.base)
            && self.namespace_imports().base.base.eq(other.namespace_imports().base.base)
            && self.module_requests().base.base.eq(other.module_requests().base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleHash {
    pub _empty: u8,
}

impl ModuleHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, module: DirectHandle<Module>) -> usize { module.hash() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleEqual {
    pub _empty: u8,
}

impl ModuleHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle<Module>, rhs: DirectHandle<Module>) -> bool {
        lhs.deref().base.base.eq(rhs.deref().base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedModuleSet {
    pub base: UnorderedSetModuleHandleEqual,
}

rt::derives!(UnorderedModuleSet, base: UnorderedSetModuleHandleEqual);

impl UnorderedModuleSet {
    #[inline]
    pub unsafe fn destroy(&self) { UnorderedSetModuleHandleEqual::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        UnorderedSetModuleHandleEqual::construct_with_n_hf(
            self,
            2,
            Ptr::to(&mut rt::zeroed!(ModuleHandleHash)),
            Ptr::to(&mut rt::zeroed!(ModuleHandleEqual)),
            Ptr::to(&mut ZoneAllocator::<Handle_2<Module>>::new(zone)),
        );
    }
}

impl rt::Destroy for UnorderedModuleSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedModuleSet) { UnorderedModuleSet::destroy(&*this) }
}

impl Module {
    /// Dispatches [module] to the handler in [handlers...] whose
    /// Handle/DirectHandle<InState<ModuleT, kStates...>> parameter matches
    /// module->status(). Any status not handled by [handlers...] (including
    /// out-of-range values from heap corruption) crashes reliably, naming the
    /// actual and expected statuses in all build modes.
    #[inline]
    pub unsafe fn match_state_async_module_execution_rejected_closure(
        module: DirectHandle<SourceTextModule>,
        handlers: Ptr<SourceTextModuleAsyncModuleExecutionRejectedClosure_2>,
        handlers_2: Ptr<SourceTextModuleAsyncModuleExecutionRejectedClosure>,
    ) {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloadedAsyncModuleExecutionRejectedClosure = {
            rt::local!(v, ModuleOverloadedAsyncModuleExecutionRejectedClosure);
            *v.cast::<SourceTextModuleAsyncModuleExecutionRejectedClosure>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                overloaded.call(unchecked_cast_direct_handle(module));
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_source_text_module_direct_handle_inner_module_evaluation_closure(
        module: DirectHandle<SourceTextModule>,
        handlers: Ptr<SourceTextModuleInnerModuleEvaluationClosure_6>,
        handlers_2: Ptr<SourceTextModuleInnerModuleEvaluationClosure_8>,
        handlers_3: Ptr<SourceTextModuleInnerModuleEvaluationClosure_7>,
    ) -> bool {
        let handled_mask: u32 = 224;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2 = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2);
            *v.cast::<SourceTextModuleInnerModuleEvaluationClosure_6>().m() = *handlers;
            *v.cast::<u8>()
                .add(offset_of!(
                    ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2,
                    isolate_bytes_
                ))
                .cast::<SourceTextModuleInnerModuleEvaluationClosure_7>()
                .m() = *handlers_3;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => return overloaded.call(unchecked_cast_direct_handle(module)),
            ModuleStatus::Evaluated => {
                return overloaded
                    .p()
                    .cast::<SourceTextModuleInnerModuleEvaluationClosure_8>()
                    .call(unchecked_cast_direct_handle(module));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(
                        ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2,
                        isolate_bytes_
                    ))
                    .cast::<SourceTextModuleInnerModuleEvaluationClosure_7>()
                    .call(unchecked_cast_direct_handle(module));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_source_text_module_direct_handle_is_module_scc_evaluated_closure(
        module: DirectHandle<SourceTextModule>,
        handlers: Ptr<SourceTextModuleIsModuleSCCEvaluatedClosure_2>,
        handlers_2: Ptr<SourceTextModuleIsModuleSCCEvaluatedClosure>,
        handlers_3: Ptr<SourceTextModuleIsModuleSCCEvaluatedClosure_3>,
    ) -> bool {
        let handled_mask: u32 = 248;
        let mut overloaded = ModuleOverloadedIsModuleSCCEvaluatedClosure { _empty: 0 };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded.call(
                    <DirectHandle<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::Linked as i32 },
                            { ModuleStatus::Evaluating as i32 },
                        >,
                    >>::from_direct_handle_source_text_module_in_state_source_text_module_in_state_linked(
                        unchecked_cast_direct_handle(module),
                    ),
                );
            }
            ModuleStatus::Evaluating => {
                return overloaded.call(
                    DirectHandle::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
                        unchecked_cast_direct_handle(module),
                    ),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return overloaded.p().cast::<SourceTextModuleIsModuleSCCEvaluatedClosure>().call(
                    DirectHandle::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(
                        unchecked_cast_direct_handle(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return overloaded.p().cast::<SourceTextModuleIsModuleSCCEvaluatedClosure>().call(
                    <DirectHandle<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >>::from_direct_handle_source_text_module_in_state_source_text_module_in_state_evaluating_async(
                        unchecked_cast_direct_handle(module),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<SourceTextModuleIsModuleSCCEvaluatedClosure_3>()
                    .call(unchecked_cast_direct_handle(module));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state(
        module: DirectHandle<SourceTextModule>,
        handlers: Ptr<GetStalledTopLevelAwaitMessagesClosure>,
    ) {
        let handled_mask: u32 = 32;
        let mut overloaded: ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure = {
            rt::local!(v, ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure);
            *v.cast::<GetStalledTopLevelAwaitMessagesClosure>().m() = *handlers;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                overloaded.call(unchecked_cast_direct_handle(module));
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_reset_graph_closure(
        module: Handle_2<Self>,
        handlers: Ptr<ModuleResetGraphClosure_2>,
        handlers_2: Ptr<ModuleResetGraphClosure>,
    ) {
        let handled_mask: u32 = 239;
        let mut overloaded: ModuleOverloaded<ModuleResetGraphClosure_2, ModuleResetGraphClosure> = {
            rt::local!(v, ModuleOverloaded<ModuleResetGraphClosure_2, ModuleResetGraphClosure>);
            *v.cast::<ModuleResetGraphClosure>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => return,
            ModuleStatus::PreLinking => {
                overloaded.call(DirectHandle::from_handle_module_6(unchecked_cast(module)));
                return;
            }
            ModuleStatus::Linking => {
                overloaded.call(DirectHandle::from_handle_module_5(unchecked_cast(module)));
                return;
            }
            ModuleStatus::Linked => return,
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => return,
            ModuleStatus::Evaluated => return,
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_prepare_instantiate_closure(
        module: Handle_2<Self>,
        handlers: Ptr<ModulePrepareInstantiateClosure>,
        handlers_2: Ptr<ModulePrepareInstantiateClosure_2>,
    ) -> bool {
        let handled_mask: u32 = 235;
        let mut overloaded: ModuleOverloadedPrepareInstantiateClosure = {
            rt::local!(v, ModuleOverloadedPrepareInstantiateClosure);
            *v.cast::<ModulePrepareInstantiateClosure_2>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => return overloaded.call(unchecked_cast(module)),
            ModuleStatus::PreLinking => {
                return overloaded
                    .p()
                    .cast::<ModulePrepareInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_6(unchecked_cast(module)));
            }
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded
                    .p()
                    .cast::<ModulePrepareInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_3(unchecked_cast(module)));
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return overloaded
                    .p()
                    .cast::<ModulePrepareInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_4(unchecked_cast(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded
                    .p()
                    .cast::<ModulePrepareInstantiateClosure>()
                    .call(DirectHandle::from_handle_module(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<ModulePrepareInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_2(unchecked_cast(module)));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_finish_instantiate_closure(
        module: Handle_2<Self>,
        handlers: Ptr<ModuleFinishInstantiateClosure>,
        handlers_2: Ptr<ModuleFinishInstantiateClosure_2>,
    ) -> bool {
        let handled_mask: u32 = 238;
        let mut overloaded: ModuleOverloadedFinishInstantiateClosure = {
            rt::local!(v, ModuleOverloadedFinishInstantiateClosure);
            *v.cast::<ModuleFinishInstantiateClosure_2>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => return overloaded.call(unchecked_cast(module)),
            ModuleStatus::Linking => {
                return overloaded
                    .p()
                    .cast::<ModuleFinishInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_5(unchecked_cast(module)));
            }
            ModuleStatus::Linked => {
                return overloaded
                    .p()
                    .cast::<ModuleFinishInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_3(unchecked_cast(module)));
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return overloaded
                    .p()
                    .cast::<ModuleFinishInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_4(unchecked_cast(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded
                    .p()
                    .cast::<ModuleFinishInstantiateClosure>()
                    .call(DirectHandle::from_handle_module(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<ModuleFinishInstantiateClosure>()
                    .call(DirectHandle::from_handle_module_2(unchecked_cast(module)));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_with_4_handlers(
        module: Handle_2<Self>,
        handlers: Ptr<ModuleEvaluateClosure_3>,
        handlers_2: Ptr<ModuleEvaluateClosure_4>,
        handlers_3: Ptr<ModuleEvaluateClosure_5>,
        handlers_4: Ptr<ModuleEvaluateClosure_6>,
    ) -> MaybeDirectHandle<JSPromise> {
        let handled_mask: u32 = 232;
        let mut overloaded: ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure);
            *v.cast::<ModuleEvaluateClosure_3>().m() = *handlers;
            *v.cast::<u8>()
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes_))
                .cast::<ModuleEvaluateClosure_4>()
                .m() = *handlers_2;
            *v.cast::<u8>()
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes__))
                .cast::<ModuleEvaluateClosure_5>()
                .m() = *handlers_3;
            *v.cast::<u8>()
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes___))
                .cast::<ModuleEvaluateClosure_6>()
                .m() = *handlers_4;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes___))
                    .cast::<ModuleEvaluateClosure_6>()
                    .call(unchecked_cast(module));
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return overloaded.call(DirectHandle::from_handle(unchecked_cast::<
                    _,
                    Handle_2<InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>,
                >(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes_))
                    .cast::<ModuleEvaluateClosure_4>()
                    .call(DirectHandle::from_handle(unchecked_cast::<
                        _,
                        Handle_2<InState<Self, { ModuleStatus::Evaluated as i32 }>>,
                    >(module)));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes__))
                    .cast::<ModuleEvaluateClosure_5>()
                    .call(DirectHandle::from_handle(unchecked_cast::<
                        _,
                        Handle_2<InState<Self, { ModuleStatus::EvaluatedError as i32 }>>,
                    >(module)));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_ready_for_sync_execution_closure_module(
        module: Handle_2<Self>,
        handlers: Ptr<SourceTextModuleReadyForSyncExecutionClosure_3>,
        handlers_2: Ptr<SourceTextModuleReadyForSyncExecutionClosure_4>,
    ) -> bool {
        let handled_mask: u32 = 216;
        let mut overloaded = ModuleOverloadedReadyForSyncExecutionClosure_2 { _empty: 0 };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded.call(DirectHandleModule::from_handle_module_3(unchecked_cast(module)));
            }
            ModuleStatus::Evaluating => {
                return overloaded.p().cast::<SourceTextModuleReadyForSyncExecutionClosure_4>().call(
                    DirectHandle::from_handle(unchecked_cast::<
                        _,
                        Handle_2<InState<Self, { ModuleStatus::Evaluating as i32 }>>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatingAsync => {}
            ModuleStatus::Evaluated => {
                return overloaded.call(DirectHandleModule::from_handle_module(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded.call(DirectHandleModule::from_handle_module_2(unchecked_cast(module)));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_finish_instantiate_closure_2(
        module: Handle_2<Self>,
        handlers: Ptr<SourceTextModuleFinishInstantiateClosure>,
        handlers_2: Ptr<SourceTextModuleFinishInstantiateClosure_2>,
    ) {
        let handled_mask: u32 = 236;
        let mut overloaded: ModuleOverloadedFinishInstantiateClosure_2 = {
            rt::local!(v, ModuleOverloadedFinishInstantiateClosure_2);
            *v.cast::<SourceTextModuleFinishInstantiateClosure>().m() = *handlers;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {
                overloaded.call(DirectHandle::from_handle(unchecked_cast::<
                    _,
                    Handle_2<InState<Self, { ModuleStatus::Linking as i32 }>>,
                >(module)));
                return;
            }
            ModuleStatus::Linked => return,
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => return,
            ModuleStatus::Evaluated => return,
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_with_3_handlers(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<ModuleEvaluateClosure_7>,
        handlers_2: Ptr<ModuleEvaluateClosure>,
        handlers_3: Ptr<ModuleEvaluateClosure_2>,
    ) -> Handle_2<Self> {
        let handled_mask: u32 = 232;
        let mut overloaded: ModuleOverloadedEvaluateClosureEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosureEvaluateClosure);
            *v.cast::<ModuleEvaluateClosure>().m() = *handlers_2;
            *v.cast::<u8>()
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosure, isolate_bytes_))
                .cast::<ModuleEvaluateClosure_2>()
                .m() = *handlers_3;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded.p().cast::<ModuleEvaluateClosure_7>().call(unchecked_cast(module));
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return overloaded.call(DirectHandle::from_handle_source_text_module_handle(unchecked_cast(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded.call(DirectHandle::from_handle_source_text_module_handle_2(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosure, isolate_bytes_))
                    .cast::<ModuleEvaluateClosure_2>()
                    .call(unchecked_cast(module));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_with_2_handlers(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleEvaluateClosure_2>,
        handlers_2: Ptr<SourceTextModuleEvaluateClosure>,
    ) -> bool {
        let handled_mask: u32 = 96;
        let mut overloaded: ModuleOverloadedEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosure);
            *v.cast::<SourceTextModuleEvaluateClosure>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return overloaded.p().cast::<SourceTextModuleEvaluateClosure_2>().call(DirectHandle::from_handle(
                    unchecked_cast::<_, Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>>(
                        module,
                    ),
                ));
            }
            ModuleStatus::Evaluated => {
                return overloaded.call(DirectHandle::from_handle(unchecked_cast::<
                    _,
                    Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>,
                >(module)));
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_async_module_execution_fulfilled_closure(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleAsyncModuleExecutionFulfilledClosure_3>,
        handlers_2: Ptr<SourceTextModuleAsyncModuleExecutionFulfilledClosure>,
    ) -> Maybe<bool> {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloaded<
            SourceTextModuleAsyncModuleExecutionFulfilledClosure_3,
            SourceTextModuleAsyncModuleExecutionFulfilledClosure,
        > = {
            rt::local!(v, ModuleOverloaded<SourceTextModuleAsyncModuleExecutionFulfilledClosure_3, SourceTextModuleAsyncModuleExecutionFulfilledClosure>);
            *v.cast::<SourceTextModuleAsyncModuleExecutionFulfilledClosure>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => return overloaded.call(unchecked_cast(module)),
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => {
                return overloaded.p().cast::<SourceTextModuleAsyncModuleExecutionFulfilledClosure_3>().call(
                    DirectHandle::from_handle(unchecked_cast::<
                        _,
                        Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
                    >(module)),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_async_module_execution_fulfilled_closure_2(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleAsyncModuleExecutionFulfilledClosure_4>,
        handlers_2: Ptr<SourceTextModuleAsyncModuleExecutionFulfilledClosure_2>,
    ) {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloaded<
            SourceTextModuleAsyncModuleExecutionFulfilledClosure_4,
            SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
        > = {
            rt::local!(v, ModuleOverloaded<SourceTextModuleAsyncModuleExecutionFulfilledClosure_4, SourceTextModuleAsyncModuleExecutionFulfilledClosure_2>);
            *v.cast::<SourceTextModuleAsyncModuleExecutionFulfilledClosure_2>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                overloaded.call(unchecked_cast(module));
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_source_text_module_handle(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleInnerModuleEvaluationClosure>,
        handlers_2: Ptr<SourceTextModuleInnerModuleEvaluationClosure_3>,
        handlers_3: Ptr<SourceTextModuleInnerModuleEvaluationClosure_4>,
    ) -> bool {
        let handled_mask: u32 = 248;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure);
            *v.cast::<SourceTextModuleInnerModuleEvaluationClosure_3>().m() = *handlers_2;
            *v.cast::<u8>()
                .add(offset_of!(
                    ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure,
                    dfs_index_bytes
                ))
                .cast::<SourceTextModuleInnerModuleEvaluationClosure_4>()
                .m() = *handlers_3;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(
                        ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure,
                        dfs_index_bytes
                    ))
                    .cast::<SourceTextModuleInnerModuleEvaluationClosure_4>()
                    .call(unchecked_cast(module));
            }
            ModuleStatus::Evaluating => {
                return overloaded.p().cast::<SourceTextModuleInnerModuleEvaluationClosure>().call(
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle_3(
                        unchecked_cast(module),
                    ),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return overloaded.p().cast::<SourceTextModuleInnerModuleEvaluationClosure>().call(
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle(unchecked_cast(
                        module,
                    )),
                );
            }
            ModuleStatus::Evaluated => {
                return overloaded.p().cast::<SourceTextModuleInnerModuleEvaluationClosure>().call(
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle_2(
                        unchecked_cast(module),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return overloaded.call(DirectHandle::from_handle(unchecked_cast::<
                    _,
                    Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
                >(module)));
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_inner_module_evaluation_closure(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleInnerModuleEvaluationClosure_5>,
        handlers_2: Ptr<SourceTextModuleInnerModuleEvaluationClosure_2>,
    ) -> bool {
        let handled_mask: u32 = 112;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosure = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosure);
            *v.cast::<SourceTextModuleInnerModuleEvaluationClosure_5>().m() = *handlers;
            *v.cast::<u8>()
                .add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                .cast::<SourceTextModuleInnerModuleEvaluationClosure_2>()
                .m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {
                return overloaded.call(DirectHandle::from_handle(unchecked_cast::<
                    _,
                    Handle_2<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
                >(module)));
            }
            ModuleStatus::EvaluatingAsync => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                    .cast::<SourceTextModuleInnerModuleEvaluationClosure_2>()
                    .call(DirectHandle::from_handle_source_text_module_handle(unchecked_cast(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded
                    .p()
                    .cast::<u8>()
                    .add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                    .cast::<SourceTextModuleInnerModuleEvaluationClosure_2>()
                    .call(DirectHandle::from_handle_source_text_module_handle_2(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_ready_for_sync_execution_closure_source_text_module(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleReadyForSyncExecutionClosure>,
        handlers_2: Ptr<SourceTextModuleReadyForSyncExecutionClosure_2>,
    ) -> bool {
        let handled_mask: u32 = 120;
        let mut overloaded: ModuleOverloadedReadyForSyncExecutionClosure = {
            rt::local!(v, ModuleOverloadedReadyForSyncExecutionClosure);
            *v.cast::<SourceTextModuleReadyForSyncExecutionClosure_2>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return overloaded.call(<DirectHandle<
                    InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>,
                >>::from_handle_source_text_module_in_state_linked(
                    unchecked_cast(module)
                ));
            }
            ModuleStatus::Evaluating => {
                return overloaded
                    .p()
                    .cast::<SourceTextModuleReadyForSyncExecutionClosure>()
                    .call(DirectHandle::from_handle_source_text_module_handle_3(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatingAsync => {
                return overloaded
                    .p()
                    .cast::<SourceTextModuleReadyForSyncExecutionClosure>()
                    .call(DirectHandle::from_handle_source_text_module_handle(unchecked_cast(module)));
            }
            ModuleStatus::Evaluated => {
                return overloaded.call(DirectHandle::from_handle_source_text_module_handle_2(unchecked_cast(module)));
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_gather_available_ancestors_closure(
        module: Handle_2<SourceTextModule>,
        handlers: Ptr<SourceTextModuleGatherAvailableAncestorsClosure_2>,
        handlers_2: Ptr<SourceTextModuleGatherAvailableAncestorsClosure>,
    ) {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloadedGatherAvailableAncestorsClosure = {
            rt::local!(v, ModuleOverloadedGatherAvailableAncestorsClosure);
            *v.cast::<SourceTextModuleGatherAvailableAncestorsClosure>().m() = *handlers_2;
            *v
        };
        let status = module.status();
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                overloaded.call(unchecked_cast(module));
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }
}

impl<ModuleT: Copy> InState2<ModuleT, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(&self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        // DCHECK(!Module::exports_finalized());
        self.p().cast::<Module>().set_exports(value, mode);
    }
}

impl InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(&self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        // DCHECK(!Module::exports_finalized());
        Module::set_exports(self, value, mode);
    }
}

impl InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(&self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        // DCHECK(!Module::exports_finalized());
        Module::set_exports(self, value, mode);
    }
}

impl
    InState_2<
        SourceTextModule,
        { ModuleStatus::Linking as i32 },
        { ModuleStatus::Linked as i32 },
        { ModuleStatus::Evaluating as i32 },
    >
{
    #[inline]
    pub unsafe fn set_star_exports(&self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        Module::set_exports(self, value, mode);
    }

    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn exports_finalized(&self) -> bool { Module::exports_finalized(self) }
}

impl InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn get_cycle_root(&self) -> Tagged<SourceTextModule> {
        checked_cast_union_2::<SourceTextModule, _, _, _, CastTraitsSourceTextModule, _>(self.cycle_root())
    }

    #[inline]
    pub unsafe fn get_cycle_root_with_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<SourceTextModule> {
        handle(self.get_cycle_root(), isolate)
    }
}

impl InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn get_cycle_root(&self) -> Tagged<SourceTextModule> {
        checked_cast_union_2::<SourceTextModule, _, _, _, CastTraitsSourceTextModule, _>(self.cycle_root())
    }

    #[inline]
    pub unsafe fn get_cycle_root_with_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<SourceTextModule> {
        handle(self.get_cycle_root(), isolate)
    }

    #[inline]
    pub unsafe fn decrement_pending_async_dependencies(&self) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        SourceTextModule::decrement_pending_async_dependencies(self);
    }
}

impl InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }> {
    #[inline]
    pub unsafe fn try_get_cycle_root(&self, isolate: Ptr<Isolate>) -> MaybeHandle<SourceTextModule> {
        // DCHECK(is_state_in<kStates...>(this->status()));
        let root = self.cycle_root();
        if is_the_hole_tagged(root.base) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(handle::<_, Handle_2<SourceTextModule>>(
            cast::<SourceTextModule, Union<SourceTextModule, TheHole>, _, Tagged<SourceTextModule>>(root),
            isolate,
        ))
    }
}

impl<const STATES0: i32> InState<SourceTextModule, STATES0> {
    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn dfs_index(&self) -> i32 { SourceTextModule::dfs_index(self) }

    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn dfs_ancestor_index(&self) -> i32 { SourceTextModule::dfs_ancestor_index(self) }

    #[inline]
    // DCHECK(is_state_in<kStates...>(this->status()));
    pub unsafe fn has_pending_async_dependencies(&self) -> bool {
        SourceTextModule::has_pending_async_dependencies(self)
    }
}

impl InState<SourceTextModule, { ModuleStatus::Linking as i32 }> {
    #[inline]
    pub unsafe fn update_dfs_ancestor_index(
        &self,
        child: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) {
        self.set_dfs_ancestor_index(self.dfs_ancestor_index().min(child.dfs_ancestor_index()));
    }
}

impl InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }> {
    #[inline]
    pub unsafe fn update_dfs_ancestor_index_2(
        &self,
        child: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) {
        self.set_dfs_ancestor_index(self.dfs_ancestor_index().min(child.dfs_ancestor_index()));
    }

    #[inline]
    pub unsafe fn increment_pending_async_dependencies(&self) {
        // DCHECK(is_state_in<kStates...>(this->status()));
        SourceTextModule::increment_pending_async_dependencies(self);
    }
}

impl SourceTextModule {
    /// Appends a parent module to the async parent modules ArrayList of an
    /// async-evaluating module.
    #[inline]
    pub unsafe fn add_async_parent_module(
        isolate: Ptr<Isolate>,
        module: DirectHandle<
            InState2<Self, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
        parent: DirectHandle<InState<Self, { ModuleStatus::Evaluating as i32 }>>,
    ) {
        rt::dcheck!(Self::has_async_evaluation_ordinal(&module));
        let async_parent_modules = <DirectHandle<ArrayList>>::with_object(module.async_parent_modules(), isolate);
        let new_array_list = ArrayList::add_object(
            isolate,
            async_parent_modules,
            DirectHandle::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(parent),
            AllocationType::Young,
        );
        module.set_async_parent_modules(new_array_list.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Returns a SourceTextModule, the
    /// ith parent in depth first traversal order of a given async child.
    #[inline]
    pub unsafe fn get_async_parent_module(&self, isolate: Ptr<Isolate>, index: u32) -> Handle_2<Self> {
        let module = Handle_2::with_object(
            cast::<Self, Object, _, Tagged<Self>>(self.async_parent_modules().get(index)),
            isolate,
        );
        module
    }

    /// Returns the number of async parent modules for a given async child.
    #[inline]
    pub unsafe fn async_parent_module_count(&self) -> u32 {
        *Ptr::to(&mut self.async_parent_modules().ulength()).value_move()
    }

    #[inline]
    pub unsafe fn has_async_evaluation_ordinal(&self) -> bool {
        self.async_evaluation_ordinal() >= Self::FIRST_ASYNC_EVALUATION_ORDINAL
    }

    #[inline]
    // DCHECK_GE(pending_async_dependencies(), 0);
    pub unsafe fn has_pending_async_dependencies(&self) -> bool { self.pending_async_dependencies() > 0 }

    #[inline]
    pub unsafe fn increment_pending_async_dependencies(&self) {
        self.set_pending_async_dependencies(self.pending_async_dependencies().wrapping_add(1));
    }

    #[inline]
    pub unsafe fn decrement_pending_async_dependencies(&self) {
        self.set_pending_async_dependencies(self.pending_async_dependencies().wrapping_sub(1));
    }
}

impl Module {
    #[inline]
    pub unsafe fn exports(&self) -> Tagged<ObjectHashTable> { self.exports.load() }

    #[inline]
    pub unsafe fn set_exports(&self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        check!(!self.exports_finalized(), c"!ExportsFinalized()");
        self.exports.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn hash(&self) -> i32 { self.hash.load_smi().value() }

    #[inline]
    pub unsafe fn set_hash(&self, value: i32) {
        self.hash.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn status(&self) -> ModuleStatus { ModuleStatus::from_raw(self.status.load_smi().value()) }

    #[inline]
    pub unsafe fn set_status(&self, value: i32) {
        self.status.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn module_namespace(&self) -> TaggedUnion<Union<Cell, Undefined>> { self.module_namespace.load_2() }

    #[inline]
    pub unsafe fn set_module_namespace(&self, value: TaggedUnion<Union<Cell, Undefined>>, mode: WriteBarrierMode) {
        self.module_namespace.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn deferred_module_namespace(&self) -> TaggedUnion<Union<Cell, Undefined>> {
        self.deferred_module_namespace.load_2()
    }

    #[inline]
    pub unsafe fn set_deferred_module_namespace(
        &self,
        value: TaggedUnion<Union<Cell, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.deferred_module_namespace.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// Once a module namespace (normal or deferred) has been created in
    /// get_module_namespace, all star exports have been fetched and {exports} is
    /// finalized (must not be mutated or rehashed as ICs index into it).
    #[inline]
    pub unsafe fn exports_finalized(&self) -> bool {
        let res = (!is_undefined(self.module_namespace().base)
            && is_js_module_namespace(
                cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(self.module_namespace()).value(),
            ))
            || (!is_undefined(self.deferred_module_namespace().base)
                && is_js_module_namespace(
                    cast::<Cell, Union<Cell, Undefined>, _, Tagged<Cell>>(self.deferred_module_namespace()).value(),
                ));
        rt::dcheck!(!res || self.status() as i32 >= ModuleStatus::Linking as i32);
        res
    }
}

impl JSModuleNamespace {
    #[inline]
    pub unsafe fn module(&self) -> Tagged<Module> { self.module.load() }

    #[inline]
    pub unsafe fn set_module(&self, value: Tagged<Module>, mode: WriteBarrierMode) {
        self.module.store(self.base.base.base.base.base.p(), value, mode);
    }
}

impl Module {
    #[inline]
    pub unsafe fn exception(&self) -> TaggedObject { self.exception.load_object() }

    #[inline]
    pub unsafe fn set_exception(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.exception.store_object(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn top_level_capability(&self) -> TaggedUnion<Union<JSPromise, Undefined>> {
        self.top_level_capability.load_2()
    }

    #[inline]
    pub unsafe fn set_top_level_capability(
        &self,
        value: TaggedUnion<Union<JSPromise, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        self.top_level_capability.store_heap_object_ptr(self.p().cast(), value, mode);
    }

    /// Human-readable name of [status]; "<invalid>" for out-of-range values.
    pub unsafe fn status_string(status: ModuleStatus) -> Ptr<i8> {
        match status {
            ModuleStatus::Unlinked => c"Unlinked".p(),
            ModuleStatus::PreLinking => c"PreLinking".p(),
            ModuleStatus::Linking => c"Linking".p(),
            ModuleStatus::Linked => c"Linked".p(),
            ModuleStatus::Evaluating => c"Evaluating".p(),
            ModuleStatus::EvaluatingAsync => c"EvaluatingAsync".p(),
            ModuleStatus::Evaluated => c"Evaluated".p(),
            ModuleStatus::EvaluatedError => c"EvaluatedError".p(),
        }
    }

    /// Crashes with a message naming [status] and the statuses in [handled_mask],
    /// in release builds too, so that a module reaching a MatchState in an
    /// unexpected state produces a diagnosable crash signature.
    pub unsafe fn fatal_unexpected_status(status: ModuleStatus, status_mask: u32) -> ! {
        rt::object!(expected = stringstream::construct());
        let mut s = ModuleStatus::FIRST as i32;
        while s <= ModuleStatus::LAST as i32 {
            'next: {
                if (status_mask & 1u32.wrapping_shl(s as u32)) == 0 {
                    break 'next;
                }
                if {
                    rt::object!(string, t = expected.str());
                    !t.empty()
                } {
                    print_str(expected.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                print_str(
                    expected.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    Self::status_string(ModuleStatus::from_raw(s)),
                );
            }
            s += 1;
        }
        // Multi-argument FATAL keeps its message in all build modes, so the crash
        // signature names the offending state.
        {
            let a = Self::status_string(status);
            rt::temp!(t, string);
            expected.str(t.p());
            v8_fatal(
                c"Module in unexpected status %s (%d), expected one of {%s}".p(),
                rt::va!(a, status as i32, t.live().data_mut()),
            )
        }
    }

    pub unsafe fn set_status_internal(&self, new_status: ModuleStatus) { self.set_status(new_status as i32); }

    pub unsafe fn record_error_internal(&self, isolate: Ptr<Isolate>, error: TaggedObject) {
        rt::dcheck!(is_the_hole_object(self.exception()));
        rt::dcheck!(!is_the_hole_object(error));
        let mut self_ = <Tagged<SourceTextModule>>::new();
        if try_cast_tagged::<SourceTextModule, _, _, _, CastTraitsSourceTextModule, _>(
            Tagged::from_ptr(self.p()),
            self_.p(),
        ) {
            // Revert to minimal SFI in case we have already been instantiating or
            // evaluating.
            self_.set_code(
                TaggedUnion::from_tagged(self_.get_shared_function_info()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        self.set_status_internal(ModuleStatus::EvaluatedError);
        if isolate.is_catchable_by_javascript(error) {
            self.set_exception(error, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            // v8::TryCatch uses `null` for termination exceptions.
            self.set_exception(
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn reset_graph(mut isolate: Ptr<Isolate>, module: Handle_2<Self>) {
        Self::match_state_reset_graph_closure(
            module,
            Ptr::to(&mut ModuleResetGraphClosure_2 { _empty: 0 }),
            Ptr::to(&mut ModuleResetGraphClosure { isolate: isolate.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleResetGraphClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleResetGraphClosure {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl ModuleResetGraphClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) {
        let mut stm = <DirectHandle<SourceTextModule>>::new();
        if !try_cast_direct_handle_2::<_, _, CastTraitsSourceTextModule>(m, stm.p()) {
            Module::reset(*self.isolate, m);
            return;
        }
        // Reset() clears requested_modules, so read it beforehand.
        let requested_modules = <DirectHandle<FixedArray>>::with_object(stm.requested_modules(), *self.isolate);
        Module::reset(*self.isolate, m);
        let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
        for i in 0..requested_modules_len {
            let descendant = Handle::<Object>::with_object_object(requested_modules.get(i), *self.isolate);
            let mut requested_module = Handle_2::<Module>::new();
            if try_cast_object::<_, CastTraitsImpl<Module>, CastTraitsModule>(descendant, requested_module.p()) {
                Module::reset_graph(*self.isolate, requested_module);
            } else {
                // Source phase imports store a JSReceiver (e.g. WasmModuleObject)
                // in requested_modules. Pre-linking entries are Undefined.
                check!(
                    is_undefined_object(descendant.deref_object()) || is_js_receiver(descendant.deref_object()),
                    c"IsUndefined(*descendant) || IsJSReceiver(*descendant)"
                );
            }
        }
    }
}

impl Module {
    /// Set module's status back to Unlinked and reset other internal state.
    /// This is used when instantiation fails.
    pub unsafe fn reset(
        isolate: Ptr<Isolate>,
        module: DirectHandle<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) {
        rt::dcheck!(is_the_hole_object(Self::exception(&module)));
        // The namespace cells could have been created during resolve_export for
        // 'export * as ns', reset them here.
        module.set_module_namespace(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        module.set_deferred_module_namespace(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut stm = <DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        >>::new();
        if !try_cast_in_state(module, stm.p()) {
            let exports =
                <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                    isolate,
                    *Ptr::to(
                        &mut cast::<
                            SyntheticModule,
                            InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
                            _,
                            Tagged<SyntheticModule>,
                        >(module.deref())
                        .export_names()
                        .ulength(),
                    )
                    .value_move(),
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                ));
            module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            Self::transition_status_module(module);
            return;
        }
        let exports =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                isolate,
                *Ptr::to(&mut stm.regular_exports().ulength()).value_move(),
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        SourceTextModule::reset(isolate, stm);
        module.set_exports(exports.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::transition_status_module(module);
    }

    /// The exception in the case {status} is EvaluatedError.
    // DCHECK_EQ(status(), Module::EvaluatedError);
    // DCHECK(!is_the_hole(exception()));
    pub unsafe fn get_exception(&self) -> TaggedObject { self.exception() }

    pub unsafe fn resolve_export(
        isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        module_specifier: DirectHandle<String>,
        export_name: Handle_2<String>,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: Ptr<ResolveSet>,
    ) -> MaybeHandle<Cell> {
        let mut stm = Handle_2::<SourceTextModule>::new();
        if try_cast_module_handle(module, stm.p()) {
            SourceTextModule::resolve_export(
                isolate,
                checked_cast_handle(stm),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            )
        } else {
            SyntheticModule::resolve_export(
                isolate,
                DirectHandleSyntheticModule::from_handle(checked_cast_handle::<
                    InState_2<
                        SyntheticModule,
                        { ModuleStatus::PreLinking as i32 },
                        { ModuleStatus::Linking as i32 },
                        { ModuleStatus::Linked as i32 },
                    >,
                    _,
                >(module)),
                module_specifier,
                DirectHandle::from_handle(export_name),
                loc,
                must_resolve,
            )
        }
    }

    /// Implementation of spec operation ModuleDeclarationInstantiation.
    /// Returns false if an exception occurred during instantiation, true
    /// otherwise. (In the case where the callback throws an exception, that
    /// exception is propagated.)
    pub unsafe fn instantiate(
        isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        context: Local<Context>,
        callbacks: Ptr<UserResolveCallbacks>,
    ) -> bool {
        if !Self::prepare_instantiate(isolate, module, context, callbacks) {
            Self::reset_graph(isolate, module);
            // DCHECK_EQ(module->status(), Unlinked);
            return false;
        }
        rt::object!(zone = Zone::construct(isolate.allocator(), c"Instantiate".p()));
        rt::scoped!(
            ZoneForwardList<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
            stack = ZoneForwardList::<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>::new(zone)
        );
        let mut dfs_index: u32 = 0;
        let mut max_depth: u32 = 0;
        if !Self::finish_instantiate(isolate, module, stack.p(), dfs_index.p(), zone, 1, max_depth.p()) {
            Self::reset_graph(isolate, module);
            // DCHECK_EQ(module->status(), Unlinked);
            return false;
        }
        // DCHECK_GE(module->status(), Linked);
        // DCHECK(stack.empty());
        isolate.counters().esm_modules_per_page().add_sample(dfs_index as i32);
        isolate.counters().esm_import_graph_depth().add_sample(max_depth as i32);
        true
    }

    pub unsafe fn prepare_instantiate(
        mut isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        mut context: Local<Context>,
        callbacks: Ptr<UserResolveCallbacks>,
    ) -> bool {
        Self::match_state_prepare_instantiate_closure(
            module,
            Ptr::to(&mut ModulePrepareInstantiateClosure { _empty: 0 }),
            Ptr::to(&mut ModulePrepareInstantiateClosure_2 { isolate: isolate.p(), context: context.p(), callbacks }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulePrepareInstantiateClosure {
    pub _empty: u8,
}

impl ModulePrepareInstantiateClosure {
    #[inline]
    pub unsafe fn call(&self, p1: DirectHandle<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulePrepareInstantiateClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub context: Ptr<Local<Context>>,
    pub callbacks: Ptr<UserResolveCallbacks>,
}

impl ModulePrepareInstantiateClosure_2 {
    #[inline]
    pub unsafe fn call(&self, unlinked: Handle_2<InState<Module, { ModuleStatus::Unlinked as i32 }>>) -> bool {
        let pre_linking = Module::transition_status::<{ ModuleStatus::PreLinking as i32 }, _, _>(unlinked);
        stack_check!(*self.isolate, false);
        let mut stm = Handle_2::<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>::new();
        if try_cast_module_in_state(pre_linking, stm.p()) {
            SourceTextModule::prepare_instantiate(
                *self.isolate,
                DirectHandle::from_handle(stm),
                *self.context,
                self.callbacks,
            )
        } else {
            SyntheticModule::prepare_instantiate(
                *self.isolate,
                DirectHandle::from_handle(cast::<
                    InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>,
                    InState<Module, { ModuleStatus::PreLinking as i32 }>,
                    _,
                    Handle_2<InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>,
                >(pre_linking)),
                *self.context,
            )
        }
    }
}

impl Module {
    pub unsafe fn finish_instantiate(
        mut isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        mut stack: Ptr<ZoneForwardList<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>,
        mut dfs_index: Ptr<u32>,
        mut zone: Ptr<Zone>,
        mut depth: u32,
        mut max_depth: Ptr<u32>,
    ) -> bool {
        if !max_depth.is_null() {
            *max_depth.m() = (*max_depth).max(depth);
        }
        Self::match_state_finish_instantiate_closure(
            module,
            Ptr::to(&mut ModuleFinishInstantiateClosure { _empty: 0 }),
            Ptr::to(&mut ModuleFinishInstantiateClosure_2 {
                isolate: isolate.p(),
                stack: stack.p(),
                dfs_index: dfs_index.p(),
                zone: zone.p(),
                depth: depth.p(),
                max_depth: max_depth.p(),
            }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleFinishInstantiateClosure {
    pub _empty: u8,
}

impl ModuleFinishInstantiateClosure {
    #[inline]
    pub unsafe fn call(&self, p1: DirectHandle<InStateLinked<{ ModuleStatus::Linking as i32 }>>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleFinishInstantiateClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub stack: Ptr<Ptr<ZoneForwardList<Handle_2<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>>,
    pub dfs_index: Ptr<Ptr<u32>>,
    pub zone: Ptr<Ptr<Zone>>,
    pub depth: Ptr<u32>,
    pub max_depth: Ptr<Ptr<u32>>,
}

impl ModuleFinishInstantiateClosure_2 {
    #[inline]
    pub unsafe fn call(&self, pre_linking: Handle_2<InState<Module, { ModuleStatus::PreLinking as i32 }>>) -> bool {
        stack_check!(*self.isolate, false);
        let mut stm = Handle_2::<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>::new();
        if try_cast_module_in_state(pre_linking, stm.p()) {
            SourceTextModule::finish_instantiate(
                *self.isolate,
                stm,
                *self.stack,
                *self.dfs_index,
                *self.zone,
                *self.depth,
                *self.max_depth,
            )
        } else {
            SyntheticModule::finish_instantiate(
                *self.isolate,
                cast::<
                    InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>,
                    InState<Module, { ModuleStatus::PreLinking as i32 }>,
                    _,
                    _,
                >(pre_linking),
            )
        }
    }
}

impl Module {
    /// Implementation of spec operation ModuleEvaluation. Returns the module's
    /// top-level capability promise, or an empty handle with the exception
    /// pending if evaluation was aborted by a termination exception or a
    /// synthetic module's evaluation steps threw. If |debug_event| is false,
    /// rejecting the capability is not reported to the debugger. If |body_threw|
    /// is given, it is set to true when a module body threw during this
    /// evaluation.
    /// https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn evaluate(
        mut isolate: Ptr<Isolate>,
        mut module: Handle_2<Self>,
        mut debug_event: bool,
        mut body_threw: Ptr<bool>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 2. Assert: module.[[Status]] is one of LINKED, EVALUATING-ASYNC, or
        //    EVALUATED.
        // DCHECK(module->status() == Linked || module->status() == EvaluatingAsync || module->status() == Evaluated
        //     || module->status() == EvaluatedError);
        // 3. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        // A synthetic module has no dependencies, so it is its own cycle root.
        let mut stm = Handle_2::<SourceTextModule>::new();
        if try_cast_module_handle(module, stm.p()) {
            module = Self::match_state_with_3_handlers(
                stm,
                Ptr::to(&mut ModuleEvaluateClosure_7 { _empty: 0 }),
                Ptr::to(&mut ModuleEvaluateClosure { isolate: isolate.p() }),
                Ptr::to(&mut ModuleEvaluateClosure_2 { isolate: isolate.p() }),
            );
        }
        // 4. If module.[[TopLevelCapability]] is not EMPTY, then
        //    a. Return module.[[TopLevelCapability]].[[Promise]].
        if is_js_promise_heap_object(module.top_level_capability().base) {
            let capability = <DirectHandle<JSPromise>>::with_object(
                cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(module.top_level_capability()),
                isolate,
            );
            // DCHECK_IMPLIES(module->status() == Evaluated, capability->status() == Promise::Fulfilled);
            // DCHECK_IMPLIES(module->status() == EvaluatedError, capability->status() == Promise::Rejected &&
            //     capability->result() == module->exception());
            return MaybeDirectHandle::from_direct_handle(capability);
        }
        // DCHECK(IsUndefined(module->top_level_capability()));
        // If module.[[TopLevelCapability]] is EMPTY for an already-evaluating or
        // already-evaluated module, steps 6-11 of #sec-moduleevaluation allocate and
        // store a new capability on `module` and call inner_module_evaluation(module,
        // stack, 0), which immediately returns in step 2 (#sec-innermoduleevaluation)
        // without modifying `stack`:
        //   - EVALUATING-ASYNC: step 2.a returns NormalCompletion(0); step 10.c is
        //     skipped; step 11 returns the pending capability.
        //   - EVALUATED (no error): step 2.a returns NormalCompletion(0); step
        //     10.c.iii resolves the capability with undefined; step 11 returns it.
        //   - EVALUATED (errored): step 2.b returns module.[[EvaluationError]] with
        //     `stack` empty; step 9.d rejects the capability with the error; step 11
        //     returns it.
        Self::match_state_with_4_handlers(
            module,
            Ptr::to(&mut ModuleEvaluateClosure_3 { isolate: isolate.p() }),
            Ptr::to(&mut ModuleEvaluateClosure_4 { isolate: isolate.p() }),
            Ptr::to(&mut ModuleEvaluateClosure_5 { isolate: isolate.p(), debug_event: debug_event.p() }),
            Ptr::to(&mut ModuleEvaluateClosure_6 {
                isolate: isolate.p(),
                debug_event: debug_event.p(),
                body_threw: body_threw.p(),
            }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_7 {
    pub _empty: u8,
}

impl ModuleEvaluateClosure_7 {
    #[inline]
    // DCHECK(is_the_hole(m->cycle_root()));
    pub unsafe fn call(
        &self,
        m: Handle_2<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Handle_2<Module> {
        Handle_2::<Module>::from_handle(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl ModuleEvaluateClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
        >,
    ) -> Handle_2<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        Handle_2::from_handle(m.get_cycle_root_with_isolate(*self.isolate))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_2 {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl ModuleEvaluateClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        m: Handle_2<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Handle_2<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        let mut cycle_root = Handle_2::<SourceTextModule>::new();
        if m.try_get_cycle_root(*self.isolate).to_handle(cycle_root.p()) {
            return Handle_2::from_handle(cycle_root);
        }
        // b. Else,
        //   i. Assert: module.[[Status]] is EVALUATED and
        //      module.[[EvaluationError]] is a throw completion.
        rt::dcheck!(matches!(Module::status(&m), ModuleStatus::EvaluatedError));
        rt::dcheck!(!is_the_hole_object(Module::exception(&m)));
        Handle_2::from_handle(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_3 {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl ModuleEvaluateClosure_3 {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability =
            <DirectHandle<JSPromise>>::from_handle((*self.isolate).factory().new_js_promise(DirectHandle::new()));
        // 7. Set module.[[TopLevelCapability]] to capability.
        m.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::from_direct_handle(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_4 {
    pub isolate: Ptr<Ptr<Isolate>>,
}

impl ModuleEvaluateClosure_4 {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<InState<Module, { ModuleStatus::Evaluated as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability =
            <DirectHandle<JSPromise>>::from_handle((*self.isolate).factory().new_js_promise(DirectHandle::new()));
        // 7. Set module.[[TopLevelCapability]] to capability.
        m.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 10.c.iii. Perform ! Call(capability.[[Resolve]], undefined,
        //                          « undefined »).
        if JSPromise::resolve(
            capability,
            DirectHandle::from_handle_undefined((*self.isolate).factory().undefined_value()),
        )
        .is_null()
        {
            m.set_top_level_capability(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(*self.isolate).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::from_direct_handle(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_5 {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub debug_event: Ptr<bool>,
}

impl ModuleEvaluateClosure_5 {
    #[inline]
    pub unsafe fn call(
        &self,
        m: DirectHandle<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability =
            <DirectHandle<JSPromise>>::from_handle((*self.isolate).factory().new_js_promise(DirectHandle::new()));
        // 7. Set module.[[TopLevelCapability]] to capability.
        m.set_top_level_capability(
            TaggedUnion::from_tagged(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.b returns module.[[EvaluationError]].
        // 9.d. Perform ! Call(capability.[[Reject]], undefined,
        //                     « result.[[Value]] »).
        if JSPromise::reject(capability, direct_handle_tagged(m.get_exception(), *self.isolate), *self.debug_event)
            .is_null()
        {
            m.set_top_level_capability(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(*self.isolate).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::from_direct_handle(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_6 {
    pub isolate: Ptr<Ptr<Isolate>>,
    pub debug_event: Ptr<bool>,
    pub body_threw: Ptr<Ptr<bool>>,
}

impl ModuleEvaluateClosure_6 {
    #[inline]
    pub unsafe fn call(
        &self,
        linked: Handle_2<InState<Module, { ModuleStatus::Linked as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        let mut stm = Handle_2::<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>::new();
        if try_cast_module_in_state(linked, stm.p()) {
            SourceTextModule::evaluate(*self.isolate, stm, *self.debug_event, *self.body_threw)
        } else {
            SyntheticModule::evaluate(
                *self.isolate,
                DirectHandle::from_handle(cast::<
                    InState<SyntheticModule, { ModuleStatus::Linked as i32 }>,
                    InState<Module, { ModuleStatus::Linked as i32 }>,
                    _,
                    Handle_2<InState<SyntheticModule, { ModuleStatus::Linked as i32 }>>,
                >(linked)),
            )
        }
    }
}

impl Module {
    /// Implementation of spec abstract operation evaluate_module_sync. Throws and
    /// returns false if the module is not ready for synchronous execution or if
    /// evaluation rejects.
    /// https://tc39.es/proposal-defer-import-eval/#sec-EvaluateModuleSync
    pub unsafe fn evaluate_module_sync(isolate: Ptr<Isolate>, module: Handle_2<Self>) -> bool {
        // 2. If ReadyForSyncExecution(module) is false, throw a TypeError exception.
        {
            rt::object!(zone = Zone::construct(isolate.allocator(), c"EvaluateModuleSync".p()));
            rt::object!(seen_modules = UnorderedModuleSet::construct(zone));
            if !SourceTextModule::ready_for_sync_execution(isolate, module, seen_modules) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate.factory().new_type_error(MessageTemplate::NotReadyForSyncExec).deref().base.base,
                    ),
                    Ptr::null(),
                    false,
                );
                return false;
            }
        }
        // A side-effect-free debug-evaluate must not start the evaluation.
        if matches!(isolate.debug_execution_mode(), ExecutionMode::SideEffects) {
            isolate.debug().fail_side_effect_check_for_deferred_module_evaluation();
            return false;
        }
        // 3. Let promise be module.Evaluate().
        // The capability is internal and its result is thrown again below, so
        // rejecting it is not a debug event.
        let mut promise = <DirectHandle<JSPromise>>::new();
        let mut body_threw = false;
        if !Self::evaluate(isolate, module, /* debug_event */ false, body_threw.p()).to_handle(promise.p()) {
            rt::dcheck!(isolate.has_exception());
            return false;
        }
        // 4. Assert: promise.[[PromiseState]] is either FULFILLED or REJECTED.
        // DCHECK(promise->status() == Promise::Fulfilled || promise->status() == Promise::Rejected);
        // 5. If promise.[[PromiseState]] is REJECTED, then
        if matches!(promise.status(), PromiseState::Rejected) {
            // a. If promise.[[PromiseIsHandled]] is false, perform
            //    HostPromiseRejectionTracker(promise, "handle").
            if !promise.has_handler() {
                isolate.report_promise_reject(
                    promise,
                    DirectHandle::new(),
                    PromiseRejectEvent::PromiseHandlerAddedAfterReject,
                );
                if isolate.check_termination_after_callback() {
                    return false;
                }
            }
            // b. Set promise.[[PromiseIsHandled]] to true.
            promise.set_has_handler(true);
            // c. Throw promise.[[PromiseResult]].
            // If a module body threw during this evaluation, the debugger already
            // reported the exception at its original throw site.
            rt::scoped!(OptionalSuppressDebug, suppress_debug = OptionalSuppressDebug::new());
            if body_threw {
                suppress_debug.emplace_with_arg_2::<Ptr<Debug>, Ptr<Debug>>(Ptr::to(&mut isolate.debug()));
            }
            isolate.throw(promise.result(), Ptr::null(), false);
            return false;
        }
        // DCHECK_EQ(promise->status(), Promise::Fulfilled);
        // 6. Return UNUSED.
        true
    }

    /// Get the namespace object for [module].  If it doesn't exist yet, it is
    /// created.
    pub unsafe fn get_module_namespace_cell(
        isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        phase: ModuleImportPhase,
    ) -> Handle_2<Cell> {
        rt::dcheck!(matches!(phase, ModuleImportPhase::Evaluation | ModuleImportPhase::Defer));
        let maybe_cell = TaggedObject::from_tagged_impl(
            (if matches!(phase, ModuleImportPhase::Evaluation) {
                module.module_namespace()
            } else {
                module.deferred_module_namespace()
            })
            .base
            .base,
        );
        if !is_undefined_object(maybe_cell) {
            return handle(cast::<Cell, Object, _, Tagged<Cell>>(maybe_cell), isolate);
        }
        let cell = isolate.factory().new_cell();
        if matches!(phase, ModuleImportPhase::Evaluation) {
            module.set_module_namespace(TaggedUnion::from_tagged(cell.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            module.set_deferred_module_namespace(
                TaggedUnion::from_tagged(cell.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        cell
    }

    pub unsafe fn get_module_namespace(
        isolate: Ptr<Isolate>,
        module: Handle_2<Self>,
        phase: ModuleImportPhase,
    ) -> DirectHandle<JSModuleNamespace> {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        rt::dcheck!(matches!(phase, ModuleImportPhase::Evaluation | ModuleImportPhase::Defer));
        let ns_cell = <DirectHandle<Cell>>::from_handle(Self::get_module_namespace_cell(isolate, module, phase));
        let cur = ns_cell.value();
        if !is_undefined_object(cur) {
            return direct_handle_tagged(cast::<JSModuleNamespace, Object, _, Tagged<JSModuleNamespace>>(cur), isolate);
        }
        // Collect the export names.
        rt::object!(zone = Zone::construct(isolate.allocator(), c"GetModuleNamespace".p()));
        rt::object!(visited = UnorderedModuleSet::construct(zone));
        let mut stm = Handle_2::<SourceTextModule>::new();
        if try_cast_module_handle(module, stm.p()) {
            SourceTextModule::fetch_star_exports(isolate, checked_cast_handle(stm), zone, visited);
        }
        let exports = <DirectHandle<ObjectHashTable>>::with_object(module.exports(), isolate);
        let names = ZoneVector::<Handle_2<String>>::new(zone);
        names.reserve(exports.number_of_elements() as usize);
        let mut skipped_then = false;
        let range = exports.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut key = TaggedObject::new();
                if !exports.to_key_read_only_roots::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Object, Handle<Object>>>>(roots, i, key.p()) {
                    break 'next;
                }
                // https://tc39.es/proposal-defer-import-eval/#sec-getmodulenamespace
                // Deferred namespaces never expose a "then" export, so that awaiting
                // import.defer() resolves to the namespace itself.
                if matches!(phase, ModuleImportPhase::Defer) && key.eq(roots.then_string().base.base.base) {
                    skipped_then = true;
                    break 'next;
                }
                names.push_back(Ptr::to(&mut handle::<_, Handle_2<String>>(
                    cast::<String, Object, _, Tagged<String>>(key),
                    isolate,
                )));
            }
            begin.inc();
        }
        // DCHECK_EQ(static_cast<int>(names.size()), exports->NumberOfElements() - (skipped_then ? 1 : 0));
        // Sort them alphabetically.
        sort_with_comp_ptr_2(names.begin_mut(), names.end_mut(), move |a: Handle_2<String>, b: Handle_2<String>| {
            matches!(
                String::compare(isolate, DirectHandle::from_handle(a), DirectHandle::from_handle(b)),
                ComparisonResult::LessThan
            )
        });
        // Create the namespace object (initially empty).
        let ns: DirectHandle<JSModuleNamespace> = if matches!(phase, ModuleImportPhase::Evaluation) {
            isolate.factory().new_js_module_namespace()
        } else {
            <DirectHandle<JSModuleNamespace>>::from_direct_handle_js_deferred_module_namespace(
                isolate.factory().new_js_deferred_module_namespace(),
            )
        };
        ns.set_module(module.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        ns_cell
            .arrow()
            .arrow()
            .arrow()
            .set_value(TaggedObject::from_tagged_impl(ns.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // Create the properties in the namespace object. Transition the object
        // to dictionary mode so that property addition is faster.
        let attr = DONT_DELETE;
        JSObject::normalize_properties(
            isolate,
            DirectHandle::from_direct_handle_js_module_namespace(ns),
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            names.size() as i32,
            c"JSModuleNamespace".p(),
        );
        JSObject::normalize_elements(isolate, DirectHandle::from_direct_handle_js_module_namespace(ns));
        let module_namespace_property_accessor =
            <DirectHandle<AccessorInfo>>::from_handle(isolate.factory().module_namespace_property_accessor());
        for name in rt::each(names.begin_mut(), names.end_mut()) {
            let mut index: u32 = 0;
            if name.as_array_index(index.p()) {
                JSObject::set_normalized_element(
                    DirectHandle::from_direct_handle_js_module_namespace(ns),
                    index,
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(
                        module_namespace_property_accessor,
                    ),
                    PropertyDetails::with_kind(PropertyKind::Accessor, attr, PropertyCellType::Mutable, 0),
                );
            } else {
                JSObject::set_normalized_property(
                    DirectHandle::from_direct_handle_js_module_namespace(ns),
                    DirectHandle::from_handle_string(*name),
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_info(
                        module_namespace_property_accessor,
                    ),
                    PropertyDetails::with_kind(PropertyKind::Accessor, attr, PropertyCellType::Mutable, 0),
                )
                .check();
            }
        }
        JSObject::prevent_extensions(
            isolate,
            DirectHandle::from_direct_handle_js_module_namespace(ns),
            ShouldThrow::ThrowOnError,
        )
        .to_checked();
        // Optimize the namespace object as a prototype, for two reasons:
        // - The object's map is guaranteed not to be shared. ICs rely on this.
        // - We can store a pointer from the map back to the namespace object.
        //   Turbofan can use this for inlining the access.
        JSObject::optimize_as_prototype(DirectHandle::from_direct_handle_js_module_namespace(ns), true);
        let proto_info =
            Map::get_or_create_prototype_info(DirectHandle::from_direct_handle_js_module_namespace(ns), isolate);
        proto_info.set_module_namespace(TaggedUnion::from_tagged(ns.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        ns
    }
}

impl JSModuleNamespace {
    pub unsafe fn has_export(&self, isolate: Ptr<Isolate>, name: DirectHandle<String>) -> bool {
        let object = DirectHandle::<Object, Handle<Object>>::with_object_object(
            self.module().exports().lookup(DirectHandle::from_direct_handle(name)),
            isolate,
        );
        !is_the_hole_object(object.deref_object())
    }

    /// Retrieve the value exported by [module] under the given [name]. If there is
    /// no such export, return just(undefined). If the export is uninitialized,
    /// schedule an exception and return Nothing.
    pub unsafe fn get_export(&self, isolate: Ptr<Isolate>, name: DirectHandle<String>) -> MaybeDirectHandle<Object> {
        let object = DirectHandle::<Object, Handle<Object>>::with_object_object(
            self.module().exports().lookup(DirectHandle::from_direct_handle(name)),
            isolate,
        );
        if is_the_hole_object(object.deref_object()) {
            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
        }
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            cast::<Cell, Object, _, Tagged<Cell>>(object.deref_object()).value(),
            isolate,
        );
        if is_tdz_hole_object(value.deref_object()) {
            // According to https://tc39.es/ecma262/#sec-InnerModuleLinking
            // step 10 and
            // https://tc39.es/ecma262/#sec-source-text-module-record-initialize-environment
            // step 8-25, variables must be declared in Link. And according to
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-get-p-receiver,
            // here accessing uninitialized variable error should be thrown.
            throw_new_error!(
                isolate,
                new_reference_error_with_args_string_direct_handle(
                    MessageTemplate::AccessedUninitializedVariable,
                    name
                )
            );
        }
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    /// Counts an access to a missing `default` export on the namespace [it] starts
    /// at, when that module has an `export * from '...'` statement. Such a
    /// `default` is absent today because `export *` skips it, but would resolve to
    /// the star-exported default (if it exists) under the export-star-default
    /// proposal (https://github.com/tc39/proposal-export-star-default).
    /// Called from [[Get]] and [[has_property]]. Only valid while [it] is in the
    /// LookupIterator::MODULE_NAMESPACE state.
    pub unsafe fn maybe_count_missing_default_with_star_export(it: Ptr<LookupIterator>) {
        rt::dcheck!(matches!(it.state(), LookupIteratorState::MODULE_NAMESPACE));
        if it.is_element() {
            return;
        }
        let isolate = it.isolate();
        let default_string =
            <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().default_string());
        if it.name().deref().base.base.ne(default_string.deref().base.base) {
            return;
        }
        let ns = it.get_holder::<Self, Handle_2<Self>>();
        if ns.has_export(isolate, default_string) {
            return;
        }
        let module = ns.module();
        if !is_source_text_module_heap_object(module.base) {
            return;
        }
        if !cast::<SourceTextModule, Module, _, Tagged<SourceTextModule>>(module).info().has_star_exports() {
            return;
        }
        isolate.count_usage(UseCounterFeature::ModuleNamespaceMissingDefaultWithStarExport);
    }

    /// Return the (constant) property attributes for the referenced property,
    /// which is assumed to correspond to an export. If the export is
    /// uninitialized, schedule an exception and return Nothing.
    pub unsafe fn get_property_attributes(it: Ptr<LookupIterator>) -> Maybe<u32> {
        let object = it.get_holder::<Self, Handle_2<Self>>();
        let name = cast::<String, Name, _, DirectHandle<String>>(it.get_name());
        rt::dcheck!(
            matches!(it.state(), LookupIteratorState::ACCESSOR)
                || matches!(it.state(), LookupIteratorState::MODULE_NAMESPACE)
        );
        let isolate = it.isolate();
        let lookup = DirectHandle::<Object, Handle<Object>>::with_object_object(
            object.module().exports().lookup(DirectHandle::from_direct_handle(name)),
            isolate,
        );
        if is_the_hole_object(lookup.deref_object()) {
            return just(ABSENT);
        }
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            cast::<Cell, Object, _, DirectHandle<Cell>>(lookup).value(),
            isolate,
        );
        if is_tdz_hole_object(value.deref_object()) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_reference_error_with_args_string_direct_handle(MessageTemplate::NotDefined, name)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<PropertyAttributes>();
        }
        if is_js_deferred_module_namespace_heap_object(object.deref().base) {
            just(DONT_DELETE)
        } else {
            just(it.property_attributes())
        }
    }
}

impl JSDeferredModuleNamespace {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GetModuleExportsList
    pub unsafe fn evaluate_module_sync(isolate: Ptr<Isolate>, holder: DirectHandle<Self>) {
        // Callers check isolate->has_exception().
        use_!(Use::new(Ptr::to(&mut Module::evaluate_module_sync(isolate, handle(holder.module(), isolate)))));
    }

    pub unsafe fn triggers_evaluation(it: Ptr<LookupIterator>) -> bool {
        let ns = it.get_holder::<JSModuleNamespace, Handle_2<JSModuleNamespace>>();
        if is_js_deferred_module_namespace_heap_object(ns.deref().base) {
            let isolate = it.isolate();
            let name = it.get_name();
            // https://tc39.es/proposal-defer-import-eval/#sec-IsSymbolLikeNamespaceKey
            if name.deref().base.base.eq(ReadOnlyRoots::from_isolate(isolate).then_string().base.base.base)
                || is_symbol_heap_object(name.deref().base)
            {
                return false;
            }
            return !matches!(ns.module().status(), ModuleStatus::Evaluated);
        }
        false
    }
}

impl JSModuleNamespace {
    /// ES
    /// https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
    pub unsafe fn define_own_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Self>,
        key: DirectHandle<Object, Handle<Object>>,
        desc: Ptr<PropertyDescriptor>,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. If Type(P) is Symbol, return OrdinaryDefineOwnProperty(O, P, Desc).
        if is_symbol(key.deref_object()) {
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::from_direct_handle_js_module_namespace(object),
                key,
                desc,
                should_throw,
            );
        }
        // 2. Let current be ? O.[[GetOwnProperty]](P).
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct_direct_handle_2::<Object>(isolate, key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_module_namespace(object),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        let mut current = PropertyDescriptor::new();
        let has_own = JSReceiver::get_own_property_descriptor(it, current.p());
        maybe_return!(has_own, nothing::<bool>());
        // 3. If current is undefined, return false.
        // 4. If Desc.[[Configurable]] is present and has value true, return false.
        // 5. If Desc.[[Enumerable]] is present and has value false, return false.
        // 6. If ! IsAccessorDescriptor(Desc) is true, return false.
        // 7. If Desc.[[Writable]] is present and has value false, return false.
        // 8. If Desc.[[Value]] is present, return
        //    SameValue(Desc.[[Value]], current.[[Value]]).
        if !has_own.from_just()
            || (desc.has_configurable() && desc.configurable())
            || (desc.has_enumerable() && !desc.enumerable())
            || PropertyDescriptor::is_accessor_descriptor(desc)
            || (desc.has_writable() && !desc.writable())
            || (desc.has_value() && !Object::same_value(desc.value().deref().base, current.value().deref().base))
        {
            return_failure!(
                isolate,
                get_should_throw(isolate, should_throw),
                new_type_error_with_args_object_direct_handle(MessageTemplate::RedefineDisallowed, key)
            );
        }
        just(true)
    }
}

impl Module {
    /// Returns if this module or any transitively requested module is [[Async]],
    /// i.e. has a top-level await.
    pub unsafe fn is_graph_async(&self, isolate: Ptr<Isolate>) -> bool {
        // Only SourceTextModules may be async.
        if !is_heap_object::<SourceTextModule, CastTraitsSourceTextModule>(self.p().cast()) {
            return false;
        }
        let root = cast_ptr::<SourceTextModule, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        rt::dcheck!(Self::status(&root) as i32 >= ModuleStatus::Linked as i32);
        rt::object!(zone = Zone::construct(isolate.allocator(), c"IsGraphAsync".p()));
        let bucket_count: usize = 2;
        rt::object!(visited = ZoneUnorderedSetSourceTextModule::construct(zone, bucket_count));
        let worklist = ZoneVector::<Tagged<SourceTextModule>>::new(zone);
        UnorderedSetSourceTextModule::insert_copy(&*visited, root.p());
        worklist.push_back_copy(root.p());
        loop {
            let current = *worklist.back_mut();
            worklist.pop_back();
            rt::dcheck!(Self::status(&current) as i32 >= ModuleStatus::Linked as i32);
            if current.has_toplevel_await() {
                return true;
            }
            let requested_modules = current.requested_modules();
            let requested_modules_len = *Ptr::to(&mut requested_modules.ulength()).value_move();
            for i in 0..requested_modules_len {
                let raw_descendant = requested_modules.get(i);
                // The current module must have been linked as the root has been linked.
                // If the request is a source phase import, the descendant can be a
                // JavaScript object, and it can not be async. Skip it.
                // If the request is an evaluation phase import, the descendant can be
                // either a SourceTextModule or a SyntheticModule. Visit it if it is a
                // SourceTextModule.
                if is_source_text_module(raw_descendant) {
                    let descendant = cast::<SourceTextModule, Object, _, Tagged<SourceTextModule>>(raw_descendant);
                    let cycle = !UnorderedSetSourceTextModule::insert_copy(&*visited, descendant.p()).second;
                    if !cycle {
                        worklist.push_back_copy(descendant.p());
                    }
                }
            }
            if worklist.empty() {
                break;
            }
        }
        false
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/module.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
