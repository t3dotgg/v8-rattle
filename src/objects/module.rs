// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/module-inl.h, src/objects/module.cc, src/objects/module.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing_2};
use crate::include::v8_promise::{PromiseRejectEvent, PromiseState};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::OptionalSuppressDebug;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_set::{UnorderedSetModuleHandleEqual, UnorderedSetSourceTextModule};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AllocationType, MinimumCapacity, ShouldThrow, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::include::v8_maybe::nothing_bool;
use crate::src::copies::lib::algorithm::sort_with_comp_string;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, maybe_return, return_failure, stack_check};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleModule, DirectHandleSourceTextModuleEvaluatingAsync, DirectHandleSyntheticModule, Handle,
    direct_handle_tagged, handle, unchecked_cast, unchecked_cast_direct_handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::objects;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    AllowFromModule, cast, cast_ptr, checked_cast_handle, checked_cast_union_2, is_2, is_heap_object,
    try_cast_direct_handle, try_cast_in_state, try_cast_module_handle, try_cast_module_in_state,
    try_cast_object_handle, try_cast_tagged,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::debug_objects::ExecutionMode;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    BaseShape, HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{
    HeapObject, is_js_deferred_module_namespace_heap_object, is_js_module_namespace, is_js_promise_heap_object,
    is_js_receiver, is_source_text_module, is_source_text_module_heap_object, is_symbol, is_symbol_heap_object,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsSourceTextModule, ComparisonResult, Object, PropertyNormalizationMode, WriteBarrierMode, get_should_throw,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_tdz_hole_object, is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, DONT_DELETE, PropertyAttributes, PropertyCellType, PropertyDetails, PropertyKind,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{
    GetStalledTopLevelAwaitMessagesClosure, ModuleRequest, ResolveSet, SourceTextModule,
    SourceTextModuleAsyncModuleExecutionFulfilledClosure, SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
    SourceTextModuleAsyncModuleExecutionRejectedClosure, SourceTextModuleAsyncModuleExecutionRejectedClosure_2,
    SourceTextModuleEvaluateClosure, SourceTextModuleEvaluateClosure_2, SourceTextModuleFinishInstantiateClosure,
    SourceTextModuleFinishInstantiateClosure_2, SourceTextModuleInfo, SourceTextModuleInnerModuleEvaluationClosure,
    SourceTextModuleInnerModuleEvaluationClosure_2, SourceTextModuleInnerModuleEvaluationClosure_3,
    SourceTextModuleInnerModuleEvaluationClosure_4, SourceTextModuleInnerModuleEvaluationClosure_5,
    SourceTextModuleInnerModuleEvaluationClosure_6, SourceTextModuleInnerModuleEvaluationClosure_7,
    SourceTextModuleInnerModuleEvaluationClosure_8, SourceTextModuleIsModuleSCCEvaluatedClosure,
    SourceTextModuleIsModuleSCCEvaluatedClosure_2, SourceTextModuleIsModuleSCCEvaluatedClosure_3,
    SourceTextModuleReadyForSyncExecutionClosure, SourceTextModuleReadyForSyncExecutionClosure_2,
    SourceTextModuleReadyForSyncExecutionClosure_3, SourceTextModuleReadyForSyncExecutionClosure_4,
};
use crate::src::objects::string::String;
use crate::src::objects::struct_::Struct;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSourceTextModulePreLinking, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{JSAny, Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneUnorderedSetSourceTextModule, ZoneVector};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_object, v8_script};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::MaybeLocal;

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
    ) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_script::Module>> {
        &raw const self.module_callback_bytes
            as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_script::Module>>
    }

    #[inline(always)]
    pub unsafe fn source_callback(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_object::Object>> {
        &raw const self.source_callback_bytes
            as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<v8_object::Object>>
    }

    #[inline(always)]
    pub unsafe fn module_callback_by_index(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_script::Module>> {
        &raw const self.module_callback_by_index_bytes
            as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_script::Module>>
    }

    #[inline(always)]
    pub unsafe fn source_callback_by_index(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_object::Object>> {
        &raw const self.source_callback_by_index_bytes
            as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<v8_object::Object>>
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ModuleOverloaded<Ts0, Ts1> {
    pub isolate_bytes: [u8; 8],
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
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
    pub unsafe fn transition_status_synthetic_module<const STATES0: i32, const TO: i32>(
        module: DirectHandle<InState<SyntheticModule, STATES0>>,
    ) -> DirectHandle<InState<SyntheticModule, TO>> {
        rt::check!(
            Self::status(module.arrow().arrow().arrow() as *const Self) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::set_status_internal(module.arrow().arrow().arrow() as *mut Self, ModuleStatus::from_raw(TO));
        unchecked_cast_direct_handle::<InState<SyntheticModule, STATES0>, InState<SyntheticModule, TO>>(module)
    }

    #[inline]
    pub unsafe fn transition_status<ModuleT: Copy, const STATES0: i32, const TO: i32>(
        module: Handle<InState<ModuleT, STATES0>>,
    ) -> Handle<InState<ModuleT, TO>> {
        rt::check!(
            Self::status(module.arrow().arrow() as *const Self) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::set_status_internal(module.arrow().arrow() as *mut Self, ModuleStatus::from_raw(TO));
        unchecked_cast::<InState<ModuleT, STATES0>, InState<ModuleT, TO>>(module)
    }

    /// Transitions from Evaluating or EvaluatingAsync to EvaluatedError.
    /// Records [error] as {exception} (null for a termination exception) and, for
    /// source text modules, drops the generator and ends async evaluation.
    #[inline]
    pub unsafe fn record_error<ModuleT: Copy, const STATES0: i32>(
        isolate: *mut Isolate,
        module: DirectHandle<InState<ModuleT, STATES0>>,
        error: DirectHandle<Object>,
    ) -> DirectHandle<InState<ModuleT, { ModuleStatus::EvaluatedError as i32 }>> {
        rt::check!(
            Self::status(module.arrow().arrow().arrow() as *const Self) as i32 == STATES0,
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::record_error_internal(module.arrow().arrow().arrow() as *mut Self, isolate, error.deref_object());
        unchecked_cast_direct_handle::<
            InState<ModuleT, STATES0>,
            InState<ModuleT, { ModuleStatus::EvaluatedError as i32 }>,
        >(module)
    }

    /// Dispatches [module] to the handler in [handlers...] whose
    /// Handle/DirectHandle<InState<ModuleT, kStates...>> parameter matches
    /// module->status(). Any status not handled by [handlers...] (including
    /// out-of-range values from heap corruption) crashes reliably, naming the
    /// actual and expected statuses in all build modes.
    #[inline]
    pub unsafe fn match_state<Handlers0: Copy, Handlers1: Copy, T: Copy>(
        module: Handle<SourceTextModule>,
        handlers: *mut Handlers0,
        handlers_2: *mut Handlers1,
    ) where
        Handlers1: Call,
    {
        let handled_mask: u32 = 160;
        let mut overloaded: T = {
            rt::local!(v, T);
            *(v as *mut Handlers1) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                <Handlers1 as Call>::call(
                    &raw mut overloaded as *const Handlers1,
                    unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module),
                );
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => return,
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn is_state_in_linking(s: ModuleStatus) -> bool {
        matches!(s, ModuleStatus::PreLinking) || matches!(s, ModuleStatus::Linking)
    }
}

impl UserResolveCallbacks {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            module_callback_bytes: [0; 8],
            source_callback_bytes: [0; 8],
            module_callback_by_index_bytes: [0; 8],
            source_callback_by_index_bytes: [0; 8],
        };
        *this.module_callback() = None;
        *this.source_callback() = None;
        *this.module_callback_by_index() = None;
        *this.source_callback_by_index() = None;
        this
    }
}

impl Module {
    #[inline]
    pub unsafe fn transition_status_module(
        module: DirectHandle<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) -> DirectHandle<InState<Self, { ModuleStatus::Unlinked as i32 }>> {
        rt::check!(
            matches!(Self::status(module.arrow().arrow().arrow() as *const Self), ModuleStatus::PreLinking)
                || matches!(Self::status(module.arrow().arrow().arrow() as *const Self), ModuleStatus::Linking),
            v8_fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::set_status_internal(module.arrow().arrow().arrow() as *mut Self, ModuleStatus::Unlinked);
        unchecked_cast_direct_handle::<
            InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
            InState<Self, { ModuleStatus::Unlinked as i32 }>,
        >(module)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState<ModuleT, const STATES0: i32> {
    pub base: ModuleT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState3<ModuleT, const STATES0: i32, const STATES1: i32, const STATES2: i32> {
    pub base: ModuleT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InStateLinked<const STATES0: i32> {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState2<ModuleT, const STATES0: i32, const STATES1: i32> {
    pub base: ModuleT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InState_2<ModuleT, const STATES0: i32, const STATES1: i32, const STATES2: i32> {
    pub base: ModuleT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsInState<To> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<To>,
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
        if !Module::is_state_in::<N>(Module::status(value.arrow() as *const Module)) {
            return false;
        }
        is_2::<InState<Module, N>, TaggedHeapObject, SourceTextModule, CastTraitsSourceTextModule, ()>(value)
    }
}

impl<const N: i32, const M: i32, const K: i32> CastTraitsInState<InState_2<SourceTextModule, N, M, K>> {
    #[inline]
    pub unsafe fn allow_from(value: Tagged<SourceTextModule>) -> bool {
        if !Module::is_state_in_2::<N, M, K>(Module::status(value.arrow() as *const Module)) {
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
        if !Module::is_state_in_linking(Module::status(value.arrow() as *const Module)) {
            return false;
        }
        is_2::<
            InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
            TaggedHeapObject,
            SourceTextModule,
            CastTraitsSourceTextModule,
            (),
        >(value)
    }

    #[inline]
    pub unsafe fn allow_from_source_text_module(value: TaggedSourceTextModulePreLinking) -> bool {
        if !Module::is_state_in_linking(Module::status(value.arrow() as *const Module)) {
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
        >(Module::status(value.arrow()))
        {
            return false;
        }
        is_2::<Module, TaggedHeapObject, SyntheticModule, objects::CastTraitsSyntheticModule, ()>(value)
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

rt::forward!(CastTraitsInState<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> as AllowFromModule<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>: allow_from(value: Tagged<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>) -> bool = CastTraitsInState::<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>::allow_from);
rt::forward!(CastTraitsInState<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>> as AllowFromModule<InState_2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }, { ModuleStatus::Linked as i32 }>>: allow_from(value: TaggedSourceTextModulePreLinking) -> bool = CastTraitsInState::<InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>::allow_from_source_text_module);
rt::forward!(CastTraitsSyntheticModule as AllowFromModule<Module>: allow_from(value: Tagged<Module>) -> bool = Self::allow_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSModuleNamespace {
    pub base: JSSpecialObject,
    pub module: TaggedMember<Module>,
}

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

impl ScriptOrModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn resource_name(this: *const Self) -> TaggedObject { (*this).resource_name.load_object() }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> Tagged<FixedArray> { (*this).host_defined_options.load() }
}

impl SourceTextModule {
    /// Whether or not this module contains a toplevel await. Set during module
    /// creation and does not change afterwards.
    #[inline]
    pub unsafe fn has_toplevel_await(this: *const Self) -> bool {
        Self::flags(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_has_toplevel_await(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn async_evaluation_ordinal(this: *const Self) -> u32 {
        Self::flags(this)
            .base
            .get::<u32, 1, 30, { BitField::<u32, 1, 30, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_1 }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_async_evaluation_ordinal(this: *mut Self, value: u32) {
        Self::set_flags(this, Self::flags(this).base.with_u32::<1, 30, { BitField::<u32, 1, 30, u32>::MASK_U32 }, { BitField::<u32, 1, 30, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(value));
    }
}

impl ModuleRequest {
    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { Self::flags(this).position() }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase {
        let value = Self::flags(this).phase();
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
    pub unsafe fn call(self, module: Tagged<Module>) -> usize { Module::hash(module.arrow()) as usize }
}

impl SourceTextModule {
    /// Get the SourceTextModuleInfo associated with the code.
    #[inline]
    pub unsafe fn info(this: *const Self) -> Tagged<SourceTextModuleInfo> {
        ScopeInfo::module_descriptor_info(
            SharedFunctionInfo::scope_info(Self::get_shared_function_info(this).arrow()).arrow(),
        )
    }
}

impl SourceTextModuleInfo {
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::MODULE_REQUESTS_INDEX,
        ))
    }

    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::SPECIAL_EXPORTS_INDEX,
        ))
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::REGULAR_EXPORTS_INDEX,
        ))
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::REGULAR_IMPORTS_INDEX,
        ))
    }

    #[inline]
    pub unsafe fn namespace_imports(this: *const Self) -> Tagged<FixedArray> {
        cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::NAMESPACE_IMPORTS_INDEX,
        ))
    }

    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    #[inline]
    pub unsafe fn equals(this: *const Self, other: Tagged<Self>) -> bool {
        Self::regular_exports(this).base.base.eq(Self::regular_exports(other.arrow()).base.base)
            && Self::regular_imports(this).base.base.eq(Self::regular_imports(other.arrow()).base.base)
            && Self::special_exports(this).base.base.eq(Self::special_exports(other.arrow()).base.base)
            && Self::namespace_imports(this).base.base.eq(Self::namespace_imports(other.arrow()).base.base)
            && Self::module_requests(this).base.base.eq(Self::module_requests(other.arrow()).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleHash {
    pub _empty: u8,
}

impl ModuleHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, module: DirectHandle<Module>) -> usize {
        Module::hash(module.arrow().arrow().arrow()) as usize
    }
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

impl UnorderedModuleSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetModuleHandleEqual::destroy(this as *mut UnorderedSetModuleHandleEqual);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        UnorderedSetModuleHandleEqual::construct_with_n_hf(
            this as *mut UnorderedSetModuleHandleEqual,
            2,
            &rt::zeroed!(ModuleHandleHash),
            &rt::zeroed!(ModuleHandleEqual),
            &ZoneAllocator::<Handle<Module>>::new(zone),
        );
    }
}

impl rt::Destroy for UnorderedModuleSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedModuleSet) { UnorderedModuleSet::destroy(this) }
}

impl Module {
    #[inline]
    pub unsafe fn match_state_async_module_execution_rejected_closure(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModuleAsyncModuleExecutionRejectedClosure_2,
        handlers_2: *mut SourceTextModuleAsyncModuleExecutionRejectedClosure,
    ) {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloadedAsyncModuleExecutionRejectedClosure = {
            rt::local!(v, ModuleOverloadedAsyncModuleExecutionRejectedClosure);
            *(v as *mut SourceTextModuleAsyncModuleExecutionRejectedClosure) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                SourceTextModuleAsyncModuleExecutionRejectedClosure::call(
                    &raw mut overloaded as *const SourceTextModuleAsyncModuleExecutionRejectedClosure,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module),
                );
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
        handlers: *mut SourceTextModuleInnerModuleEvaluationClosure_6,
        handlers_2: *mut SourceTextModuleInnerModuleEvaluationClosure_8,
        handlers_3: *mut SourceTextModuleInnerModuleEvaluationClosure_7,
    ) -> bool {
        let handled_mask: u32 = 224;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2 = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2);
            *(v as *mut SourceTextModuleInnerModuleEvaluationClosure_6) = *handlers;
            *((v as *mut u8).add(offset_of!(
                ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2,
                isolate_bytes_
            )) as *mut SourceTextModuleInnerModuleEvaluationClosure_7) = *handlers_3;
            *v
        };
        let status = Self::status(module.arrow().arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleInnerModuleEvaluationClosure_6::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure_6,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleInnerModuleEvaluationClosure_8::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure_8,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
                    >(module),
                );
            }
            ModuleStatus::EvaluatedError => {
                return SourceTextModuleInnerModuleEvaluationClosure_7::call(
                    (&raw mut overloaded as *mut u8).add(offset_of!(
                        ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure_2,
                        isolate_bytes_
                    )) as *const SourceTextModuleInnerModuleEvaluationClosure_7,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>,
                    >(module),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_source_text_module_direct_handle_is_module_scc_evaluated_closure(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModuleIsModuleSCCEvaluatedClosure,
        handlers_2: *mut SourceTextModuleIsModuleSCCEvaluatedClosure_2,
        handlers_3: *mut SourceTextModuleIsModuleSCCEvaluatedClosure_3,
    ) -> bool {
        let handled_mask: u32 = 248;
        let mut overloaded = ModuleOverloadedIsModuleSCCEvaluatedClosure { _empty: 0 };
        let status = Self::status(module.arrow().arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return SourceTextModuleIsModuleSCCEvaluatedClosure::call(
                    &raw mut overloaded as *const SourceTextModuleIsModuleSCCEvaluatedClosure,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::Linked as i32 },
                            { ModuleStatus::Evaluating as i32 },
                        >,
                    >::from_direct_handle_source_text_module_in_state_source_text_module_in_state_linked(
                        unchecked_cast_direct_handle::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::Linked as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::Evaluating => {
                return SourceTextModuleIsModuleSCCEvaluatedClosure::call(
                    &raw mut overloaded as *const SourceTextModuleIsModuleSCCEvaluatedClosure,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::Linked as i32 },
                            { ModuleStatus::Evaluating as i32 },
                        >,
                    >::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
                        unchecked_cast_direct_handle::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleIsModuleSCCEvaluatedClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleIsModuleSCCEvaluatedClosure_2,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle_2(
                        unchecked_cast_direct_handle::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleIsModuleSCCEvaluatedClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleIsModuleSCCEvaluatedClosure_2,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_direct_handle_source_text_module_in_state_source_text_module_in_state_evaluating_async(
                        unchecked_cast_direct_handle::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return SourceTextModuleIsModuleSCCEvaluatedClosure_3::call(
                    &raw mut overloaded as *const SourceTextModuleIsModuleSCCEvaluatedClosure_3,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>,
                    >(module),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_2(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut GetStalledTopLevelAwaitMessagesClosure,
    ) {
        let handled_mask: u32 = 32;
        let mut overloaded: ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure = {
            rt::local!(v, ModuleOverloadedGetStalledTopLevelAwaitMessagesClosure);
            *(v as *mut GetStalledTopLevelAwaitMessagesClosure) = *handlers;
            *v
        };
        let status = Self::status(module.arrow().arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                GetStalledTopLevelAwaitMessagesClosure::call(
                    &raw mut overloaded as *const GetStalledTopLevelAwaitMessagesClosure,
                    unchecked_cast_direct_handle::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module),
                );
                return;
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_reset_graph_closure(
        module: Handle<Self>,
        handlers: *mut ModuleResetGraphClosure_2,
        handlers_2: *mut ModuleResetGraphClosure,
    ) {
        let handled_mask: u32 = 239;
        let mut overloaded: ModuleOverloaded<ModuleResetGraphClosure_2, ModuleResetGraphClosure> = {
            rt::local!(v, ModuleOverloaded<ModuleResetGraphClosure_2, ModuleResetGraphClosure>);
            *(v as *mut ModuleResetGraphClosure) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => return,
            ModuleStatus::PreLinking => {
                ModuleResetGraphClosure::call(&raw mut overloaded as *const ModuleResetGraphClosure, DirectHandle::<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>::from_handle_module_6(unchecked_cast::<Self, InState<Self, { ModuleStatus::PreLinking as i32 }>>(module)));
                return;
            }
            ModuleStatus::Linking => {
                ModuleResetGraphClosure::call(&raw mut overloaded as *const ModuleResetGraphClosure, DirectHandle::<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>::from_handle_module_5(unchecked_cast::<Self, InState<Self, { ModuleStatus::Linking as i32 }>>(module)));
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
        module: Handle<Self>,
        handlers: *mut ModulePrepareInstantiateClosure,
        handlers_2: *mut ModulePrepareInstantiateClosure_2,
    ) -> bool {
        let handled_mask: u32 = 235;
        let mut overloaded: ModuleOverloadedPrepareInstantiateClosure = {
            rt::local!(v, ModuleOverloadedPrepareInstantiateClosure);
            *(v as *mut ModulePrepareInstantiateClosure_2) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => {
                return ModulePrepareInstantiateClosure_2::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure_2,
                    unchecked_cast::<Self, InState<Self, { ModuleStatus::Unlinked as i32 }>>(module),
                );
            }
            ModuleStatus::PreLinking => {
                return ModulePrepareInstantiateClosure::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>::from_handle_module_6(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::PreLinking as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return ModulePrepareInstantiateClosure::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>::from_handle_module_3(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::Linked as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return ModulePrepareInstantiateClosure::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>::from_handle_module_4(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return ModulePrepareInstantiateClosure::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>::from_handle_module(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::Evaluated as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return ModulePrepareInstantiateClosure::call(
                    &raw mut overloaded as *const ModulePrepareInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>::from_handle_module_2(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatedError as i32 }>>(module),
                    ),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_finish_instantiate_closure(
        module: Handle<Self>,
        handlers: *mut ModuleFinishInstantiateClosure,
        handlers_2: *mut ModuleFinishInstantiateClosure_2,
    ) -> bool {
        let handled_mask: u32 = 238;
        let mut overloaded: ModuleOverloadedFinishInstantiateClosure = {
            rt::local!(v, ModuleOverloadedFinishInstantiateClosure);
            *(v as *mut ModuleFinishInstantiateClosure_2) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {
                return ModuleFinishInstantiateClosure_2::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure_2,
                    unchecked_cast::<Self, InState<Self, { ModuleStatus::PreLinking as i32 }>>(module),
                );
            }
            ModuleStatus::Linking => {
                return ModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::Linking as i32 }>>::from_handle_module_5(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::Linking as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Linked => {
                return ModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::Linking as i32 }>>::from_handle_module_3(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::Linked as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return ModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::Linking as i32 }>>::from_handle_module_4(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return ModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::Linking as i32 }>>::from_handle_module(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::Evaluated as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return ModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const ModuleFinishInstantiateClosure,
                    DirectHandle::<InStateLinked<{ ModuleStatus::Linking as i32 }>>::from_handle_module_2(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatedError as i32 }>>(module),
                    ),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_evaluate_closure(
        module: Handle<Self>,
        handlers: *mut ModuleEvaluateClosure_3,
        handlers_2: *mut ModuleEvaluateClosure_4,
        handlers_3: *mut ModuleEvaluateClosure_5,
        handlers_4: *mut ModuleEvaluateClosure_6,
    ) -> MaybeDirectHandle<JSPromise> {
        let handled_mask: u32 = 232;
        let mut overloaded: ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure);
            *(v as *mut ModuleEvaluateClosure_3) = *handlers;
            *((v as *mut u8)
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes_))
                as *mut ModuleEvaluateClosure_4) = *handlers_2;
            *((v as *mut u8)
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes__))
                as *mut ModuleEvaluateClosure_5) = *handlers_3;
            *((v as *mut u8)
                .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes___))
                as *mut ModuleEvaluateClosure_6) = *handlers_4;
            *v
        };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return ModuleEvaluateClosure_6::call(
                    (&raw mut overloaded as *mut u8).add(offset_of!(
                        ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure,
                        isolate_bytes___
                    )) as *const ModuleEvaluateClosure_6,
                    unchecked_cast::<Self, InState<Self, { ModuleStatus::Linked as i32 }>>(module),
                );
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return ModuleEvaluateClosure_3::call(
                    &raw mut overloaded as *const ModuleEvaluateClosure_3,
                    DirectHandle::<InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>::from_handle(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatingAsync as i32 }>>(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return ModuleEvaluateClosure_4::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes_))
                        as *const ModuleEvaluateClosure_4,
                    DirectHandle::<InState<Self, { ModuleStatus::Evaluated as i32 }>>::from_handle(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::Evaluated as i32 }>,
                    >(
                        module
                    )),
                );
            }
            ModuleStatus::EvaluatedError => {
                return ModuleEvaluateClosure_5::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosureEvaluateClosure, isolate_bytes__))
                        as *const ModuleEvaluateClosure_5,
                    DirectHandle::<InState<Self, { ModuleStatus::EvaluatedError as i32 }>>::from_handle(
                        unchecked_cast::<Self, InState<Self, { ModuleStatus::EvaluatedError as i32 }>>(module),
                    ),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_ready_for_sync_execution_closure_module(
        module: Handle<Self>,
        handlers: *mut SourceTextModuleReadyForSyncExecutionClosure,
        handlers_2: *mut SourceTextModuleReadyForSyncExecutionClosure_4,
    ) -> bool {
        let handled_mask: u32 = 216;
        let mut overloaded = ModuleOverloadedReadyForSyncExecutionClosure_2 { _empty: 0 };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return SourceTextModuleReadyForSyncExecutionClosure::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure,
                    DirectHandleModule::from_handle_module_3(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::Linked as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::Evaluating => {
                return SourceTextModuleReadyForSyncExecutionClosure_4::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure_4,
                    DirectHandle::<InState<Self, { ModuleStatus::Evaluating as i32 }>>::from_handle(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::Evaluating as i32 }>,
                    >(
                        module
                    )),
                );
            }
            ModuleStatus::EvaluatingAsync => {}
            ModuleStatus::Evaluated => {
                return SourceTextModuleReadyForSyncExecutionClosure::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure,
                    DirectHandleModule::from_handle_module(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::Evaluated as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatedError => {
                return SourceTextModuleReadyForSyncExecutionClosure::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure,
                    DirectHandleModule::from_handle_module_2(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::EvaluatedError as i32 }>,
                    >(module)),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_finish_instantiate_closure_2(
        module: Handle<Self>,
        handlers: *mut SourceTextModuleFinishInstantiateClosure,
        handlers_2: *mut SourceTextModuleFinishInstantiateClosure_2,
    ) {
        let handled_mask: u32 = 236;
        let mut overloaded: ModuleOverloadedFinishInstantiateClosure_2 = {
            rt::local!(v, ModuleOverloadedFinishInstantiateClosure_2);
            *(v as *mut SourceTextModuleFinishInstantiateClosure) = *handlers;
            *v
        };
        let status = Self::status(module.arrow().arrow());
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {
                SourceTextModuleFinishInstantiateClosure::call(
                    &raw mut overloaded as *const SourceTextModuleFinishInstantiateClosure,
                    DirectHandle::<InState<Self, { ModuleStatus::Linking as i32 }>>::from_handle(unchecked_cast::<
                        Self,
                        InState<Self, { ModuleStatus::Linking as i32 }>,
                    >(
                        module
                    )),
                );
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
    pub unsafe fn match_state_source_text_module_handle_evaluate_closure(
        module: Handle<SourceTextModule>,
        handlers: *mut ModuleEvaluateClosure_7,
        handlers_2: *mut ModuleEvaluateClosure,
        handlers_3: *mut ModuleEvaluateClosure_2,
    ) -> Handle<Self> {
        let handled_mask: u32 = 232;
        let mut overloaded: ModuleOverloadedEvaluateClosureEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosureEvaluateClosure);
            *(v as *mut ModuleEvaluateClosure) = *handlers_2;
            *((v as *mut u8).add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosure, isolate_bytes_))
                as *mut ModuleEvaluateClosure_2) = *handlers_3;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return ModuleEvaluateClosure_7::call(
                    &raw mut overloaded as *const ModuleEvaluateClosure_7,
                    unchecked_cast::<SourceTextModule, InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>(
                        module,
                    ),
                );
            }
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return ModuleEvaluateClosure::call(
                    &raw mut overloaded as *const ModuleEvaluateClosure,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_handle_source_text_module_handle(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::Evaluated => {
                return ModuleEvaluateClosure::call(
                    &raw mut overloaded as *const ModuleEvaluateClosure,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_handle_source_text_module_handle_2(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatedError => {
                return ModuleEvaluateClosure_2::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(ModuleOverloadedEvaluateClosureEvaluateClosure, isolate_bytes_))
                        as *const ModuleEvaluateClosure_2,
                    unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>,
                    >(module),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_evaluate_closure_move(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModuleEvaluateClosure_2,
        handlers_2: *mut SourceTextModuleEvaluateClosure,
    ) -> bool {
        let handled_mask: u32 = 96;
        let mut overloaded: ModuleOverloadedEvaluateClosure = {
            rt::local!(v, ModuleOverloadedEvaluateClosure);
            *(v as *mut SourceTextModuleEvaluateClosure) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleEvaluateClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleEvaluateClosure_2,
                    DirectHandle::<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>::from_handle(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleEvaluateClosure::call(
                    &raw mut overloaded as *const SourceTextModuleEvaluateClosure,
                    DirectHandle::<InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>::from_handle(
                        unchecked_cast::<SourceTextModule, InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>(
                            module,
                        ),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_async_module_execution_fulfilled_closure(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
        handlers_2: *mut SourceTextModuleAsyncModuleExecutionFulfilledClosure,
    ) -> Maybe<bool> {
        let handled_mask: u32 = 160;
        let mut overloaded: ModuleOverloaded<
            SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
            SourceTextModuleAsyncModuleExecutionFulfilledClosure,
        > = {
            rt::local!(v, ModuleOverloaded<SourceTextModuleAsyncModuleExecutionFulfilledClosure_2, SourceTextModuleAsyncModuleExecutionFulfilledClosure>);
            *(v as *mut SourceTextModuleAsyncModuleExecutionFulfilledClosure) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {}
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleAsyncModuleExecutionFulfilledClosure::call(
                    &raw mut overloaded as *const SourceTextModuleAsyncModuleExecutionFulfilledClosure,
                    unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module),
                );
            }
            ModuleStatus::Evaluated => {}
            ModuleStatus::EvaluatedError => {
                return SourceTextModuleAsyncModuleExecutionFulfilledClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleAsyncModuleExecutionFulfilledClosure_2,
                    DirectHandle::<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>::from_handle(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>,
                        >(module),
                    ),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_source_text_module_handle_inner_module_evaluation_closure(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModuleInnerModuleEvaluationClosure,
        handlers_2: *mut SourceTextModuleInnerModuleEvaluationClosure_3,
        handlers_3: *mut SourceTextModuleInnerModuleEvaluationClosure_4,
    ) -> bool {
        let handled_mask: u32 = 248;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure);
            *(v as *mut SourceTextModuleInnerModuleEvaluationClosure_3) = *handlers_2;
            *((v as *mut u8).add(offset_of!(
                ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure,
                dfs_index_bytes
            )) as *mut SourceTextModuleInnerModuleEvaluationClosure_4) = *handlers_3;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return SourceTextModuleInnerModuleEvaluationClosure_4::call(
                    (&raw mut overloaded as *mut u8).add(offset_of!(
                        ModuleOverloadedInnerModuleEvaluationClosureInnerModuleEvaluationClosure,
                        dfs_index_bytes
                    )) as *const SourceTextModuleInnerModuleEvaluationClosure_4,
                    unchecked_cast::<SourceTextModule, InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>(
                        module,
                    ),
                );
            }
            ModuleStatus::Evaluating => {
                return SourceTextModuleInnerModuleEvaluationClosure::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure,
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle_3(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleInnerModuleEvaluationClosure::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure,
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleInnerModuleEvaluationClosure::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure,
                    DirectHandleSourceTextModuleEvaluatingAsync::from_handle_source_text_module_handle_2(
                        unchecked_cast::<SourceTextModule, InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>>(
                            module,
                        ),
                    ),
                );
            }
            ModuleStatus::EvaluatedError => {
                return SourceTextModuleInnerModuleEvaluationClosure_3::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure_3,
                    DirectHandle::<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>::from_handle(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>,
                        >(module),
                    ),
                );
            }
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_inner_module_evaluation_closure(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModuleInnerModuleEvaluationClosure_5,
        handlers_2: *mut SourceTextModuleInnerModuleEvaluationClosure_2,
    ) -> bool {
        let handled_mask: u32 = 112;
        let mut overloaded: ModuleOverloadedInnerModuleEvaluationClosure = {
            rt::local!(v, ModuleOverloadedInnerModuleEvaluationClosure);
            *(v as *mut SourceTextModuleInnerModuleEvaluationClosure_5) = *handlers;
            *((v as *mut u8).add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                as *mut SourceTextModuleInnerModuleEvaluationClosure_2) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {}
            ModuleStatus::Evaluating => {
                return SourceTextModuleInnerModuleEvaluationClosure_5::call(
                    &raw mut overloaded as *const SourceTextModuleInnerModuleEvaluationClosure_5,
                    DirectHandle::<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>::from_handle(
                        unchecked_cast::<
                            SourceTextModule,
                            InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
                        >(module),
                    ),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleInnerModuleEvaluationClosure_2::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                        as *const SourceTextModuleInnerModuleEvaluationClosure_2,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_handle_source_text_module_handle(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleInnerModuleEvaluationClosure_2::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(ModuleOverloadedInnerModuleEvaluationClosure, isolate_bytes_))
                        as *const SourceTextModuleInnerModuleEvaluationClosure_2,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::EvaluatingAsync as i32 },
                            { ModuleStatus::Evaluated as i32 },
                        >,
                    >::from_handle_source_text_module_handle_2(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }

    #[inline]
    pub unsafe fn match_state_ready_for_sync_execution_closure_source_text_module(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModuleReadyForSyncExecutionClosure_3,
        handlers_2: *mut SourceTextModuleReadyForSyncExecutionClosure_2,
    ) -> bool {
        let handled_mask: u32 = 120;
        let mut overloaded: ModuleOverloadedReadyForSyncExecutionClosure = {
            rt::local!(v, ModuleOverloadedReadyForSyncExecutionClosure);
            *(v as *mut SourceTextModuleReadyForSyncExecutionClosure_2) = *handlers_2;
            *v
        };
        let status = Self::status(module.arrow().arrow() as *const Self);
        match status {
            ModuleStatus::Unlinked => {}
            ModuleStatus::PreLinking => {}
            ModuleStatus::Linking => {}
            ModuleStatus::Linked => {
                return SourceTextModuleReadyForSyncExecutionClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure_2,
                    DirectHandle::<
                        InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>,
                    >::from_handle_source_text_module_in_state_linked(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Linked as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::Evaluating => {
                return SourceTextModuleReadyForSyncExecutionClosure_3::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure_3,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::Evaluating as i32 },
                            { ModuleStatus::EvaluatingAsync as i32 },
                        >,
                    >::from_handle_source_text_module_handle_3(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatingAsync => {
                return SourceTextModuleReadyForSyncExecutionClosure_3::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure_3,
                    DirectHandle::<
                        InState2<
                            SourceTextModule,
                            { ModuleStatus::Evaluating as i32 },
                            { ModuleStatus::EvaluatingAsync as i32 },
                        >,
                    >::from_handle_source_text_module_handle(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::Evaluated => {
                return SourceTextModuleReadyForSyncExecutionClosure_2::call(
                    &raw mut overloaded as *const SourceTextModuleReadyForSyncExecutionClosure_2,
                    DirectHandle::<
                        InState2<SourceTextModule, { ModuleStatus::Linked as i32 }, { ModuleStatus::Evaluated as i32 }>,
                    >::from_handle_source_text_module_handle_2(unchecked_cast::<
                        SourceTextModule,
                        InState<SourceTextModule, { ModuleStatus::Evaluated as i32 }>,
                    >(module)),
                );
            }
            ModuleStatus::EvaluatedError => {}
        }
        Self::fatal_unexpected_status(status, handled_mask)
    }
}

pub trait Call: Sized {
    unsafe fn call(
        this: *const Self,
        evaluating_m: Handle<InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }>>,
    );
}

impl<ModuleT: Copy> InState2<ModuleT, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }> {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        Module::set_exports(&raw mut (*this).base.base, value, mode);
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
    pub unsafe fn set_star_exports(this: *mut Self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }

    #[inline]
    pub unsafe fn exports_finalized(this: *const Self) -> bool { Module::exports_finalized(this as *const Module) }
}

impl InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }> {
    #[inline]
    pub unsafe fn get_cycle_root(this: *const Self) -> Tagged<SourceTextModule> {
        checked_cast_union_2::<
            Union<SourceTextModule, TheHole>,
            TaggedHeapObject,
            Tagged<SourceTextModule>,
            SourceTextModule,
            CastTraitsSourceTextModule,
            (),
        >(SourceTextModule::cycle_root(this as *const SourceTextModule))
    }

    #[inline]
    pub unsafe fn get_cycle_root_with_isolate(this: *const Self, isolate: *mut Isolate) -> Handle<SourceTextModule> {
        handle::<Tagged<SourceTextModule>, SourceTextModule>(Self::get_cycle_root(this), isolate)
    }
}

impl InState<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }> {
    #[inline]
    pub unsafe fn get_cycle_root(this: *const Self) -> Tagged<SourceTextModule> {
        checked_cast_union_2::<
            Union<SourceTextModule, TheHole>,
            TaggedHeapObject,
            Tagged<SourceTextModule>,
            SourceTextModule,
            CastTraitsSourceTextModule,
            (),
        >(SourceTextModule::cycle_root(this as *const SourceTextModule))
    }

    #[inline]
    pub unsafe fn get_cycle_root_with_isolate(this: *const Self, isolate: *mut Isolate) -> Handle<SourceTextModule> {
        handle::<Tagged<SourceTextModule>, SourceTextModule>(Self::get_cycle_root(this), isolate)
    }

    #[inline]
    pub unsafe fn decrement_pending_async_dependencies(this: *mut Self) {
        SourceTextModule::decrement_pending_async_dependencies(this as *mut SourceTextModule);
    }
}

impl InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }> {
    #[inline]
    pub unsafe fn try_get_cycle_root(this: *const Self, isolate: *mut Isolate) -> MaybeHandle<SourceTextModule> {
        let root = SourceTextModule::cycle_root(this as *const SourceTextModule);
        if is_the_hole_tagged(root.base) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<SourceTextModule>(handle::<Tagged<SourceTextModule>, SourceTextModule>(
            cast::<
                TaggedUnion<Union<SourceTextModule, TheHole>>,
                Tagged<SourceTextModule>,
                SourceTextModule,
                Union<SourceTextModule, TheHole>,
            >(root),
            isolate,
        ))
    }
}

impl<const STATES0: i32> InState<SourceTextModule, STATES0> {
    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { SourceTextModule::dfs_index(this as *const SourceTextModule) }

    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 {
        SourceTextModule::dfs_ancestor_index(this as *const SourceTextModule)
    }

    #[inline]
    pub unsafe fn has_pending_async_dependencies(this: *mut Self) -> bool {
        SourceTextModule::has_pending_async_dependencies(this as *mut SourceTextModule)
    }
}

impl InState<SourceTextModule, { ModuleStatus::Linking as i32 }> {
    #[inline]
    pub unsafe fn update_dfs_ancestor_index(
        this: *mut Self,
        child: DirectHandle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>,
    ) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this).min(Self::dfs_ancestor_index(child.arrow().arrow().arrow())),
        );
    }
}

impl InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }> {
    #[inline]
    pub unsafe fn update_dfs_ancestor_index_2(
        this: *mut Self,
        child: DirectHandle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>,
    ) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this).min(Self::dfs_ancestor_index(child.arrow().arrow().arrow())),
        );
    }

    #[inline]
    pub unsafe fn increment_pending_async_dependencies(this: *mut Self) {
        SourceTextModule::increment_pending_async_dependencies(this as *mut SourceTextModule);
    }
}

impl SourceTextModule {
    /// Appends a parent module to the async parent modules ArrayList of an
    /// async-evaluating module.
    #[inline]
    pub unsafe fn add_async_parent_module(
        isolate: *mut Isolate,
        module: DirectHandle<
            InState2<Self, { ModuleStatus::Evaluating as i32 }, { ModuleStatus::EvaluatingAsync as i32 }>,
        >,
        parent: DirectHandle<InState<Self, { ModuleStatus::Evaluating as i32 }>>,
    ) {
        let async_parent_modules = DirectHandle::<ArrayList>::with_object(
            Self::async_parent_modules(module.arrow().arrow().arrow() as *const Self),
            isolate,
        );
        let new_array_list = ArrayList::add_object(
            isolate,
            async_parent_modules,
            DirectHandle::<Object>::from_direct_handle_source_text_module_in_state_source_text_module_direct_handle(
                parent,
            ),
            AllocationType::Young,
        );
        Self::set_async_parent_modules(
            module.arrow().arrow().arrow() as *mut Self,
            new_array_list.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns a SourceTextModule, the
    /// ith parent in depth first traversal order of a given async child.
    #[inline]
    pub unsafe fn get_async_parent_module(this: *mut Self, isolate: *mut Isolate, index: u32) -> Handle<Self> {
        let module = Handle::<Self>::with_object(
            cast::<TaggedObject, Tagged<Self>, Self, Object>(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                Self::async_parent_modules(this).arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                index,
            )),
            isolate,
        );
        module
    }

    /// Returns the number of async parent modules for a given async child.
    #[inline]
    pub unsafe fn async_parent_module_count(this: *mut Self) -> u32 {
        *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(Self::async_parent_modules(this).arrow()))
    }

    #[inline]
    pub unsafe fn has_async_evaluation_ordinal(this: *const Self) -> bool {
        Self::async_evaluation_ordinal(this) >= Self::FIRST_ASYNC_EVALUATION_ORDINAL
    }

    #[inline]
    pub unsafe fn has_pending_async_dependencies(this: *mut Self) -> bool { Self::pending_async_dependencies(this) > 0 }

    #[inline]
    pub unsafe fn increment_pending_async_dependencies(this: *mut Self) {
        Self::set_pending_async_dependencies(this, Self::pending_async_dependencies(this).wrapping_add(1));
    }

    #[inline]
    pub unsafe fn decrement_pending_async_dependencies(this: *mut Self) {
        Self::set_pending_async_dependencies(this, Self::pending_async_dependencies(this).wrapping_sub(1));
    }
}

impl Module {
    #[inline]
    pub unsafe fn exports(this: *const Self) -> Tagged<ObjectHashTable> { (*this).exports.load() }

    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged<ObjectHashTable>, mode: WriteBarrierMode) {
        check!(!Self::exports_finalized(this), c"!ExportsFinalized()");
        <TaggedMember<ObjectHashTable>>::store(&raw mut (*this).exports, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash.load_smi().value() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).hash,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> ModuleStatus {
        ModuleStatus::from_raw((*this).status.load_smi().value())
    }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).status,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> TaggedUnion<Union<Cell, Undefined>> {
        (*this).module_namespace.load_2()
    }

    #[inline]
    pub unsafe fn set_module_namespace(
        this: *mut Self,
        value: TaggedUnion<Union<Cell, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Cell, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).module_namespace,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn deferred_module_namespace(this: *const Self) -> TaggedUnion<Union<Cell, Undefined>> {
        (*this).deferred_module_namespace.load_2()
    }

    #[inline]
    pub unsafe fn set_deferred_module_namespace(
        this: *mut Self,
        value: TaggedUnion<Union<Cell, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Cell, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).deferred_module_namespace,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Once a module namespace (normal or deferred) has been created in
    /// get_module_namespace, all star exports have been fetched and {exports} is
    /// finalized (must not be mutated or rehashed as ICs index into it).
    #[inline]
    pub unsafe fn exports_finalized(this: *const Self) -> bool {
        let res = (!is_undefined(Self::module_namespace(this).base)
            && is_js_module_namespace(Cell::value(
                cast::<TaggedUnion<Union<Cell, Undefined>>, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                    Self::module_namespace(this),
                )
                .arrow(),
            )))
            || (!is_undefined(Self::deferred_module_namespace(this).base)
                && is_js_module_namespace(Cell::value(
                    cast::<TaggedUnion<Union<Cell, Undefined>>, Tagged<Cell>, Cell, Union<Cell, Undefined>>(
                        Self::deferred_module_namespace(this),
                    )
                    .arrow(),
                )));
        res
    }
}

impl JSModuleNamespace {
    #[inline]
    pub unsafe fn module(this: *const Self) -> Tagged<Module> { (*this).module.load() }

    #[inline]
    pub unsafe fn set_module(this: *mut Self, value: Tagged<Module>, mode: WriteBarrierMode) {
        <TaggedMember<Module>>::store(&raw mut (*this).module, &raw mut (*this).base.base.base.base.base, value, mode);
    }
}

impl Module {
    #[inline]
    pub unsafe fn exception(this: *const Self) -> TaggedObject { (*this).exception.load_object() }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).exception, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn top_level_capability(this: *const Self) -> TaggedUnion<Union<JSPromise, Undefined>> {
        (*this).top_level_capability.load_2()
    }

    #[inline]
    pub unsafe fn set_top_level_capability(
        this: *mut Self,
        value: TaggedUnion<Union<JSPromise, Undefined>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<JSPromise, Undefined>>>::store_heap_object_ptr(
            &raw mut (*this).top_level_capability,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Human-readable name of [status]; "<invalid>" for out-of-range values.
    pub unsafe fn status_string(status: ModuleStatus) -> *const i8 {
        match status {
            ModuleStatus::Unlinked => c"Unlinked".as_ptr(),
            ModuleStatus::PreLinking => c"PreLinking".as_ptr(),
            ModuleStatus::Linking => c"Linking".as_ptr(),
            ModuleStatus::Linked => c"Linked".as_ptr(),
            ModuleStatus::Evaluating => c"Evaluating".as_ptr(),
            ModuleStatus::EvaluatingAsync => c"EvaluatingAsync".as_ptr(),
            ModuleStatus::Evaluated => c"Evaluated".as_ptr(),
            ModuleStatus::EvaluatedError => c"EvaluatedError".as_ptr(),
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
                    rt::temp!(t, string);
                    stringstream::str(t.p(), expected);
                    !string::empty(t.live())
                } {
                    print_str(
                        (expected as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", ".as_ptr(),
                    );
                }
                print_str(
                    (expected as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Self::status_string(ModuleStatus::from_raw(s)),
                );
            }
            s += 1;
        }
        // Multi-argument FATAL keeps its message in all build modes, so the crash
        // signature names the offending state.
        {
            rt::temp!(t, string);
            v8_fatal(
                c"Module in unexpected status %s (%d), expected one of {%s}".as_ptr(),
                rt::va!(
                    Self::status_string(status),
                    status as i32,
                    string::data_mut({
                        stringstream::str(t.p(), expected);
                        t.live()
                    })
                ),
            )
        }
    }

    pub unsafe fn set_status_internal(this: *mut Self, new_status: ModuleStatus) {
        Self::set_status(this, new_status as i32);
    }

    pub unsafe fn record_error_internal(this: *mut Self, isolate: *mut Isolate, error: TaggedObject) {
        let mut self_ = <Tagged<SourceTextModule>>::new();
        if try_cast_tagged::<
            Self,
            TaggedHeapObject,
            Tagged<SourceTextModule>,
            SourceTextModule,
            CastTraitsSourceTextModule,
            (),
        >(<Tagged<Self>>::from_ptr(this), &raw mut self_)
        {
            // Revert to minimal SFI in case we have already been instantiating or
            // evaluating.
            SourceTextModule::set_code(
                self_.arrow(),
                <TaggedUnion<Union3<SharedFunctionInfo, JSFunction, JSGeneratorObject>>>::from_tagged::<
                    SharedFunctionInfo,
                >(SourceTextModule::get_shared_function_info(self_.arrow())),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        Self::set_status_internal(this, ModuleStatus::EvaluatedError);
        if Isolate::is_catchable_by_javascript(isolate, error) {
            Self::set_exception(this, error, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            // v8::TryCatch uses `null` for termination exceptions.
            Self::set_exception(
                this,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn reset_graph(mut isolate: *mut Isolate, module: Handle<Self>) {
        Self::match_state_reset_graph_closure(
            module,
            &mut ModuleResetGraphClosure_2 { _empty: 0 },
            &mut ModuleResetGraphClosure { isolate: &raw mut isolate },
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
    pub isolate: *mut *mut Isolate,
}

impl ModuleResetGraphClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) {
        let mut stm = DirectHandle::<SourceTextModule>::new();
        if !try_cast_direct_handle::<
            InState2<Module, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
            SourceTextModule,
            CastTraitsSourceTextModule,
        >(m, &raw mut stm)
        {
            Module::reset(*(*this).isolate, m);
            return;
        }
        // Reset() clears requested_modules, so read it beforehand.
        let requested_modules = DirectHandle::<FixedArray>::with_object(
            SourceTextModule::requested_modules(stm.arrow().arrow().arrow()),
            *(*this).isolate,
        );
        Module::reset(*(*this).isolate, m);
        let requested_modules_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            requested_modules.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..requested_modules_len {
            let descendant = Handle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    requested_modules.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                *(*this).isolate,
            );
            let mut requested_module = Handle::<Module>::new();
            if try_cast_object_handle::<Module>(descendant, &raw mut requested_module) {
                Module::reset_graph(*(*this).isolate, requested_module);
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
        isolate: *mut Isolate,
        module: DirectHandle<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>,
    ) {
        // The namespace cells could have been created during resolve_export for
        // 'export * as ns', reset them here.
        Self::set_module_namespace(
            module.arrow().arrow().arrow() as *mut Self,
            <TaggedUnion<Union<Cell, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::set_deferred_module_namespace(
            module.arrow().arrow().arrow() as *mut Self,
            <TaggedUnion<Union<Cell, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let mut stm = DirectHandle::<
            InState2<SourceTextModule, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
        >::new();
        if !try_cast_in_state::<InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>>(
            module,
            &raw mut stm,
        ) {
            let exports = DirectHandle::<ObjectHashTable>::from_handle(HashTable::<
                ObjectHashTable,
                ObjectHashTableShape,
            >::make(
                isolate,
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    SyntheticModule::export_names(
                        cast::<
                            Tagged<
                                InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
                            >,
                            Tagged<SyntheticModule>,
                            SyntheticModule,
                            InState2<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>,
                        >(module.deref())
                        .arrow(),
                    )
                    .arrow() as *const FixedArrayBase,
                )),
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
            InState2::<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>::set_exports(
                module.arrow().arrow().arrow(),
                exports.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Self::transition_status_module(module);
            return;
        }
        let exports =
            DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                isolate,
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    SourceTextModule::regular_exports(stm.arrow().arrow().arrow() as *const SourceTextModule).arrow()
                        as *const FixedArrayBase,
                )),
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        SourceTextModule::reset(isolate, stm);
        InState2::<Self, { ModuleStatus::PreLinking as i32 }, { ModuleStatus::Linking as i32 }>::set_exports(
            module.arrow().arrow().arrow(),
            exports.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::transition_status_module(module);
    }

    /// The exception in the case {status} is EvaluatedError.
    pub unsafe fn get_exception(this: *mut Self) -> TaggedObject { Self::exception(this) }

    pub unsafe fn resolve_export(
        isolate: *mut Isolate,
        module: Handle<Self>,
        module_specifier: DirectHandle<String>,
        export_name: Handle<String>,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut ResolveSet,
    ) -> MaybeHandle<Cell> {
        let mut stm = Handle::<SourceTextModule>::new();
        if try_cast_module_handle(module, &raw mut stm) {
            SourceTextModule::resolve_export(
                isolate,
                checked_cast_handle::<
                    SourceTextModule,
                    InState_2<
                        SourceTextModule,
                        { ModuleStatus::PreLinking as i32 },
                        { ModuleStatus::Linking as i32 },
                        { ModuleStatus::Linked as i32 },
                    >,
                >(stm),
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
                    Self,
                    InState_2<
                        SyntheticModule,
                        { ModuleStatus::PreLinking as i32 },
                        { ModuleStatus::Linking as i32 },
                        { ModuleStatus::Linked as i32 },
                    >,
                >(module)),
                module_specifier,
                DirectHandle::<String>::from_handle(export_name),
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
        isolate: *mut Isolate,
        module: Handle<Self>,
        context: Local<Context>,
        callbacks: *const UserResolveCallbacks,
    ) -> bool {
        if !Self::prepare_instantiate(isolate, module, context, callbacks) {
            Self::reset_graph(isolate, module);
            return false;
        }
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"Instantiate".as_ptr()));
        rt::scoped!(
            ZoneForwardList<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
            stack = ZoneForwardList::<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>::new(zone)
        );
        let mut dfs_index: u32 = 0;
        let mut max_depth: u32 = 0;
        if !Self::finish_instantiate(isolate, module, &raw mut stack, &raw mut dfs_index, zone, 1, &raw mut max_depth) {
            Self::reset_graph(isolate, module);
            return false;
        }
        Histogram::add_sample(Counters::esm_modules_per_page(Isolate::counters(isolate)), dfs_index as i32);
        Histogram::add_sample(Counters::esm_import_graph_depth(Isolate::counters(isolate)), max_depth as i32);
        true
    }

    pub unsafe fn prepare_instantiate(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut context: Local<Context>,
        callbacks: *const UserResolveCallbacks,
    ) -> bool {
        Self::match_state_prepare_instantiate_closure(
            module,
            &mut ModulePrepareInstantiateClosure { _empty: 0 },
            &mut ModulePrepareInstantiateClosure_2 { isolate: &raw mut isolate, context: &raw mut context, callbacks },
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
    pub unsafe fn call(
        this: *const Self,
        p1: DirectHandle<InStateLinked<{ ModuleStatus::PreLinking as i32 }>>,
    ) -> bool {
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulePrepareInstantiateClosure_2 {
    pub isolate: *mut *mut Isolate,
    pub context: *mut Local<Context>,
    pub callbacks: *const UserResolveCallbacks,
}

impl ModulePrepareInstantiateClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        unlinked: Handle<InState<Module, { ModuleStatus::Unlinked as i32 }>>,
    ) -> bool {
        let pre_linking = Module::transition_status::<
            Module,
            { ModuleStatus::Unlinked as i32 },
            { ModuleStatus::PreLinking as i32 },
        >(unlinked);
        stack_check!(*(*this).isolate, false);
        let mut stm = Handle::<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>::new();
        if try_cast_module_in_state::<{ ModuleStatus::PreLinking as i32 }>(pre_linking, &raw mut stm) {
            SourceTextModule::prepare_instantiate(
                *(*this).isolate,
                DirectHandle::<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>::from_handle(stm),
                *(*this).context,
                (*this).callbacks,
            )
        } else {
            SyntheticModule::prepare_instantiate(
                *(*this).isolate,
                DirectHandle::<InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>::from_handle(cast::<
                    Handle<InState<Module, { ModuleStatus::PreLinking as i32 }>>,
                    Handle<InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>,
                    InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>,
                    InState<Module, { ModuleStatus::PreLinking as i32 }>,
                >(
                    pre_linking,
                )),
                *(*this).context,
            )
        }
    }
}

impl Module {
    pub unsafe fn finish_instantiate(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut stack: *mut ZoneForwardList<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
        mut dfs_index: *mut u32,
        mut zone: *mut Zone,
        mut depth: u32,
        mut max_depth: *mut u32,
    ) -> bool {
        if !max_depth.is_null() {
            *max_depth = (*max_depth).max(depth);
        }
        Self::match_state_finish_instantiate_closure(
            module,
            &mut ModuleFinishInstantiateClosure { _empty: 0 },
            &mut ModuleFinishInstantiateClosure_2 {
                isolate: &raw mut isolate,
                stack: &raw mut stack,
                dfs_index: &raw mut dfs_index,
                zone: &raw mut zone,
                depth: &raw mut depth,
                max_depth: &raw mut max_depth,
            },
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle<InStateLinked<{ ModuleStatus::Linking as i32 }>>) -> bool {
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleFinishInstantiateClosure_2 {
    pub isolate: *mut *mut Isolate,
    pub stack: *mut *mut ZoneForwardList<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>,
    pub dfs_index: *mut *mut u32,
    pub zone: *mut *mut Zone,
    pub depth: *mut u32,
    pub max_depth: *mut *mut u32,
}

impl ModuleFinishInstantiateClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        pre_linking: Handle<InState<Module, { ModuleStatus::PreLinking as i32 }>>,
    ) -> bool {
        stack_check!(*(*this).isolate, false);
        let mut stm = Handle::<InState<SourceTextModule, { ModuleStatus::PreLinking as i32 }>>::new();
        if try_cast_module_in_state::<{ ModuleStatus::PreLinking as i32 }>(pre_linking, &raw mut stm) {
            SourceTextModule::finish_instantiate(
                *(*this).isolate,
                stm,
                *(*this).stack,
                *(*this).dfs_index,
                *(*this).zone,
                *(*this).depth,
                *(*this).max_depth,
            )
        } else {
            SyntheticModule::finish_instantiate(
                *(*this).isolate,
                cast::<
                    Handle<InState<Module, { ModuleStatus::PreLinking as i32 }>>,
                    Handle<InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>>,
                    InState<SyntheticModule, { ModuleStatus::PreLinking as i32 }>,
                    InState<Module, { ModuleStatus::PreLinking as i32 }>,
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
        mut isolate: *mut Isolate,
        mut module: Handle<Self>,
        mut debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle<JSPromise> {
        // 2. Assert: module.[[Status]] is one of LINKED, EVALUATING-ASYNC, or
        //    EVALUATED.
        // 3. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        // A synthetic module has no dependencies, so it is its own cycle root.
        let mut stm = Handle::<SourceTextModule>::new();
        if try_cast_module_handle(module, &raw mut stm) {
            module = Self::match_state_source_text_module_handle_evaluate_closure(
                stm,
                &mut ModuleEvaluateClosure_7 { _empty: 0 },
                &mut ModuleEvaluateClosure { isolate: &raw mut isolate },
                &mut ModuleEvaluateClosure_2 { isolate: &raw mut isolate },
            );
        }
        // 4. If module.[[TopLevelCapability]] is not EMPTY, then
        //    a. Return module.[[TopLevelCapability]].[[Promise]].
        if is_js_promise_heap_object(Self::top_level_capability(module.arrow().arrow()).base) {
            let capability = DirectHandle::<JSPromise>::with_object(
                cast::<
                    TaggedUnion<Union<JSPromise, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSPromise, Undefined>,
                >(Self::top_level_capability(module.arrow().arrow())),
                isolate,
            );
            return MaybeDirectHandle::from_direct_handle(capability);
        }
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
        Self::match_state_evaluate_closure(
            module,
            &mut ModuleEvaluateClosure_3 { isolate: &raw mut isolate },
            &mut ModuleEvaluateClosure_4 { isolate: &raw mut isolate },
            &mut ModuleEvaluateClosure_5 { isolate: &raw mut isolate, debug_event: &raw mut debug_event },
            &mut ModuleEvaluateClosure_6 {
                isolate: &raw mut isolate,
                debug_event: &raw mut debug_event,
                body_threw: &raw mut body_threw,
            },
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
    pub unsafe fn call(
        this: *const Self,
        m: Handle<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>,
    ) -> Handle<Module> {
        Handle::<Module>::from_handle::<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure {
    pub isolate: *mut *mut Isolate,
}

impl ModuleEvaluateClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<
            InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
        >,
    ) -> Handle<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        Handle::from_handle::<SourceTextModule>(InState2::<
            SourceTextModule,
            { ModuleStatus::EvaluatingAsync as i32 },
            { ModuleStatus::Evaluated as i32 },
        >::get_cycle_root_with_isolate(
            m.arrow().arrow().arrow(), *(*this).isolate
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_2 {
    pub isolate: *mut *mut Isolate,
}

impl ModuleEvaluateClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: Handle<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> Handle<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        let mut cycle_root = Handle::<SourceTextModule>::new();
        if InState::<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>::try_get_cycle_root(
            m.arrow().arrow(),
            *(*this).isolate,
        )
        .to_handle(&raw mut cycle_root)
        {
            return Handle::from_handle::<SourceTextModule>(cycle_root);
        }
        // b. Else,
        //   i. Assert: module.[[Status]] is EVALUATED and
        //      module.[[EvaluationError]] is a throw completion.
        Handle::from_handle::<InState<SourceTextModule, { ModuleStatus::EvaluatedError as i32 }>>(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleEvaluateClosure_3 {
    pub isolate: *mut *mut Isolate,
}

impl ModuleEvaluateClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<InState<Module, { ModuleStatus::EvaluatingAsync as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.arrow().arrow().arrow() as *mut Module,
            <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged::<JSPromise>(capability.deref()),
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
    pub isolate: *mut *mut Isolate,
}

impl ModuleEvaluateClosure_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<InState<Module, { ModuleStatus::Evaluated as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.arrow().arrow().arrow() as *mut Module,
            <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged::<JSPromise>(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 10.c.iii. Perform ! Call(capability.[[Resolve]], undefined,
        //                          « undefined »).
        if JSPromise::resolve(
            capability,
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
                <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(*(*this).isolate).undefined_value(),
                ),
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
    pub isolate: *mut *mut Isolate,
    pub debug_event: *mut bool,
}

impl ModuleEvaluateClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        m: DirectHandle<InState<Module, { ModuleStatus::EvaluatedError as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::from_handle(Factory::new_js_promise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.arrow().arrow().arrow() as *mut Module,
            <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged::<JSPromise>(capability.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.b returns module.[[EvaluationError]].
        // 9.d. Perform ! Call(capability.[[Reject]], undefined,
        //                     « result.[[Value]] »).
        if JSPromise::reject(
            capability,
            direct_handle_tagged::<TaggedObject, Object>(
                Module::get_exception(m.arrow().arrow().arrow() as *mut Module),
                *(*this).isolate,
            ),
            *(*this).debug_event,
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.arrow().arrow().arrow() as *mut Module,
                <TaggedUnion<Union<JSPromise, Undefined>>>::from_tagged_read_only::<Undefined>(
                    ReadOnlyRoots::from_isolate(*(*this).isolate).undefined_value(),
                ),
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
    pub isolate: *mut *mut Isolate,
    pub debug_event: *mut bool,
    pub body_threw: *mut *mut bool,
}

impl ModuleEvaluateClosure_6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        linked: Handle<InState<Module, { ModuleStatus::Linked as i32 }>>,
    ) -> MaybeDirectHandle<JSPromise> {
        let mut stm = Handle::<InState<SourceTextModule, { ModuleStatus::Linked as i32 }>>::new();
        if try_cast_module_in_state::<{ ModuleStatus::Linked as i32 }>(linked, &raw mut stm) {
            SourceTextModule::evaluate(*(*this).isolate, stm, *(*this).debug_event, *(*this).body_threw)
        } else {
            SyntheticModule::evaluate(
                *(*this).isolate,
                DirectHandle::<InState<SyntheticModule, { ModuleStatus::Linked as i32 }>>::from_handle(cast::<
                    Handle<InState<Module, { ModuleStatus::Linked as i32 }>>,
                    Handle<InState<SyntheticModule, { ModuleStatus::Linked as i32 }>>,
                    InState<SyntheticModule, { ModuleStatus::Linked as i32 }>,
                    InState<Module, { ModuleStatus::Linked as i32 }>,
                >(
                    linked
                )),
            )
        }
    }
}

impl Module {
    /// Implementation of spec abstract operation evaluate_module_sync. Throws and
    /// returns false if the module is not ready for synchronous execution or if
    /// evaluation rejects.
    /// https://tc39.es/proposal-defer-import-eval/#sec-EvaluateModuleSync
    pub unsafe fn evaluate_module_sync(isolate: *mut Isolate, module: Handle<Self>) -> bool {
        // 2. If ReadyForSyncExecution(module) is false, throw a TypeError exception.
        {
            rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"EvaluateModuleSync".as_ptr()));
            rt::object!(seen_modules = UnorderedModuleSet::construct(zone));
            if !SourceTextModule::ready_for_sync_execution(isolate, module, seen_modules) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::NotReadyForSyncExec)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
        }
        // A side-effect-free debug-evaluate must not start the evaluation.
        if matches!(Isolate::debug_execution_mode(isolate), ExecutionMode::SideEffects) {
            Debug::fail_side_effect_check_for_deferred_module_evaluation(Isolate::debug(isolate));
            return false;
        }
        // 3. Let promise be module.Evaluate().
        // The capability is internal and its result is thrown again below, so
        // rejecting it is not a debug event.
        let mut promise = DirectHandle::<JSPromise>::new();
        let mut body_threw = false;
        if !Self::evaluate(isolate, module, /* debug_event */ false, &raw mut body_threw).to_handle(&raw mut promise) {
            return false;
        }
        // 4. Assert: promise.[[PromiseState]] is either FULFILLED or REJECTED.
        // 5. If promise.[[PromiseState]] is REJECTED, then
        if matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Rejected) {
            // a. If promise.[[PromiseIsHandled]] is false, perform
            //    HostPromiseRejectionTracker(promise, "handle").
            if !JSPromise::has_handler(promise.arrow().arrow().arrow()) {
                Isolate::report_promise_reject(
                    isolate,
                    promise,
                    DirectHandle::<Object>::new(),
                    PromiseRejectEvent::PromiseHandlerAddedAfterReject,
                );
                if Isolate::check_termination_after_callback(isolate) {
                    return false;
                }
            }
            // b. Set promise.[[PromiseIsHandled]] to true.
            JSPromise::set_has_handler(promise.arrow().arrow().arrow(), true);
            // c. Throw promise.[[PromiseResult]].
            // If a module body threw during this evaluation, the debugger already
            // reported the exception at its original throw site.
            rt::scoped!(OptionalSuppressDebug, suppress_debug = OptionalSuppressDebug::new());
            if body_threw {
                OptionalSuppressDebug::emplace::<Debug>(&raw mut suppress_debug, &mut Isolate::debug(isolate));
            }
            Isolate::throw(
                isolate,
                JSPromise::result(promise.arrow().arrow().arrow()),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 6. Return UNUSED.
        true
    }

    /// Get the namespace object for [module].  If it doesn't exist yet, it is
    /// created.
    pub unsafe fn get_module_namespace_cell(
        isolate: *mut Isolate,
        module: Handle<Self>,
        phase: ModuleImportPhase,
    ) -> Handle<Cell> {
        let maybe_cell = TaggedObject::from_tagged_impl(
            (if matches!(phase, ModuleImportPhase::Evaluation) {
                Self::module_namespace(module.arrow().arrow())
            } else {
                Self::deferred_module_namespace(module.arrow().arrow())
            })
            .base
            .base,
        );
        if !is_undefined_object(maybe_cell) {
            return handle::<Tagged<Cell>, Cell>(cast::<TaggedObject, Tagged<Cell>, Cell, Object>(maybe_cell), isolate);
        }
        let cell = Factory::new_cell(Isolate::factory(isolate));
        if matches!(phase, ModuleImportPhase::Evaluation) {
            Self::set_module_namespace(
                module.arrow().arrow(),
                <TaggedUnion<Union<Cell, Undefined>>>::from_tagged::<Cell>(cell.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_deferred_module_namespace(
                module.arrow().arrow(),
                <TaggedUnion<Union<Cell, Undefined>>>::from_tagged::<Cell>(cell.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        cell
    }

    pub unsafe fn get_module_namespace(
        isolate: *mut Isolate,
        module: Handle<Self>,
        phase: ModuleImportPhase,
    ) -> DirectHandle<JSModuleNamespace> {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let ns_cell = DirectHandle::<Cell>::from_handle(Self::get_module_namespace_cell(isolate, module, phase));
        let cur = Cell::value(ns_cell.arrow().arrow().arrow());
        if !is_undefined_object(cur) {
            return direct_handle_tagged::<Tagged<JSModuleNamespace>, JSModuleNamespace>(
                cast::<TaggedObject, Tagged<JSModuleNamespace>, JSModuleNamespace, Object>(cur),
                isolate,
            );
        }
        // Collect the export names.
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"GetModuleNamespace".as_ptr()));
        rt::object!(visited = UnorderedModuleSet::construct(zone));
        let mut stm = Handle::<SourceTextModule>::new();
        if try_cast_module_handle(module, &raw mut stm) {
            SourceTextModule::fetch_star_exports(
                isolate,
                checked_cast_handle::<
                    SourceTextModule,
                    InState_2<
                        SourceTextModule,
                        { ModuleStatus::Linking as i32 },
                        { ModuleStatus::Linked as i32 },
                        { ModuleStatus::Evaluating as i32 },
                    >,
                >(stm),
                zone,
                visited,
            );
        }
        let exports = DirectHandle::<ObjectHashTable>::with_object(Self::exports(module.arrow().arrow()), isolate);
        let mut names = ZoneVector::<Handle<String>>::new(zone);
        ZoneVector::<Handle<String>>::reserve(
            &raw mut names,
            HashTableBase::number_of_elements(exports.arrow().arrow().arrow() as *const HashTableBase) as usize,
        );
        let mut skipped_then = false;
        let mut range = HashTableBase::iterate_entries(exports.arrow().arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut key = TaggedObject::new();
                if !HashTable::<ObjectHashTable, ObjectHashTableShape>::to_key_read_only_roots::<
                    BaseShape<DirectHandle<Object>>,
                >(
                    exports.arrow().arrow().arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>,
                    roots,
                    i,
                    &raw mut key,
                ) {
                    break 'next;
                }
                // https://tc39.es/proposal-defer-import-eval/#sec-getmodulenamespace
                // Deferred namespaces never expose a "then" export, so that awaiting
                // import.defer() resolves to the namespace itself.
                if matches!(phase, ModuleImportPhase::Defer) && key.base.eq(roots.then_string().base.base.base) {
                    skipped_then = true;
                    break 'next;
                }
                ZoneVector::<Handle<String>>::push_back(
                    &raw mut names,
                    &mut handle::<Tagged<String>, String>(
                        cast::<TaggedObject, Tagged<String>, String, Object>(key),
                        isolate,
                    ),
                );
            }
            InternalIndex::inc(&raw mut begin);
        }
        // Sort them alphabetically.
        sort_with_comp_string(
            ZoneVector::<Handle<String>>::begin_mut(&raw mut names),
            ZoneVector::<Handle<String>>::end_mut(&raw mut names),
            move |a: Handle<String>, b: Handle<String>| {
                matches!(
                    String::compare(
                        isolate,
                        DirectHandle::<String>::from_handle(a),
                        DirectHandle::<String>::from_handle(b)
                    ),
                    ComparisonResult::LessThan
                )
            },
        );
        // Create the namespace object (initially empty).
        let ns: DirectHandle<JSModuleNamespace> = if matches!(phase, ModuleImportPhase::Evaluation) {
            Factory::new_js_module_namespace(Isolate::factory(isolate))
        } else {
            DirectHandle::<JSModuleNamespace>::from_direct_handle_js_deferred_module_namespace(
                Factory::new_js_deferred_module_namespace(Isolate::factory(isolate)),
            )
        };
        JSModuleNamespace::set_module(
            ns.arrow().arrow().arrow(),
            module.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Cell::set_value(
            ns_cell.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(ns.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Create the properties in the namespace object. Transition the object
        // to dictionary mode so that property addition is faster.
        let attr = DONT_DELETE;
        JSObject::normalize_properties(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns),
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            ZoneVector::<Handle<String>>::size(&raw const names) as i32,
            c"JSModuleNamespace".as_ptr(),
        );
        JSObject::normalize_elements(isolate, DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns));
        let module_namespace_property_accessor = DirectHandle::<AccessorInfo>::from_handle(
            Factory::module_namespace_property_accessor(Isolate::factory(isolate)),
        );
        for name in rt::each(
            ZoneVector::<Handle<String>>::begin_mut(&raw mut names),
            ZoneVector::<Handle<String>>::end_mut(&raw mut names),
        ) {
            let mut index: u32 = 0;
            if String::as_array_index((*name).arrow().arrow(), &raw mut index) {
                JSObject::set_normalized_element(
                    DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns),
                    index,
                    DirectHandle::<Object>::from_direct_handle_accessor_info(module_namespace_property_accessor),
                    PropertyDetails::with_kind(PropertyKind::Accessor, attr, PropertyCellType::Mutable, 0),
                );
            } else {
                JSObject::set_normalized_property(
                    DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns),
                    DirectHandle::<Name>::from_handle_string(*name),
                    DirectHandle::<Object>::from_direct_handle_accessor_info(module_namespace_property_accessor),
                    PropertyDetails::with_kind(PropertyKind::Accessor, attr, PropertyCellType::Mutable, 0),
                )
                .check();
            }
        }
        Maybe::<bool>::to_checked(&JSObject::prevent_extensions(
            isolate,
            DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns),
            ShouldThrow::ThrowOnError,
        ));
        // Optimize the namespace object as a prototype, for two reasons:
        // - The object's map is guaranteed not to be shared. ICs rely on this.
        // - We can store a pointer from the map back to the namespace object.
        //   Turbofan can use this for inlining the access.
        JSObject::optimize_as_prototype(DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(ns), true);
        let proto_info = Map::get_or_create_prototype_info(
            DirectHandle::<JSReceiver>::from_direct_handle_js_module_namespace(ns),
            isolate,
        );
        PrototypeInfo::set_module_namespace(
            proto_info.arrow().arrow().arrow(),
            <TaggedUnion<Union<JSModuleNamespace, Undefined>>>::from_tagged::<JSModuleNamespace>(ns.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ns
    }
}

impl JSModuleNamespace {
    pub unsafe fn has_export(this: *mut Self, isolate: *mut Isolate, name: DirectHandle<String>) -> bool {
        let object = DirectHandle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                Module::exports(Self::module(this).arrow()).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(name),
            ),
            isolate,
        );
        !is_the_hole_object(object.deref_object())
    }

    /// Retrieve the value exported by [module] under the given [name]. If there is
    /// no such export, return just(undefined). If the export is uninitialized,
    /// schedule an exception and return Nothing.
    pub unsafe fn get_export(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        let object = DirectHandle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                Module::exports(Self::module(this).arrow()).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(name),
            ),
            isolate,
        );
        if is_the_hole_object(object.deref_object()) {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let value = DirectHandle::<Object>::with_object_object(
            Cell::value(cast::<TaggedObject, Tagged<Cell>, Cell, Object>(object.deref_object()).arrow()),
            isolate,
        );
        if is_tdz_hole_object(value.deref_object()) {
            // According to https://tc39.es/ecma262/#sec-InnerModuleLinking
            // step 10 and
            // https://tc39.es/ecma262/#sec-source-text-module-record-initialize-environment
            // step 8-25, variables must be declared in Link. And according to
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-get-p-receiver,
            // here accessing uninitialized variable error should be thrown.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_reference_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::AccessedUninitializedVariable,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(value)
    }

    /// Counts an access to a missing `default` export on the namespace [it] starts
    /// at, when that module has an `export * from '...'` statement. Such a
    /// `default` is absent today because `export *` skips it, but would resolve to
    /// the star-exported default (if it exists) under the export-star-default
    /// proposal (https://github.com/tc39/proposal-export-star-default).
    /// Called from [[Get]] and [[has_property]]. Only valid while [it] is in the
    /// LookupIterator::MODULE_NAMESPACE state.
    pub unsafe fn maybe_count_missing_default_with_star_export(it: *mut LookupIterator) {
        if LookupIterator::is_element(it) {
            return;
        }
        let isolate = LookupIterator::isolate(it);
        let default_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::default_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if LookupIterator::name(it).deref().base.base.ne(default_string.deref().base.base) {
            return;
        }
        let ns = LookupIterator::get_holder::<Self>(it);
        if Self::has_export(ns.arrow().arrow().arrow(), isolate, default_string) {
            return;
        }
        let module = Self::module(ns.arrow().arrow().arrow());
        if !is_source_text_module_heap_object(module.base) {
            return;
        }
        if !SourceTextModuleInfo::has_star_exports(
            SourceTextModule::info(
                cast::<Tagged<Module>, Tagged<SourceTextModule>, SourceTextModule, Module>(module).arrow(),
            )
            .arrow(),
        ) {
            return;
        }
        Isolate::count_usage(isolate, UseCounterFeature::ModuleNamespaceMissingDefaultWithStarExport);
    }

    /// Return the (constant) property attributes for the referenced property,
    /// which is assumed to correspond to an export. If the export is
    /// uninitialized, schedule an exception and return Nothing.
    pub unsafe fn get_property_attributes(it: *mut LookupIterator) -> Maybe<u32> {
        let object = LookupIterator::get_holder::<Self>(it);
        let name = cast::<DirectHandle<Name>, DirectHandle<String>, String, Name>(LookupIterator::get_name(it));
        let isolate = LookupIterator::isolate(it);
        let lookup = DirectHandle::<Object>::with_object_object(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                Module::exports(Self::module(object.arrow().arrow().arrow()).arrow()).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle(name),
            ),
            isolate,
        );
        if is_the_hole_object(lookup.deref_object()) {
            return just::<PropertyAttributes>(ABSENT);
        }
        let value = DirectHandle::<Object>::with_object_object(
            Cell::value(cast::<DirectHandle<Object>, DirectHandle<Cell>, Cell, Object>(lookup).arrow().arrow().arrow()),
            isolate,
        );
        if is_tdz_hole_object(value.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_reference_error_with_args::<DirectHandle<String>, String>(
                        Isolate::factory(isolate),
                        MessageTemplate::NotDefined,
                        name,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return nothing_2();
        }
        if is_js_deferred_module_namespace_heap_object(object.deref().base) {
            just::<PropertyAttributes>(DONT_DELETE)
        } else {
            just::<PropertyAttributes>(LookupIterator::property_attributes(it))
        }
    }
}

impl JSDeferredModuleNamespace {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GetModuleExportsList
    pub unsafe fn evaluate_module_sync(isolate: *mut Isolate, holder: DirectHandle<Self>) {
        // Callers check isolate->has_exception().
        use_2!(Use::new::<bool>(&mut Module::evaluate_module_sync(
            isolate,
            handle::<Tagged<Module>, Module>(
                JSModuleNamespace::module(holder.arrow().arrow().arrow() as *const JSModuleNamespace),
                isolate
            )
        )));
    }

    pub unsafe fn triggers_evaluation(it: *mut LookupIterator) -> bool {
        let ns = LookupIterator::get_holder::<JSModuleNamespace>(it);
        if is_js_deferred_module_namespace_heap_object(ns.deref().base) {
            let isolate = LookupIterator::isolate(it);
            let name = LookupIterator::get_name(it);
            // https://tc39.es/proposal-defer-import-eval/#sec-IsSymbolLikeNamespaceKey
            if name.deref().base.base.eq(ReadOnlyRoots::from_isolate(isolate).then_string().base.base.base)
                || is_symbol_heap_object(name.deref().base)
            {
                return false;
            }
            return !matches!(
                Module::status(JSModuleNamespace::module(ns.arrow().arrow().arrow()).arrow()),
                ModuleStatus::Evaluated
            );
        }
        false
    }
}

impl JSModuleNamespace {
    /// ES
    /// https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
    pub unsafe fn define_own_property(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        // 1. If Type(P) is Symbol, return OrdinaryDefineOwnProperty(O, P, Desc).
        if is_symbol(key.deref_object()) {
            return JSReceiver::ordinary_define_own_property(
                isolate,
                DirectHandle::<JSObject>::from_direct_handle_js_module_namespace(object),
                key,
                desc,
                should_throw,
            );
        }
        // 2. Let current be ? O.[[GetOwnProperty]](P).
        rt::local!(PropertyKey, lookup_key = PropertyKey::construct::<Object>(isolate, key));
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_module_namespace(object),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        let mut current = PropertyDescriptor::new();
        let has_own = JSReceiver::get_own_property_descriptor(it, &raw mut current);
        maybe_return!(has_own, nothing_bool());
        // 3. If current is undefined, return false.
        // 4. If Desc.[[Configurable]] is present and has value true, return false.
        // 5. If Desc.[[Enumerable]] is present and has value false, return false.
        // 6. If ! IsAccessorDescriptor(Desc) is true, return false.
        // 7. If Desc.[[Writable]] is present and has value false, return false.
        // 8. If Desc.[[Value]] is present, return
        //    SameValue(Desc.[[Value]], current.[[Value]]).
        if !Maybe::<bool>::from_just(&raw const has_own)
            || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
            || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
            || PropertyDescriptor::is_accessor_descriptor(desc)
            || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
            || (PropertyDescriptor::has_value(desc)
                && !Object::same_value(
                    PropertyDescriptor::value(desc).deref_2().base,
                    PropertyDescriptor::value(&raw const current).deref_2().base,
                ))
        {
            return_failure!(isolate, get_should_throw(isolate, should_throw), key);
        }
        just::<bool>(true)
    }
}

impl Module {
    /// Returns if this module or any transitively requested module is [[Async]],
    /// i.e. has a top-level await.
    pub unsafe fn is_graph_async(this: *const Self, isolate: *mut Isolate) -> bool {
        // Only SourceTextModules may be async.
        if !is_heap_object::<SourceTextModule, CastTraitsSourceTextModule>(this as *const HeapObject) {
            return false;
        }
        let root = cast_ptr::<Self, SourceTextModule, Tagged<Self>>(this, SourceLocation::current_if_debug());
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"IsGraphAsync".as_ptr()));
        let bucket_count: usize = 2;
        rt::object!(visited = ZoneUnorderedSetSourceTextModule::construct(zone, bucket_count));
        let mut worklist = ZoneVector::<Tagged<SourceTextModule>>::new(zone);
        UnorderedSetSourceTextModule::insert_copy(visited as *mut UnorderedSetSourceTextModule, &raw const root);
        ZoneVector::<Tagged<SourceTextModule>>::push_back_copy(&raw mut worklist, &raw const root);
        loop {
            let current = *ZoneVector::<Tagged<SourceTextModule>>::back_mut(&raw mut worklist);
            ZoneVector::<Tagged<SourceTextModule>>::pop_back(&raw mut worklist);
            if SourceTextModule::has_toplevel_await(current.arrow()) {
                return true;
            }
            let requested_modules = SourceTextModule::requested_modules(current.arrow());
            let requested_modules_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                requested_modules.arrow() as *const FixedArrayBase,
            ));
            for i in 0..requested_modules_len {
                let raw_descendant = <TaggedArrayBase<FixedArray, Object>>::get(
                    requested_modules.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                // The current module must have been linked as the root has been linked.
                // If the request is a source phase import, the descendant can be a
                // JavaScript object, and it can not be async. Skip it.
                // If the request is an evaluation phase import, the descendant can be
                // either a SourceTextModule or a SyntheticModule. Visit it if it is a
                // SourceTextModule.
                if is_source_text_module(raw_descendant) {
                    let descendant =
                        cast::<TaggedObject, Tagged<SourceTextModule>, SourceTextModule, Object>(raw_descendant);
                    let cycle = !UnorderedSetSourceTextModule::insert_copy(
                        visited as *mut UnorderedSetSourceTextModule,
                        &raw const descendant,
                    )
                    .second;
                    if !cycle {
                        ZoneVector::<Tagged<SourceTextModule>>::push_back_copy(
                            &raw mut worklist,
                            &raw const descendant,
                        );
                    }
                }
            }
            if ZoneVector::<Tagged<SourceTextModule>>::empty(&raw const worklist) {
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
