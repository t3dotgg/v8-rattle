// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug.cc, src/debug/debug.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::stdout;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::SideEffectType;
use crate::lib::tree;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, __cxx_atomic_base_impl};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{
    MapConstIteratorUsizeUsize, MapI32UnorderedSet, MapUsizeUsize, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalExceptionScope, optional_3};
use crate::lib::set::SetAccessorPair;
use crate::lib::tree::TreeNodeUsizeUsize;
use crate::lib::unordered_map::{UnorderedMapUsizePtr, eq, eq_hash_const_iterator};
use crate::lib::vector::{VectorAccessorPairHandle, VectorJSFunctionHandle, VectorSharedFunctionInfoHandle, vector};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_isize, relaxed_store_isize};
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::{check, check_not_null, cmp_eq_impl_5, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::{AllowAllocation, CreateSourcePositions, PerformHeapLimitCheck};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::{
    AllowJavascriptExecution, AllowSideEffectsInInterruptHandler, DisallowGarbageCollection,
    DisallowJavascriptExecution,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, FUNCTION_ENTRY_BYTECODE_OFFSET, FUNCTION_LITERAL_ID_TOP_LEVEL,
    GarbageCollectionReason, HeapObjectReferenceType, MAX_INT, MinimumCapacity, NO_ID, NO_SOURCE_POSITION,
    RELAXED_LOAD, RELAXED_STORE, SYSTEM_POINTER_SIZE, StackFrameId,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, RedirectActiveFunctionsMode};
use crate::src::debug::debug_interface::{ActionAfterInstrumentation, BreakReason, DebugDelegate, ExceptionType};
use crate::src::debug::interface_types::{BreakLocationType, Location};
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    DebuggableStackFrameIterator, FrameSummaries, FrameSummary, InterpretedFrame, JavaScriptFrame,
    JavaScriptFrameSummary, JavaScriptStackFrameIterator, StackFrame, StackFrameIterator, UnoptimizedJSFrame,
    WasmFrame,
};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{CatchType, ExecutionAccess, Isolate, PromiseHandler, StackLimitCheck};
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::heap::{GCFlag, HeapObjectAllocationTracker, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, checked_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugScriptScopeInfo, DebuggerHints, ExecutionMode,
    SideEffectState,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList, WeakFixedArray};
use crate::src::objects::function_kind::{is_async_function, is_generator_function};
use crate::src::objects::hash_table::{
    BaseShape, ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_code_heap_object, is_feedback_vector_heap_object, is_fixed_array,
    is_function_template_info, is_js_function, is_js_function_heap_object, is_js_generator_object_heap_object,
    is_js_object_heap_object, is_js_promise, is_js_receiver, is_name, is_script, is_script_heap_object,
    is_shared_function_info_heap_object, is_weak_array_list_heap_object, is_weak_fixed_array,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{AccessorComponent, CastTraitsJSGeneratorObject, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined, is_undefined_object};
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq, sbxcheck_ge};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::printf;
use crate::src::wasm::wasm_code_manager::WasmCodeRefScope;
use crate::src::wasm::wasm_objects::WasmScript;
use rt::{Place as _, Ptr, Text as _};

/// Step actions.
#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepAction {
    /// Stepping not prepared.
    StepNone = -1,
    /// Step out of the current function.
    StepOut = 0,
    /// Step to the next statement in the current function.
    StepOver = 1,
    /// Step into new functions invoked or the next statement
    /// in the current function.
    StepInto = 2,
}

impl StepAction {
    pub const LAST_STEP_ACTION: Self = Self::StepInto;
}

impl StepAction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i8) -> Self {
        if number < Self::StepNone as i8 || number > Self::LAST_STEP_ACTION as i8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Type of exception break. NOTE: These values are in macros.py as well.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionBreakType {
    BreakCaughtException = 0,
    BreakUncaughtException = 1,
}

impl ExceptionBreakType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::BreakUncaughtException as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Type of debug break. NOTE: The order matters for the predicates
/// below inside BreakLocation, so be careful when adding / removing.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugBreakType {
    NOT_DEBUG_BREAK,
    DEBUG_BREAK_AT_ENTRY,
    DEBUGGER_STATEMENT,
    DEBUG_BREAK_SLOT,
    DEBUG_BREAK_SLOT_AT_CALL,
    DEBUG_BREAK_SLOT_AT_RETURN,
    DEBUG_BREAK_SLOT_AT_SUSPEND,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IgnoreBreakMode {
    IgnoreIfAllFramesBlackboxed,
    IgnoreIfTopFrameBlackboxed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub abstract_code: Handle_2<AbstractCode>,
    pub code_offset: i32,
    pub type_: DebugBreakType,
    pub position: i32,
    pub generator_obj_reg_index: i32,
    pub generator_suspend_id: i32,
}

impl BreakLocation {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().abstract_code = other.abstract_code;
        self.m().code_offset = other.code_offset;
        self.m().type_ = other.type_;
        self.m().position = other.position;
        self.m().generator_obj_reg_index = other.generator_obj_reg_index;
        self.m().generator_suspend_id = other.generator_suspend_id;
        self.p()
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new(-1, DebugBreakType::NOT_DEBUG_BREAK) }

    #[inline]
    pub unsafe fn is_suspend(&self) -> bool { matches!(self.type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) }

    #[inline]
    pub unsafe fn is_return(&self) -> bool { matches!(self.type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN) }

    #[inline]
    pub unsafe fn is_return_or_suspend(&self) -> bool {
        self.type_ as i32 >= DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN as i32
    }

    #[inline]
    pub unsafe fn is_call(&self) -> bool { matches!(self.type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL) }

    #[inline]
    pub unsafe fn is_debug_break_slot(&self) -> bool { self.type_ as i32 >= DebugBreakType::DEBUG_BREAK_SLOT as i32 }

    #[inline]
    pub unsafe fn is_debugger_statement(&self) -> bool { matches!(self.type_, DebugBreakType::DEBUGGER_STATEMENT) }

    #[inline]
    pub unsafe fn is_debug_break_at_entry(&self) -> bool { matches!(self.type_, DebugBreakType::DEBUG_BREAK_AT_ENTRY) }

    #[inline]
    pub unsafe fn generator_suspend_id(&self) -> i32 { self.generator_suspend_id }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.position }

    #[inline]
    pub unsafe fn with_abstract_code(
        abstract_code: Handle_2<AbstractCode>,
        type_: DebugBreakType,
        code_offset: i32,
        position: i32,
        generator_obj_reg_index: i32,
        generator_suspend_id: i32,
    ) -> Self {
        // DCHECK_NE(NOT_DEBUG_BREAK, type_);
        Self { abstract_code, code_offset, type_, position, generator_obj_reg_index, generator_suspend_id }
    }

    #[inline]
    pub unsafe fn new(position: i32, type_: DebugBreakType) -> Self {
        Self {
            abstract_code: Handle_2::new(),
            code_offset: 0,
            type_,
            position,
            generator_obj_reg_index: 0,
            generator_suspend_id: -1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakIterator {
    pub debug_info: Handle_2<DebugInfo>,
    pub break_index: i32,
    pub position: i32,
    pub statement_position: i32,
    pub source_position_iterator: SourcePositionTableIterator,
    pub bytecode_iterator: BytecodeArrayIterator,
}

impl BreakIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.bytecode_iterator.destroy(); }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.source_position_iterator.done() }

    #[inline]
    pub unsafe fn skip_to(&self, mut count: i32) {
        while {
            let v = count;
            count = v.wrapping_sub(1);
            v
        } > 0
        {
            self.next();
        }
    }

    #[inline]
    pub unsafe fn code_offset(&self) -> i32 { self.source_position_iterator.code_offset() }

    #[inline]
    pub unsafe fn break_index(&self) -> i32 { self.break_index }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.position }

    #[inline]
    pub unsafe fn statement_position(&self) -> i32 { self.statement_position }
}

impl rt::Destroy for BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakIterator) { BreakIterator::destroy(&*this) }
}

/// Holds all active DebugInfo objects. This is a composite data structure
/// consisting of
///
/// - an unsorted list-like structure for fast iteration and
///   deletion-during-iteration, and
/// - a map-like structure for fast SharedFunctionInfo-DebugInfo lookups.
///
/// DebugInfos are held strongly through global handles.
///
/// TODO(jgruber): Now that we use an unordered_map as the map-like structure,
/// which supports deletion-during-iteration, the list-like part of this data
/// structure could be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoCollection {
    pub isolate: Ptr<Isolate>,
    pub list: vector<Ptr<usize>, allocator<Ptr<usize>>>,
    pub map: UnorderedMapUsizePtr,
}

impl DebugInfoCollection {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.map.destroy_2();
        self.list.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoCollectionIterator {
    pub collection: Ptr<DebugInfoCollection>,
    /// `int` because deletion may rewind to -1.
    pub index: i32,
}

impl DebugInfoCollectionIterator {
    #[inline]
    pub unsafe fn new(collection: Ptr<DebugInfoCollection>) -> Self { Self { collection, index: 0 } }

    #[inline]
    pub unsafe fn has_next(self) -> bool { self.index < self.collection.list.size() as i32 }

    #[inline]
    pub unsafe fn next(self) -> Tagged<DebugInfo> {
        rt::dcheck!(self.index >= 0);
        if !self.has_next() {
            return Tagged::new();
        }
        self.collection.entry_as_debug_info(self.index as usize)
    }

    #[inline]
    pub unsafe fn advance(&self) {
        rt::dcheck!(self.has_next());
        self.m().index = self.index.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn delete_next(&self) {
        rt::dcheck!(self.index >= 0);
        rt::dcheck!(self.has_next());
        self.collection.delete_index(self.index as usize);
        self.m().index = self.index.wrapping_sub(1); // `Advance` must be called next.
    }
}

impl DebugInfoCollection {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        Self { isolate, list: vector::new(), map: UnorderedMapUsizePtr::new() }
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.list.size() }
}

/// This class contains the debugger support. The main purpose is to handle
/// setting break points in the code.
///
/// This class controls the debug info for all functions which currently have
/// active breakpoints in them. This debug info is held in the heap root object
/// debug_info which is a FixedArray. Each entry in this list is of class
/// DebugInfo.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Debug {
    pub debug_delegate: Ptr<DebugDelegate>,
    /// Debugger is active, i.e. there is a debug event listener attached.
    /// This field is atomic because background compilation jobs can read it
    /// through Isolate::needs_detailed_optimized_code_line_info.
    pub is_active: AtomicBool,
    /// Suppress debug events.
    pub is_suppressed: bool,
    /// Do not trigger debug break events.
    pub break_disabled: bool,
    /// Do not break on break points.
    pub break_points_active: bool,
    /// Trigger debug break events for caught exceptions.
    pub break_on_caught_exception: bool,
    /// Trigger debug break events for uncaught exceptions.
    pub break_on_uncaught_exception: bool,
    /// Termination exception because side effect check has failed.
    pub side_effect_check_failed: bool,
    /// List of active debug info objects.
    pub debug_infos: DebugInfoCollection,
    pub temporary_objects: unique_ptr<TemporaryObjectsTracker, default_delete<TemporaryObjectsTracker>>,
    pub regexp_match_info: Handle_2<RegExpMatchInfo>,
    /// Storage location for registers when handling debug break calls
    pub thread_local: DebugThreadLocal,
    /// This is a global handle, lazily initialized.
    pub wasm_scripts_with_break_points: Handle_2<WeakArrayList>,
    /// Ephemeron table caching DebugScriptScopeInfo for Scripts.
    /// This is a global handle, lazily initialized.
    pub script_scope_infos: Handle_2<EphemeronHashTable>,
    /// Ephemeron table mapping Scripts to WeakArrayLists of NativeContexts.
    /// This is a global handle, lazily initialized.
    /// Unlike script_scope_infos, this intentionally survives Debug::unload():
    /// it is populated regardless of whether a delegate is attached, since it has
    /// to be able to reconstruct the mapping on a later Debugger.enable.
    pub script_to_contexts: Handle_2<EphemeronHashTable>,
    /// This is a part of machinery for allowing to ignore side effects for one
    /// call to this API function. See Function::new_instance_with_side_effect_type().
    /// Since the FunctionTemplateInfo is allowlisted right before the call to
    /// constructor there must be never more than one such object at a time.
    pub ignore_side_effects_for_function_template_info: Handle_2<FunctionTemplateInfo>,
    pub isolate: Ptr<Isolate>,
    /// The isolate id is set by the inspector via an embedder provided RNG
    /// (if provided) but stored in debug instance so we can access it internally
    /// in V8.
    pub isolate_id: usize,
}

/// Break point handling.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakPointKind {
    Regular,
    Instrumentation,
}

/// Per-thread data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugThreadLocal {
    /// Top debugger entry.
    pub current_debug_scope: isize,
    /// Frame id for the frame of the current break.
    pub break_frame_id: StackFrameId,
    /// Step action for last step performed.
    pub last_step_action: StepAction,
    /// If set, next prepare_step_in will ignore this function until stepped into
    /// another function, at which point this will be cleared.
    pub ignore_step_into_function: TaggedObject,
    /// If set then we need to repeat StepOut action at return.
    pub fast_forward_to_return: bool,
    /// If set, StepOver also enters functions selected by the delegate. Set by
    /// StepOver with enter_functions and preserved across internally re-prepared
    /// steps (e.g. stepping out of entered functions or generator initial
    /// yield).
    pub step_over_enters_functions: bool,
    /// Source statement position from last step next action.
    pub last_statement_position: i32,
    /// Bytecode offset from last step next action.
    pub last_bytecode_offset: i32,
    /// Frame pointer from last step next or step frame action.
    pub last_frame_count: i32,
    /// Frame pointer of the target frame we want to arrive at.
    pub target_frame_count: i32,
    /// Value of the accumulator at the point of entering the debugger.
    pub return_value: TaggedObject,
    /// The suspended generator object to track when stepping.
    pub suspended_generator: TaggedObject,
    /// Last used inspector breakpoint id.
    pub last_breakpoint_id: i32,
    /// This flag is true when set_break_on_next_function_call is called and it forces
    /// debugger to break on next function call.
    pub break_on_next_function_call: bool,
    /// Non-empty when we break via stack check (BreakReason::Scheduled or
    /// BreakReason::OOM). We don't stay paused there but instead "step in" to
    /// the function similar to what "BreakOnNextFunctionCall" does.
    pub scheduled_break_on_next_function_call: BreakReasons,
    /// Frame ID for the frame that needs to be restarted. StackFrameId::NO_ID
    /// otherwise. The unwinder uses the id to restart execution in this frame
    /// instead of any potential catch handler.
    pub restart_frame_id: StackFrameId,
    /// If `restart_frame_id` is an optimized frame, then this index denotes
    /// which of the inlined frames we actually want to restart. The
    /// deoptimizer uses the info to materialize and drop execution into the
    /// right frame.
    pub restart_inline_frame_index: i32,
    /// If the most recent breakpoint did not result in a break because its
    /// condition was false, we will mute other break reasons if we are still at
    /// the same location. In that case, this points to the SharedFunctionInfo
    /// (if JavaScript) or Script (if Wasm) of the location where stopping has
    /// been muted; otherwise it is Smi::zero().
    pub muted_function: TaggedObject,
    /// The source position at which breaking is muted. Only relevant if
    /// muted_function is set.
    pub muted_position: i32,
}

impl Debug {
    #[inline]
    pub unsafe fn wasm_scripts_with_break_points(&self) -> DirectHandle<WeakArrayList> {
        DirectHandle::from_handle(self.wasm_scripts_with_break_points)
    }

    #[inline]
    pub unsafe fn init_thread(&self, lock: Ptr<ExecutionAccess>) { self.thread_init(); }

    #[inline]
    pub unsafe fn check_execution_state(&self) -> bool { self.is_active() }

    /// Flags and states.
    #[inline]
    pub unsafe fn is_active(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.is_active)
    }

    #[inline]
    pub unsafe fn in_debug_scope(&self) -> bool {
        relaxed_load_isize(self.thread_local.current_debug_scope.p().raw()) != 0
    }

    #[inline]
    pub unsafe fn needs_check_on_function_call(&self) -> bool {
        self.isolate.isolate_data_mut().debug_hook_on_function_call()
    }

    #[inline]
    pub unsafe fn set_break_points_active(&self, v: bool) { self.m().break_points_active = v; }

    #[inline]
    pub unsafe fn break_points_active(&self) -> bool { self.break_points_active }

    #[inline]
    pub unsafe fn break_frame_id(&self) -> StackFrameId { self.thread_local.break_frame_id }

    #[inline]
    pub unsafe fn return_value(&self) -> TaggedObject { self.thread_local.return_value }

    #[inline]
    pub unsafe fn set_return_value(&self, value: TaggedObject) { self.m().thread_local.return_value = value; }

    /// Support for embedding into generated code.
    #[inline]
    pub unsafe fn is_active_address(&self) -> usize { self.is_active.p().raw() as usize }

    #[inline]
    pub unsafe fn hook_on_function_call_address(&self) -> usize {
        self.isolate.isolate_data_mut().debug_hook_on_function_call_address()
    }

    #[inline]
    pub unsafe fn suspended_generator_address(&self) -> usize {
        self.thread_local.suspended_generator.p().raw() as usize
    }

    #[inline]
    pub unsafe fn last_step_action(&self) -> StepAction { self.thread_local.last_step_action }

    #[inline]
    pub unsafe fn break_on_next_function_call(&self) -> bool { self.thread_local.break_on_next_function_call }

    #[inline]
    pub unsafe fn set_step_over_enters_functions(&self, value: bool) {
        self.m().thread_local.step_over_enters_functions = value;
    }

    /// Whether the current StepOver enters functions selected by the delegate.
    #[inline]
    pub unsafe fn step_over_enters_functions(&self) -> bool {
        matches!(self.thread_local.last_step_action, StepAction::StepOver)
            && self.thread_local.step_over_enters_functions
    }

    #[inline]
    pub unsafe fn scheduled_break_on_function_call(&self) -> bool {
        !self.thread_local.scheduled_break_on_next_function_call.empty()
    }

    #[inline]
    pub unsafe fn scheduled_break_on_next_function_call(&self) -> BreakReasons {
        self.thread_local.scheduled_break_on_next_function_call
    }

    /// Raw state, for Debug-internal checks right after a delegate callback
    /// returns while a DebugScope is still on the stack (e.g.
    /// on_instrumentation_break).
    #[inline]
    pub unsafe fn has_scheduled_restart_frame(&self) -> bool { self.thread_local.restart_frame_id != NO_ID }

    /// For code that runs JS or unwinds frames. False while a DebugScope is
    /// active, so embedder JS that runs from inspector notifications does not see
    /// the pending restart.
    #[inline]
    pub unsafe fn is_restart_frame_scheduled(&self) -> bool {
        !self.in_debug_scope() && self.has_scheduled_restart_frame()
    }

    #[inline]
    pub unsafe fn should_restart_frame(&self, id: StackFrameId) -> bool {
        self.is_restart_frame_scheduled() && self.thread_local.restart_frame_id == id
    }

    #[inline]
    pub unsafe fn clear_restart_frame(&self) {
        self.m().thread_local.restart_frame_id = NO_ID;
        self.m().thread_local.restart_inline_frame_index = -1;
    }

    #[inline]
    pub unsafe fn restart_inline_frame_index(&self) -> i32 { self.thread_local.restart_inline_frame_index }

    #[inline]
    pub unsafe fn break_disabled(&self) -> bool { self.break_disabled }

    /// For functions in which we cannot set a break point, use a canonical
    /// source position for break points.
    pub const BREAK_AT_ENTRY_POSITION: i32 = 0;

    /// Use -1 to encode instrumentation breakpoints.
    pub const INSTRUMENTATION_ID: i32 = -1;

    #[inline]
    pub unsafe fn isolate_id(&self) -> usize { self.isolate_id }

    #[inline]
    pub unsafe fn set_isolate_id(&self, id: usize) { self.m().isolate_id = id; }

    #[inline]
    pub unsafe fn ignore_events(&self) -> bool {
        self.is_suppressed
            || !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.is_active)
            || matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects)
    }

    #[inline]
    pub unsafe fn clear_suspended_generator(&self) { self.thread_local.suspended_generator.assign(Smi::zero().base); }

    #[inline]
    pub unsafe fn has_suspended_generator(&self) -> bool { self.thread_local.suspended_generator.ne(Smi::zero().base) }
}

impl DebugThreadLocal {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            current_debug_scope: 0,
            break_frame_id: 0,
            last_step_action: StepAction::StepOut,
            ignore_step_into_function: TaggedObject::new(),
            fast_forward_to_return: false,
            step_over_enters_functions: false,
            last_statement_position: 0,
            last_bytecode_offset: 0,
            last_frame_count: 0,
            target_frame_count: 0,
            return_value: TaggedObject::new(),
            suspended_generator: TaggedObject::new(),
            last_breakpoint_id: 0,
            break_on_next_function_call: false,
            scheduled_break_on_next_function_call: BreakReasons::new(),
            restart_frame_id: 0,
            restart_inline_frame_index: 0,
            muted_function: TaggedObject::new(),
            muted_position: 0,
        }
    }
}

/// This scope is used to load and enter the debug context and create a new
/// break state.  Leaving the scope will restore the previous state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScope {
    pub debug: Ptr<Debug>,
    /// Previous scope if entered recursively.
    pub prev: Ptr<DebugScope>,
    /// Previous break frame id.
    pub break_frame_id: StackFrameId,
    pub no_interrupts: PostponeInterruptsScope,
    /// This is used as a boolean.
    pub terminate_on_resume: bool,
}

impl rt::Destroy for DebugScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugScope) { DebugScope::destroy(&*this) }
}

/// This scope is used to handle return values in nested debug break points.
/// When there are nested debug breaks, we use this to restore the return
/// value to the previous state. This is not merged with DebugScope because
/// return_value will not be cleared when we use DebugScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValueScope {
    pub debug: Ptr<Debug>,
    /// Previous result.
    pub return_value: Handle<Object>,
}

impl rt::Destroy for ReturnValueScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnValueScope) { ReturnValueScope::destroy(&*this) }
}

/// Stack allocated class for disabling break.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreak {
    pub debug: Ptr<Debug>,
    pub previous_break_disabled: bool,
}

impl DisableBreak {
    #[inline]
    pub unsafe fn new(debug: Ptr<Debug>, disable: bool) -> Self {
        let this = Self { debug, previous_break_disabled: debug.break_disabled };
        this.debug.m().break_disabled = disable;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.debug.m().break_disabled = self.previous_break_disabled; }
}

impl rt::Destroy for DisableBreak {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreak) { DisableBreak::destroy(&*this) }
}

/// Stack allocated class for disabling temporary object tracking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTemporaryObjectTracking {
    pub debug: Ptr<Debug>,
    pub previous_tracking_disabled: bool,
}

impl DisableTemporaryObjectTracking {
    #[inline]
    pub unsafe fn new(debug: Ptr<Debug>) -> Self {
        let this = Self { debug, previous_tracking_disabled: debug.get_temporary_object_tracking_disabled() };
        this.debug.set_temporary_object_tracking_disabled(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.debug.set_temporary_object_tracking_disabled(self.previous_tracking_disabled); }
}

rt::forward!(DisableTemporaryObjectTracking as NewWithZone<Ptr<Debug>, false, (), (), (), false>: new(debug: Ptr<Debug>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuppressDebug {
    pub debug: Ptr<Debug>,
    pub old_state: bool,
}

impl SuppressDebug {
    #[inline]
    pub unsafe fn new(debug: Ptr<Debug>) -> Self {
        let this = Self { debug, old_state: debug.is_suppressed };
        this.debug.m().is_suppressed = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.debug.m().is_suppressed = self.old_state; }
}

impl rt::Destroy for SuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuppressDebug) { SuppressDebug::destroy(&*this) }
}

rt::forward!(SuppressDebug as NewWithZone<Ptr<Debug>, false, (), (), (), false>: new(debug: Ptr<Debug>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryObjectsTracker {
    pub base: HeapObjectAllocationTracker,
    pub disabled: bool,
    /// Tracking addresses is not enough, because a single allocation may combine
    /// multiple objects due to allocation folding. We track both start and end
    /// (exclusive) address of regions. We index by end address for faster lookup.
    /// Map: end address => start address
    pub regions: MapUsizeUsize,
    pub mutex: Mutex,
}

rt::derives!(TemporaryObjectsTracker, base: HeapObjectAllocationTracker);

impl TemporaryObjectsTracker {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<HeapObjectAllocationTracker>().m() = HeapObjectAllocationTracker::new();
        self.m().vptr = Ptr::new(rt::table!(TEMPORARY_OBJECTS_TRACKER_VTABLE));
        self.m().disabled = false;
        self.regions.construct();
        self.mutex.construct();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TemporaryObjectsTrackerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEMPORARY_OBJECTS_TRACKER_VTABLE));
        self.mutex.destroy();
        self.regions.destroy_3::<allocator<TreeNodeUsizeUsize>>();
        HeapObjectAllocationTracker::destroy(self);
    }

    #[inline]
    pub unsafe fn allocation_event(&self, addr: usize, size: i32) {
        if self.disabled {
            self.remove_from_regions(addr, addr.wrapping_add(size as usize));
            return;
        }
        self.add_region(addr, addr.wrapping_add(size as usize));
    }

    #[inline]
    pub unsafe fn move_event(&self, from: usize, to: usize, size: i32) {
        if from == to {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.remove_from_regions(from, from.wrapping_add(size as usize)) {
            // We had the object tracked as temporary, so we will track the
            // new location as temporary, too.
            self.add_region(to, to.wrapping_add(size as usize));
        } else {
            // The object we moved is a non-temporary, so the new location is also
            // non-temporary. Thus we remove everything we track there (because it
            // must have become dead).
            self.remove_from_regions(to, to.wrapping_add(size as usize));
        }
    }

    #[inline]
    pub unsafe fn has_object(&self, obj: DirectHandle<HeapObject>) -> bool {
        if is_js_object_heap_object(obj.deref_heap_object())
            && cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(obj).get_embedder_field_count() != 0
        {
            // Embedder may store any pointers using embedder fields and implements
            // non trivial logic, e.g. create wrappers lazily and store pointer to
            // native object inside embedder field. We should consider all objects
            // with embedder fields as non temporary.
            return false;
        }
        let addr = obj.arrow().arrow_heap_object().arrow().address();
        self.has_region_containing_object(addr, addr.wrapping_add(obj.size() as usize))
    }

    #[inline]
    pub unsafe fn has_region_containing_object(&self, start: usize, end: usize) -> bool {
        // Check if there is a region that contains (overlaps) this object's space.
        let it = self.find_overlapping_region(start, end, false);
        // If there is, we expect the region to contain the entire object.
        // DCHECK_IMPLIES(it != regions.end(), it->second <= start && end <= it->first);
        ne_tree_const_iterator(it, self.regions.end_2())
    }

    /// This function returns any one of the overlapping regions (there might be
    /// multiple). If {include_adjacent} is true, it will also consider regions
    /// that have no overlap but are directly connected.
    #[inline]
    pub unsafe fn find_overlapping_region(
        &self,
        start: usize,
        end: usize,
        include_adjacent: bool,
    ) -> MapConstIteratorUsizeUsize {
        // Region A = [start, end) overlaps with an existing region [existing_start,
        // existing_end) iff (start <= existing_end) && (existing_start <= end).
        // Since we index {regions} by end address, we can find a candidate that
        // satisfies the first condition using lower_bound.
        if include_adjacent {
            let it = self.regions.lower_bound_usize(start.p());
            if eq_tree_const_iterator(it, self.regions.end_2()) {
                return self.regions.end_2();
            }
            if it.arrow().second <= end {
                return it;
            }
        } else {
            let it = self.regions.upper_bound::<TreeNodeUsizeUsize>(start.p());
            if eq_tree_const_iterator(it, self.regions.end_2()) {
                return self.regions.end_2();
            }
            if it.arrow().second < end {
                return it;
            }
        }
        self.regions.end_2()
    }

    #[inline]
    pub unsafe fn add_region(&self, mut start: usize, mut end: usize) {
        rt::dcheck!(start < end);
        // Region [start, end) can be combined with an existing region if they
        // overlap.
        loop {
            let it = self.find_overlapping_region(start, end, true);
            // If there is no such region, we don't need to merge anything.
            if eq_tree_const_iterator(
                it,
                MapConstIteratorUsizeUsize::from___value_type_tree_iterator(self.regions.end_mut_2()),
            ) {
                break;
            }
            // Otherwise, we found an overlapping region. We remove the old one and
            // add the new region recursively (to handle cases where the new region
            // overlaps multiple existing ones).
            start = start.min(it.arrow().second);
            end = end.max(it.arrow().first);
            self.regions.erase(it);
        }
        // Add the new (possibly combined) region.
        self.regions.emplace_usize_ref(end.p(), start.p());
    }

    #[inline]
    pub unsafe fn remove_from_regions(&self, start: usize, end: usize) -> bool {
        // Check if we have anything that overlaps with [start, end).
        let mut it = self.find_overlapping_region(start, end, false);
        if eq_tree_const_iterator(
            it,
            MapConstIteratorUsizeUsize::from___value_type_tree_iterator(self.regions.end_mut_2()),
        ) {
            return false;
        }
        // We need to update all overlapping regions.
        while ne_tree_const_iterator(
            it,
            MapConstIteratorUsizeUsize::from___value_type_tree_iterator(self.regions.end_mut_2()),
        ) {
            let existing_start = it.arrow().second;
            let existing_end = it.arrow().first;
            // If we remove the region [start, end) from an existing region
            // [existing_start, existing_end), there can be at most 2 regions left:
            self.regions.erase(it);
            // The one before {start} is: [existing_start, start)
            if existing_start < start {
                self.add_region(existing_start, start);
            }
            // And the one after {end} is: [end, existing_end)
            if end < existing_end {
                self.add_region(end, existing_end);
            }
            it = self.find_overlapping_region(start, end, false);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryObjectsTrackerVtable {
    pub allocation_event: unsafe fn(*mut TemporaryObjectsTracker, usize, i32),
    pub move_event: unsafe fn(*mut TemporaryObjectsTracker, usize, usize, i32),
    pub update_object_size_event: unsafe fn(*mut TemporaryObjectsTracker, usize, i32),
    pub destroy: unsafe fn(*mut TemporaryObjectsTracker),
    pub delete: unsafe fn(*mut TemporaryObjectsTracker),
}

pub static TEMPORARY_OBJECTS_TRACKER_VTABLE: rt::Const<(rt::VTable<TemporaryObjectsTrackerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TemporaryObjectsTrackerVtable {
            allocation_event: |p0, p1, p2| unsafe { (*p0).allocation_event(p1, p2) },
            move_event: |p0, p1, p2, p3| unsafe { (*p0).move_event(p1, p2, p3) },
            update_object_size_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut HeapObjectAllocationTracker).update_object_size_event(p1, p2)
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl Debug {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().debug_delegate = Ptr::null();
        self.m().is_active = AtomicBool::from_value(false);
        self.m().is_suppressed = false;
        self.m().break_disabled = false;
        self.m().break_points_active = true;
        self.m().break_on_caught_exception = false;
        self.m().break_on_uncaught_exception = false;
        self.m().side_effect_check_failed = false;
        self.m().debug_infos = DebugInfoCollection::new(isolate);
        self.m().temporary_objects =
            unique_ptr::<TemporaryObjectsTracker, default_delete<TemporaryObjectsTracker>>::new();
        self.m().regexp_match_info = Handle_2::<RegExpMatchInfo>::new();
        self.m().thread_local = DebugThreadLocal::new();
        self.m().wasm_scripts_with_break_points = Handle_2::<WeakArrayList>::new();
        self.m().script_scope_infos = Handle_2::<EphemeronHashTable>::new();
        self.m().script_to_contexts = Handle_2::<EphemeronHashTable>::new();
        self.m().ignore_side_effects_for_function_template_info = Handle_2::<FunctionTemplateInfo>::new();
        self.m().isolate = isolate;
        self.m().isolate_id = 0;
        self.thread_init();
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.debug_delegate.is_null());
        self.temporary_objects.destroy::<(), (), (), ()>();
        self.debug_infos.destroy();
    }

    pub unsafe fn get_script_scope_info(&self, script: DirectHandle<Script>) -> DirectHandle<DebugScriptScopeInfo> {
        if self.script_scope_infos.base.is_null() {
            return DirectHandle::new();
        }
        let obj = self.script_scope_infos.lookup(DirectHandle::from_direct_handle_script(script));
        if is_the_hole_object(obj) {
            return DirectHandle::new();
        }
        direct_handle_tagged(cast::<DebugScriptScopeInfo, Object, _, Tagged<DebugScriptScopeInfo>>(obj), self.isolate)
    }

    pub unsafe fn set_script_scope_info(&self, script: DirectHandle<Script>, info: DirectHandle<DebugScriptScopeInfo>) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let mut table: Handle_2<EphemeronHashTable> = if self.script_scope_infos.base.is_null() {
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                self.isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            self.script_scope_infos
        };
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            self.isolate,
            table,
            DirectHandle::from_direct_handle_script(script),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_debug_script_scope_info(info),
        );
        if self.script_scope_infos.base.is_null() {
            self.m().script_scope_infos = self.isolate.global_handles().create(table.deref());
        } else if table.deref().base.base.ne(self.script_scope_infos.deref().base.base) {
            GlobalHandles::destroy_with_location(self.script_scope_infos.base.location());
            self.m().script_scope_infos = self.isolate.global_handles().create(table.deref());
        }
    }

    pub unsafe fn clear_script_scope_infos(&self) {
        if !self.script_scope_infos.base.is_null() {
            GlobalHandles::destroy_with_location(self.script_scope_infos.base.location());
            self.m().script_scope_infos = Handle_2::<EphemeronHashTable>::new();
        }
    }

    pub unsafe fn get_context_scripts(&self, context_scripts: Ptr<MapI32UnorderedSet>) {
        if self.script_to_contexts.base.is_null() {
            return;
        }
        let range = self.script_to_contexts.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut key = TaggedObject::new();
                if !self.script_to_contexts.to_key::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Object, Handle<Object>>>>(i, key.p()) {
                    break 'next;
                }
                let script = cast::<Script, Object, _, Tagged<Script>>(key);
                if !script.has_valid_source() {
                    break 'next;
                }
                let contexts =
                    cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(self.script_to_contexts.value_at(i));
                let contexts_len = *Ptr::to(&mut contexts.length()).value_move();
                for j in 0..contexts_len {
                    let mut heap_object = TaggedHeapObject::new();
                    if !contexts.get(j).get_heap_object_if_weak_weak(heap_object.p()) {
                        continue;
                    }
                    let debug_context_id = cast::<NativeContext, HeapObject, _, Tagged<NativeContext>>(heap_object)
                        .debug_context_id()
                        .base;
                    if !is_smi_object(debug_context_id) {
                        continue;
                    }
                    let context_id = Smi::to_int(debug_context_id);
                    if context_id > 0 {
                        context_scripts.index_copy(context_id.p()).insert(Ptr::to(&mut script.id()));
                    }
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn record_script_context(&self, script: DirectHandle<Script>) {
        rt::dcheck!(!self.isolate.serializer_enabled());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let context = <DirectHandle<NativeContext>>::from_handle(self.isolate.native_context());
        let mut list = <DirectHandle<WeakArrayList>>::new();
        let mut table: Handle_2<EphemeronHashTable>;
        if self.script_to_contexts.base.is_null() {
            table = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                self.isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        } else {
            table = self.script_to_contexts;
            let obj = table.lookup(DirectHandle::from_direct_handle_script(script));
            if !is_the_hole_object(obj) {
                list = direct_handle_tagged::<WeakArrayList, _, Handle_2<WeakArrayList>>(
                    cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(obj),
                    self.isolate,
                );
            }
        }
        if !list.is_null() && list.contains(TaggedUnion::from_tagged_weak(make_weak(context.deref()))) {
            return;
        }
        if list.is_null() {
            list = self.isolate.factory().new_weak_array_list(1, AllocationType::Old);
        }
        list = WeakArrayList::append(
            self.isolate,
            list,
            MaybeObjectDirectHandle::weak_tagged(
                TaggedObject::from_tagged_impl(context.deref().base.base),
                self.isolate,
            ),
            AllocationType::Old,
        );
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            self.isolate,
            table,
            DirectHandle::from_direct_handle_script(script),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_weak_array_list(list),
        );
        if self.script_to_contexts.base.is_null() {
            self.m().script_to_contexts = self.isolate.global_handles().create(table.deref());
        } else if table.deref().base.base.ne(self.script_to_contexts.deref().base.base) {
            GlobalHandles::destroy_with_location(self.script_to_contexts.base.location());
            self.m().script_to_contexts = self.isolate.global_handles().create(table.deref());
        }
    }
}

impl BreakLocation {
    pub unsafe fn from_frame(debug_info: Handle_2<DebugInfo>, frame: Ptr<JavaScriptFrame>) -> Self {
        if debug_info.can_break_at_entry() {
            return Self::new(Debug::BREAK_AT_ENTRY_POSITION, DebugBreakType::DEBUG_BREAK_AT_ENTRY);
        }
        let summary: JavaScriptFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_java_script()
        };
        let offset = summary.code_offset();
        let abstract_code = <DirectHandle<AbstractCode>>::from_handle(summary.abstract_code());
        rt::object!(it = BreakIterator::construct(debug_info));
        it.skip_to(Self::break_index_from_code_offset(debug_info, abstract_code, offset));
        if it.done() {
            return Self::invalid();
        }
        it.get_break_location()
    }

    pub unsafe fn is_paused_in_js_function_entry(frame: Ptr<JavaScriptFrame>) -> bool {
        rt::object!(summary = FrameSummary::get_innermost(frame.cast()));
        summary.code_offset() == FUNCTION_ENTRY_BYTECODE_OFFSET
    }
}

impl Debug {
    pub unsafe fn check_break_points_for_locations(
        &self,
        debug_info: Handle_2<DebugInfo>,
        break_locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
        has_break_points: Ptr<bool>,
    ) -> MaybeDirectHandle<FixedArray> {
        let break_points_hit = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            debug_info.get_break_point_count(self.isolate),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut break_points_hit_count: u32 = 0;
        let mut has_break_points_at_all = false;
        let mut i: usize = 0;
        while i < break_locations.size() {
            let mut location_has_break_points = false;
            let check_result = MaybeDirectHandle::from_maybe_handle(self.check_break_points(
                debug_info,
                break_locations.index_mut(i),
                location_has_break_points.p(),
            ));
            has_break_points_at_all |= location_has_break_points;
            if !check_result.is_null() {
                let break_points_current_hit = check_result.to_handle_checked();
                let num_objects = *Ptr::to(&mut break_points_current_hit.ulength()).value_move();
                for j in 0..num_objects {
                    break_points_hit.set_value(break_points_hit_count, break_points_current_hit.get(j), DEFAULT_MODE);
                    break_points_hit_count = break_points_hit_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        *has_break_points.m() = has_break_points_at_all;
        if break_points_hit_count == 0 {
            return MaybeDirectHandle::new();
        }
        break_points_hit.right_trim(self.isolate, break_points_hit_count);
        MaybeDirectHandle::from_direct_handle(break_points_hit)
    }
}

impl BreakLocation {
    pub unsafe fn all_at_current_statement(
        debug_info: Handle_2<DebugInfo>,
        frame: Ptr<JavaScriptFrame>,
        result_out: Ptr<vector<Self, allocator<Self>>>,
    ) {
        // DCHECK(!debug_info->can_break_at_entry());
        let summary: JavaScriptFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
            *t.as_java_script()
        };
        let mut offset = summary.code_offset();
        let abstract_code = <DirectHandle<AbstractCode>>::from_handle(summary.abstract_code());
        if is_code_heap_object(abstract_code.deref().base) {
            offset = offset.wrapping_sub(1);
        }
        let statement_position: i32 = {
            rt::object!(it = BreakIterator::construct(debug_info));
            it.skip_to(Self::break_index_from_code_offset(debug_info, abstract_code, offset));
            it.statement_position()
        };
        rt::object!(it = BreakIterator::construct(debug_info));
        while !it.done() {
            if it.statement_position() == statement_position {
                result_out.push_back(Ptr::to(&mut it.get_break_location()));
            }
            it.next();
        }
    }

    pub unsafe fn get_generator_object_for_suspended_frame(
        &self,
        frame: Ptr<JavaScriptFrame>,
    ) -> Tagged<JSGeneratorObject> {
        rt::dcheck!(self.is_suspend());
        sbxcheck_ge!(self.generator_obj_reg_index, 0, c"generator_obj_reg_index_ >= 0");
        let generator_obj =
            UnoptimizedJSFrame::cast_mut(frame.cast()).read_interpreter_register(self.generator_obj_reg_index);
        checked_cast::<
            JSGeneratorObject,
            Object,
            _,
            _,
            CastTraitsImpl<JSGeneratorObject>,
            CastTraitsJSGeneratorObject,
            (),
            _,
            CastTraitsJSGeneratorObject,
            (),
            _,
            _,
            _,
            _,
        >(generator_obj)
    }

    pub unsafe fn break_index_from_code_offset(
        debug_info: Handle_2<DebugInfo>,
        abstract_code: DirectHandle<AbstractCode>,
        offset: i32,
    ) -> i32 {
        // Run through all break points to locate the one closest to the address.
        let mut closest_break: i32 = 0;
        let mut distance = MAX_INT;
        rt::dcheck!(FUNCTION_ENTRY_BYTECODE_OFFSET <= offset && offset < HeapObject::size(&abstract_code));
        {
            rt::object!(it = BreakIterator::construct(debug_info));
            while !it.done() {
                // Check if this break point is closer that what was previously found.
                if it.code_offset() <= offset && offset.wrapping_sub(it.code_offset()) < distance {
                    closest_break = it.break_index();
                    distance = offset.wrapping_sub(it.code_offset());
                    // Check whether we can't get any closer.
                    if distance == 0 {
                        break;
                    }
                }
                it.next();
            }
        }
        closest_break
    }

    pub unsafe fn has_break_point(&self, isolate: Ptr<Isolate>, debug_info: Handle_2<DebugInfo>) -> bool {
        // First check whether there is a break point with the same source position.
        if !debug_info.has_break_info() || !debug_info.has_break_point(isolate, self.position) {
            return false;
        }
        if debug_info.can_break_at_entry() {
            debug_info.break_at_entry()
        } else {
            // Then check whether a break point at that source position would have
            // the same code offset. Otherwise it's just a break location that we can
            // step to, but not actually a location where we can put a break point.
            // DCHECK(is_bytecode_array(*abstract_code));
            rt::object!(it = BreakIterator::construct(debug_info));
            it.skip_to_position(self.position);
            if it.done() {
                return false;
            }
            it.code_offset() == self.code_offset
        }
    }

    pub unsafe fn type_(&self) -> BreakLocationType {
        match self.type_ {
            DebugBreakType::DEBUGGER_STATEMENT => BreakLocationType::DebuggerStatementBreakLocation,
            DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL => BreakLocationType::CallBreakLocation,
            DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN => BreakLocationType::ReturnBreakLocation,
            // Externally, suspend breaks should look like normal breaks.
            _ => BreakLocationType::CommonBreakLocation,
        }
    }
}

impl BreakIterator {
    pub unsafe fn construct(&self, debug_info: Handle_2<DebugInfo>) {
        self.m().debug_info = debug_info;
        self.m().break_index = -1;
        _ = DisallowGarbageCollection::new();
        self.source_position_iterator.construct(
            debug_info.debug_bytecode_array_with_isolate(Isolate::Current()).source_position_table(),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry,
        );
        self.bytecode_iterator.construct_tagged(
            debug_info.original_bytecode_array_isolate(Isolate::Current()),
            0,
            self.debug_info.p().cast(),
        );
        sbxcheck_eq!(debug_info.debug_bytecode_array_with_isolate(Isolate::Current()).length(), debug_info.original_bytecode_array_isolate(Isolate::Current()).length(), c"debug_info->DebugBytecodeArray(Isolate::Current())->length() == debug_info->OriginalBytecodeArray(Isolate::Current())->length()");
        self.m().position = debug_info.shared().start_position();
        self.m().statement_position = self.position;
        if !self.done() {
            self.next();
        }
    }

    pub unsafe fn break_index_from_position(&self, source_position: i32) -> i32 {
        while !self.done() {
            'next: {
                if matches!(self.get_debug_break_type(), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
                    break 'next;
                }
                if source_position <= self.position() {
                    let first_break = self.break_index();
                    while !self.done() {
                        'next2: {
                            if matches!(self.get_debug_break_type(), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
                                break 'next2;
                            }
                            if source_position == self.position() {
                                return self.break_index();
                            }
                        }
                        self.next();
                    }
                    return first_break;
                }
            }
            self.next();
        }
        self.break_index()
    }

    pub unsafe fn next(&self) {
        rt::dcheck!(!self.done());
        let mut first = self.break_index == -1;
        while !self.done() {
            if !first {
                self.source_position_iterator.advance();
            }
            first = false;
            if self.done() {
                return;
            }
            if !self.source_position_iterator.is_breakable() {
                continue;
            }
            self.m().position = self.source_position_iterator.source_position().script_offset();
            if self.source_position_iterator.is_statement() {
                self.m().statement_position = self.position;
            }
            rt::dcheck!(0 <= self.position);
            rt::dcheck!(0 <= self.statement_position);
            while !self.bytecode_iterator.done() && self.bytecode_iterator.current_offset() < self.code_offset() {
                self.bytecode_iterator.advance();
            }
            sbxcheck!(!self.bytecode_iterator.done(), c"!bytecode_iterator_.done()");
            sbxcheck_eq!(
                self.bytecode_iterator.current_offset(),
                self.code_offset(),
                c"bytecode_iterator_.current_offset() == code_offset()"
            );
            let type_ = self.get_debug_break_type();
            if !matches!(type_, DebugBreakType::NOT_DEBUG_BREAK) {
                break;
            }
        }
        self.m().break_index = self.break_index.wrapping_add(1);
    }

    pub unsafe fn get_debug_break_type(&self) -> DebugBreakType {
        rt::dcheck!(self.bytecode_iterator.current_offset() == self.code_offset());
        let bytecode = self.bytecode_iterator.current_bytecode();
        if matches!(bytecode, Bytecode::Debugger) {
            DebugBreakType::DEBUGGER_STATEMENT
        } else if matches!(bytecode, Bytecode::Return) {
            DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN
        } else if matches!(bytecode, Bytecode::SuspendGenerator) {
            // suspend_generator should always only carry an expression position that
            // is used in stack trace construction, but should never be a breakable
            // position reported to the debugger front-end.
            rt::dcheck!(!self.source_position_iterator.is_statement());
            DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND
        } else if Bytecodes::is_call_or_construct(bytecode) {
            DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL
        } else if self.source_position_iterator.is_statement() {
            DebugBreakType::DEBUG_BREAK_SLOT
        } else {
            DebugBreakType::NOT_DEBUG_BREAK
        }
    }

    pub unsafe fn skip_to_position(&self, position: i32) {
        rt::object!(it = Self::construct(self.debug_info));
        self.skip_to(it.break_index_from_position(position));
    }

    pub unsafe fn set_debug_break(&self) {
        rt::dcheck!(self.get_debug_break_type() as i32 >= DebugBreakType::DEBUGGER_STATEMENT as i32);
        let isolate = Isolate::Current();
        rt::object!(
            t = BytecodeArrayIterator::construct_tagged(
                self.debug_info.debug_bytecode_array_with_isolate(isolate),
                self.code_offset(),
                self.debug_info.p().cast()
            )
        );
        t.apply_debug_break();
    }

    pub unsafe fn clear_debug_break(&self) {
        rt::dcheck!(self.get_debug_break_type() as i32 >= DebugBreakType::DEBUGGER_STATEMENT as i32);
        let isolate = Isolate::Current();
        let bytecode_array = self.debug_info.debug_bytecode_array_with_isolate(isolate);
        let original = self.debug_info.original_bytecode_array_isolate(isolate);
        bytecode_array.set(self.code_offset(), original.get(self.code_offset()));
    }

    pub unsafe fn get_break_location(&self) -> BreakLocation {
        rt::dcheck!(!self.done());
        let isolate = Isolate::Current();
        let code = Handle_2::with_object(
            cast::<AbstractCode, BytecodeArray, _, Tagged<AbstractCode>>(
                self.debug_info.debug_bytecode_array_with_isolate(isolate),
            ),
            isolate,
        );
        let type_ = self.get_debug_break_type();
        let mut generator_object_reg_index: i32 = -1;
        let mut generator_suspend_id: i32 = -1;
        if matches!(type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
            // For suspend break, we'll need the generator object to be able to step
            // over the suspend as if it didn't return. We get the interpreter register
            // index that holds the generator object by reading it directly off the
            // bytecode array, and we'll read the actual generator object off the
            // interpreter stack frame in get_generator_object_for_suspended_frame.
            rt::dcheck!(self.bytecode_iterator.current_offset() == self.code_offset());
            rt::dcheck!(matches!(self.bytecode_iterator.current_bytecode(), Bytecode::SuspendGenerator));
            let generator_obj_reg = self.bytecode_iterator.get_register_operand(0);
            generator_object_reg_index = generator_obj_reg.index();
            // Also memorize the suspend ID, to be able to decide whether
            // we are paused on the implicit initial yield later.
            generator_suspend_id = self.bytecode_iterator.get_unsigned_immediate_operand(3) as i32;
        }
        BreakLocation::with_abstract_code(
            code,
            type_,
            self.code_offset(),
            self.position,
            generator_object_reg_index,
            generator_suspend_id,
        )
    }
}

impl Debug {
    /// Threading support.
    pub unsafe fn thread_init(&self) {
        self.m().thread_local.break_frame_id = NO_ID;
        self.m().thread_local.last_step_action = StepAction::StepNone;
        self.m().thread_local.last_statement_position = NO_SOURCE_POSITION;
        self.m().thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
        self.m().thread_local.last_frame_count = -1;
        self.m().thread_local.fast_forward_to_return = false;
        self.m().thread_local.step_over_enters_functions = false;
        self.thread_local.ignore_step_into_function.assign(Smi::zero().base);
        self.m().thread_local.target_frame_count = -1;
        self.thread_local.return_value.assign(Smi::zero().base);
        self.m().thread_local.last_breakpoint_id = 0;
        self.clear_restart_frame();
        self.clear_suspended_generator();
        relaxed_store_isize(self.thread_local.current_debug_scope.p().raw(), 0);
        self.m().thread_local.break_on_next_function_call = false;
        self.m().thread_local.scheduled_break_on_next_function_call = BreakReasons::new();
        self.update_hook_on_function_call();
        self.thread_local.muted_function.assign(Smi::zero().base);
        self.m().thread_local.muted_position = -1;
    }

    /// Threading support.
    pub unsafe fn archive_debug(&self, storage: Ptr<i8>) -> Ptr<i8> {
        mem_copy(storage.cast(), self.thread_local.p().cast(), Self::archive_space_per_thread() as usize);
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn restore_debug(&self, storage: Ptr<i8>) -> Ptr<i8> {
        mem_copy(self.thread_local.p().cast(), storage.cast(), Self::archive_space_per_thread() as usize);
        // Enter the isolate.
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate.cast()));
        // Enter the debugger.
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        // Clear any one-shot breakpoints that may have been set by the other
        // thread, and reapply breakpoints for this thread.
        self.clear_one_shot();
        if !matches!(self.thread_local.last_step_action, StepAction::StepNone) {
            let mut current_frame_count = self.current_frame_count();
            let target_frame_count = self.thread_local.target_frame_count;
            rt::dcheck!(current_frame_count >= target_frame_count);
            rt::local!(frames_it = DebuggableStackFrameIterator::construct(self.isolate));
            while current_frame_count > target_frame_count {
                current_frame_count = current_frame_count.wrapping_sub(frames_it.frame_function_count());
                frames_it.advance();
            }
            rt::dcheck!(current_frame_count == target_frame_count);
            // Set frame to what it was at Step break
            self.m().thread_local.break_frame_id = frames_it.frame().id();
            // Reset the previous step action for this thread.
            self.prepare_step(self.thread_local.last_step_action);
        }
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<DebugThreadLocal>() as i32 }

    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        Self::iterate_with_thread_local_data(v, self.thread_local.p());
    }

    pub unsafe fn iterate_with_thread_storage(v: Ptr<RootVisitor>, thread_storage: Ptr<i8>) -> Ptr<i8> {
        let thread_local_data = thread_storage.cast::<DebugThreadLocal>();
        Self::iterate_with_thread_local_data(v, thread_local_data);
        thread_storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_with_thread_local_data(v: Ptr<RootVisitor>, thread_local_data: Ptr<DebugThreadLocal>) {
        v.dyn_visit_root_pointer(
            Root::Debug,
            Ptr::null(),
            FullObjectSlot::with_object(thread_local_data.return_value.p().cast()),
        );
        v.dyn_visit_root_pointer(
            Root::Debug,
            Ptr::null(),
            FullObjectSlot::with_object(thread_local_data.suspended_generator.p().cast()),
        );
        v.dyn_visit_root_pointer(
            Root::Debug,
            Ptr::null(),
            FullObjectSlot::with_object(thread_local_data.ignore_step_into_function.p().cast()),
        );
        v.dyn_visit_root_pointer(
            Root::Debug,
            Ptr::null(),
            FullObjectSlot::with_object(thread_local_data.muted_function.p().cast()),
        );
    }
}

impl DebugInfoCollection {
    pub unsafe fn insert(&self, sfi: Tagged<SharedFunctionInfo>, debug_info: Tagged<DebugInfo>) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.isolate.shared_function_info_access()));
        // DCHECK_EQ(sfi, debug_info->shared());
        rt::dcheck!(!self.contains(sfi));
        let mut location = self.isolate.global_handles().create_2(debug_info).base.location();
        self.list.push_back_copy(location);
        let inserted = self.map.emplace_i32(Ptr::to(&mut sfi.unique_id()), location.p()).second;
        sbxcheck!(inserted, c"inserted");
        rt::dcheck!(self.contains(sfi));
        // DCHECK_EQ(list.size(), map.size());
    }

    pub unsafe fn contains(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let it = self.map.find(Ptr::to(&mut (sfi.unique_id() as u32)));
        if eq_hash_const_iterator(it, self.map.end()) {
            return false;
        }
        let _cmp = cmp_eq_impl_5(
            trusted_cast::<DebugInfo, Object, _, Tagged<DebugInfo>>(TaggedObject::with_usize(*it.second)).shared(),
            sfi,
        );
        rt::check!(_cmp, v8_fatal, c"TrustedCast<DebugInfo>(Tagged<Object>(*it->second))->shared() == sfi");
        true
    }

    pub unsafe fn find(&self, sfi: Tagged<SharedFunctionInfo>) -> optional_3<Tagged<DebugInfo>> {
        let it = self.map.find(Ptr::to(&mut (sfi.unique_id() as u32)));
        if eq_hash_const_iterator(it, self.map.end()) {
            return optional_3::new();
        }
        let di = trusted_cast::<DebugInfo, Object, _, Tagged<DebugInfo>>(TaggedObject::with_usize(*it.second));
        let _cmp = cmp_eq_impl_5(di.shared(), sfi);
        rt::check!(_cmp, v8_fatal, c"di->shared() == sfi");
        optional_3::from_value(di)
    }

    pub unsafe fn delete_slow(&self, sfi: Tagged<SharedFunctionInfo>) {
        let it = DebugInfoCollectionIterator::new(self.p());
        while it.has_next() {
            'next: {
                let debug_info = it.next();
                if debug_info.shared().base.base.ne(sfi.base.base) {
                    break 'next;
                }
                it.delete_next();
                return;
            }
            it.advance();
        }
        unreachable!()
    }

    // DCHECK_LT(index, list.size());
    pub unsafe fn entry_as_debug_info(&self, index: usize) -> Tagged<DebugInfo> {
        trusted_cast::<DebugInfo, Object, _, _>(TaggedObject::with_usize(**self.list.index(index)))
    }

    pub unsafe fn delete_index(&self, index: usize) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.isolate.shared_function_info_access()));
        let debug_info = self.entry_as_debug_info(index);
        let sfi = debug_info.shared();
        rt::dcheck!(self.contains(sfi));
        let it = self.map.find_mut_2(Ptr::to(&mut (sfi.unique_id() as u32)));
        sbxcheck!(!eq(it, self.map.end_mut()), c"it != map_.end()");
        let location = it.second;
        sbxcheck_eq!(location, *self.list.index_mut(index), c"location == list_[index]");
        self.map.erase(it);
        *self.list.index_mut(index).m() = *self.list.back_mut();
        self.list.pop_back();
        GlobalHandles::destroy_with_location(location);
        rt::dcheck!(!self.contains(sfi));
        // DCHECK_EQ(list.size(), map.size());
    }
}

impl Debug {
    pub unsafe fn unload(&self) {
        self.clear_all_break_points();
        self.clear_stepping();
        self.remove_all_coverage_infos();
        self.clear_all_debugger_hints();
        self.clear_script_scope_infos();
        self.m().debug_delegate = Ptr::null();
    }

    pub unsafe fn on_instrumentation_break(&self) -> ActionAfterInstrumentation {
        if self.debug_delegate.is_null() {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        rt::dcheck!(self.in_debug_scope());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        self.debug_delegate.dyn_break_on_instrumentation(
            Utils::to_local::<NativeContext, _, Context>(self.isolate.native_context()),
            Self::INSTRUMENTATION_ID,
        )
    }

    /// The break target may not be the top-most frame, since we may be
    /// breaking before entering a function that cannot contain break points.
    pub unsafe fn break_(&self, frame: Ptr<JavaScriptFrame>, break_target: DirectHandle<JSFunction>) {
        // Just continue if breaks are disabled or debugger cannot be loaded.
        if self.break_disabled() || self.is_restart_frame_scheduled() {
            return;
        }
        // Enter the debugger.
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        let shared = Handle_2::with_object(break_target.shared(), self.isolate);
        if !self.ensure_break_info(shared) {
            return;
        }
        let debug_info =
            Handle_2::with_object(*Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(), self.isolate);
        if !debug_info.can_break_at_entry() {
            sbxcheck!(frame.is_unoptimized_js(), c"frame->is_unoptimized_js()");
            let active_bytecode = shared.get_active_bytecode_array(self.isolate);
            let frame_bytecode = UnoptimizedJSFrame::cast_mut(frame.cast()).get_bytecode_array();
            let _cmp = cmp_eq_impl_5(active_bytecode, frame_bytecode);
            rt::check!(_cmp, v8_fatal, c"active_bytecode == frame_bytecode");
        }
        self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
        if debug_info.can_break_at_entry() {
            sbxcheck!(debug_info.break_at_entry(), c"debug_info->BreakAtEntry()");
        } else {
            sbxcheck!(debug_info.has_instrumented_bytecode_array(), c"debug_info->HasInstrumentedBytecodeArray()");
            let debug_bytecode = debug_info.debug_bytecode_array_with_isolate(self.isolate);
            let frame_bytecode = UnoptimizedJSFrame::cast_mut(frame.cast()).get_bytecode_array();
            let _cmp = cmp_eq_impl_5(debug_bytecode, frame_bytecode);
            rt::check!(_cmp, v8_fatal, c"debug_bytecode == frame_bytecode");
        }
        // Find the break location where execution has stopped.
        let mut location = BreakLocation::from_frame(debug_info, frame);
        let hit_instrumentation_break = self.is_break_on_instrumentation(debug_info, location.p());
        let mut should_pause_after_instrumentation = false;
        if hit_instrumentation_break {
            let action = self.on_instrumentation_break();
            if self.has_scheduled_restart_frame() {
                return;
            }
            match action {
                ActionAfterInstrumentation::Pause => {
                    should_pause_after_instrumentation = true;
                }
                ActionAfterInstrumentation::PauseIfBreakpointsHit => {
                    should_pause_after_instrumentation = false;
                }
                ActionAfterInstrumentation::Continue => return,
            }
        }
        // Find actual break points, if any, and trigger debug break event.
        self.clear_muted_location();
        let mut has_break_points = false;
        let scheduled_break = self.scheduled_break_on_function_call() || should_pause_after_instrumentation;
        let break_points_hit = self.check_break_points(debug_info, location.p(), has_break_points.p());
        if !break_points_hit.is_null() || self.break_on_next_function_call() || scheduled_break {
            let last_step_action = self.last_step_action();
            let break_reasons = self.thread_local.scheduled_break_on_next_function_call;
            if should_pause_after_instrumentation {
                break_reasons.add(BreakReason::Scheduled);
            }
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let is_debugger_statement = location.is_debugger_statement();
            if is_debugger_statement {
                break_reasons.add(BreakReason::DebuggerStatement);
            }
            // Clear all current stepping setup.
            self.clear_stepping();
            // Notify the debug event listeners.
            self.on_debug_break(
                <DirectHandle<FixedArray>>::from_handle(if !break_points_hit.is_null() {
                    break_points_hit.to_handle_checked()
                } else {
                    self.isolate.factory().empty_fixed_array()
                }),
                last_step_action,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                self.set_muted_location(DirectHandle::from_handle(shared), location.p());
            }
            return;
        }
        // Debug break at function entry, do not worry about stepping.
        if location.is_debug_break_at_entry() {
            // DCHECK(debug_info->break_at_entry());
            return;
        }
        rt::dcheck!(!frame.is_null());
        // No break point. Check for stepping.
        let step_action = self.last_step_action();
        let current_frame_count = self.current_frame_count();
        let target_frame_count = self.thread_local.target_frame_count;
        let last_frame_count = self.thread_local.last_frame_count;
        // StepOut at not return position was requested and return break locations
        // were flooded with one shots.
        if self.thread_local.fast_forward_to_return {
            // We might hit an instrumentation breakpoint before running into a
            // return/suspend location.
            rt::dcheck!(location.is_return_or_suspend() || hit_instrumentation_break);
            // We have to ignore recursive calls to function.
            if current_frame_count > target_frame_count {
                return;
            }
            self.clear_stepping();
            self.prepare_step(StepAction::StepOut);
            return;
        }
        let mut step_break = false;
        match step_action {
            StepAction::StepNone => {
                if has_break_points {
                    self.set_muted_location(DirectHandle::from_handle(shared), location.p());
                }
                return;
            }
            StepAction::StepOut => {
                // StepOut should not break in a deeper frame than target frame.
                if current_frame_count > target_frame_count {
                    return;
                }
                step_break = true;
            }
            StepAction::StepOver | StepAction::StepInto => {
                if step_action == StepAction::StepOver {
                    // StepOver should not break in a deeper frame than target frame, unless
                    // the function was entered (see prepare_step_in).
                    if current_frame_count > target_frame_count
                        && !(self.step_over_enters_functions()
                            && self.should_enter_function(DirectHandle::from_handle(shared)))
                    {
                        return;
                    }
                }
                // StepInto and StepOver should enter "generator stepping" mode, except
                // for the implicit initial yield in generators, where it should simply
                // step out of the generator function.
                if location.is_suspend() {
                    rt::dcheck!(!self.has_suspended_generator());
                    self.clear_stepping();
                    if !is_generator_function(shared.kind()) || location.generator_suspend_id() > 0 {
                        self.thread_local
                            .suspended_generator
                            .assign(location.get_generator_object_for_suspended_frame(frame).base.base);
                    } else {
                        self.prepare_step(StepAction::StepOut);
                    }
                    return;
                }
                rt::object!(summary = FrameSummary::get_innermost(frame.cast()));
                let frame_or_statement_changed = current_frame_count != last_frame_count
                    || self.thread_local.last_statement_position != summary.source_statement_position();
                // If we stayed on the same frame and reached the same bytecode offset
                // since the last step, we are in a loop and should pause. Otherwise
                // we keep "stepping" through the loop without ever actually pausing.
                let potential_single_statement_loop = current_frame_count == last_frame_count
                    && self.thread_local.last_bytecode_offset == summary.code_offset();
                step_break =
                    step_break || location.is_return() || potential_single_statement_loop || frame_or_statement_changed;
            }
        }
        let last_step_action = self.last_step_action();
        // Clear all current stepping setup.
        self.clear_stepping();
        if step_break {
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let break_reasons = BreakReasons::new();
            let is_debugger_statement = location.is_debugger_statement();
            if is_debugger_statement {
                break_reasons.add(BreakReason::DebuggerStatement);
            } else if self.continue_stepping_if_skipped(last_step_action) {
                return;
            }
            // Notify the debug event listeners.
            self.on_debug_break(
                DirectHandle::from_handle(self.isolate.factory().empty_fixed_array()),
                last_step_action,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                self.set_muted_location(DirectHandle::from_handle(shared), location.p());
            }
        } else {
            // Re-prepare to continue.
            self.prepare_step(step_action);
        }
    }

    pub unsafe fn is_break_on_instrumentation(
        &self,
        debug_info: Handle_2<DebugInfo>,
        location: Ptr<BreakLocation>,
    ) -> bool {
        let has_break_points_to_check = self.break_points_active && location.has_break_point(self.isolate, debug_info);
        if !has_break_points_to_check {
            return false;
        }
        let break_points = debug_info.get_break_points(self.isolate, location.position());
        rt::dcheck!(!is_undefined_object(break_points.deref_object()));
        if !is_fixed_array(break_points.deref_object()) {
            let break_point = cast::<BreakPoint, Object, _, DirectHandle<BreakPoint>>(break_points);
            return break_point.id() == Self::INSTRUMENTATION_ID;
        }
        let array = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(break_points.deref_object()),
            self.isolate,
        );
        let array_len = *Ptr::to(&mut array.ulength()).value_move();
        for i in 0..array_len {
            let break_point =
                cast::<BreakPoint, Object, _, DirectHandle<BreakPoint>>(direct_handle_tagged::<
                    Object,
                    _,
                    Handle<Object>,
                >(array.get(i), self.isolate));
            if break_point.id() == Self::INSTRUMENTATION_ID {
                return true;
            }
        }
        false
    }

    /// Find break point objects for this location, if any, and evaluate them.
    /// Return an array of break point objects that evaluated true, or an empty
    /// handle if none evaluated true.
    /// has_break_points will be true, if there is any (non-instrumentation)
    /// breakpoint.
    pub unsafe fn check_break_points(
        &self,
        debug_info: Handle_2<DebugInfo>,
        location: Ptr<BreakLocation>,
        has_break_points: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        let has_break_points_to_check = self.break_points_active && location.has_break_point(self.isolate, debug_info);
        if !has_break_points_to_check {
            *has_break_points.m() = false;
            return MaybeHandle::new();
        }
        self.get_hit_break_points(DirectHandle::from_handle(debug_info), location.position(), has_break_points)
    }

    pub unsafe fn is_muted_at_any_break_location(
        &self,
        function: DirectHandle<SharedFunctionInfo>,
        locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
    ) -> bool {
        // A break location is considered muted if break locations on the current
        // statement have at least one break point, and all of these break points
        // evaluate to false. Aside from not triggering a debug break event at the
        // break location, we also do not trigger one for debugger statements, nor
        // an exception event on exception at this location.
        // This should have been computed at last break, and we should just
        // check that we are not at that location.

        if is_smi_object(self.thread_local.muted_function)
            || function.deref().base.base.ne(self.thread_local.muted_function.base)
        {
            return false;
        }
        for location in rt::each(locations.begin().__i, locations.end().__i) {
            if location.position() == self.thread_local.muted_position {
                return true;
            }
        }
        false
    }

    /// Mute additional pauses from this Wasm location.
    pub unsafe fn set_muted_wasm_location(&self, script: DirectHandle<Script>, position: i32) {
        self.thread_local.muted_function.assign(script.deref().base.base);
        self.m().thread_local.muted_position = position;
    }

    pub unsafe fn is_muted_at_wasm_location(&self, script: Tagged<Script>, position: i32) -> bool {
        script.base.base.eq(self.thread_local.muted_function.base) && position == self.thread_local.muted_position
    }
}

/// Convenience helper for easier std::optional translation.
pub unsafe fn to_handle(
    isolate: Ptr<Isolate>,
    debug_info: optional_3<Tagged<DebugInfo>>,
    out: Ptr<Handle_2<DebugInfo>>,
) -> bool {
    if !debug_info.base.base.base.base.base.has_value() {
        return false;
    }
    *out.m() = handle(*debug_info.value_mut(), isolate);
    true
}

impl Debug {
    /// Check whether a BreakPoint object is hit. Evaluate condition depending
    /// on whether this is a regular break location or a break at function entry.
    /// Check whether a single break point object is triggered.
    pub unsafe fn check_break_point(&self, break_point: DirectHandle<BreakPoint>, is_break_at_entry: bool) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Instrumentation breakpoints are handled separately.
        if break_point.id() == Self::INSTRUMENTATION_ID {
            return false;
        }
        // The condition of another break point at the same location might have
        // disabled the debugger (see below). Don't evaluate any further conditions
        // in that case, debug-evaluate requires an active debugger.
        if self.debug_delegate.is_null() {
            return false;
        }
        if break_point.condition().length() == 0 {
            return true;
        }
        let condition = <DirectHandle<String>>::with_object(break_point.condition(), self.isolate);
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        let maybe_result: MaybeDirectHandle<Object> = if is_break_at_entry {
            DebugEvaluate::with_topmost_arguments(self.isolate, condition)
        } else {
            // Since we call CheckBreakpoint only for deoptimized frame on top of stack,
            // we can use 0 as index of inlined frame.
            let inlined_jsframe_index: i32 = 0;
            let throw_on_side_effect = false;
            DebugEvaluate::local(
                self.isolate,
                self.break_frame_id(),
                inlined_jsframe_index,
                condition,
                throw_on_side_effect,
                0,
            )
        };
        let mut maybe_exception = DirectHandle::<Object, Handle<Object>>::new();
        let mut exception_thrown = true;
        if maybe_result.to_handle_direct_handle_ptr(result.p()) {
            exception_thrown = false;
        } else if self.isolate.has_exception() {
            maybe_exception = direct_handle_tagged::<Object, _, Handle<Object>>(self.isolate.exception(), self.isolate);
            self.isolate.clear_exception();
        }
        check!(self.in_debug_scope(), c"in_debug_scope()");
        // Evaluating the condition might have disabled the debugger (e.g. an
        // embedder that dispatches `debugger.disable` synchronously from within the
        // condition), in which case there is no delegate anymore and the break point
        // has been cleared.
        if self.debug_delegate.is_null() {
            return false;
        }
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        self.debug_delegate.dyn_breakpoint_condition_evaluated(
            Utils::to_local::<NativeContext, _, Context>(self.isolate.native_context()),
            break_point.id(),
            exception_thrown,
            Utils::to_local_object(maybe_exception),
        );
        if !result.is_null() { Object::boolean_value(result.deref_object(), self.isolate) } else { false }
    }

    pub unsafe fn set_breakpoint(
        &self,
        shared: Handle_2<SharedFunctionInfo>,
        break_point: DirectHandle<BreakPoint>,
        source_position: Ptr<i32>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Make sure the function is compiled and has set up the debug info.
        if !self.ensure_break_info(shared) {
            return false;
        }
        self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
        let debug_info =
            Handle_2::with_object(*Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(), self.isolate);
        // Source positions starts with zero.
        rt::dcheck!(0 <= *source_position);
        // Find the break point and change it.
        *source_position.m() = self.find_breakable_position(debug_info, *source_position);
        DebugInfo::set_break_point(self.isolate, DirectHandle::from_handle(debug_info), *source_position, break_point);
        // At least one active break point now.
        // DCHECK_LT(0, debug_info->get_break_point_count(isolate));
        self.clear_break_points(debug_info);
        self.apply_break_points(debug_info);
        true
    }

    pub unsafe fn set_break_point_for_script(
        &self,
        script: Handle_2<Script>,
        condition: DirectHandle<String>,
        source_position: Ptr<i32>,
        id: Ptr<i32>,
    ) -> bool {
        self.m().thread_local.last_breakpoint_id = self.thread_local.last_breakpoint_id.wrapping_add(1);
        *id.m() = self.thread_local.last_breakpoint_id;
        let break_point =
            <DirectHandle<BreakPoint>>::from_handle(self.isolate.factory().new_break_point(*id, condition));
        if matches!(script.type_(), ScriptType::Wasm) {
            return WasmScript::set_break_point(DirectHandle::from_handle(script), source_position, break_point);
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Obtain shared function info for the innermost function containing this
        // position.
        let result = self.find_innermost_containing_function_info(script, *source_position);
        if is_undefined_object(result.deref_object()) {
            return false;
        }
        let mut shared = cast::<SharedFunctionInfo, Object, _, Handle_2<SharedFunctionInfo>>(result);
        if !self.ensure_break_info(shared) {
            return false;
        }
        self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
        // Find the nested shared function info that is closest to the position within
        // the containing function.
        shared = self.find_closest_shared_function_info_from_position(*source_position, script, shared);
        // Set the breakpoint in the function.
        self.set_breakpoint(shared, break_point, source_position)
    }

    /// Find the closest source position for a break point for a given position.
    pub unsafe fn find_breakable_position(&self, debug_info: Handle_2<DebugInfo>, source_position: i32) -> i32 {
        if debug_info.can_break_at_entry() {
            Self::BREAK_AT_ENTRY_POSITION
        } else {
            // DCHECK(debug_info->has_instrumented_bytecode_array());
            rt::object!(it = BreakIterator::construct(debug_info));
            it.skip_to_position(source_position);
            it.position()
        }
    }

    /// Instrument code to break at break points.
    pub unsafe fn apply_break_points(&self, debug_info: Handle_2<DebugInfo>) {
        if debug_info.can_break_at_entry() {
            debug_info.set_break_at_entry();
        } else {
            if !debug_info.has_instrumented_bytecode_array() {
                return;
            }
            let break_points = debug_info.break_points();
            let break_points_len = *Ptr::to(&mut break_points.ulength()).value_move();
            for i in 0..break_points_len {
                if is_undefined_object(break_points.get(i)) {
                    continue;
                }
                let info = cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(break_points.get(i));
                if info.get_break_point_count(self.isolate) == 0 {
                    continue;
                }
                // DCHECK(debug_info->has_instrumented_bytecode_array());
                rt::object!(it = BreakIterator::construct(debug_info));
                it.skip_to_position(info.source_position());
                if it.done() {
                    continue;
                }
                it.set_debug_break();
            }
        }
        debug_info.set_debug_execution_mode(ExecutionMode::Breakpoints);
    }

    /// Clear code from instrumentation.
    pub unsafe fn clear_break_points(&self, debug_info: Handle_2<DebugInfo>) {
        if debug_info.can_break_at_entry() {
            debug_info.clear_break_at_entry();
        } else {
            // If we attempt to clear breakpoints but none exist, simply return. This
            // can happen e.g. CoverageInfos exist but no breakpoints are set.
            if !debug_info.has_instrumented_bytecode_array() || !debug_info.has_break_info() {
                return;
            }
            rt::object!(it = BreakIterator::construct(debug_info));
            while !it.done() {
                it.clear_debug_break();
                it.next();
            }
        }
    }

    pub unsafe fn clear_break_point(&self, break_point: DirectHandle<BreakPoint>) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let it = DebugInfoCollectionIterator::new(self.debug_infos.p());
        while it.has_next() {
            'next: {
                let debug_info = Handle_2::with_object(it.next(), self.isolate);
                if !debug_info.has_break_info() {
                    break 'next;
                }
                let result =
                    DebugInfo::find_break_point_info(self.isolate, DirectHandle::from_handle(debug_info), break_point);
                if is_undefined_object(result.deref_object()) {
                    break 'next;
                }
                if DebugInfo::clear_break_point(self.isolate, DirectHandle::from_handle(debug_info), break_point) {
                    self.clear_break_points(debug_info);
                    if debug_info.get_break_point_count(self.isolate) == 0 {
                        debug_info.clear_break_info(self.isolate);
                        if debug_info.is_empty() {
                            it.delete_next();
                        }
                    } else {
                        self.apply_break_points(debug_info);
                    }
                    return;
                }
            }
            it.advance();
        }
    }

    pub unsafe fn get_function_debugging_id(&self, function: DirectHandle<JSFunction>) -> i32 {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), self.isolate);
        let debug_info = <DirectHandle<DebugInfo>>::from_handle(self.get_or_create_debug_info(shared));
        let mut id = debug_info.debugging_id();
        if id == DebugInfo::NO_DEBUGGING_ID {
            id = self.isolate.heap_mut().next_debugging_id();
            debug_info.set_debugging_id(id);
        }
        id
    }

    pub unsafe fn set_breakpoint_for_function(
        &self,
        shared: Handle_2<SharedFunctionInfo>,
        condition: DirectHandle<String>,
        id: Ptr<i32>,
        kind: BreakPointKind,
    ) -> bool {
        if matches!(kind, BreakPointKind::Instrumentation) {
            *id.m() = Self::INSTRUMENTATION_ID;
        } else {
            self.m().thread_local.last_breakpoint_id = self.thread_local.last_breakpoint_id.wrapping_add(1);
            *id.m() = self.thread_local.last_breakpoint_id;
        }
        let breakpoint =
            <DirectHandle<BreakPoint>>::from_handle(self.isolate.factory().new_break_point(*id, condition));
        let mut source_position: i32 = 0;
        if shared.has_wasm_exported_function_data(IsolateForSandbox::from_isolate(self.isolate)) {
            let function_data = shared.wasm_exported_function_data();
            let func_index = function_data.function_index();
            // TODO(42204563): Avoid crashing if the instance object is not available.
            check!(
                function_data.instance_data().has_instance_object(),
                c"function_data->instance_data()->has_instance_object()"
            );
            let module_obj = function_data.instance_data().instance_object().module_object();
            let script = <DirectHandle<Script>>::with_object(module_obj.script(), self.isolate);
            return WasmScript::set_break_point_on_first_breakable_for_function(script, func_index, breakpoint);
        }
        self.set_breakpoint(shared, breakpoint, source_position.p())
    }

    pub unsafe fn remove_breakpoint(&self, id: i32) {
        let breakpoint =
            <DirectHandle<BreakPoint>>::from_handle(self.isolate.factory().new_break_point(
                id,
                DirectHandle::from_handle_internalized_string(self.isolate.factory().empty_string()),
            ));
        self.clear_break_point(breakpoint);
    }

    pub unsafe fn set_instrumentation_breakpoint_for_wasm_script(&self, script: DirectHandle<Script>, id: Ptr<i32>) {
        // DCHECK_EQ(Script::Type::Wasm, script->type());
        *id.m() = Self::INSTRUMENTATION_ID;
        let break_point = <DirectHandle<BreakPoint>>::from_handle(self.isolate.factory().new_break_point(
            *id,
            DirectHandle::from_handle_internalized_string(self.isolate.factory().empty_string()),
        ));
        WasmScript::set_instrumentation_breakpoint(script, break_point);
    }

    pub unsafe fn remove_breakpoint_for_wasm_script(&self, script: DirectHandle<Script>, id: i32) {
        if matches!(script.type_(), ScriptType::Wasm) {
            WasmScript::clear_break_point_by_id(script, id);
        }
    }

    pub unsafe fn record_wasm_script_with_breakpoints(&self, script: DirectHandle<Script>) {
        if self.wasm_scripts_with_break_points.base.is_null() {
            let new_list = self.isolate.factory().new_weak_array_list(4, AllocationType::Young);
            self.m().wasm_scripts_with_break_points = self.isolate.global_handles().create(new_list.deref());
        }
        let wasm_scripts_len = *Ptr::to(&mut self.wasm_scripts_with_break_points.length()).value_move();
        rt::dcheck!(wasm_scripts_len <= MAX_INT as u32);
        let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
        while idx >= 0 {
            let mut wasm_script = TaggedHeapObject::new();
            if self.wasm_scripts_with_break_points.get(idx as u32).get_heap_object_with_result_weak(wasm_script.p())
                && wasm_script.base.eq(script.deref().base.base)
            {
                return;
            }
            idx -= 1;
        }
        let new_list = WeakArrayList::append(
            self.isolate,
            DirectHandle::from_handle(self.wasm_scripts_with_break_points),
            MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle_script(script)),
            AllocationType::Young,
        );
        if new_list.deref().base.base.ne(self.wasm_scripts_with_break_points.deref().base.base) {
            GlobalHandles::destroy_with_location(self.wasm_scripts_with_break_points.base.location());
            self.m().wasm_scripts_with_break_points = self.isolate.global_handles().create(new_list.deref());
        }
    }

    /// Clear all code from instrumentation.
    /// Clear out all the debug break code.
    pub unsafe fn clear_all_break_points(&self) {
        self.clear_all_debug_infos(Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut Handle_2<DebugInfo>>>(rt::function!(
                move |info: *mut Handle_2<DebugInfo>| {
                    let info = *info;
                    self.clear_break_points(info);
                    info.clear_break_info(self.isolate);
                }
            ))
            .0,
        ));
        // Clear all wasm breakpoints.
        if !self.wasm_scripts_with_break_points.base.is_null() {
            let wasm_scripts_len = *Ptr::to(&mut self.wasm_scripts_with_break_points.length()).value_move();
            rt::dcheck!(wasm_scripts_len <= MAX_INT as u32);
            let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
            while idx >= 0 {
                let mut raw_wasm_script = TaggedHeapObject::new();
                if self
                    .wasm_scripts_with_break_points
                    .get(idx as u32)
                    .get_heap_object_with_result_weak(raw_wasm_script.p())
                {
                    let wasm_script = cast::<Script, HeapObject, _, Tagged<Script>>(raw_wasm_script);
                    WasmScript::clear_all_breakpoints(wasm_script);
                    Ptr::to(&mut rt::scoped(wasm_script.wasm_native_module()).0)
                        .arrow_mut()
                        .get_debug_info()
                        .remove_isolate(self.isolate);
                }
                idx -= 1;
            }
            self.m().wasm_scripts_with_break_points = Handle_2::<WeakArrayList>::new();
        }
    }

    /// Instrument a function with one-shots. Blackboxed functions are ignored.
    pub unsafe fn flood_with_one_shot(&self, shared: Handle_2<SharedFunctionInfo>, returns_only: bool) {
        if self.is_blackboxed(DirectHandle::from_handle(shared)) {
            return;
        }
        self.flood_with_one_shot_including_blackboxed(shared, returns_only);
    }

    /// Same as {flood_with_one_shot}, but also instruments blackboxed functions.
    pub unsafe fn flood_with_one_shot_including_blackboxed(
        &self,
        shared: Handle_2<SharedFunctionInfo>,
        returns_only: bool,
    ) {
        // Make sure the function is compiled and has set up the debug info.
        if !self.ensure_break_info(shared) {
            return;
        }
        self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
        let debug_info =
            Handle_2::with_object(*Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(), self.isolate);
        // Flood the function with break points.
        // DCHECK(debug_info->has_instrumented_bytecode_array());
        rt::object!(it = BreakIterator::construct(debug_info));
        while !it.done() {
            'next: {
                if returns_only && !it.get_break_location().is_return_or_suspend() {
                    break 'next;
                }
                it.set_debug_break();
            }
            it.next();
        }
    }

    pub unsafe fn change_break_on_exception(&self, type_: ExceptionBreakType, enable: bool) {
        if matches!(type_, ExceptionBreakType::BreakUncaughtException) {
            self.m().break_on_uncaught_exception = enable;
        } else {
            self.m().break_on_caught_exception = enable;
        }
    }

    pub unsafe fn is_break_on_exception(&self, type_: ExceptionBreakType) -> bool {
        if matches!(type_, ExceptionBreakType::BreakUncaughtException) {
            self.break_on_uncaught_exception
        } else {
            self.break_on_caught_exception
        }
    }

    /// Find breakpoints from the debug info and the break location and check
    /// whether they are hit. Return an empty handle if not, or a FixedArray with
    /// hit BreakPoint objects. has_break_points is set to true if position has
    /// any non-instrumentation breakpoint.
    pub unsafe fn get_hit_break_points(
        &self,
        debug_info: DirectHandle<DebugInfo>,
        position: i32,
        has_break_points: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        let break_points = debug_info.get_break_points(self.isolate, position);
        let is_break_at_entry = debug_info.break_at_entry();
        rt::dcheck!(!is_undefined_object(break_points.deref_object()));
        if !is_fixed_array(break_points.deref_object()) {
            let break_point = cast::<BreakPoint, Object, _, DirectHandle<BreakPoint>>(break_points);
            *has_break_points.m() = break_point.id() != Self::INSTRUMENTATION_ID;
            if !self.check_break_point(break_point, is_break_at_entry) {
                return MaybeHandle::new();
            }
            let break_points_hit =
                self.isolate.factory().new_fixed_array(1, AllocationType::Young, AllocationHint::new());
            break_points_hit.set_value(0, break_points.deref_object(), DEFAULT_MODE);
            return MaybeHandle::from_handle(break_points_hit);
        }
        let array = <DirectHandle<FixedArray>>::with_object(
            cast::<FixedArray, Object, _, Tagged<FixedArray>>(break_points.deref_object()),
            self.isolate,
        );
        let num_objects = *Ptr::to(&mut array.ulength()).value_move();
        let break_points_hit =
            self.isolate.factory().new_fixed_array(num_objects, AllocationType::Young, AllocationHint::new());
        let mut break_points_hit_count: u32 = 0;
        *has_break_points.m() = false;
        for i in 0..num_objects {
            let break_point =
                cast::<BreakPoint, Object, _, DirectHandle<BreakPoint>>(direct_handle_tagged::<
                    Object,
                    _,
                    Handle<Object>,
                >(array.get(i), self.isolate));
            *has_break_points.m() |= break_point.id() != Self::INSTRUMENTATION_ID;
            if self.check_break_point(break_point, is_break_at_entry) {
                break_points_hit.set_value(
                    break_points_hit_count,
                    TaggedObject::from_tagged_impl(break_point.deref().base.base),
                    DEFAULT_MODE,
                );
                break_points_hit_count = break_points_hit_count.wrapping_add(1);
            }
        }
        if break_points_hit_count == 0 {
            return MaybeHandle::new();
        }
        break_points_hit.right_trim(self.isolate, break_points_hit_count);
        MaybeHandle::from_handle(break_points_hit)
    }

    pub unsafe fn set_break_on_next_function_call(&self) {
        // This method forces V8 to break on next function call regardless current
        // last_step_action. If any break happens between set_break_on_next_function_call
        // and clear_break_on_next_function_call, we will clear this flag and stepping. If
        // break does not happen, e.g. all called functions are blackboxed or no
        // function is called, then we will clear this flag and let stepping continue
        // its normal business.
        self.m().thread_local.break_on_next_function_call = true;
        self.update_hook_on_function_call();
    }

    pub unsafe fn clear_break_on_next_function_call(&self) {
        self.m().thread_local.break_on_next_function_call = false;
        self.update_hook_on_function_call();
    }

    pub unsafe fn prepare_step_in(&self, function: DirectHandle<JSFunction>) {
        let step_in = self.last_step_action() as i32 >= StepAction::StepInto as i32
            || self.break_on_next_function_call()
            || self.scheduled_break_on_function_call();
        check!(step_in || self.step_over_enters_functions(), c"step_in || step_over_enters_functions()");
        if self.ignore_events() {
            return;
        }
        if self.in_debug_scope() {
            return;
        }
        if self.break_disabled() {
            return;
        }
        let shared = Handle_2::with_object(function.shared(), self.isolate);
        if self.is_blackboxed(DirectHandle::from_handle(shared)) {
            return;
        }
        if !step_in && !self.should_enter_function(DirectHandle::from_handle(shared)) {
            return;
        }
        if function.deref().base.base.eq(self.thread_local.ignore_step_into_function.base) {
            return;
        }
        self.thread_local.ignore_step_into_function.assign(Smi::zero().base);
        self.flood_with_one_shot(shared, false);
    }

    pub unsafe fn prepare_step_in_suspended_generator(&self) {
        check!(self.has_suspended_generator(), c"has_suspended_generator()");
        if self.ignore_events() {
            return;
        }
        if self.in_debug_scope() {
            return;
        }
        if self.break_disabled() {
            return;
        }
        self.m().thread_local.last_step_action = StepAction::StepInto;
        self.update_hook_on_function_call();
        let function = <DirectHandle<JSFunction>>::with_object(
            cast::<JSGeneratorObject, Object, _, Tagged<JSGeneratorObject>>(self.thread_local.suspended_generator)
                .function(),
            self.isolate,
        );
        self.flood_with_one_shot(handle(function.shared(), self.isolate), false);
        self.clear_suspended_generator();
    }

    pub unsafe fn prepare_step_on_throw(&self) {
        if matches!(self.last_step_action(), StepAction::StepNone) {
            return;
        }
        if self.ignore_events() {
            return;
        }
        if self.in_debug_scope() {
            return;
        }
        if self.break_disabled() {
            return;
        }
        self.clear_one_shot();
        let mut current_frame_count = self.current_frame_count();
        // Iterate through the stack looking for handlers.
        // To keep current_frame_count consistent with current_frame_count() and
        // target_frame_count, iterate with DebuggableStackFrameIterator and
        // decrement by it.frame_function_count() for every frame visited (including
        // Wasm frames, which cannot contain JS catch handlers).
        rt::local!(it = DebuggableStackFrameIterator::construct(self.isolate));
        while !it.done() {
            if it.is_javascript() {
                let frame = it.javascript_frame();
                if frame.dyn_lookup_exception_handler_in_table(Ptr::null(), Ptr::null()) > 0 {
                    break;
                }
            }
            current_frame_count = current_frame_count.wrapping_sub(it.frame_function_count());
            it.advance();
        }
        // No handler found. Nothing to instrument.
        if it.done() {
            return;
        }
        let mut found_handler = false;
        // Iterate frames, including inlined frames. First, find the handler frame.
        // Then skip to the frame we want to break in, then instrument for stepping.
        while !it.done() {
            'next: {
                if !it.is_javascript() {
                    current_frame_count = current_frame_count.wrapping_sub(it.frame_function_count());
                    break 'next;
                }
                let frame = it.javascript_frame();
                if matches!(self.last_step_action(), StepAction::StepInto) || self.step_over_enters_functions() {
                    // Deoptimize frame to ensure calls are checked for step-in.
                    Deoptimizer::deoptimize_function(
                        frame.function(),
                        LazyDeoptimizeReason::Debugger,
                        frame.lookup_code(),
                    );
                }
                rt::local!(summaries, FrameSummaries);
                frame.dyn_summarize(summaries, AllowAllocation::new(true));
                let _summaries = rt::guard(summaries);
                let mut i = summaries.size() as usize;
                while i != 0 {
                    'next2: {
                        let summary = summaries.frames.index_mut(i - 1);
                        if !found_handler {
                            // We have yet to find the handler. If the frame inlines multiple
                            // functions, we have to check each one for the handler.
                            // If it only contains one function, we already found the handler.
                            if summaries.size() > 1 {
                                if !summary.is_java_script() {
                                    break 'next2;
                                }
                                let code =
                                    <DirectHandle<AbstractCode>>::from_handle(summary.as_java_script().abstract_code());
                                if matches!(code.kind(), CodeKind::BUILTIN) {
                                    break 'next2;
                                }
                                let _cmp = matches!(code.kind(), CodeKind::INTERPRETED_FUNCTION);
                                rt::check!(_cmp, v8_fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
                                rt::local!(
                                    table = HandlerTable::construct_from_bytecode_array(code.get_bytecode_array())
                                );
                                let code_offset = summary.code_offset();
                                found_handler =
                                    table.lookup_handler_index_for_range(code_offset) != HandlerTable::NO_HANDLER_FOUND;
                            } else {
                                found_handler = true;
                            }
                        }
                        if found_handler {
                            // We found the handler. If we are stepping next or out, we need to
                            // iterate until we found the suitable target frame to break in.
                            if (matches!(self.last_step_action(), StepAction::StepOver)
                                || matches!(self.last_step_action(), StepAction::StepOut))
                                && current_frame_count > self.thread_local.target_frame_count
                            {
                                break 'next2;
                            }
                            if !summary.is_java_script() {
                                break 'next2;
                            }
                            let info =
                                Handle_2::with_object(summary.as_java_script().function().shared(), self.isolate);
                            if !info.is_subject_to_debugging() {
                                break 'next2;
                            }
                            if self.is_blackboxed(DirectHandle::from_handle(info)) {
                                break 'next2;
                            }
                            self.flood_with_one_shot(info, false);
                            return;
                        }
                    }
                    i -= 1;
                    current_frame_count = current_frame_count.wrapping_sub(1);
                }
            }
            it.advance();
        }
    }

    /// Stepping handling.
    pub unsafe fn prepare_step(&self, mut step_action: StepAction) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        rt::dcheck!(self.in_debug_scope());
        // Get the frame where the execution has stopped and skip the debug frame if
        // any. The debug frame will only be present if execution was stopped due to
        // hitting a break point. In other situations (e.g. unhandled exception) the
        // debug frame is not present.
        let frame_id = self.break_frame_id();
        // If there is no JavaScript stack don't do anything.
        if frame_id == NO_ID {
            return;
        }
        self.m().thread_local.last_step_action = step_action;
        rt::local!(frames_it = DebuggableStackFrameIterator::construct_with_id(self.isolate, frame_id));
        let frame = frames_it.frame();
        let mut location = BreakLocation::invalid();
        let mut shared = Handle_2::<SharedFunctionInfo>::new();
        let mut current_frame_count = self.current_frame_count();
        if frame.is_javascript() {
            // DCHECK(is_js_function(js_frame->function()));
            // Get the debug info (create it if it does not exist).
            let summary: JavaScriptFrameSummary = {
                rt::object!(t = FrameSummary::get_innermost(frame));
                *t.as_java_script()
            };
            let function = <DirectHandle<JSFunction>>::from_handle(summary.function());
            shared = Handle_2::with_object(function.shared(), self.isolate);
            if !self.ensure_break_info(shared) {
                return;
            }
            self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
            // prepare_function_for_debug_execution can invalidate Baseline frames
            let js_frame = JavaScriptFrame::cast(frames_it.reframe().cast());
            let debug_info = Handle_2::with_object(
                *Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(),
                self.isolate,
            );
            location = BreakLocation::from_frame(debug_info, js_frame);
            // Any step at a return is a step-out, and a step-out at a suspend behaves
            // like a return.
            if location.is_return() || (location.is_suspend() && matches!(step_action, StepAction::StepOut)) {
                // On StepOut we'll ignore our further calls to current function in
                // prepare_step_in callback.
                if matches!(self.last_step_action(), StepAction::StepOut) {
                    self.thread_local.ignore_step_into_function.assign(function.deref().base.base);
                }
                step_action = StepAction::StepOut;
                if !self.step_over_enters_functions() {
                    self.m().thread_local.last_step_action = StepAction::StepInto;
                }
            }
            // We need to schedule DebugOnFunction call callback
            self.update_hook_on_function_call();
            // A step-next in blackboxed function is a step-out.
            if matches!(step_action, StepAction::StepOver) && self.is_blackboxed(DirectHandle::from_handle(shared)) {
                step_action = StepAction::StepOut;
            }
            self.m().thread_local.last_statement_position = summary.source_statement_position();
            self.m().thread_local.last_bytecode_offset = summary.code_offset();
            self.m().thread_local.last_frame_count = current_frame_count;
            // No longer perform the current async step.
            self.clear_suspended_generator();
        } else if frame.is_wasm() && !matches!(step_action, StepAction::StepOut) {
            // Handle stepping in wasm.
            let wasm_frame = WasmFrame::cast(frame.cast());
            let native_module = wasm_frame.native_module();
            let debug_info = native_module.get_debug_info();
            if debug_info.prepare_step(wasm_frame) {
                self.update_hook_on_function_call();
                return;
            }
            // If the wasm code is not debuggable or will return after this step
            // (indicated by {prepare_step} returning false), then step out of that frame
            // instead.
            step_action = StepAction::StepOut;
            self.update_hook_on_function_call();
        }
        match step_action {
            StepAction::StepNone => {
                unreachable!();
            }
            StepAction::StepOut => {
                // Clear last position info. For stepping out it does not matter.
                self.m().thread_local.last_statement_position = NO_SOURCE_POSITION;
                self.m().thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
                self.m().thread_local.last_frame_count = -1;
                if !shared.base.is_null() {
                    if !location.is_return_or_suspend() && !self.is_blackboxed(DirectHandle::from_handle(shared)) {
                        // At not return position we flood return positions with one shots and
                        // will repeat StepOut automatically at next break.
                        self.m().thread_local.target_frame_count = current_frame_count;
                        self.m().thread_local.fast_forward_to_return = true;
                        self.flood_with_one_shot(shared, true);
                        return;
                    }
                    if is_async_function(shared.kind()) {
                        // Stepping out of an async function whose implicit promise is awaited
                        // by some other async function, should resume the latter. The return
                        // value here is either a JSPromise or a JSGeneratorObject (for the
                        // initial yield of async generators).
                        // It's possible to change the return value to something else though
                        // via the Chrome DevTools Protocol, so double-check first.
                        if is_js_receiver(self.thread_local.return_value) {
                            let return_value = <DirectHandle<JSReceiver>>::with_object(
                                cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.thread_local.return_value),
                                self.isolate,
                            );
                            let awaited_by_holder = DirectHandle::<Object, Handle<Object>>::from_handle(
                                JSReceiver::get_data_property_isolate(
                                    self.isolate,
                                    return_value,
                                    DirectHandle::from_handle_symbol(
                                        self.isolate.factory().promise_awaited_by_symbol(),
                                    ),
                                    AllowAllocation::new(true),
                                ),
                            );
                            if is_weak_fixed_array(awaited_by_holder.deref_object()) {
                                let weak_fixed_array =
                                    cast::<WeakFixedArray, Object, _, DirectHandle<WeakFixedArray>>(awaited_by_holder);
                                if *Ptr::to(&mut weak_fixed_array.ulength()).value_move() == 1
                                    && weak_fixed_array.get(0).is_weak_weak()
                                {
                                    let awaited_by = <DirectHandle<HeapObject>>::with_object_heap_object(weak_fixed_array.get(0).get_heap_object_assume_weak_with_isolate::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(self.isolate), self.isolate);
                                    if is_js_generator_object_heap_object(awaited_by.deref_heap_object()) {
                                        rt::dcheck!(!self.has_suspended_generator());
                                        self.thread_local
                                            .suspended_generator
                                            .assign(awaited_by.deref_heap_object().base);
                                        self.clear_stepping();
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
                // Skip the current frame, find the first frame we want to step out to
                // and deoptimize every frame along the way.
                let mut in_current_frame = true;
                while !frames_it.done() {
                    'next: {
                        if frames_it.frame().is_wasm() {
                            if in_current_frame {
                                in_current_frame = false;
                                break 'next;
                            }
                            // Handle stepping out into Wasm.
                            let wasm_frame = WasmFrame::cast(frames_it.frame().cast());
                            let native_module = wasm_frame.native_module();
                            let debug_info = native_module.get_debug_info();
                            if debug_info.is_frame_blackboxed(wasm_frame) {
                                break 'next;
                            }
                            debug_info.prepare_step_out_to(wasm_frame);
                            return;
                        }
                        let js_frame = JavaScriptFrame::cast(frames_it.frame().cast());
                        if matches!(self.last_step_action(), StepAction::StepInto) || self.step_over_enters_functions()
                        {
                            // Deoptimize frame to ensure calls are checked for step-in.
                            Deoptimizer::deoptimize_function(
                                js_frame.function(),
                                LazyDeoptimizeReason::Debugger,
                                js_frame.lookup_code(),
                            );
                        }
                        let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                        rt::scoped!(VectorSharedFunctionInfoHandle, infos = VectorSharedFunctionInfoHandle::new());
                        js_frame.get_functions_handle(infos.p());
                        while !infos.empty() {
                            'next2: {
                                let info = *infos.back_mut();
                                infos.pop_back();
                                if in_current_frame {
                                    // We want to step out, so skip the current frame.
                                    in_current_frame = false;
                                    break 'next2;
                                }
                                if self.is_blackboxed(DirectHandle::from_handle(info)) {
                                    break 'next2;
                                }
                                self.flood_with_one_shot(info, false);
                                self.m().thread_local.target_frame_count = current_frame_count;
                                return;
                            }
                            current_frame_count = current_frame_count.wrapping_sub(1);
                        }
                    }
                    frames_it.advance();
                }
            }
            StepAction::StepOver | StepAction::StepInto => {
                if step_action == StepAction::StepOver {
                    self.m().thread_local.target_frame_count = current_frame_count;
                }
                self.flood_with_one_shot(shared, false);
            }
        }
    }

    /// Simple function for returning the source positions for active break points.
    pub unsafe fn get_source_break_locations(
        isolate: Ptr<Isolate>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object, Handle<Object>> {
        if !shared.has_break_info(isolate) {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        let debug_info = <DirectHandle<DebugInfo>>::with_object(
            *Ptr::to(&mut isolate.debug().try_get_debug_info(shared.deref())).value_move(),
            isolate,
        );
        if debug_info.get_break_point_count(isolate) == 0 {
            return DirectHandle::from_handle_undefined(isolate.factory().undefined_value());
        }
        let locations = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            debug_info.get_break_point_count(isolate),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut count: u32 = 0;
        let break_points_len = *Ptr::to(&mut debug_info.break_points().ulength()).value_move();
        for i in 0..break_points_len {
            if !is_undefined_object(debug_info.break_points().get(i)) {
                let break_point_info =
                    cast::<BreakPointInfo, Object, _, Tagged<BreakPointInfo>>(debug_info.break_points().get(i));
                let break_points = break_point_info.get_break_point_count(isolate);
                if break_points == 0 {
                    continue;
                }
                for _ in 0..break_points {
                    locations.set(count, Smi::from_int(break_point_info.source_position()));
                    count = count.wrapping_add(1);
                }
            }
        }
        DirectHandle::from_direct_handle_fixed_array(locations)
    }

    pub unsafe fn clear_stepping(&self) {
        // Clear the various stepping setup.
        self.clear_one_shot();
        self.clear_muted_location();
        self.m().thread_local.last_step_action = StepAction::StepNone;
        self.m().thread_local.last_statement_position = NO_SOURCE_POSITION;
        self.m().thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
        self.thread_local.ignore_step_into_function.assign(Smi::zero().base);
        self.m().thread_local.fast_forward_to_return = false;
        self.m().thread_local.last_frame_count = -1;
        self.m().thread_local.target_frame_count = -1;
        self.m().thread_local.break_on_next_function_call = false;
        self.m().thread_local.scheduled_break_on_next_function_call = BreakReasons::new();
        self.clear_restart_frame();
        self.update_hook_on_function_call();
    }

    /// Clear all one-shot instrumentations, but restore break points.
    /// Clears all the one-shot break points that are currently set. Normally this
    /// function is called each time a break point is hit as one shot break points
    /// are used to support stepping.
    pub unsafe fn clear_one_shot(&self) {
        // The current implementation just runs through all the breakpoints. When the
        // last break point for a function is removed that function is automatically
        // removed from the list.
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let it = DebugInfoCollectionIterator::new(self.debug_infos.p());
        while it.has_next() {
            let debug_info = Handle_2::with_object(it.next(), self.isolate);
            self.clear_break_points(debug_info);
            self.apply_break_points(debug_info);
            it.advance();
        }
    }

    /// Clear information pertaining to break location muting.
    pub unsafe fn clear_muted_location(&self) {
        self.thread_local.muted_function.assign(Smi::zero().base);
        self.m().thread_local.muted_position = -1;
    }

    /// Mute additional pauses from this JavaScript location.
    pub unsafe fn set_muted_location(&self, function: DirectHandle<SharedFunctionInfo>, location: Ptr<BreakLocation>) {
        self.thread_local.muted_function.assign(function.deref().base.base);
        self.m().thread_local.muted_position = location.position();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardBaselineCodeVisitor {
    pub base: ThreadVisitor,
    pub shared: Tagged<SharedFunctionInfo>,
}

rt::derives!(DiscardBaselineCodeVisitor, base: ThreadVisitor);

impl DiscardBaselineCodeVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ThreadVisitor::destroy(self); }

    #[inline]
    pub unsafe fn with_shared(shared: Tagged<SharedFunctionInfo>) -> Self {
        let mut this = Self { base: ThreadVisitor::new(), shared };
        this.vptr = Ptr::new(rt::table!(DISCARD_BASELINE_CODE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadVisitor::new(), shared: Tagged::new() };
        this.vptr = Ptr::new(rt::table!(DISCARD_BASELINE_CODE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_thread(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        let deopt_all = self.shared.base.base.eq(<Tagged<SharedFunctionInfo>>::new().base.base);
        rt::local!(it = JavaScriptStackFrameIterator::construct_with_top(isolate, top));
        while !it.done() {
            'next: {
                if !deopt_all && it.frame().function().shared().base.base.ne(self.shared.base.base) {
                    break 'next;
                }
                if it.frame().type_() != StackFrame::BASELINE && it.frame().type_() != StackFrame::INTERPRETED {
                    break 'next;
                }
                let code = it.frame().lookup_code();
                // We need to check CodeKind rather than StackFrame type here since
                // previous iterations might already patched this baseline code,
                // but we need to update remaining baseline stack frames as well.
                if matches!(code.kind(), CodeKind::BASELINE) {
                    let frame = UnoptimizedJSFrame::cast_mut(it.frame().cast());
                    if V8_FLAGS.trace_baseline.to_value() {
                        printf(c"[Sparkplug] discarding on-stack ".p(), rt::va!());
                        short_print(code.base.base, *stdout.p());
                        printf(c"\n".p(), rt::va!());
                    }
                    let bytecode_offset =
                        code.get_bytecode_offset_for_baseline_pc(frame.pc(), frame.get_bytecode_array());
                    let pc_addr = frame.pc_address();
                    let advance: usize = if bytecode_offset == FUNCTION_ENTRY_BYTECODE_OFFSET {
                        isolate.builtins().code_handle(builtin::BaselineOutOfLinePrologueDeopt).instruction_start()
                    } else {
                        isolate.builtins().code_handle(builtin::InterpreterEnterAtNextBytecode).instruction_start()
                    };
                    if FlagValues::CET_COMPATIBLE.to_value() {
                        frame
                            .lookup_code()
                            .set_marked_for_deoptimization_isolate(isolate, LazyDeoptimizeReason::Debugger);
                        Deoptimizer::patch_to_jump(*pc_addr, advance);
                    } else {
                        PointerAuthentication::replace_pc(pc_addr, advance, SYSTEM_POINTER_SIZE);
                    }
                    InterpretedFrame::cast_mut(it.reframe().cast()).patch_bytecode_offset(bytecode_offset);
                }
            }
            it.advance();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardBaselineCodeVisitorVtable {
    pub visit_thread: unsafe fn(*mut DiscardBaselineCodeVisitor, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut DiscardBaselineCodeVisitor),
    pub delete: unsafe fn(*mut DiscardBaselineCodeVisitor),
}

pub static DISCARD_BASELINE_CODE_VISITOR_VTABLE: rt::Const<(rt::VTable<DiscardBaselineCodeVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiscardBaselineCodeVisitorVtable {
            visit_thread: |p0, p1, p2| unsafe { (*p0).visit_thread(Ptr::new(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl Debug {
    pub unsafe fn discard_baseline_code(&self, shared: Tagged<SharedFunctionInfo>) {
        // DCHECK(shared->has_baseline_code());
        if V8_FLAGS.trace_baseline.to_value() {
            printf(c"[Sparkplug] discarding baseline code for ".p(), rt::va!());
            short_print(shared.base.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::with_shared(shared);
        visitor.visit_thread(self.isolate, self.isolate.thread_local_top_mut());
        self.isolate.thread_manager().iterate_archived_threads(visitor.p().cast());
        // TODO(v8:11429): Avoid this heap walk somehow.
        rt::object!(
            iterator = HeapObjectIterator::construct(self.isolate.heap_mut(), HeapObjectsFiltering::NoFiltering)
        );
        let trampoline = self.isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline);
        shared.flush_baseline_code();
        let mut obj = iterator.next();
        while !obj.is_null() {
            if is_js_function_heap_object(obj) {
                let fun = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj);
                if fun.shared().base.base.eq(shared.base.base)
                    && fun.active_tier_is_baseline(IsolateForSandbox::from_isolate(self.isolate))
                {
                    fun.update_code(self.isolate, trampoline.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            }
            obj = iterator.next();
        }
    }

    pub unsafe fn discard_all_baseline_code(&self) {
        if V8_FLAGS.trace_baseline.to_value() {
            printf(c"[Sparkplug] discarding all baseline code\n".p(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::new();
        visitor.visit_thread(self.isolate, self.isolate.thread_local_top_mut());
        rt::object!(
            iterator = HeapObjectIterator::construct(self.isolate.heap_mut(), HeapObjectsFiltering::NoFiltering)
        );
        let trampoline = self.isolate.builtins().code_handle(builtin::InterpreterEntryTrampoline);
        self.isolate.thread_manager().iterate_archived_threads(visitor.p().cast());
        let mut obj = iterator.next();
        while !obj.is_null() {
            if is_js_function_heap_object(obj) {
                let fun = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj);
                if fun.active_tier_is_baseline(IsolateForSandbox::from_isolate(self.isolate)) {
                    fun.update_code(self.isolate, trampoline.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            } else if is_shared_function_info_heap_object(obj) {
                let shared = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(obj);
                if shared.has_baseline_code() {
                    shared.flush_baseline_code();
                }
            }
            obj = iterator.next();
        }
    }

    pub unsafe fn deoptimize_function(&self, shared: DirectHandle<SharedFunctionInfo>) {
        if shared.has_baseline_code() {
            self.discard_baseline_code(shared.deref());
        }
        Deoptimizer::deoptimize_all_optimized_code_with_function(self.isolate, shared);
    }

    pub unsafe fn prepare_function_for_debug_execution(&self, shared: DirectHandle<SharedFunctionInfo>) {
        // To prepare bytecode for debugging, we already need to have the debug
        // info (containing the debug copy) upfront, but since we do not recompile,
        // preparing for break points cannot fail.
        // DCHECK(shared->is_compiled());
        let debug_info = <DirectHandle<DebugInfo>>::with_object(
            *Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(),
            self.isolate,
        );
        let flags = debug_info.flags(RELAXED_LOAD);
        let needs_deopt_for_break_info = debug_info.has_break_info() && !flags.deoptimized_for_break_info();
        if flags.prepared_for_debug_execution() && !needs_deopt_for_break_info {
            return;
        }
        // Ensure all optimized code (and inlined callers) are deoptimized. We only
        // mark deoptimized_for_break_info when has_break_info() is true so that an
        // earlier side-effect check does not prevent subsequent deoptimization when
        // break info is added later.
        if !flags.deoptimized_for_break_info() {
            if debug_info.can_break_at_entry() {
                // Deopt everything in case the function is inlined anywhere.
                Deoptimizer::deoptimize_all(self.isolate);
                self.discard_all_baseline_code();
            } else {
                self.deoptimize_function(shared);
            }
            if debug_info.has_break_info() {
                debug_info
                    .set_flags(debug_info.flags(RELAXED_LOAD).with_deoptimized_for_break_info(true), RELAXED_STORE);
            }
        }
        if flags.prepared_for_debug_execution() {
            return;
        }
        if shared.has_bytecode_array() {
            // DCHECK(!shared->has_baseline_code());
            SharedFunctionInfo::install_debug_bytecode(shared, self.isolate);
        }
        if debug_info.can_break_at_entry() {
            self.install_debug_break_trampoline();
        } else {
            // Update PCs on the stack to point to recompiled code.
            rt::local!(
                redirect_visitor = RedirectActiveFunctions::construct(
                    self.isolate,
                    shared.deref(),
                    RedirectActiveFunctionsMode::UseDebugBytecode
                )
            );
            redirect_visitor.visit_thread(self.isolate, self.isolate.thread_local_top_mut());
            self.isolate.thread_manager().iterate_archived_threads(redirect_visitor.cast());
        }
        debug_info.set_flags(debug_info.flags(RELAXED_LOAD).with_prepared_for_debug_execution(true), RELAXED_STORE);
    }
}

pub unsafe fn is_js_function_and_needs_trampoline(isolate: Ptr<Isolate>, maybe_function: TaggedObject) -> bool {
    if !is_js_function(maybe_function) {
        return false;
    }
    let debug_info =
        isolate.debug().try_get_debug_info(cast::<JSFunction, Object, _, Tagged<JSFunction>>(maybe_function).shared());
    debug_info.base.base.base.base.base.has_value() && debug_info.value_mut().can_break_at_entry()
}

impl Debug {
    pub unsafe fn install_debug_break_trampoline(&self) {
        // Check the list of debug infos whether the debug break trampoline needs to
        // be installed. If that's the case, iterate the heap for functions to rewire
        // to the trampoline.
        // If there is a breakpoint at function entry, we need to install trampoline.
        let mut needs_to_use_trampoline = false;
        // If there we break at entry to an api callback, we need to clear ICs.
        let mut needs_to_clear_ic = false;
        let it = DebugInfoCollectionIterator::new(self.debug_infos.p());
        while it.has_next() {
            let debug_info = it.next();
            if debug_info.can_break_at_entry() {
                needs_to_use_trampoline = true;
                if debug_info.shared().is_api_function() {
                    needs_to_clear_ic = true;
                    break;
                }
            }
            it.advance();
        }
        if !needs_to_use_trampoline {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let trampoline =
            <DirectHandle<Code>>::from_handle(self.isolate.builtins().code_handle(builtin::DebugBreakTrampoline));
        rt::scoped!(VectorJSFunctionHandle, needs_compile = VectorJSFunctionHandle::new());
        rt::scoped!(VectorAccessorPairHandle, needs_instantiate = VectorAccessorPairHandle::new());
        {
            // Deduplicate {needs_instantiate} by recording all collected AccessorPairs.
            rt::object!(recorded = SetAccessorPair::construct());
            rt::object!(
                iterator = HeapObjectIterator::construct(self.isolate.heap_mut(), HeapObjectsFiltering::NoFiltering)
            );
            let mut obj = iterator.next();
            while !obj.is_null() {
                if needs_to_clear_ic && is_feedback_vector_heap_object(obj) {
                    cast::<FeedbackVector, HeapObject, _, Tagged<FeedbackVector>>(obj).clear_slots(self.isolate);
                } else if is_js_function_and_needs_trampoline(self.isolate, TaggedObject::from_tagged_impl(obj.base)) {
                    let fun = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj);
                    if !fun.is_compiled(IsolateForSandbox::from_isolate(self.isolate)) {
                        needs_compile.push_back_move(handle::<_, Handle_2<JSFunction>>(fun, self.isolate));
                    } else {
                        fun.update_code(self.isolate, trampoline.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                } else if is_js_object_heap_object(obj) {
                    let object = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(obj);
                    let descriptors = object.map().instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
                    let range = object.map().iterate_own_descriptors();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        'next: {
                            let i = begin.deref();
                            if matches!(descriptors.get_details(i).kind(), PropertyKind::Accessor) {
                                let value = descriptors.get_strong_value(i);
                                if !is_accessor_pair(value) {
                                    break 'next;
                                }
                                let accessor_pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                                if !is_function_template_info(accessor_pair.getter())
                                    && !is_function_template_info(accessor_pair.setter())
                                {
                                    break 'next;
                                }
                                if tree::ne_tree_const_iterator(
                                    recorded.find_mut(accessor_pair.p()),
                                    recorded.end_mut(),
                                ) {
                                    break 'next;
                                }
                                needs_instantiate
                                    .emplace_back_with_2_args::<Handle_2<AccessorPair>, Handle_2<NativeContext>, _, _>(
                                        handle::<_, Handle_2<AccessorPair>>(accessor_pair, self.isolate),
                                        handle::<_, Handle_2<NativeContext>>(
                                            *Ptr::to(&mut object.get_creation_context()).value_move(),
                                            self.isolate,
                                        ),
                                    );
                                recorded.insert_copy_2(accessor_pair.p());
                            }
                        }
                        begin.inc();
                    }
                }
                obj = iterator.next();
            }
        }
        // Forcibly instantiate all lazy accessor pairs to make sure that they
        // properly hit the debug break trampoline.
        for tuple in rt::values(needs_instantiate.begin_mut().__i, needs_instantiate.end_mut().__i) {
            let accessor_pair = <DirectHandle<AccessorPair>>::from_handle(tuple.first);
            let native_context = <DirectHandle<NativeContext>>::from_handle(tuple.second);
            let getter = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(AccessorPair::get_component(
                self.isolate,
                native_context,
                accessor_pair,
                AccessorComponent::ACCESSOR_GETTER,
            ));
            if is_js_function_and_needs_trampoline(self.isolate, getter.deref_object()) {
                cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(getter).update_code(
                    self.isolate,
                    trampoline.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            let setter = DirectHandle::<Object, Handle<Object>>::from_handle_js_any(AccessorPair::get_component(
                self.isolate,
                native_context,
                accessor_pair,
                AccessorComponent::ACCESSOR_SETTER,
            ));
            if is_js_function_and_needs_trampoline(self.isolate, setter.deref_object()) {
                cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(setter).update_code(
                    self.isolate,
                    trampoline.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // By overwriting the function code with DebugBreakTrampoline, which tailcalls
        // to shared code, we bypass compile_lazy. Perform compile_lazy here instead.
        let begin = needs_compile.begin_mut();
        let end = needs_compile.end_mut();
        while !eq_wrap_iter(begin, end) {
            let fun = <DirectHandle<JSFunction>>::from_handle(*begin.deref());
            let mut is_compiled_scope = IsCompiledScope::new();
            Compiler::compile(self.isolate, fun, ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p());
            rt::dcheck!(is_compiled_scope.is_compiled());
            fun.update_code(self.isolate, trampoline.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            begin.inc();
        }
    }
}

pub unsafe fn find_breakable_positions(
    debug_info: Handle_2<DebugInfo>,
    start_position: i32,
    end_position: i32,
    locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
) {
    // DCHECK(debug_info->has_instrumented_bytecode_array());
    rt::object!(it = BreakIterator::construct(debug_info));
    while !it.done() {
        if !matches!(it.get_debug_break_type(), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND)
            && it.position() >= start_position
            && it.position() < end_position
        {
            locations.push_back(Ptr::to(&mut it.get_break_location()));
        }
        it.next();
    }
}

pub unsafe fn compile_top_level(
    isolate: Ptr<Isolate>,
    script: Handle_2<Script>,
    result: Ptr<MaybeHandle<SharedFunctionInfo>>,
) -> bool {
    if !script.is_host() {
        return false;
    }
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    let flags = UnoptimizedCompileFlags::for_script_compile(isolate, script.deref());
    flags.set_is_reparse(true);
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
    let mut is_compiled_scope = IsCompiledScope::new();
    let maybe_result = Compiler::compile_toplevel(parse_info, script, isolate, is_compiled_scope.p());
    if maybe_result.is_null() {
        if isolate.has_exception() {
            isolate.clear_exception();
        }
        return false;
    }
    if !result.is_null() {
        *result.m() = maybe_result;
    }
    true
}

impl Debug {
    pub unsafe fn get_possible_breakpoints(
        &self,
        script: Handle_2<Script>,
        start_position: i32,
        end_position: i32,
        restrict_to_function: bool,
        locations: Ptr<vector<BreakLocation, allocator<BreakLocation>>>,
    ) -> bool {
        if restrict_to_function {
            let result = self.find_innermost_containing_function_info(script, start_position);
            if is_undefined_object(result.deref_object()) {
                return false;
            }
            // Make sure the function has set up the debug info.
            let shared = cast::<SharedFunctionInfo, Object, _, Handle_2<SharedFunctionInfo>>(result);
            if !self.ensure_break_info(shared) {
                return false;
            }
            self.prepare_function_for_debug_execution(DirectHandle::from_handle(shared));
            let debug_info = Handle_2::with_object(
                *Ptr::to(&mut self.try_get_debug_info(shared.deref())).value_move(),
                self.isolate,
            );
            find_breakable_positions(debug_info, start_position, end_position, locations);
            return true;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        rt::scoped!(VectorSharedFunctionInfoHandle, candidates = VectorSharedFunctionInfoHandle::new());
        if !self.find_shared_function_infos_intersecting_range(script, start_position, end_position, candidates.p()) {
            return false;
        }
        for candidate in rt::each(candidates.begin_mut().__i, candidates.end_mut().__i) {
            check!(candidate.has_break_info(self.isolate), c"candidate->HasBreakInfo(isolate_)");
            let debug_info = Handle_2::with_object(
                *Ptr::to(&mut self.try_get_debug_info((*candidate).deref())).value_move(),
                self.isolate,
            );
            find_breakable_positions(debug_info, start_position, end_position, locations);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoFinder {
    pub current_candidate: Tagged<SharedFunctionInfo>,
    pub current_candidate_closure: Tagged<JSFunction>,
    pub current_start_position: i32,
    pub target_position: i32,
}

impl SharedFunctionInfoFinder {
    #[inline]
    pub unsafe fn new(target_position: i32) -> Self {
        Self {
            current_candidate: Tagged::new(),
            current_candidate_closure: Tagged::new(),
            current_start_position: NO_SOURCE_POSITION,
            target_position,
        }
    }

    #[inline]
    pub unsafe fn new_candidate(&self, shared: Tagged<SharedFunctionInfo>, closure: Tagged<JSFunction>) {
        if !shared.is_subject_to_debugging() {
            return;
        }
        let mut start_position = shared.function_token_position();
        if start_position == NO_SOURCE_POSITION {
            start_position = shared.start_position();
        }
        if start_position > self.target_position {
            return;
        }
        if self.target_position >= shared.end_position() {
            // The SharedFunctionInfo::end_position() is generally exclusive, but there
            // are assumptions in various places in the debugger that for script level
            // (toplevel function) there's an end position that is technically outside
            // the script. It might be worth revisiting the overall design here at
            // some point in the future.
            if !shared.is_toplevel() || self.target_position > shared.end_position() {
                return;
            }
        }
        if !self.current_candidate.base.is_null() {
            if self.current_start_position == start_position
                && shared.end_position() == self.current_candidate.end_position()
            {
                // If we already have a matching closure, do not throw it away.
                if !self.current_candidate_closure.base.is_null() && closure.base.is_null() {
                    return;
                }
                // If a top-level function contains only one function
                // declaration the source for the top-level and the function
                // is the same. In that case prefer the non top-level function.
                if !self.current_candidate.is_toplevel() && shared.is_toplevel() {
                    return;
                }
            } else if start_position < self.current_start_position
                || self.current_candidate.end_position() < shared.end_position()
            {
                return;
            }
        }
        self.m().current_start_position = start_position;
        self.m().current_candidate = shared;
        self.m().current_candidate_closure = closure;
    }

    #[inline]
    pub unsafe fn result(&self) -> Tagged<SharedFunctionInfo> { self.current_candidate }
}

pub unsafe fn find_shared_function_info_candidate(
    position: i32,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
) -> Tagged<SharedFunctionInfo> {
    let finder = SharedFunctionInfoFinder::new(position);
    rt::local!(iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = iterator.next();
    while !info.base.is_null() {
        finder.new_candidate(info, Tagged::new());
        info = iterator.next();
    }
    finder.result()
}

impl Debug {
    pub unsafe fn find_closest_shared_function_info_from_position(
        &self,
        position: i32,
        script: Handle_2<Script>,
        outer_shared: Handle_2<SharedFunctionInfo>,
    ) -> Handle_2<SharedFunctionInfo> {
        let outer_debug_info = Handle_2::with_object(
            *Ptr::to(&mut self.try_get_debug_info(outer_shared.deref())).value_move(),
            self.isolate,
        );
        check!(outer_debug_info.has_break_info(), c"outer_debug_info->HasBreakInfo()");
        let mut closest_position = self.find_breakable_position(outer_debug_info, position);
        let mut closest_candidate = outer_shared;
        if closest_position == position {
            return outer_shared;
        }
        let start_position = outer_shared.start_position();
        let end_position = outer_shared.end_position();
        if start_position == end_position {
            return outer_shared;
        }
        // If the outer function has no breakable position at or after the requested
        // position, find_breakable_position() returns the last breakable position of
        // the outer function (or its start position if it has no breakable positions
        // at all), which comes before the requested position. In that case, search
        // for nested functions until the end of the outer function instead.
        if closest_position < position {
            closest_position = end_position;
        }
        rt::scoped!(VectorSharedFunctionInfoHandle, candidates = VectorSharedFunctionInfoHandle::new());
        // Find all shared function infos of functions that are intersecting from
        // the requested position until the end of the enclosing function.
        if !self.find_shared_function_infos_intersecting_range(script, position, closest_position, candidates.p()) {
            return outer_shared;
        }
        for candidate in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
            let debug_info = Handle_2::with_object(
                *Ptr::to(&mut self.try_get_debug_info(candidate.deref())).value_move(),
                self.isolate,
            );
            check!(debug_info.has_break_info(), c"debug_info->HasBreakInfo()");
            let candidate_position = self.find_breakable_position(debug_info, position);
            if candidate_position >= position && candidate_position < closest_position {
                closest_position = candidate_position;
                closest_candidate = candidate;
            }
            if closest_position == position {
                break;
            }
        }
        closest_candidate
    }

    pub unsafe fn find_shared_function_infos_intersecting_range(
        &self,
        script: Handle_2<Script>,
        start_position: i32,
        end_position: i32,
        intersecting_shared: Ptr<VectorSharedFunctionInfoHandle>,
    ) -> bool {
        let mut candidate_subsumes_range = false;
        let mut tried_top_level_compile = false;
        loop {
            rt::scoped!(VectorSharedFunctionInfoHandle, candidates = VectorSharedFunctionInfoHandle::new());
            rt::scoped!(vector<IsCompiledScope, allocator<IsCompiledScope>>, compiled_scopes = vector::<IsCompiledScope, allocator<IsCompiledScope>>::new());
            {
                rt::local!(
                    iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(self.isolate, script.deref())
                );
                let mut info = iterator.next();
                while !info.base.is_null() {
                    'next: {
                        if info.end_position() < start_position || info.start_position() >= end_position {
                            break 'next;
                        }
                        candidate_subsumes_range |=
                            info.start_position() <= start_position && info.end_position() >= end_position;
                        if !info.is_subject_to_debugging() {
                            break 'next;
                        }
                        if !info.is_compiled() && !info.allows_lazy_compilation() {
                            break 'next;
                        }
                        candidates.push_back_move(handle::<_, Handle_2<SharedFunctionInfo>>(info, self.isolate));
                    }
                    info = iterator.next();
                }
            }
            if !tried_top_level_compile
                && !candidate_subsumes_range
                && *Ptr::to(&mut script.infos().ulength()).value_move() > 0
            {
                let shared = self.get_top_level_with_recompile(script, tried_top_level_compile.p());
                if shared.is_null() {
                    return false;
                }
                if tried_top_level_compile {
                    continue;
                }
            }
            let mut was_compiled = false;
            for candidate in rt::each(candidates.begin_mut().__i, candidates.end_mut().__i) {
                let mut is_compiled_scope = candidate.is_compiled_scope_isolate(self.isolate);
                if !is_compiled_scope.is_compiled() {
                    // InstructionStream that cannot be compiled lazily are internal and not
                    // debuggable.
                    // DCHECK(candidate->allows_lazy_compilation());
                    if !Compiler::compile_shared_function_info(
                        self.isolate,
                        *candidate,
                        ClearExceptionFlag::CLEAR_EXCEPTION,
                        is_compiled_scope.p(),
                        CreateSourcePositions::new(false),
                    ) {
                        return false;
                    } else {
                        was_compiled = true;
                    }
                }
                rt::dcheck!(is_compiled_scope.is_compiled());
                compiled_scopes.push_back_copy(is_compiled_scope);
                if !self.ensure_break_info(*candidate) {
                    return false;
                }
                self.prepare_function_for_debug_execution(DirectHandle::from_handle(*candidate));
            }
            if was_compiled {
                continue;
            }
            intersecting_shared.assign_move(candidates.p());
            return true;
        }
    }

    pub unsafe fn get_top_level_with_recompile(
        &self,
        script: Handle_2<Script>,
        did_compile: Ptr<bool>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        // DCHECK_LE(static_cast<uint32_t>(FUNCTION_LITERAL_ID_TOP_LEVEL), script->infos()->ulength().value());
        let maybe_toplevel = script.infos().get(FUNCTION_LITERAL_ID_TOP_LEVEL as u32);
        let mut heap_object = TaggedHeapObject::new();
        let top_level_info_exists =
            maybe_toplevel.get_heap_object_with_result_weak(heap_object.p()) && !is_undefined(heap_object);
        if top_level_info_exists {
            if !did_compile.is_null() {
                *did_compile.m() = false;
            }
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                SharedFunctionInfo,
                _,
                Handle_2<SharedFunctionInfo>,
            >(
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object),
                self.isolate,
            ));
        }
        let mut shared = MaybeHandle::<SharedFunctionInfo>::new();
        compile_top_level(self.isolate, script, shared.p());
        if !did_compile.is_null() {
            *did_compile.m() = true;
        }
        MaybeDirectHandle::from_maybe_handle(shared)
    }

    /// This function is used in FunctionNameUsing* tests.
    /// We need to find a SFI for a literal that may not yet have been compiled yet,
    /// and there may not be a JSFunction referencing it. Find the SFI closest to
    /// the given position, compile it to reveal possible inner SFIs and repeat.
    /// While we are at this, also ensure code with debug break slots so that we do
    /// not have to compile a SFI without JSFunction, which is paifu for those that
    /// cannot be compiled without context (need to find outer compilable SFI etc.)
    pub unsafe fn find_innermost_containing_function_info(
        &self,
        script: Handle_2<Script>,
        position: i32,
    ) -> Handle<Object> {
        let mut iteration: i32 = 0;
        'outer: loop {
            'next: {
                // Go through all shared function infos associated with this script to
                // find the innermost function containing this position.
                // If there is no shared function info for this script at all, there is
                // no point in looking for it by walking the heap.

                let shared =
                    find_shared_function_info_candidate(position, DirectHandle::from_handle(script), self.isolate);
                if shared.base.is_null() {
                    if iteration > 0 {
                        break 'outer;
                    }
                    // It might be that the shared function info is not available as the
                    // top level functions are removed due to the GC. Try to recompile
                    // the top level functions.
                    let success = compile_top_level(self.isolate, script, Ptr::null());
                    if !success {
                        break 'outer;
                    }
                    break 'next;
                }
                // We found it if it's already compiled.
                let mut is_compiled_scope = shared.is_compiled_scope_isolate(self.isolate);
                if is_compiled_scope.is_compiled() {
                    let shared_handle = Handle_2::with_object(shared, self.isolate);
                    // If the iteration count is larger than 1, we had to compile the outer
                    // function in order to create this shared function info. So there can
                    // be no JSFunction referencing it. We can anticipate creating a debug
                    // info while bypassing prepare_function_for_debug_execution.
                    if iteration > 1 {
                        self.create_break_info(DirectHandle::from_handle(shared_handle));
                    }
                    return Handle::from_handle(shared_handle);
                }
                // If not, compile to reveal inner functions.
                let _scope = rt::scoped(HandleScope::new(self.isolate));
                // InstructionStream that cannot be compiled lazily are internal and not
                // debuggable.
                // DCHECK(shared->allows_lazy_compilation());
                if !Compiler::compile_shared_function_info(
                    self.isolate,
                    handle(shared, self.isolate),
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    is_compiled_scope.p(),
                    CreateSourcePositions::new(false),
                ) {
                    break 'outer;
                }
            }
            iteration = iteration.wrapping_add(1);
        }
        Handle::from_handle(self.isolate.factory().undefined_value())
    }

    /// Returns whether the operation succeeded.
    /// Ensures the debug information is present for shared.
    pub unsafe fn ensure_break_info(&self, shared: Handle_2<SharedFunctionInfo>) -> bool {
        // Return if we already have the break info for shared.
        if shared.has_break_info(self.isolate) {
            // DCHECK(shared->is_compiled());
            return true;
        }
        if !shared.is_subject_to_debugging() && !self.can_break_at_entry(DirectHandle::from_handle(shared)) {
            return false;
        }
        let mut is_compiled_scope = shared.is_compiled_scope_isolate(self.isolate);
        if !is_compiled_scope.is_compiled()
            && !Compiler::compile_shared_function_info(
                self.isolate,
                shared,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope.p(),
                CreateSourcePositions::new(true),
            )
        {
            return false;
        }
        self.create_break_info(DirectHandle::from_handle(shared))
    }

    pub unsafe fn create_break_info(&self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        SharedFunctionInfo::ensure_source_positions_available(self.isolate, shared);
        if shared.has_bytecode_array() && !shared.get_bytecode_array_isolate(self.isolate).has_source_position_table() {
            return false;
        }
        let debug_info = <DirectHandle<DebugInfo>>::from_handle(self.get_or_create_debug_info(shared));
        // Initialize with break information.

        // DCHECK(!debug_info->has_break_info());
        let factory = self.isolate.factory();
        let break_points = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
            DebugInfo::ESTIMATED_NOF_BREAK_POINTS_IN_FUNCTION as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut flags = debug_info.flags(RELAXED_LOAD).with_has_break_info(true);
        if self.can_break_at_entry(shared) {
            flags = flags.with_can_break_at_entry(true);
        }
        debug_info.set_flags(flags, RELAXED_STORE);
        debug_info.set_break_points(break_points.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        true
    }

    pub unsafe fn get_or_create_debug_info(&self, shared: DirectHandle<SharedFunctionInfo>) -> Handle_2<DebugInfo> {
        let di = self.debug_infos.find(shared.deref());
        if di.to_bool() {
            return handle(*di.value_mut(), self.isolate);
        }
        let debug_info = self.isolate.factory().new_debug_info(shared);
        self.debug_infos.insert(shared.deref(), debug_info.deref());
        debug_info
    }

    pub unsafe fn install_coverage_info(
        &self,
        shared: DirectHandle<SharedFunctionInfo>,
        coverage_info: DirectHandle<CoverageInfo>,
    ) {
        // DCHECK(!coverage_info.is_null());
        let debug_info = <DirectHandle<DebugInfo>>::from_handle(self.get_or_create_debug_info(shared));
        // DCHECK(!debug_info->has_coverage_info());
        debug_info.set_flags(debug_info.flags(RELAXED_LOAD).with_has_coverage_info(true), RELAXED_STORE);
        debug_info
            .set_coverage_info(TaggedUnion::from_tagged(coverage_info.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn remove_all_coverage_infos(&self) {
        rt::object!(
            function<*const __policy_storage, *mut Handle_2<DebugInfo>>,
            t = function::<*const __policy_storage, *mut Handle_2<DebugInfo>>::construct::<RemoveAllCoverageInfosClosure>(
                RemoveAllCoverageInfosClosure { this_: self.p() }
            )
        );
        self.clear_all_debug_infos(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveAllCoverageInfosClosure {
    pub this_: Ptr<Debug>,
}

impl RemoveAllCoverageInfosClosure {
    #[inline]
    pub unsafe fn call(&self, info: DirectHandle<DebugInfo>) { info.clear_coverage_info(self.this_.isolate); }
}

impl Debug {
    pub unsafe fn clear_all_debugger_hints(&self) {
        rt::object!(
            function<*const __policy_storage, *mut Handle_2<DebugInfo>>,
            t = function::<*const __policy_storage, *mut Handle_2<DebugInfo>>::construct::<ClearAllDebuggerHintsClosure>(
                ClearAllDebuggerHintsClosure { _empty: 0 }
            )
        );
        self.clear_all_debug_infos(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearAllDebuggerHintsClosure {
    pub _empty: u8,
}

impl ClearAllDebuggerHintsClosure {
    #[inline]
    pub unsafe fn call(&self, info: DirectHandle<DebugInfo>) { info.set_debugger_hints(DebuggerHints::new(0)); }
}

impl Debug {
    pub unsafe fn clear_all_debug_infos(
        &self,
        clear_function: Ptr<function<*const __policy_storage, *mut Handle_2<DebugInfo>>>,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let it = DebugInfoCollectionIterator::new(self.debug_infos.p());
        while it.has_next() {
            let debug_info = Handle_2::with_object(it.next(), self.isolate);
            clear_function.call_2(debug_info);
            if debug_info.is_empty() {
                it.delete_next();
            }
            it.advance();
        }
    }

    pub unsafe fn remove_break_info_and_maybe_free(&self, debug_info: DirectHandle<DebugInfo>) {
        debug_info.clear_break_info(self.isolate);
        if debug_info.is_empty() {
            self.debug_infos.delete_slow(debug_info.shared());
        }
    }

    /// Check whether this frame is just about to return.
    pub unsafe fn is_break_at_return(&self, frame: Ptr<JavaScriptFrame>) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        // Get the executing function in which the debug break occurred.
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(frame.function().shared(), self.isolate);
        // With no debug info there are no break points, so we can't be at a return.
        let mut debug_info = Handle_2::<DebugInfo>::new();
        if !to_handle(self.isolate, self.try_get_debug_info(shared.deref()), debug_info.p())
            || !debug_info.has_break_info()
        {
            return false;
        }
        rt::dcheck!(!frame.is_optimized());
        let location = BreakLocation::from_frame(debug_info, frame);
        location.is_return()
    }

    /// Scripts handling.
    pub unsafe fn get_loaded_scripts(&self) -> DirectHandle<FixedArray> {
        self.isolate.heap_mut().collect_all_garbage(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Debugger,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
        );
        let factory = self.isolate.factory();
        if !is_weak_array_list_heap_object(factory.script_list().deref().base) {
            return DirectHandle::from_handle(factory.empty_fixed_array());
        }
        let array = cast::<WeakArrayList, WeakArrayList, _, Handle_2<WeakArrayList>>(factory.script_list());
        let array_length = *Ptr::to(&mut array.length()).value_move();
        let results = factory.new_fixed_array(array_length, AllocationType::Young, AllocationHint::new());
        let mut length: i32 = 0;
        {
            rt::local!(iterator = ScriptIterator::construct(self.isolate));
            let mut script = iterator.next();
            while !script.base.is_null() {
                if script.has_valid_source() {
                    results.set_value(length as u32, TaggedObject::from_tagged_impl(script.base.base), DEFAULT_MODE);
                    length = length.wrapping_add(1);
                }
                script = iterator.next();
            }
        }
        DirectHandle::from_handle(FixedArray::right_trim_or_empty_handle(self.isolate, results, length as u32))
    }

    /// DebugInfo accessors.
    pub unsafe fn try_get_debug_info(&self, sfi: Tagged<SharedFunctionInfo>) -> optional_3<Tagged<DebugInfo>> {
        self.debug_infos.find(sfi)
    }

    pub unsafe fn has_debug_info(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        self.try_get_debug_info(sfi).base.base.base.base.base.has_value()
    }

    pub unsafe fn has_coverage_info(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let debug_info = self.try_get_debug_info(sfi);
        if debug_info.to_bool() {
            return debug_info.value_mut().has_coverage_info();
        }
        false
    }

    pub unsafe fn has_break_info(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let debug_info = self.try_get_debug_info(sfi);
        if debug_info.to_bool() {
            return debug_info.value_mut().has_break_info();
        }
        false
    }

    pub unsafe fn break_at_entry(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let debug_info = self.try_get_debug_info(sfi);
        if debug_info.to_bool() {
            return debug_info.value_mut().break_at_entry();
        }
        false
    }

    pub unsafe fn on_throw(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
        is_stack_overflow: bool,
    ) -> optional_3<TaggedObject> {
        if self.in_debug_scope() || self.ignore_events() {
            return optional_3::new();
        }
        // Temporarily clear any exception to allow evaluating
        // JavaScript from the debug event handler.
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        {
            rt::scoped!(OptionalExceptionScope, exception_scope = OptionalExceptionScope::new());
            if self.isolate.has_exception() {
                exception_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(self.isolate.p());
            }
            let catch_type = self.isolate.predict_exception_catcher();
            self.on_exception(
                exception,
                MaybeDirectHandle::new(),
                if matches!(catch_type, CatchType::CAUGHT_BY_ASYNC_AWAIT | CatchType::CAUGHT_BY_PROMISE) {
                    ExceptionType::PromiseRejection
                } else {
                    ExceptionType::Exception
                },
                is_stack_overflow,
            );
        }
        // If the on_exception handler requested frame restart or termination, then
        // indicate this to our caller Isolate::Throw so it can deal with it
        // immediately instead of throwing the original exception.
        if self.is_restart_frame_scheduled() {
            return optional_3::from_value(self.isolate.terminate_execution());
        }
        if self.isolate.stack_guard().check_terminate_execution() {
            self.isolate.stack_guard().clear_terminate_execution();
            return optional_3::from_value(self.isolate.terminate_execution());
        }
        self.prepare_step_on_throw();
        optional_3::new()
    }

    pub unsafe fn on_promise_reject(
        &self,
        promise: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        if self.in_debug_scope() || self.ignore_events() {
            return;
        }
        let mut maybe_promise = MaybeDirectHandle::<JSPromise>::new();
        if is_js_promise(promise.deref_object()) {
            let js_promise = cast::<JSPromise, Object, _, DirectHandle<JSPromise>>(promise);
            if js_promise.is_silent() {
                return;
            }
            maybe_promise = MaybeDirectHandle::from_direct_handle(js_promise);
        }
        self.on_exception(value, maybe_promise, ExceptionType::PromiseRejection, false);
    }

    pub unsafe fn is_frame_blackboxed(&self, frame: Ptr<JavaScriptFrame>) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        rt::scoped!(VectorSharedFunctionInfoHandle, infos = VectorSharedFunctionInfoHandle::new());
        frame.get_functions_handle(infos.p());
        for info in rt::each(infos.begin_mut().__i, infos.end_mut().__i) {
            if !self.is_blackboxed(DirectHandle::from_handle(*info)) {
                return false;
            }
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_exception(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
        promise: MaybeDirectHandle<JSPromise>,
        exception_type: ExceptionType,
        is_stack_overflow: bool,
    ) {
        rt::dcheck!(!self.is_restart_frame_scheduled());
        // Do not trigger exception event on stack overflow. We cannot perform
        // anything useful for debugging in that situation.
        if is_stack_overflow {
            return;
        }
        // Return if the event has nowhere to go.
        if self.debug_delegate.is_null() {
            return;
        }
        // Return if we are not interested in exception events.
        if !self.break_on_caught_exception && !self.break_on_uncaught_exception {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let mut all_frames_ignored = true;
        let mut is_debuggable = false;
        let uncaught = !self.isolate.walk_call_stack_and_promise_tree(
            promise,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut PromiseHandler>>(rt::function!({
                    let all_frames_ignored = all_frames_ignored.p();
                    let is_debuggable = is_debuggable.p();
                    move |handler: *mut PromiseHandler| {
                        let handler = *handler;
                        if !handler.async_ {
                            *is_debuggable.m() = true;
                        } else if !*is_debuggable {
                            // Don't bother checking ignore listing if there are no debuggable
                            // frames on the callstack
                            return;
                        }
                        *all_frames_ignored.m() = *all_frames_ignored
                            && self.is_blackboxed(direct_handle_tagged(handler.function_info, self.isolate));
                    }
                }))
                .0,
            ),
        );
        if all_frames_ignored || !is_debuggable {
            return;
        }
        if !uncaught {
            if !self.break_on_caught_exception {
                return;
            }
        } else if !self.break_on_uncaught_exception {
            return;
        }
        {
            rt::local!(it = StackFrameIterator::construct(self.isolate));
            'outer: while !it.done() {
                'next: {
                    if it.frame().is_javascript() {
                        let frame = JavaScriptFrame::cast(it.frame());
                        rt::local!(summaries, FrameSummaries);
                        frame.dyn_summarize(summaries, AllowAllocation::new(true));
                        let _summaries = rt::guard(summaries);
                        if summaries.size() == 0 {
                            // DCHECK_EQ(frame->function()->shared()->builtin_id(), Builtin::kWasmMethodWrapper);
                            break 'next;
                        }
                        let summary = summaries.frames.back_mut();
                        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(
                            summary.as_java_script().function().shared(),
                            self.isolate,
                        );
                        if shared.is_subject_to_debugging() {
                            let mut debug_info = Handle_2::<DebugInfo>::new();
                            rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, break_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
                            if to_handle(self.isolate, self.try_get_debug_info(shared.deref()), debug_info.p())
                                && debug_info.has_break_info()
                            {
                                // Enter the debugger.
                                rt::object!(debug_scope = DebugScope::construct(self.p()));
                                BreakLocation::all_at_current_statement(debug_info, frame, break_locations.p());
                            }
                            if self.is_muted_at_any_break_location(shared, break_locations.p()) {
                                return;
                            }
                            // Stop at first debuggable function
                            break 'outer;
                        }
                    } else if it.frame().is_wasm() {
                        let frame = WasmFrame::cast(it.frame());
                        let top_wasm_position: i32 = {
                            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
                            t.as_wasm().source_position()
                        };
                        if self.is_muted_at_wasm_location(frame.script(), top_wasm_position) {
                            return;
                        }
                        // Wasm is always subject to debugging
                        break 'outer;
                    }
                }
                it.advance();
            }
            if it.done() {
                // Do not trigger an event with an empty stack.
                return;
            }
        }
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        // An API call inside a restricted API_INTERRUPT (e.g. v8::Script::Compile
        // syntax error) can throw with JS frames on the stack and pause here when
        // pause-on-exceptions is active. All optimized JS frames were already
        // lazy-deoptimized above, so re-allow side effects for exception_thrown /
        // pause inspection.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate(self.isolate));
        let mut promise_object = DirectHandle::<Object, Handle<Object>>::new();
        if !promise.to_handle_js_promise(promise_object.p()) {
            promise_object =
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate.factory().undefined_value());
        }
        self.m().thread_local.step_over_enters_functions = false;
        self.debug_delegate.dyn_exception_thrown(
            Utils::to_local::<NativeContext, _, Context>(self.isolate.native_context()),
            Utils::to_local_object(exception),
            Utils::to_local_object(promise_object),
            uncaught,
            exception_type,
        );
    }

    /// Debug event triggers.
    pub unsafe fn on_debug_break(
        &self,
        break_points_hit: DirectHandle<FixedArray>,
        last_step_action: StepAction,
        break_reasons: BreakReasons,
    ) {
        // DCHECK(!break_points_hit.is_null());
        // The caller provided for DebugScope.
        // Bail out if there is no listener for this event
        if self.ignore_events() {
            return;
        }
        if self.debug_delegate.is_null() {
            return;
        }
        rt::dcheck!(self.in_debug_scope());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        rt::scoped!(vector<i32, allocator<i32>>, inspector_break_points_hit = vector::<i32, allocator<i32>>::new());
        // This array contains breakpoints installed using JS debug API.
        let break_points_hit_count = *Ptr::to(&mut break_points_hit.ulength()).value_move();
        for i in 0..break_points_hit_count {
            let break_point = cast::<BreakPoint, Object, _, Tagged<BreakPoint>>(break_points_hit.get(i));
            inspector_break_points_hit.push_back_move(break_point.id());
        }
        if !matches!(last_step_action, StepAction::StepNone) {
            break_reasons.add(BreakReason::Step);
        }
        self.m().thread_local.step_over_enters_functions = false;
        self.debug_delegate.dyn_break_program_requested(
            Utils::to_local::<NativeContext, _, Context>(self.isolate.native_context()),
            inspector_break_points_hit.p(),
            break_reasons,
        );
    }

    /// Must only be called for breaks that are caused purely by stepping (i.e.
    /// not by breakpoints, debugger statements, scheduled pauses, asserts, ...)
    /// after stepping was cleared. If the current location is covered by the skip
    /// list of the last StepInto/StepOver, stepping is re-armed and true is
    /// returned. In that case the caller must not pause.
    pub unsafe fn continue_stepping_if_skipped(&self, last_step_action: StepAction) -> bool {
        rt::dcheck!(self.in_debug_scope());
        // The skip list only applies to StepInto and StepOver.
        if !matches!(last_step_action, StepAction::StepOver | StepAction::StepInto) {
            return false;
        }
        if self.ignore_events() || self.debug_delegate.is_null() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        if !self.should_be_skipped() {
            return false;
        }
        self.prepare_step(last_step_action);
        true
    }
}

pub unsafe fn get_debug_location(script: DirectHandle<Script>, source_position: i32) -> Location {
    let mut info = ScriptPositionInfo::new();
    Script::get_position_info_script(script, source_position, info.p(), OffsetFlag::WithOffset);
    // V8 provides ScriptCompiler::compile_function method which takes
    // expression and compile it as anonymous function like (function() ..
    // expression ..). To produce correct locations for stmts inside of this
    // expression V8 compile this function with negative offset. Instead of stmt
    // position blackboxing use function start position which is negative in
    // described case.
    rt::local!(v = Location::construct_with_line_number(info.line.max(0), info.column.max(0)));
    *v
}

impl Debug {
    pub unsafe fn is_function_blackboxed(&self, script: DirectHandle<Script>, start: i32, end: i32) -> bool {
        let start_location = get_debug_location(script, start);
        let end_location = get_debug_location(script, end);
        self.debug_delegate.dyn_is_function_blackboxed(
            to_api_handle(DirectHandle::from_direct_handle_script(script)),
            start_location.p(),
            end_location.p(),
        )
    }

    pub unsafe fn should_enter_function(&self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if self.debug_delegate.is_null() || !shared.is_subject_to_debugging() || !is_script_heap_object(shared.script())
        {
            return false;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(self.p()));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(self.isolate, StackGuard::ALL_INTERRUPTS));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
            self.isolate,
        );
        self.debug_delegate.dyn_should_enter_function(
            to_api_handle(DirectHandle::from_direct_handle_script(script)),
            Ptr::to(&mut get_debug_location(script, shared.start_position())),
            Ptr::to(&mut get_debug_location(script, shared.end_position())),
        )
    }

    pub unsafe fn is_blackboxed(&self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if self.debug_delegate.is_null() {
            return !shared.is_subject_to_debugging();
        }
        let debug_info = <DirectHandle<DebugInfo>>::from_handle(self.get_or_create_debug_info(shared));
        if !debug_info.computed_debug_is_blackboxed() {
            let mut is_blackboxed = !shared.is_subject_to_debugging() || !is_script_heap_object(shared.script());
            if !is_blackboxed {
                let _while_processing = rt::scoped(SuppressDebug::new(self.p()));
                let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
                rt::object!(
                    no_interrupts = PostponeInterruptsScope::construct(self.isolate, StackGuard::ALL_INTERRUPTS)
                );
                let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
                // DCHECK(is_script(shared->script()));
                let script = <DirectHandle<Script>>::with_object(
                    cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                    self.isolate,
                );
                // DCHECK(script->is_user_java_script());
                is_blackboxed = self.is_function_blackboxed(script, shared.start_position(), shared.end_position());
            }
            debug_info.set_debug_is_blackboxed(is_blackboxed);
            debug_info.set_computed_debug_is_blackboxed(true);
        }
        debug_info.debug_is_blackboxed()
    }

    pub unsafe fn should_be_skipped(&self) -> bool {
        let _while_processing = rt::scoped(SuppressDebug::new(self.p()));
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(self.isolate, StackGuard::ALL_INTERRUPTS));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        rt::local!(iterator = DebuggableStackFrameIterator::construct(self.isolate));
        rt::object!(FrameSummary, summary = iterator.get_top_valid_frame());
        let script_obj = DirectHandle::<Object, Handle<Object>>::from_handle(summary.script());
        if !is_script(script_obj.deref_object()) {
            return false;
        }
        let script = cast::<Script, Object, _, DirectHandle<Script>>(script_obj);
        summary.ensure_source_positions_available();
        let source_position = summary.source_position();
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(script, source_position, info.p(), OffsetFlag::WithOffset);
        self.debug_delegate.dyn_should_be_skipped(
            to_api_handle(DirectHandle::from_direct_handle_script(script)),
            info.line,
            info.column,
        )
    }

    /// Walks the call stack to see if any frames are not ignore listed.
    pub unsafe fn all_frames_on_stack_are_blackboxed(&self) -> bool {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        {
            rt::local!(
                it = StackFrameIterator::construct_with_thread_local_top(
                    self.isolate,
                    self.isolate.thread_local_top_mut()
                )
            );
            while !it.done() {
                let frame = it.frame();
                if frame.is_javascript() && !self.is_frame_blackboxed(JavaScriptFrame::cast(frame)) {
                    return false;
                }
                it.advance();
            }
        }
        true
    }

    pub unsafe fn can_break_at_entry(&self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        // Allow break at entry for builtin functions.
        if shared.native() || shared.is_api_function() {
            // Functions that are subject to debugging can have regular breakpoints.
            // DCHECK(!shared->is_subject_to_debugging());
            return true;
        }
        false
    }

    pub unsafe fn on_compile_error(&self, script: DirectHandle<Script>) { self.process_compile_event(true, script); }

    pub unsafe fn on_after_compile(&self, script: DirectHandle<Script>) { self.process_compile_event(false, script); }

    pub unsafe fn process_compile_event(&self, has_compile_error: bool, script: DirectHandle<Script>) {
        // Ignore temporary scripts.
        if script.id() == Script::TEMPORARY_SCRIPT_ID {
            return;
        }
        if !script.is_subject_to_debugging() {
            return;
        }
        if !self.isolate.context().base.is_null() {
            let debug_context_id = self.isolate.raw_native_context().debug_context_id().base;
            if is_smi_object(debug_context_id) && Smi::to_int(debug_context_id) > 0 {
                self.record_script_context(script);
            }
        }
        if self.ignore_events() {
            return;
        }
        if self.debug_delegate.is_null() {
            return;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(self.p()));
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        rt::object!(allow_script = AllowJavascriptExecution::construct_with_isolate(self.isolate));
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate(self.isolate));
        self.debug_delegate
            .dyn_script_compiled(to_api_handle(DirectHandle::from_direct_handle_script(script)), has_compile_error);
    }

    /// Return the number of virtual frames below debugger entry.
    pub unsafe fn current_frame_count(&self) -> i32 {
        rt::local!(it = DebuggableStackFrameIterator::construct(self.isolate));
        if self.break_frame_id() != NO_ID {
            // Skip to break frame.
            rt::dcheck!(self.in_debug_scope());
            while !it.done() && it.frame().id() != self.break_frame_id() {
                it.advance();
            }
        }
        let mut counter: i32 = 0;
        while !it.done() {
            counter = counter.wrapping_add(it.frame_function_count());
            it.advance();
        }
        counter
    }

    pub unsafe fn set_debug_delegate(&self, delegate: Ptr<DebugDelegate>) {
        rt::dcheck!(!self.isolate.serializer_enabled() || delegate.is_null());
        self.m().debug_delegate = delegate;
        self.update_state();
    }

    pub unsafe fn update_state(&self) {
        let mut is_active = !self.debug_delegate.is_null();
        if is_active == AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.is_active) {
            return;
        }
        if is_active {
            rt::dcheck!(!self.isolate.serializer_enabled());
            // Note that the debug context could have already been loaded to
            // bootstrap test cases.
            self.isolate.compilation_cache().disable_script_and_eval();
            self.isolate.collect_source_positions_for_all_bytecode_arrays();
            is_active = true;
        } else {
            self.isolate.compilation_cache().enable_script_and_eval();
            self.unload();
        }
        self.is_active.assign(is_active);
        self.isolate.promise_hook_state_updated();
    }

    pub unsafe fn update_hook_on_function_call(&self) {
        const { assert!(StepAction::LAST_STEP_ACTION as i32 == StepAction::StepInto as i32) };
        self.isolate.isolate_data_mut().set_debug_hook_on_function_call(
            matches!(self.thread_local.last_step_action, StepAction::StepInto)
                || self.step_over_enters_functions()
                || matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects)
                || self.thread_local.break_on_next_function_call,
        );
    }

    /// Breaks execution at the current statement if possible, or schedules a break
    /// on function entry / next function call. Returns true if the break was
    /// delivered or scheduled; false if it was dropped (e.g. breaks disabled,
    /// ignore_events, or stack overflow).
    pub unsafe fn handle_debug_break(&self, ignore_break_mode: IgnoreBreakMode, break_reasons: BreakReasons) -> bool {
        // Ignore debug break during bootstrapping.
        if self.isolate.bootstrapper().is_active() {
            return false;
        }
        // Just continue if breaks are disabled.
        if self.break_disabled() || self.is_restart_frame_scheduled() {
            return false;
        }
        // Ignore debug break if debugger is not active.
        if !self.is_active() {
            return false;
        }
        let check = StackLimitCheck::new(self.isolate);
        if check.has_overflowed() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let break_points = MaybeHandle::<FixedArray>::new();
        {
            rt::local!(it = DebuggableStackFrameIterator::construct(self.isolate));
            // We can get here when the early steps of processing microtasks find
            // a pending interrupt request for an OOM callback; in that case there
            // is no debuggable frame on the stack.
            let frame: Ptr<JavaScriptFrame> = if !it.done() && it.frame().is_javascript() {
                JavaScriptFrame::cast(it.frame().cast())
            } else {
                Ptr::null()
            };
            if !frame.is_null() && is_js_function_heap_object(frame.function().base) {
                let function = <DirectHandle<JSFunction>>::with_object(frame.function(), self.isolate);
                let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), self.isolate);
                // If the top frame is optimized, deoptimize it. A debugger pause can
                // execute arbitrary JS (e.g. via evaluation or inspector listeners),
                // which can modify heap state (like detaching typed arrays). We must
                // deoptimize the execution stack to discard any load-eliminated values
                // (like backing store pointers or array lengths) that could be
                // invalidated. We only need to deoptimize the topmost frame because any
                // caller frames are at a call site, which acts as a memory serialization
                // barrier, forcing them to reload all heap state upon return anyway.
                if frame.is_optimized() {
                    Deoptimizer::deoptimize_function(
                        function.deref(),
                        LazyDeoptimizeReason::Debugger,
                        frame.lookup_code(),
                    );
                }
                // Don't stop in builtin and blackboxed functions. The exception are OOM
                // breaks: They are a last resort before the process dies and the
                // inspector relies on them to happen (see
                // V8Debugger::nearHeapLimitCallback). This mirrors the inspector, where
                // OOM breaks also override "skip all pauses".
                let ignore_break = !break_reasons.contains(BreakReason::OOM)
                    && if matches!(ignore_break_mode, IgnoreBreakMode::IgnoreIfTopFrameBlackboxed) {
                        self.is_blackboxed(shared)
                    } else {
                        self.all_frames_on_stack_are_blackboxed()
                    };
                if ignore_break {
                    return false;
                }
                // Scheduled and OOM breaks are triggered by the stack check. While we
                // could pause here, the JSFunction didn't have time yet to create and
                // push its context. Instead, we step into the function and pause at the
                // first official breakable position.
                // This behavior mirrors "BreakOnNextFunctionCall". Note that we flood
                // the function directly instead of using prepare_step_in: The step-in
                // filters (e.g. blackboxing) must not drop an explicitly requested
                // pause. Blackboxing was already taken into account above.
                if (break_reasons.contains(BreakReason::Scheduled) || break_reasons.contains(BreakReason::OOM))
                    && BreakLocation::is_paused_in_js_function_entry(frame)
                {
                    if self.ignore_events() {
                        return false;
                    }
                    self.thread_local.scheduled_break_on_next_function_call.add_2(break_reasons);
                    self.flood_with_one_shot_including_blackboxed(handle(shared.deref(), self.isolate), false);
                    return true;
                }
                let mut debug_info = Handle_2::<DebugInfo>::new();
                if to_handle(self.isolate, self.try_get_debug_info(shared.deref()), debug_info.p())
                    && debug_info.has_break_info()
                {
                    // Enter the debugger.
                    rt::object!(debug_scope = DebugScope::construct(self.p()));
                    rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, break_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
                    BreakLocation::all_at_current_statement(debug_info, frame, break_locations.p());
                    if !break_reasons.contains(BreakReason::OOM)
                        && self.is_muted_at_any_break_location(shared, break_locations.p())
                    {
                        // If we get to this point, a break was triggered because e.g. of
                        // a debugger statement, an assert, .. . However, we do not stop
                        // if this position "is muted", which happens if a conditional
                        // breakpoint at this point evaluated to false. The exception are
                        // OOM breaks: They are a last resort before the process dies and
                        // the inspector relies on them to happen.
                        return false;
                    }
                }
            } else if !it.done() && it.frame().is_wasm() {
                let wasm_frame = WasmFrame::cast(it.frame().cast());
                rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                // Optimized Wasm frames cannot be deoptimized on-stack at loop stack
                // checks. Defer the pause to the next function call (or return to a
                // debuggable caller frame) so that JavaScript executed during the
                // pause cannot invalidate load-eliminated state in the optimized Wasm
                // frame.
                if !wasm_frame.wasm_code().is_liftoff() {
                    if self.ignore_events() {
                        return false;
                    }
                    self.thread_local.scheduled_break_on_next_function_call.add_2(break_reasons);
                    self.set_break_on_next_function_call();
                    it.advance();
                    'outer: while !it.done() {
                        'next: {
                            if it.frame().is_wasm() {
                                let caller_wasm = WasmFrame::cast(it.frame().cast());
                                if !caller_wasm.wasm_code().is_inspectable() {
                                    break 'next;
                                }
                                let mut debug_info = caller_wasm.native_module().get_debug_info();
                                if debug_info.is_frame_blackboxed(caller_wasm) {
                                    break 'next;
                                }
                                debug_info.prepare_step_out_to(caller_wasm);
                                break 'outer;
                            }
                            let js_frame = JavaScriptFrame::cast(it.frame().cast());
                            if js_frame.is_optimized() {
                                Deoptimizer::deoptimize_function(
                                    js_frame.function(),
                                    LazyDeoptimizeReason::Debugger,
                                    js_frame.lookup_code(),
                                );
                            }
                            let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                            rt::scoped!(VectorSharedFunctionInfoHandle, infos = VectorSharedFunctionInfoHandle::new());
                            js_frame.get_functions_handle(infos.p());
                            let mut flooded = false;
                            'outer2: while !infos.empty() {
                                'next2: {
                                    let info = *infos.back_mut();
                                    if self.is_blackboxed(DirectHandle::from_handle(info)) {
                                        break 'next2;
                                    }
                                    self.flood_with_one_shot(info, false);
                                    flooded = true;
                                    break 'outer2;
                                }
                                infos.pop_back();
                            }
                            if flooded {
                                break 'outer;
                            }
                        }
                        it.advance();
                    }
                    return true;
                }
            }
        }
        let last_step_action = self.last_step_action();
        // Clear stepping to avoid duplicate breaks.
        self.clear_stepping();
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive here
        // with interrupt-handler side effects disallowed. DeoptimizeTopmostFrame
        // above has already invalidated the interrupted frame's optimized
        // assumptions, so re-allow side effects for on_debug_break.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate(self.isolate));
        self.on_debug_break(
            <DirectHandle<FixedArray>>::from_handle(if break_points.is_null() {
                self.isolate.factory().empty_fixed_array()
            } else {
                break_points.to_handle_checked()
            }),
            last_step_action,
            break_reasons,
        );
        true
    }
}

impl DebugScope {
    pub unsafe fn construct(&self, debug: Ptr<Debug>) {
        self.m().debug = debug;
        self.m().prev =
            Ptr::new(relaxed_load_isize(debug.thread_local.current_debug_scope.p().raw()) as usize as *mut Self);
        self.no_interrupts.construct(self.debug.isolate, StackGuard::ALL_INTERRUPTS);
        self.m().terminate_on_resume = false;
        // Link recursive debugger entry.
        relaxed_store_isize(self.debug.thread_local.current_debug_scope.p().raw(), self.p().raw() as usize as isize);
        // Store the previous frame id and return value.
        self.m().break_frame_id = self.debug.break_frame_id();
        // Create the new break info. If there is no proper frames there is no break
        // frame id.
        rt::local!(it = DebuggableStackFrameIterator::construct(Isolate::Current()));
        let has_frames = !it.done();
        self.debug.m().thread_local.break_frame_id = if has_frames { it.frame().id() } else { NO_ID };
        self.debug.update_state();
    }

    pub unsafe fn set_terminate_on_resume(&self) { self.m().terminate_on_resume = true; }

    pub unsafe fn destroy(&self) {
        // Terminate on resume must have been handled by retrieving it, if this is
        // the outer scope.
        if self.terminate_on_resume {
            if self.prev.is_null() {
                self.debug.isolate.stack_guard().request_terminate_execution();
            } else {
                self.prev.set_terminate_on_resume();
            }
        }
        // Leaving this debugger entry.
        relaxed_store_isize(self.debug.thread_local.current_debug_scope.p().raw(), self.prev.raw() as usize as isize);
        // Restore to the previous break state.
        self.debug.m().thread_local.break_frame_id = self.break_frame_id;
        self.debug.update_state();
        self.no_interrupts.destroy();
    }
}

impl ReturnValueScope {
    pub unsafe fn construct(&self, debug: Ptr<Debug>) {
        self.m().debug = debug;
        self.m().return_value = Handle::<Object>::new();
        self.m().return_value = self.debug.return_value_handle();
    }

    pub unsafe fn destroy(&self) { self.debug.set_return_value(self.return_value.deref_object()); }
}

impl Debug {
    pub unsafe fn update_debug_infos_for_execution_mode(&self) {
        // Walk all debug infos and update their execution mode if it is different
        // from the isolate execution mode.
        let current_debug_execution_mode = self.isolate.debug_execution_mode();
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let it = DebugInfoCollectionIterator::new(self.debug_infos.p());
        while it.has_next() {
            let debug_info = Handle_2::with_object(it.next(), self.isolate);
            if debug_info.has_instrumented_bytecode_array()
                && debug_info.debug_execution_mode() != current_debug_execution_mode
            {
                // DCHECK(debug_info->shared()->has_bytecode_array());
                if matches!(current_debug_execution_mode, ExecutionMode::Breakpoints) {
                    self.clear_side_effect_checks(DirectHandle::from_handle(debug_info));
                    self.apply_break_points(debug_info);
                } else {
                    self.clear_break_points(debug_info);
                    self.apply_side_effect_checks(DirectHandle::from_handle(debug_info));
                }
            }
            it.advance();
        }
    }

    pub unsafe fn set_terminate_on_resume(&self) {
        let scope =
            Ptr::new(acquire_load_isize(self.thread_local.current_debug_scope.p().raw()) as usize as *mut DebugScope);
        check_not_null!(scope, c"(scope) != nullptr");
        scope.set_terminate_on_resume();
    }

    pub unsafe fn start_side_effect_check_mode(&self) {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::Breakpoints));
        self.isolate.set_debug_execution_mode(ExecutionMode::SideEffects);
        self.update_hook_on_function_call();
        self.m().side_effect_check_failed = false;
        // DCHECK(!temporary_objects);
        self.temporary_objects.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<TemporaryObjectsTracker>()).cast::<TemporaryObjectsTracker>();
            *p.m() = rt::zeroed!(TemporaryObjectsTracker);
            p.construct();
            p
        });
        self.isolate.heap_mut().add_heap_object_allocation_tracker(self.temporary_objects.get().cast());
        let current_match_info = <DirectHandle<RegExpMatchInfo>>::with_object(
            self.isolate.native_context().regexp_last_match_info(),
            self.isolate,
        );
        let register_count = current_match_info.number_of_capture_registers();
        self.m().regexp_match_info = indirect_handle_with_isolate(
            RegExpMatchInfo::make(
                self.isolate,
                JSRegExp::capture_count_for_registers(register_count),
                AllocationType::Young,
            ),
            self.isolate,
        );
        // DCHECK_EQ(regexp_match_info->number_of_capture_registers(),
        //     current_match_info->number_of_capture_registers());
        self.regexp_match_info
            .set_last_subject(current_match_info.last_subject(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.regexp_match_info.set_last_input(current_match_info.last_input(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        <TaggedArrayBase<RegExpMatchInfo, Smi>>::copy_elements(
            self.isolate,
            self.regexp_match_info.deref(),
            0,
            current_match_info.deref(),
            0,
            register_count as u32,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Update debug infos to have correct execution mode.
        self.update_debug_infos_for_execution_mode();
    }

    pub unsafe fn stop_side_effect_check_mode(&self) {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        if self.side_effect_check_failed {
            rt::dcheck!(self.isolate.has_exception());
            // DCHECK_IMPLIES(v8_flags.strict_termination_checks, isolate->is_execution_terminating());
            // Convert the termination exception into a regular exception.
            self.isolate.cancel_terminate_execution();
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_eval_error(MessageTemplate::NoSideEffectDebugEvaluate).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
        }
        self.isolate.set_debug_execution_mode(ExecutionMode::Breakpoints);
        self.update_hook_on_function_call();
        self.m().side_effect_check_failed = false;
        // DCHECK(temporary_objects);
        self.isolate.heap_mut().remove_heap_object_allocation_tracker(self.temporary_objects.get().cast());
        self.temporary_objects.reset::<(), (), (), ()>(Ptr::null());
        self.isolate.native_context().set_regexp_last_match_info(self.regexp_match_info.deref());
        self.m().regexp_match_info = Handle_2::<RegExpMatchInfo>::null();
        // Update debug infos to have correct execution mode.
        self.update_debug_infos_for_execution_mode();
    }

    pub unsafe fn apply_side_effect_checks(&self, debug_info: DirectHandle<DebugInfo>) {
        // DCHECK(debug_info->has_instrumented_bytecode_array());
        let debug_bytecode =
            Handle_2::with_object(debug_info.debug_bytecode_array_with_isolate(self.isolate), self.isolate);
        DebugEvaluate::apply_side_effect_checks(debug_bytecode);
        debug_info.set_debug_execution_mode(ExecutionMode::SideEffects);
    }

    pub unsafe fn clear_side_effect_checks(&self, debug_info: DirectHandle<DebugInfo>) {
        // DCHECK(debug_info->has_instrumented_bytecode_array());
        let debug_bytecode =
            Handle_2::with_object(debug_info.debug_bytecode_array_with_isolate(self.isolate), self.isolate);
        let original = <DirectHandle<BytecodeArray>>::with_object(
            debug_info.original_bytecode_array_isolate(self.isolate),
            self.isolate,
        );
        rt::object!(it = BytecodeArrayIterator::construct(debug_bytecode, 0));
        while !it.done() {
            // Restore from original. This may copy only the scaling prefix, which is
            // correct, since we patch scaling prefixes to debug breaks if exists.
            debug_bytecode.set(it.current_offset(), original.get(it.current_offset()));
            it.advance();
        }
    }

    pub unsafe fn perform_side_effect_check(
        &self,
        function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate));
        let mut is_compiled_scope = function.shared().is_compiled_scope_isolate(self.isolate);
        if !function.is_compiled(IsolateForSandbox::from_isolate(self.isolate))
            && !Compiler::compile(self.isolate, function, ClearExceptionFlag::KEEP_EXCEPTION, is_compiled_scope.p())
        {
            return false;
        }
        rt::dcheck!(is_compiled_scope.is_compiled());
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), self.isolate);
        let debug_info = <DirectHandle<DebugInfo>>::from_handle(self.get_or_create_debug_info(shared));
        let side_effect_state = debug_info.get_side_effect_state(self.isolate);
        if shared.has_builtin_id() {
            self.prepare_builtin_for_side_effect_check(self.isolate, shared.builtin_id());
        }
        match side_effect_state {
            SideEffectState::HasSideEffects => {
                if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                    printf(
                        c"[debug-evaluate] Function %s failed side effect check.\n".p(),
                        rt::va!(rt::scoped(function.shared().debug_name_c_str()).0.get()),
                    );
                }
                self.m().side_effect_check_failed = true;
                // Throw an uncatchable termination exception.
                self.isolate.terminate_execution();
                false
            }
            SideEffectState::RequiresRuntimeChecks => {
                if !shared.has_bytecode_array() {
                    return self.perform_side_effect_check_for_object(receiver);
                }
                // If function has bytecode array then prepare function for debug
                // execution to perform runtime side effect checks.
                // DCHECK(shared->is_compiled());
                self.prepare_function_for_debug_execution(shared);
                self.apply_side_effect_checks(debug_info);
                true
            }
            SideEffectState::HasNoSideEffect => true,
            SideEffectState::NotComputed => unreachable!(),
        }
    }

    pub unsafe fn return_value_handle(&self) -> Handle<Object> { handle(self.thread_local.return_value, self.isolate) }

    pub unsafe fn prepare_builtin_for_side_effect_check(&self, isolate: Ptr<Isolate>, id: Builtin) {
        match id {
            builtin::StringPrototypeMatch
            | builtin::StringPrototypeSearch
            | builtin::StringPrototypeSplit
            | builtin::StringPrototypeMatchAll
            | builtin::StringPrototypeReplace
            | builtin::StringPrototypeReplaceAll => {
                if Protectors::is_regexp_species_lookup_chain_intact(self.isolate) {
                    // Force RegExps to go slow path so that we have a chance to perform
                    // side-effect checks for the functions for Symbol.match,
                    // Symbol.matchAll, Symbol.search, Symbol.split and Symbol.replace.
                    if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
                        printf(c"[debug-evaluate] invalidating protector cell for RegExps\n".p(), rt::va!());
                    }
                    Protectors::invalidate_regexp_species_lookup_chain(self.isolate);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn perform_side_effect_check_for_accessor(
        &self,
        accessor_info: DirectHandle<AccessorInfo>,
        holder: DirectHandle<Object, Handle<Object>>,
        component: AccessorComponent,
    ) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        // List of allowlisted internal accessors can be found in accessors.h.
        let side_effect_type: SideEffectType = if matches!(component, AccessorComponent::ACCESSOR_SETTER) {
            accessor_info.setter_side_effect_type()
        } else {
            accessor_info.getter_side_effect_type()
        };
        match side_effect_type {
            SideEffectType::HasNoSideEffect => {
                // We do not support setter accessors with no side effects, since
                // calling set accessors go through a store bytecode. Store bytecodes
                // are considered to cause side effects (to non-temporary objects).
                rt::dcheck!(!matches!(component, AccessorComponent::ACCESSOR_SETTER));
                return true;
            }
            SideEffectType::HasSideEffectToReceiver => {
                // For the setter case receiver is the holder but for the getter case
                // the actual receiver is not available. So, for getters we treat this
                // side effect type as "has side effect to holder".
                // DCHECK(!holder.is_null());
                if self.perform_side_effect_check_for_object(holder) {
                    return true;
                }
                return false;
            }
            SideEffectType::HasSideEffect => {}
        }
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(
                c"[debug-evaluate] API Native Accessor Callback (%s) '".p(),
                rt::va!(
                    (if matches!(component, AccessorComponent::ACCESSOR_GETTER) {
                        Ptr::new(rt::literal(b"getter\0"))
                    } else {
                        Ptr::new(rt::literal(b"setter\0"))
                    })
                    .cast::<i8>()
                ),
            );
            short_print(accessor_info.name().base.base, *stdout.p());
            printf(c"' may cause side effect.\n".p(), rt::va!());
        }
        self.m().side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        self.isolate.terminate_execution();
        false
    }

    /// Make a one-time exception for a next call to given side-effectful API
    /// function.
    pub unsafe fn ignore_side_effects_on_next_call_to(&self, function: Handle_2<FunctionTemplateInfo>) {
        // DCHECK(function->has_side_effects());
        // There must be only one such call handler info.
        check!(
            self.ignore_side_effects_for_function_template_info.base.is_null(),
            c"ignore_side_effects_for_function_template_info_.is_null()"
        );
        self.m().ignore_side_effects_for_function_template_info = function;
    }

    pub unsafe fn perform_side_effect_check_for_callback(&self, function: Handle_2<FunctionTemplateInfo>) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        // If an empty |function| handle is passed here then it means that
        // the callback IS side-effectful (see CallApiCallbackWithSideEffects
        // builtin).
        if !function.base.is_null() && !function.has_side_effects() {
            return true;
        }
        if !self.ignore_side_effects_for_function_template_info.base.is_null() {
            // If the |ignore_side_effects_for_function_template_info| is set then
            // the next API callback call must be made to this function.
            check!(
                self.ignore_side_effects_for_function_template_info.base.is_identical_to_handle_base(function.base),
                c"ignore_side_effects_for_function_template_info_.is_identical_to( function)"
            );
            self.m().ignore_side_effects_for_function_template_info = Handle_2::<FunctionTemplateInfo>::new();
            return true;
        }
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(c"[debug-evaluate] FunctionTemplateInfo may cause side effect.\n".p(), rt::va!());
        }
        self.m().side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        self.isolate.terminate_execution();
        false
    }

    pub unsafe fn perform_side_effect_check_for_interceptor(
        &self,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        // Empty InterceptorInfo represents operations that do produce side effects.
        if !interceptor_info.is_null() {
            if interceptor_info.has_no_side_effect() {
                return true;
            }
        }
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(c"[debug-evaluate] API Interceptor may cause side effect.\n".p(), rt::va!());
        }
        self.m().side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        self.isolate.terminate_execution();
        false
    }

    pub unsafe fn fail_side_effect_check_for_deferred_module_evaluation(&self) {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        // Evaluating a deferred module mutates the module graph (status, top-level
        // capability) before any of its code runs, so it has to be rejected before
        // Module::evaluate is called. Terminating later, from inside the module
        // body, would be recorded as the module's evaluation error.
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(c"[debug-evaluate] Deferred module evaluation may cause side effect.\n".p(), rt::va!());
        }
        self.m().side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        self.isolate.terminate_execution();
    }

    pub unsafe fn perform_side_effect_check_at_bytecode(&self, frame: Ptr<InterpretedFrame>) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        let shared = frame.function().shared();
        let debug_info = self.try_get_debug_info(shared);
        sbxcheck!(
            debug_info.base.base.base.base.base.has_value() && debug_info.value_mut().has_instrumented_bytecode_array(),
            c"debug_info.has_value() && debug_info.value()->HasInstrumentedBytecodeArray()"
        );
        let debug_bytecode = debug_info.value_mut().debug_bytecode_array_with_isolate(self.isolate);
        let _cmp = cmp_eq_impl_5(debug_bytecode, frame.get_bytecode_array());
        rt::check!(_cmp, v8_fatal, c"debug_bytecode == frame->GetBytecodeArray()");
        let bytecode_array = debug_info.value_mut().original_bytecode_array_isolate(self.isolate);
        let offset = frame.get_bytecode_offset();
        rt::object!(bytecode_iterator = BytecodeArrayIterator::construct(handle(bytecode_array, self.isolate), offset));
        let bytecode = bytecode_iterator.current_bytecode();
        if Bytecodes::is_call_runtime(bytecode) {
            let id: FunctionId = if matches!(bytecode, Bytecode::InvokeIntrinsic) {
                bytecode_iterator.get_intrinsic_id_operand(0)
            } else {
                bytecode_iterator.get_runtime_id_operand(0)
            };
            if DebugEvaluate::is_side_effect_free_intrinsic(id) {
                return true;
            }
            self.m().side_effect_check_failed = true;
            // Throw an uncatchable termination exception.
            self.isolate.terminate_execution();
            return false;
        }
        let reg: Register = match bytecode {
            Bytecode::StaCurrentContextSlotNoCell => Register::current_context(),
            _ => bytecode_iterator.get_register_operand(0),
        };
        let object = DirectHandle::<Object, Handle<Object>>::with_object_object(
            frame.read_interpreter_register(reg.index()),
            self.isolate,
        );
        self.perform_side_effect_check_for_object(object)
    }

    pub unsafe fn perform_side_effect_check_for_object(&self, object: DirectHandle<Object, Handle<Object>>) -> bool {
        rt::dcheck!(matches!(self.isolate.debug_execution_mode(), ExecutionMode::SideEffects));
        // We expect no side-effects for primitives.
        if is_number(object.deref_object()) {
            return true;
        }
        if is_name(object.deref_object()) {
            return true;
        }
        if self.temporary_objects.has_object(cast::<HeapObject, Object, _, _>(object)) {
            return true;
        }
        if V8_FLAGS.trace_side_effect_free_debug_evaluate.to_value() {
            printf(c"[debug-evaluate] failed runtime side effect check.\n".p(), rt::va!());
        }
        self.m().side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        self.isolate.terminate_execution();
        false
    }

    pub unsafe fn set_temporary_object_tracking_disabled(&self, disabled: bool) {
        if self.temporary_objects.to_bool() {
            self.temporary_objects.m().disabled = disabled;
        }
    }

    pub unsafe fn get_temporary_object_tracking_disabled(&self) -> bool {
        if self.temporary_objects.to_bool() {
            return self.temporary_objects.disabled;
        }
        false
    }

    pub unsafe fn is_temporary_object(&self, object: DirectHandle<HeapObject>) -> bool {
        if self.temporary_objects.to_bool() {
            return self.temporary_objects.has_object(object);
        }
        false
    }

    pub unsafe fn prepare_restart_frame(&self, frame: Ptr<JavaScriptFrame>, inlined_frame_index: i32) {
        if frame.is_optimized() {
            Deoptimizer::deoptimize_function(frame.function(), LazyDeoptimizeReason::Debugger, frame.lookup_code());
        }
        self.m().thread_local.restart_frame_id = frame.id();
        self.m().thread_local.restart_inline_frame_index = inlined_frame_index;
        // TODO(crbug.com/1303521): A full "StepInto" is probably not needed. Get the
        // necessary bits out of PrepareSTep into a separate method or fold them
        // into Debug::prepare_restart_frame.
        self.prepare_step(StepAction::StepInto);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/debug/debug.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
