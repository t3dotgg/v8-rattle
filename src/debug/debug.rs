// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug.cc, src/debug/debug.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::imports::stdout;
use crate::include::{v8_context, v8_isolate};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_object::SideEffectType;
use crate::lib::tree;
use crate::lib::atomic::{AtomicBaseBool, atomic};
use crate::lib::functional::{__policy_storage, function, function_84};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    MapI32UnorderedSet, MapUsizeUsize, __map_const_iterator, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrTemporaryObjectsTracker, allocator};
use crate::lib::optional::{OptionalMoveBaseExceptionScope, optional, optional_2};
use crate::lib::set::SetAccessorPair;
use crate::lib::tree::{TreeConstIteratorUsizeValueTypeUsize, TreeNodeAccessorPair, TreeNodeUsizeUsize};
use crate::lib::unordered_map::{UnorderedMapUsizePtr, eq, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::vector::{
    VectorAccessorPairHandlePairAllocator, VectorBreakLocationAllocator_2, VectorI32Allocator, VectorIsCompiledScope,
    VectorJSFunctionHandleAllocator, VectorSharedFunctionInfoHandleAllocator, VectorUsizePtrAllocator,
};
use crate::opaque::{AllowAllocationTag, CreateSourcePositionsTag, HeapObjectSizeTag, PerformHeapLimitCheckTag};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_isize, relaxed_store_isize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_not_null, cmp_eq_impl_i32, cmp_eq_impl_ptr_5, cmp_eq_impl_tagged_tagged, unreachable, v8_fatal,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_array_gen::{Call, Call_2};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::assert_scope::{
    AllowJavascriptExecution, AllowSideEffectsInInterruptHandler, DisallowJavascriptExecution,
    PerThreadAssertScopeEmpty,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, FUNCTION_ENTRY_BYTECODE_OFFSET, FUNCTION_LITERAL_ID_TOP_LEVEL,
    GarbageCollectionReason, HeapObjectReferenceType, MAX_INT, MinimumCapacity, NO_ID, NO_SOURCE_POSITION,
    RELAXED_LOAD, RELAXED_STORE, SYSTEM_POINTER_SIZE, StackFrameId,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging::cmp_eq_impl_code_kind;
use crate::src::debug::debug_interface;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::{RedirectActiveFunctions, RedirectActiveFunctionsMode};
use crate::src::debug::debug_interface::{
    ActionAfterInstrumentation, BreakReason, DebugDelegate, DebugDelegateVtable, ExceptionType,
};
use crate::src::debug::interface_types::{BreakLocationType, Location};
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, CommonFrameWithJSLinkageVtable, DebuggableStackFrameIterator,
    FrameSummaries, FrameSummary, InterpretedFrame, JavaScriptFrame, JavaScriptFrameSummary, JavaScriptFrameVtable,
    JavaScriptStackFrameIterator, StackFrame, StackFrameIterator, StackFrameIteratorBase, UnoptimizedJSFrame,
    WasmFrame, WasmFrameSummary,
};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::isolate::{CatchType, ExceptionScope, ExecutionAccess, Isolate, PromiseHandler, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap, HeapObjectAllocationTracker, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, checked_cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{
    BreakPoint, BreakPointInfo, CoverageInfo, DebugInfo, DebugScriptScopeInfo, DebuggerHints, ExecutionMode,
    SideEffectState,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::{is_async_function, is_generator_function};
use crate::src::objects::hash_table::{
    BaseShape, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase,
};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_code_heap_object, is_feedback_vector_heap_object, is_fixed_array,
    is_function_template_info, is_js_function, is_js_function_heap_object, is_js_generator_object_heap_object,
    is_js_object_heap_object, is_js_promise, is_js_receiver, is_name, is_script, is_script_heap_object,
    is_shared_function_info_heap_object, is_weak_array_list_heap_object, is_weak_fixed_array,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{AccessorComponent, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined, is_undefined_object};
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::script::{OffsetFlag, Script, ScriptIterator, ScriptPositionInfo, ScriptType};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedCoverageInfo, TaggedHeapObject, TaggedMaybeObject, TaggedObject, make_weak,
};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::UnionHeapObject;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq, sbxcheck_ge};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::print_f;
use crate::src::wasm::wasm_debug;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCodeRefScope};
use crate::src::wasm::wasm_objects::{
    WasmExportedFunctionData, WasmInstanceObject, WasmModuleObject, WasmScript, WasmTrustedInstanceData,
};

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
    pub const LastStepAction: Self = Self::StepInto;
}

impl StepAction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn step_action(number: i8) -> Self {
        if !matches!(number, -1..=2) {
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
    pub const fn exception_break_type(number: u32) -> Self {
        if !matches!(number, 0..=1) {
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
    pub abstract_code: Handle<AbstractCode>,
    pub code_offset: i32,
    pub type_: DebugBreakType,
    pub position: i32,
    pub generator_obj_reg_index: i32,
    pub generator_suspend_id: i32,
}

impl BreakLocation {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).abstract_code = (*p1).abstract_code;
        (*this).code_offset = (*p1).code_offset;
        (*this).type_ = (*p1).type_;
        (*this).position = (*p1).position;
        (*this).generator_obj_reg_index = (*p1).generator_obj_reg_index;
        (*this).generator_suspend_id = (*p1).generator_suspend_id;
        this
    }
}

impl AssignMove<*mut BreakLocation, (), ()> for BreakLocation {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { BreakLocation::assign_move(this, p1) }
}

impl BreakLocation {
    #[inline]
    pub unsafe fn invalid() -> Self { Self::new(-1, DebugBreakType::NOT_DEBUG_BREAK) }

    #[inline]
    pub unsafe fn is_suspend(this: *const Self) -> bool {
        matches!((*this).type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND)
    }

    #[inline]
    pub unsafe fn is_return(this: *const Self) -> bool {
        matches!((*this).type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN)
    }

    #[inline]
    pub unsafe fn is_return_or_suspend(this: *const Self) -> bool {
        (*this).type_ as i32 >= DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN as i32
    }

    #[inline]
    pub unsafe fn is_call(this: *const Self) -> bool {
        matches!((*this).type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL)
    }

    #[inline]
    pub unsafe fn is_debug_break_slot(this: *const Self) -> bool {
        (*this).type_ as i32 >= DebugBreakType::DEBUG_BREAK_SLOT as i32
    }

    #[inline]
    pub unsafe fn is_debugger_statement(this: *const Self) -> bool {
        matches!((*this).type_, DebugBreakType::DEBUGGER_STATEMENT)
    }

    #[inline]
    pub unsafe fn is_debug_break_at_entry(this: *const Self) -> bool {
        matches!((*this).type_, DebugBreakType::DEBUG_BREAK_AT_ENTRY)
    }

    #[inline]
    pub unsafe fn generator_suspend_id(this: *mut Self) -> i32 { (*this).generator_suspend_id }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position }

    #[inline]
    pub unsafe fn with_abstract_code(
        abstract_code: Handle<AbstractCode>,
        type_: DebugBreakType,
        code_offset: i32,
        position: i32,
        generator_obj_reg_index: i32,
        generator_suspend_id: i32,
    ) -> Self {
        Self { abstract_code, code_offset, type_, position, generator_obj_reg_index, generator_suspend_id }
    }

    #[inline]
    pub unsafe fn new(position: i32, type_: DebugBreakType) -> Self {
        Self {
            abstract_code: Handle::<AbstractCode>::new(),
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
    pub debug_info: Handle<DebugInfo>,
    pub break_index: i32,
    pub position: i32,
    pub statement_position: i32,
    pub source_position_iterator: SourcePositionTableIterator,
    pub bytecode_iterator: BytecodeArrayIterator,
}

impl BreakIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayIterator::destroy(&raw mut (*this).bytecode_iterator); }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool {
        SourcePositionTableIterator::done(&raw const (*this).source_position_iterator)
    }

    #[inline]
    pub unsafe fn skip_to(this: *mut Self, mut count: i32) {
        while {
            let v = count;
            count = v.wrapping_sub(1);
            v
        } > 0
        {
            Self::next(this);
        }
    }

    #[inline]
    pub unsafe fn code_offset(this: *mut Self) -> i32 {
        SourcePositionTableIterator::code_offset(&raw const (*this).source_position_iterator)
    }

    #[inline]
    pub unsafe fn break_index(this: *const Self) -> i32 { (*this).break_index }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position }

    #[inline]
    pub unsafe fn statement_position(this: *const Self) -> i32 { (*this).statement_position }
}

impl rt::Destroy for BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakIterator) { BreakIterator::destroy(this) }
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
    pub isolate: *mut Isolate,
    pub list: VectorUsizePtrAllocator,
    pub map: UnorderedMapUsizePtr,
}

impl DebugInfoCollection {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapUsizePtr::destroy(&raw mut (*this).map);
        VectorUsizePtrAllocator::destroy(&raw mut (*this).list);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoCollectionIterator {
    pub collection: *mut DebugInfoCollection,
    /// `int` because deletion may rewind to -1.
    pub index: i32,
}

impl DebugInfoCollectionIterator {
    #[inline]
    pub unsafe fn new(collection: *mut DebugInfoCollection) -> Self { Self { collection, index: 0 } }

    #[inline]
    pub unsafe fn has_next(self) -> bool {
        self.index < VectorUsizePtrAllocator::size(&raw const (*self.collection).list) as i32
    }

    #[inline]
    pub unsafe fn next(self) -> Tagged<DebugInfo> {
        if !self.has_next() {
            return <Tagged<DebugInfo>>::new();
        }
        DebugInfoCollection::entry_as_debug_info(self.collection, self.index as usize)
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).index = (*this).index.wrapping_add(1); }

    #[inline]
    pub unsafe fn delete_next(this: *mut Self) {
        DebugInfoCollection::delete_index((*this).collection, (*this).index as usize);
        (*this).index = (*this).index.wrapping_sub(1); // `Advance` must be called next.
    }
}

impl DebugInfoCollection {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate, list: VectorUsizePtrAllocator::new(), map: UnorderedMapUsizePtr::new() }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VectorUsizePtrAllocator::size(&raw const (*this).list) }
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
    pub debug_delegate: *mut DebugDelegate,
    /// Debugger is active, i.e. there is a debug event listener attached.
    /// This field is atomic because background compilation jobs can read it
    /// through Isolate::needs_detailed_optimized_code_line_info.
    pub is_active: atomic<bool, AtomicBaseBool>,
    /// Debugger needs to be notified on every new function call.
    /// Used for stepping and read-only checks
    pub hook_on_function_call: bool,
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
    pub temporary_objects: UniquePtrTemporaryObjectsTracker,
    pub regexp_match_info: Handle<RegExpMatchInfo>,
    /// Storage location for registers when handling debug break calls
    pub thread_local: DebugThreadLocal,
    /// This is a global handle, lazily initialized.
    pub wasm_scripts_with_break_points: Handle<WeakArrayList>,
    /// Ephemeron table caching DebugScriptScopeInfo for Scripts.
    /// This is a global handle, lazily initialized.
    pub script_scope_infos: Handle<EphemeronHashTable>,
    /// Ephemeron table mapping Scripts to WeakArrayLists of NativeContexts.
    /// This is a global handle, lazily initialized.
    /// Unlike script_scope_infos, this intentionally survives Debug::unload():
    /// it is populated regardless of whether a delegate is attached, since it has
    /// to be able to reconstruct the mapping on a later Debugger.enable.
    pub script_to_contexts: Handle<EphemeronHashTable>,
    /// This is a part of machinery for allowing to ignore side effects for one
    /// call to this API function. See Function::new_instance_with_side_effect_type().
    /// Since the FunctionTemplateInfo is allowlisted right before the call to
    /// constructor there must be never more than one such object at a time.
    pub ignore_side_effects_for_function_template_info: Handle<FunctionTemplateInfo>,
    pub isolate: *mut Isolate,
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
    pub scheduled_break_on_next_function_call: EnumSet<BreakReason>,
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
    pub unsafe fn wasm_scripts_with_break_points(this: *const Self) -> DirectHandle<WeakArrayList> {
        DirectHandle::<WeakArrayList>::from_handle((*this).wasm_scripts_with_break_points)
    }

    #[inline]
    pub unsafe fn init_thread(this: *mut Self, lock: *const ExecutionAccess) { Self::thread_init(this); }

    #[inline]
    pub unsafe fn check_execution_state(this: *mut Self) -> bool { Self::is_active(this) }

    /// Flags and states.
    #[inline]
    pub unsafe fn is_active(this: *const Self) -> bool { AtomicBaseBool::to_bool(&raw const (*this).is_active.base) }

    #[inline]
    pub unsafe fn in_debug_scope(this: *const Self) -> bool {
        relaxed_load_isize(&raw const (*this).thread_local.current_debug_scope) != 0
    }

    #[inline]
    pub unsafe fn needs_check_on_function_call(this: *const Self) -> bool { (*this).hook_on_function_call }

    #[inline]
    pub unsafe fn set_break_points_active(this: *mut Self, v: bool) { (*this).break_points_active = v; }

    #[inline]
    pub unsafe fn break_points_active(this: *const Self) -> bool { (*this).break_points_active }

    #[inline]
    pub unsafe fn break_frame_id(this: *mut Self) -> StackFrameId { (*this).thread_local.break_frame_id }

    #[inline]
    pub unsafe fn return_value(this: *mut Self) -> TaggedObject { (*this).thread_local.return_value }

    #[inline]
    pub unsafe fn set_return_value(this: *mut Self, value: TaggedObject) { (*this).thread_local.return_value = value; }

    /// Support for embedding into generated code.
    #[inline]
    pub unsafe fn is_active_address(this: *mut Self) -> usize { &raw mut (*this).is_active as usize }

    #[inline]
    pub unsafe fn hook_on_function_call_address(this: *mut Self) -> usize {
        &raw mut (*this).hook_on_function_call as usize
    }

    #[inline]
    pub unsafe fn suspended_generator_address(this: *mut Self) -> usize {
        &raw mut (*this).thread_local.suspended_generator as usize
    }

    #[inline]
    pub unsafe fn last_step_action(this: *mut Self) -> StepAction { (*this).thread_local.last_step_action }

    #[inline]
    pub unsafe fn break_on_next_function_call(this: *const Self) -> bool {
        (*this).thread_local.break_on_next_function_call
    }

    #[inline]
    pub unsafe fn set_step_over_enters_functions(this: *mut Self, value: bool) {
        (*this).thread_local.step_over_enters_functions = value;
    }

    /// Whether the current StepOver enters functions selected by the delegate.
    #[inline]
    pub unsafe fn step_over_enters_functions(this: *const Self) -> bool {
        matches!((*this).thread_local.last_step_action, StepAction::StepOver)
            && (*this).thread_local.step_over_enters_functions
    }

    #[inline]
    pub unsafe fn scheduled_break_on_function_call(this: *const Self) -> bool {
        !(*this).thread_local.scheduled_break_on_next_function_call.empty_2()
    }

    #[inline]
    pub unsafe fn scheduled_break_on_next_function_call(this: *const Self) -> EnumSet<BreakReason> {
        (*this).thread_local.scheduled_break_on_next_function_call
    }

    /// Raw state, for Debug-internal checks right after a delegate callback
    /// returns while a DebugScope is still on the stack (e.g.
    /// on_instrumentation_break).
    #[inline]
    pub unsafe fn has_scheduled_restart_frame(this: *const Self) -> bool {
        (*this).thread_local.restart_frame_id != NO_ID
    }

    /// For code that runs JS or unwinds frames. False while a DebugScope is
    /// active, so embedder JS that runs from inspector notifications does not see
    /// the pending restart.
    #[inline]
    pub unsafe fn is_restart_frame_scheduled(this: *const Self) -> bool {
        !Self::in_debug_scope(this) && Self::has_scheduled_restart_frame(this)
    }

    #[inline]
    pub unsafe fn should_restart_frame(this: *const Self, id: StackFrameId) -> bool {
        Self::is_restart_frame_scheduled(this) && (*this).thread_local.restart_frame_id == id
    }

    #[inline]
    pub unsafe fn clear_restart_frame(this: *mut Self) {
        (*this).thread_local.restart_frame_id = NO_ID;
        (*this).thread_local.restart_inline_frame_index = -1;
    }

    #[inline]
    pub unsafe fn restart_inline_frame_index(this: *const Self) -> i32 {
        (*this).thread_local.restart_inline_frame_index
    }

    #[inline]
    pub unsafe fn break_disabled(this: *const Self) -> bool { (*this).break_disabled }

    /// For functions in which we cannot set a break point, use a canonical
    /// source position for break points.
    pub const BREAK_AT_ENTRY_POSITION: i32 = 0;

    /// Use -1 to encode instrumentation breakpoints.
    pub const INSTRUMENTATION_ID: i32 = -1;

    #[inline]
    pub unsafe fn isolate_id(this: *const Self) -> usize { (*this).isolate_id }

    #[inline]
    pub unsafe fn set_isolate_id(this: *mut Self, id: usize) { (*this).isolate_id = id; }

    #[inline]
    pub unsafe fn ignore_events(this: *const Self) -> bool {
        (*this).is_suppressed
            || !AtomicBaseBool::to_bool(&raw const (*this).is_active.base)
            || matches!(Isolate::debug_execution_mode((*this).isolate), ExecutionMode::SideEffects)
    }

    #[inline]
    pub unsafe fn clear_suspended_generator(this: *mut Self) {
        TaggedObject::assign(&raw mut (*this).thread_local.suspended_generator, Smi::zero().base);
    }

    #[inline]
    pub unsafe fn has_suspended_generator(this: *const Self) -> bool {
        (*this).thread_local.suspended_generator.base.ne(Smi::zero().base)
    }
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
            scheduled_break_on_next_function_call: <EnumSet<BreakReason>>::new(),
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
    pub debug: *mut Debug,
    /// Previous scope if entered recursively.
    pub prev: *mut DebugScope,
    /// Previous break frame id.
    pub break_frame_id: StackFrameId,
    pub no_interrupts: PostponeInterruptsScope,
    /// This is used as a boolean.
    pub terminate_on_resume: bool,
}

impl rt::Destroy for DebugScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugScope) { DebugScope::destroy(this) }
}

/// This scope is used to handle return values in nested debug break points.
/// When there are nested debug breaks, we use this to restore the return
/// value to the previous state. This is not merged with DebugScope because
/// return_value will not be cleared when we use DebugScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValueScope {
    pub debug: *mut Debug,
    /// Previous result.
    pub return_value: Handle<Object>,
}

impl rt::Destroy for ReturnValueScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnValueScope) { ReturnValueScope::destroy(this) }
}

/// Stack allocated class for disabling break.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBreak {
    pub debug: *mut Debug,
    pub previous_break_disabled: bool,
}

impl DisableBreak {
    #[inline]
    pub unsafe fn new(debug: *mut Debug, disable: bool) -> Self {
        let this = Self { debug, previous_break_disabled: (*debug).break_disabled };
        (*this.debug).break_disabled = disable;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).debug).break_disabled = (*this).previous_break_disabled; }
}

impl rt::Destroy for DisableBreak {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBreak) { DisableBreak::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for DisableBreak {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DisableBreak::destroy(this) }
}

/// Stack allocated class for disabling temporary object tracking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableTemporaryObjectTracking {
    pub debug: *mut Debug,
    pub previous_tracking_disabled: bool,
}

impl DisableTemporaryObjectTracking {
    #[inline]
    pub unsafe fn new(debug: *mut Debug) -> Self {
        let this = Self { debug, previous_tracking_disabled: Debug::get_temporary_object_tracking_disabled(debug) };
        Debug::set_temporary_object_tracking_disabled(this.debug, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Debug::set_temporary_object_tracking_disabled((*this).debug, (*this).previous_tracking_disabled);
    }
}

impl New<*mut Debug, false, (), (), (), false> for DisableTemporaryObjectTracking {
    #[inline(always)]
    unsafe fn new(debug: *mut Debug) -> Self { DisableTemporaryObjectTracking::new(debug) }
}

impl Destroy<(), (), (), 0, 0, 0> for DisableTemporaryObjectTracking {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DisableTemporaryObjectTracking::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuppressDebug {
    pub debug: *mut Debug,
    pub old_state: bool,
}

impl SuppressDebug {
    #[inline]
    pub unsafe fn new(debug: *mut Debug) -> Self {
        let this = Self { debug, old_state: (*debug).is_suppressed };
        (*this.debug).is_suppressed = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).debug).is_suppressed = (*this).old_state; }
}

impl rt::Destroy for SuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuppressDebug) { SuppressDebug::destroy(this) }
}

impl New<*mut Debug, false, (), (), (), false> for SuppressDebug {
    #[inline(always)]
    unsafe fn new(debug: *mut Debug) -> Self { SuppressDebug::new(debug) }
}

impl Destroy<(), (), (), 0, 0, 0> for SuppressDebug {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SuppressDebug::destroy(this) }
}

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

impl TemporaryObjectsTracker {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut HeapObjectAllocationTracker) = HeapObjectAllocationTracker::new();
        (*this).base.vptr = &raw const TEMPORARY_OBJECTS_TRACKER_VTABLE.0.0.slots as *const rt::Table;
        (*this).disabled = false;
        MapUsizeUsize::construct(&raw mut (*this).regions);
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEMPORARY_OBJECTS_TRACKER_VTABLE.0.0.slots as *const rt::Table;
        Mutex::destroy(&raw mut (*this).mutex);
        MapUsizeUsize::destroy_4::<allocator<TreeNodeUsizeUsize>>(&raw mut (*this).regions);
        HeapObjectAllocationTracker::destroy(this as *mut HeapObjectAllocationTracker);
    }

    #[inline]
    pub unsafe fn allocation_event(this: *mut Self, addr: usize, size: i32) {
        if (*this).disabled {
            Self::remove_from_regions(this, addr, addr.wrapping_add(size as usize));
            return;
        }
        Self::add_region(this, addr, addr.wrapping_add(size as usize));
    }

    #[inline]
    pub unsafe fn move_event(this: *mut Self, from: usize, to: usize, size: i32) {
        if from == to {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if Self::remove_from_regions(this, from, from.wrapping_add(size as usize)) {
            // We had the object tracked as temporary, so we will track the
            // new location as temporary, too.
            Self::add_region(this, to, to.wrapping_add(size as usize));
        } else {
            // The object we moved is a non-temporary, so the new location is also
            // non-temporary. Thus we remove everything we track there (because it
            // must have become dead).
            Self::remove_from_regions(this, to, to.wrapping_add(size as usize));
        }
    }

    #[inline]
    pub unsafe fn has_object(this: *const Self, obj: DirectHandle<HeapObject>) -> bool {
        if is_js_object_heap_object(obj.deref_heap_object())
            && JSObject::get_embedder_field_count(
                cast::<DirectHandle<HeapObject>, DirectHandle<JSObject>, JSObject, HeapObject>(obj)
                    .arrow()
                    .arrow()
                    .arrow(),
            ) != 0
        {
            // Embedder may store any pointers using embedder fields and implements
            // non trivial logic, e.g. create wrappers lazily and store pointer to
            // native object inside embedder field. We should consider all objects
            // with embedder fields as non temporary.
            return false;
        }
        let addr = HeapObject::address(obj.arrow().arrow_heap_object().arrow());
        Self::has_region_containing_object(
            this,
            addr,
            addr.wrapping_add(HeapObject::size(obj.arrow().arrow_heap_object().arrow()) as usize),
        )
    }

    #[inline]
    pub unsafe fn has_region_containing_object(this: *const Self, start: usize, end: usize) -> bool {
        // Check if there is a region that contains (overlaps) this object's space.
        let it = Self::find_overlapping_region(this, start, end, false);
        // If there is, we expect the region to contain the entire object.
        ne_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
            it,
            MapUsizeUsize::end_const_4(&raw const (*this).regions),
        )
    }

    /// This function returns any one of the overlapping regions (there might be
    /// multiple). If {include_adjacent} is true, it will also consider regions
    /// that have no overlap but are directly connected.
    #[inline]
    pub unsafe fn find_overlapping_region(
        this: *const Self,
        start: usize,
        end: usize,
        include_adjacent: bool,
    ) -> __map_const_iterator<TreeConstIteratorUsizeValueTypeUsize> {
        // Region A = [start, end) overlaps with an existing region [existing_start,
        // existing_end) iff (start <= existing_end) && (existing_start <= end).
        // Since we index {regions} by end address, we can find a candidate that
        // satisfies the first condition using lower_bound.
        if include_adjacent {
            let it = MapUsizeUsize::lower_bound_usize(&raw const (*this).regions, &raw const start);
            if eq_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
                it,
                MapUsizeUsize::end_const_4(&raw const (*this).regions),
            ) {
                return MapUsizeUsize::end_const_4(&raw const (*this).regions);
            }
            if (*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).second <= end {
                return it;
            }
        } else {
            let it = MapUsizeUsize::upper_bound_const::<TreeNodeUsizeUsize, ()>(
                &raw const (*this).regions,
                &raw const start,
            );
            if eq_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
                it,
                MapUsizeUsize::end_const_4(&raw const (*this).regions),
            ) {
                return MapUsizeUsize::end_const_4(&raw const (*this).regions);
            }
            if (*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).second < end {
                return it;
            }
        }
        MapUsizeUsize::end_const_4(&raw const (*this).regions)
    }

    #[inline]
    pub unsafe fn add_region(this: *mut Self, mut start: usize, mut end: usize) {
        // Region [start, end) can be combined with an existing region if they
        // overlap.
        loop {
            let it = Self::find_overlapping_region(this, start, end, true);
            // If there is no such region, we don't need to merge anything.
            if eq_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
                it,
                __map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::from___value_type_tree_iterator(
                    MapUsizeUsize::end_4(&raw mut (*this).regions),
                ),
            ) {
                break;
            }
            // Otherwise, we found an overlapping region. We remove the old one and
            // add the new region recursively (to handle cases where the new region
            // overlaps multiple existing ones).
            start =
                start.min((*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).second);
            end = end.max((*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).first);
            MapUsizeUsize::erase(&raw mut (*this).regions, it);
        }
        // Add the new (possibly combined) region.
        MapUsizeUsize::emplace_ref::<TreeNodeUsizeUsize, *mut usize>(
            &raw mut (*this).regions,
            &raw mut end,
            &raw mut start,
        );
    }

    #[inline]
    pub unsafe fn remove_from_regions(this: *mut Self, start: usize, end: usize) -> bool {
        // Check if we have anything that overlaps with [start, end).
        let mut it = Self::find_overlapping_region(this, start, end, false);
        if eq_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
            it,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::from___value_type_tree_iterator(
                MapUsizeUsize::end_4(&raw mut (*this).regions),
            ),
        ) {
            return false;
        }
        // We need to update all overlapping regions.
        while ne_tree_const_iterator::<usize, usize, TreeNodeUsizeUsize>(
            it,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::from___value_type_tree_iterator(
                MapUsizeUsize::end_4(&raw mut (*this).regions),
            ),
        ) {
            let existing_start =
                (*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).second;
            let existing_end =
                (*__map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::arrow(&raw const it)).first;
            // If we remove the region [start, end) from an existing region
            // [existing_start, existing_end), there can be at most 2 regions left:
            MapUsizeUsize::erase(&raw mut (*this).regions, it);
            // The one before {start} is: [existing_start, start)
            if existing_start < start {
                Self::add_region(this, existing_start, start);
            }
            // And the one after {end} is: [end, existing_end)
            if end < existing_end {
                Self::add_region(this, end, existing_end);
            }
            it = Self::find_overlapping_region(this, start, end, false);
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
        type_info: std::ptr::null(),
        slots: TemporaryObjectsTrackerVtable {
            allocation_event: TemporaryObjectsTracker::allocation_event,
            move_event: TemporaryObjectsTracker::move_event,
            update_object_size_event: |p0, p1, p2| unsafe {
                HeapObjectAllocationTracker::update_object_size_event(p0 as *mut HeapObjectAllocationTracker, p1, p2)
            },
            destroy: TemporaryObjectsTracker::destroy,
            delete: |p0| unsafe {
                TemporaryObjectsTracker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Debug {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).debug_delegate = std::ptr::null_mut::<DebugDelegate>();
        (*this).is_active = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).hook_on_function_call = false;
        (*this).is_suppressed = false;
        (*this).break_disabled = false;
        (*this).break_points_active = true;
        (*this).break_on_caught_exception = false;
        (*this).break_on_uncaught_exception = false;
        (*this).side_effect_check_failed = false;
        (*this).debug_infos = DebugInfoCollection::new(isolate);
        (*this).temporary_objects = UniquePtrTemporaryObjectsTracker::new();
        (*this).regexp_match_info = Handle::<RegExpMatchInfo>::new();
        (*this).thread_local = DebugThreadLocal::new();
        (*this).wasm_scripts_with_break_points = Handle::<WeakArrayList>::new();
        (*this).script_scope_infos = Handle::<EphemeronHashTable>::new();
        (*this).script_to_contexts = Handle::<EphemeronHashTable>::new();
        (*this).ignore_side_effects_for_function_template_info = Handle::<FunctionTemplateInfo>::new();
        (*this).isolate = isolate;
        (*this).isolate_id = 0;
        Self::thread_init(this);
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTemporaryObjectsTracker::destroy::<(), (), ()>(&raw mut (*this).temporary_objects);
        DebugInfoCollection::destroy(&raw mut (*this).debug_infos);
    }

    pub unsafe fn get_script_scope_info(
        this: *mut Self,
        script: DirectHandle<Script>,
    ) -> DirectHandle<DebugScriptScopeInfo> {
        if (*this).script_scope_infos.base.is_null() {
            return DirectHandle::new();
        }
        let obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
            (*this).script_scope_infos.arrow().arrow()
                as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
            DirectHandle::<Object>::from_direct_handle_script(script),
        );
        if is_the_hole_object(obj) {
            return DirectHandle::new();
        }
        direct_handle_tagged::<Tagged<DebugScriptScopeInfo>, DebugScriptScopeInfo>(
            cast::<TaggedObject, Tagged<DebugScriptScopeInfo>, DebugScriptScopeInfo, Object>(obj),
            (*this).isolate,
        )
    }

    pub unsafe fn set_script_scope_info(
        this: *mut Self,
        script: DirectHandle<Script>,
        info: DirectHandle<DebugScriptScopeInfo>,
    ) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut table: Handle<EphemeronHashTable> = if (*this).script_scope_infos.base.is_null() {
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                (*this).isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            )
        } else {
            (*this).script_scope_infos
        };
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            (*this).isolate,
            table,
            DirectHandle::<Object>::from_direct_handle_script(script),
            DirectHandle::<Object>::from_direct_handle_debug_script_scope_info(info),
        );
        if (*this).script_scope_infos.base.is_null() {
            (*this).script_scope_infos =
                GlobalHandles::create::<EphemeronHashTable>(Isolate::global_handles((*this).isolate), table.deref());
        } else if table.deref().base.base.ne((*this).script_scope_infos.deref().base.base) {
            GlobalHandles::destroy_with_location((*this).script_scope_infos.base.location());
            (*this).script_scope_infos =
                GlobalHandles::create::<EphemeronHashTable>(Isolate::global_handles((*this).isolate), table.deref());
        }
    }

    pub unsafe fn clear_script_scope_infos(this: *mut Self) {
        if !(*this).script_scope_infos.base.is_null() {
            GlobalHandles::destroy_with_location((*this).script_scope_infos.base.location());
            (*this).script_scope_infos = Handle::<EphemeronHashTable>::new();
        }
    }

    pub unsafe fn get_context_scripts(this: *mut Self, context_scripts: *mut MapI32UnorderedSet) {
        if (*this).script_to_contexts.base.is_null() {
            return;
        }
        let mut range =
            HashTableBase::iterate_entries((*this).script_to_contexts.arrow().arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut key = TaggedObject::new();
                if !HashTable::<EphemeronHashTable, EphemeronHashTableShape>::to_key::<BaseShape<DirectHandle<Object>>>(
                    (*this).script_to_contexts.arrow().arrow()
                        as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
                    i,
                    &raw mut key,
                ) {
                    break 'next;
                }
                let script = cast::<TaggedObject, Tagged<Script>, Script, Object>(key);
                if !Script::has_valid_source(script.arrow()) {
                    break 'next;
                }
                let contexts =
                    cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(ObjectHashTableBase::<
                        EphemeronHashTable,
                        EphemeronHashTableShape,
                    >::value_at(
                        (*this).script_to_contexts.arrow().arrow()
                            as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    ));
                let contexts_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(contexts.arrow()));
                for j in 0..contexts_len {
                    let mut heap_object = TaggedHeapObject::new();
                    if !WeakArrayList::get(contexts.arrow(), j).base.get_heap_object_if_weak(&raw mut heap_object) {
                        continue;
                    }
                    let debug_context_id = Context::debug_context_id(
                        cast::<TaggedHeapObject, Tagged<NativeContext>, NativeContext, HeapObject>(heap_object).arrow()
                            as *const Context,
                    )
                    .base;
                    if !is_smi_object(debug_context_id) {
                        continue;
                    }
                    let context_id = Smi::to_int(debug_context_id);
                    if context_id > 0 {
                        UnorderedSetI32EqualTo::insert(
                            MapI32UnorderedSet::index(context_scripts, &raw const context_id),
                            &mut Script::id(script.arrow()),
                        );
                    }
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
    }

    pub unsafe fn record_script_context(this: *mut Self, script: DirectHandle<Script>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context((*this).isolate));
        let mut list = DirectHandle::<WeakArrayList>::new();
        let mut table: Handle<EphemeronHashTable>;
        if (*this).script_to_contexts.base.is_null() {
            table = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                (*this).isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        } else {
            table = (*this).script_to_contexts;
            let obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_script(script),
            );
            if !is_the_hole_object(obj) {
                list = direct_handle_tagged::<Tagged<WeakArrayList>, WeakArrayList>(
                    cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(obj),
                    (*this).isolate,
                );
            }
        }
        if !list.is_null()
            && WeakArrayList::contains(
                list.arrow().arrow().arrow(),
                TaggedMaybeObject::from_tagged_weak::<NativeContext>(make_weak::<NativeContext>(context.deref())),
            )
        {
            return;
        }
        if list.is_null() {
            list = Factory::new_weak_array_list(Isolate::factory((*this).isolate), 1, AllocationType::Old);
        }
        list = WeakArrayList::append(
            (*this).isolate,
            list,
            MaybeObjectDirectHandle::weak_tagged(
                TaggedObject::from_tagged_impl(context.deref().base.base),
                (*this).isolate,
            ),
            AllocationType::Old,
        );
        table = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            (*this).isolate,
            table,
            DirectHandle::<Object>::from_direct_handle_script(script),
            DirectHandle::<Object>::from_direct_handle_weak_array_list(list),
        );
        if (*this).script_to_contexts.base.is_null() {
            (*this).script_to_contexts =
                GlobalHandles::create::<EphemeronHashTable>(Isolate::global_handles((*this).isolate), table.deref());
        } else if table.deref().base.base.ne((*this).script_to_contexts.deref().base.base) {
            GlobalHandles::destroy_with_location((*this).script_to_contexts.base.location());
            (*this).script_to_contexts =
                GlobalHandles::create::<EphemeronHashTable>(Isolate::global_handles((*this).isolate), table.deref());
        }
    }
}

impl BreakLocation {
    pub unsafe fn from_frame(debug_info: Handle<DebugInfo>, frame: *mut JavaScriptFrame) -> Self {
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            return Self::new(Debug::BREAK_AT_ENTRY_POSITION, DebugBreakType::DEBUG_BREAK_AT_ENTRY);
        }
        let summary: JavaScriptFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_java_script(t.live())
        };
        let offset = JavaScriptFrameSummary::code_offset(&raw const summary);
        let abstract_code =
            DirectHandle::<AbstractCode>::from_handle(JavaScriptFrameSummary::abstract_code(&raw const summary));
        rt::object!(it = BreakIterator::construct(debug_info));
        BreakIterator::skip_to(it, Self::break_index_from_code_offset(debug_info, abstract_code, offset));
        if BreakIterator::done(it) {
            return Self::invalid();
        }
        BreakIterator::get_break_location(it)
    }

    pub unsafe fn is_paused_in_js_function_entry(frame: *mut JavaScriptFrame) -> bool {
        rt::object!(summary = FrameSummary::get_innermost(frame as *const CommonFrame));
        FrameSummary::code_offset(summary) == FUNCTION_ENTRY_BYTECODE_OFFSET
    }
}

impl Debug {
    pub unsafe fn check_break_points_for_locations(
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        break_locations: *mut VectorBreakLocationAllocator_2,
        has_break_points: *mut bool,
    ) -> MaybeDirectHandle<FixedArray> {
        let break_points_hit = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            DebugInfo::get_break_point_count(debug_info.arrow().arrow(), (*this).isolate),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut break_points_hit_count: u32 = 0;
        let mut has_break_points_at_all = false;
        let mut i: usize = 0;
        while i < VectorBreakLocationAllocator_2::size(break_locations) {
            let mut location_has_break_points = false;
            let check_result = MaybeDirectHandle::<FixedArray>::from_maybe_handle(Self::check_break_points(
                this,
                debug_info,
                VectorBreakLocationAllocator_2::index(break_locations, i),
                &raw mut location_has_break_points,
            ));
            has_break_points_at_all |= location_has_break_points;
            if !check_result.is_null() {
                let break_points_current_hit = check_result.to_handle_checked();
                let num_objects = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    break_points_current_hit.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                for j in 0..num_objects {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        break_points_hit.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        break_points_hit_count,
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            break_points_current_hit.arrow().arrow().arrow()
                                as *const TaggedArrayBase<FixedArray, Object>,
                            j,
                        ),
                        DEFAULT_MODE,
                    );
                    break_points_hit_count = break_points_hit_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        *has_break_points = has_break_points_at_all;
        if break_points_hit_count == 0 {
            return MaybeDirectHandle::new();
        }
        FixedArray::right_trim(break_points_hit.arrow().arrow().arrow(), (*this).isolate, break_points_hit_count);
        MaybeDirectHandle::from_direct_handle(break_points_hit)
    }
}

impl BreakLocation {
    pub unsafe fn all_at_current_statement(
        debug_info: Handle<DebugInfo>,
        frame: *mut JavaScriptFrame,
        result_out: *mut VectorBreakLocationAllocator_2,
    ) {
        let summary: JavaScriptFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
            *FrameSummary::as_java_script(t.live())
        };
        let mut offset = JavaScriptFrameSummary::code_offset(&raw const summary);
        let abstract_code =
            DirectHandle::<AbstractCode>::from_handle(JavaScriptFrameSummary::abstract_code(&raw const summary));
        if is_code_heap_object(abstract_code.deref().base) {
            offset = offset.wrapping_sub(1);
        }
        let statement_position: i32 = {
            rt::object!(it = BreakIterator::construct(debug_info));
            BreakIterator::skip_to(it, Self::break_index_from_code_offset(debug_info, abstract_code, offset));
            BreakIterator::statement_position(it)
        };
        {
            rt::object!(it = BreakIterator::construct(debug_info));
            while !BreakIterator::done(it) {
                if BreakIterator::statement_position(it) == statement_position {
                    VectorBreakLocationAllocator_2::push_back_move_move_2(
                        result_out,
                        &mut BreakIterator::get_break_location(it),
                    );
                }
                BreakIterator::next(it);
            }
        }
    }

    pub unsafe fn get_generator_object_for_suspended_frame(
        this: *const Self,
        frame: *mut JavaScriptFrame,
    ) -> Tagged<JSGeneratorObject> {
        sbxcheck_ge!((*this).generator_obj_reg_index, 0, c"generator_obj_reg_index_ >= 0");
        let generator_obj = UnoptimizedJSFrame::read_interpreter_register(
            UnoptimizedJSFrame::cast(frame as *mut StackFrame),
            (*this).generator_obj_reg_index,
        );
        checked_cast::<TaggedObject, Tagged<JSGeneratorObject>, JSGeneratorObject, Object, (), (), (), (), (), (), false>(
            generator_obj,
        )
    }

    pub unsafe fn break_index_from_code_offset(
        debug_info: Handle<DebugInfo>,
        abstract_code: DirectHandle<AbstractCode>,
        offset: i32,
    ) -> i32 {
        // Run through all break points to locate the one closest to the address.
        let mut closest_break: i32 = 0;
        let mut distance = MAX_INT;
        {
            rt::object!(it = BreakIterator::construct(debug_info));
            while !BreakIterator::done(it) {
                // Check if this break point is closer that what was previously found.
                if BreakIterator::code_offset(it) <= offset
                    && offset.wrapping_sub(BreakIterator::code_offset(it)) < distance
                {
                    closest_break = BreakIterator::break_index(it);
                    distance = offset.wrapping_sub(BreakIterator::code_offset(it));
                    // Check whether we can't get any closer.
                    if distance == 0 {
                        break;
                    }
                }
                BreakIterator::next(it);
            }
        }
        closest_break
    }

    pub unsafe fn has_break_point(this: *const Self, isolate: *mut Isolate, debug_info: Handle<DebugInfo>) -> bool {
        // First check whether there is a break point with the same source position.
        if !DebugInfo::has_break_info(debug_info.arrow().arrow())
            || !DebugInfo::has_break_point(debug_info.arrow().arrow(), isolate, (*this).position)
        {
            return false;
        }
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            DebugInfo::break_at_entry(debug_info.arrow().arrow())
        } else {
            // Then check whether a break point at that source position would have
            // the same code offset. Otherwise it's just a break location that we can
            // step to, but not actually a location where we can put a break point.
            rt::object!(it = BreakIterator::construct(debug_info));
            BreakIterator::skip_to_position(it, (*this).position);
            if BreakIterator::done(it) {
                return false;
            }
            BreakIterator::code_offset(it) == (*this).code_offset
        }
    }

    pub unsafe fn type_(this: *const Self) -> BreakLocationType {
        match (*this).type_ {
            DebugBreakType::DEBUGGER_STATEMENT => BreakLocationType::DebuggerStatementBreakLocation,
            DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL => BreakLocationType::CallBreakLocation,
            DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN => BreakLocationType::ReturnBreakLocation,
            // Externally, suspend breaks should look like normal breaks.
            _ => BreakLocationType::CommonBreakLocation,
        }
    }
}

impl BreakIterator {
    pub unsafe fn construct(this: *mut Self, debug_info: Handle<DebugInfo>) {
        (*this).debug_info = debug_info;
        (*this).break_index = -1;
        _ = PerThreadAssertScopeEmpty::<false>::new();
        SourcePositionTableIterator::construct(
            &raw mut (*this).source_position_iterator,
            BytecodeArray::source_position_table(
                DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow().arrow(), Isolate::Current()).arrow(),
            ),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry,
        );
        BytecodeArrayIterator::construct_tagged(
            &raw mut (*this).bytecode_iterator,
            DebugInfo::original_bytecode_array_isolate(debug_info.arrow().arrow(), Isolate::Current()),
            0,
            &raw mut (*this).debug_info as *mut PerThreadAssertScopeEmpty<false>,
        );
        let _cmp = cmp_eq_impl_i32(
            BytecodeArray::length(
                DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow().arrow(), Isolate::Current()).arrow(),
            ),
            BytecodeArray::length(
                DebugInfo::original_bytecode_array_isolate(debug_info.arrow().arrow(), Isolate::Current()).arrow(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"debug_info->DebugBytecodeArray(Isolate::Current())->length() == debug_info->OriginalBytecodeArray(Isolate::Current())->length()");
        (*this).position = SharedFunctionInfo::start_position(DebugInfo::shared(debug_info.arrow().arrow()).arrow());
        (*this).statement_position = (*this).position;
        if !Self::done(this) {
            Self::next(this);
        }
    }

    pub unsafe fn break_index_from_position(this: *mut Self, source_position: i32) -> i32 {
        while !Self::done(this) {
            'next: {
                if matches!(Self::get_debug_break_type(this), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
                    break 'next;
                }
                if source_position <= Self::position(this) {
                    let first_break = Self::break_index(this);
                    while !Self::done(this) {
                        'next2: {
                            if matches!(Self::get_debug_break_type(this), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
                                break 'next2;
                            }
                            if source_position == Self::position(this) {
                                return Self::break_index(this);
                            }
                        }
                        Self::next(this);
                    }
                    return first_break;
                }
            }
            Self::next(this);
        }
        Self::break_index(this)
    }

    pub unsafe fn next(this: *mut Self) {
        let mut first = (*this).break_index == -1;
        while !Self::done(this) {
            if !first {
                SourcePositionTableIterator::advance(&raw mut (*this).source_position_iterator);
            }
            first = false;
            if Self::done(this) {
                return;
            }
            if !SourcePositionTableIterator::is_breakable(&raw const (*this).source_position_iterator) {
                continue;
            }
            (*this).position =
                SourcePositionTableIterator::source_position(&raw const (*this).source_position_iterator)
                    .script_offset();
            if SourcePositionTableIterator::is_statement(&raw const (*this).source_position_iterator) {
                (*this).statement_position = (*this).position;
            }
            while !BytecodeArrayIterator::done(&raw const (*this).bytecode_iterator)
                && BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator) < Self::code_offset(this)
            {
                BytecodeArrayIterator::advance(&raw mut (*this).bytecode_iterator);
            }
            sbxcheck!(
                !BytecodeArrayIterator::done(&raw const (*this).bytecode_iterator),
                c"!bytecode_iterator_.done()"
            );
            let _cmp = cmp_eq_impl_i32(
                BytecodeArrayIterator::current_offset(&raw const (*this).bytecode_iterator),
                Self::code_offset(this),
            );
            rt::check!(_cmp, v8_fatal, c"bytecode_iterator_.current_offset() == code_offset()");
            let type_ = Self::get_debug_break_type(this);
            if !matches!(type_, DebugBreakType::NOT_DEBUG_BREAK) {
                break;
            }
        }
        (*this).break_index = (*this).break_index.wrapping_add(1);
    }

    pub unsafe fn get_debug_break_type(this: *mut Self) -> DebugBreakType {
        let bytecode = BytecodeArrayIterator::current_bytecode(&raw const (*this).bytecode_iterator);
        if matches!(bytecode, Bytecode::Debugger) {
            DebugBreakType::DEBUGGER_STATEMENT
        } else if matches!(bytecode, Bytecode::Return) {
            DebugBreakType::DEBUG_BREAK_SLOT_AT_RETURN
        } else if matches!(bytecode, Bytecode::SuspendGenerator) {
            // suspend_generator should always only carry an expression position that
            // is used in stack trace construction, but should never be a breakable
            // position reported to the debugger front-end.
            DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND
        } else if Bytecodes::is_call_or_construct(bytecode) {
            DebugBreakType::DEBUG_BREAK_SLOT_AT_CALL
        } else if SourcePositionTableIterator::is_statement(&raw const (*this).source_position_iterator) {
            DebugBreakType::DEBUG_BREAK_SLOT
        } else {
            DebugBreakType::NOT_DEBUG_BREAK
        }
    }

    pub unsafe fn skip_to_position(this: *mut Self, position: i32) {
        rt::object!(it = Self::construct((*this).debug_info));
        Self::skip_to(this, Self::break_index_from_position(it, position));
    }

    pub unsafe fn set_debug_break(this: *mut Self) {
        let isolate = Isolate::Current();
        {
            rt::temp!(t, BytecodeArrayIterator);
            BytecodeArrayIterator::construct_tagged(
                t.p(),
                DebugInfo::debug_bytecode_array_with_isolate((*this).debug_info.arrow().arrow(), isolate),
                Self::code_offset(this),
                &raw mut (*this).debug_info as *mut PerThreadAssertScopeEmpty<false>,
            );
            BytecodeArrayIterator::apply_debug_break(t.live());
        }
    }

    pub unsafe fn clear_debug_break(this: *mut Self) {
        let isolate = Isolate::Current();
        let bytecode_array = DebugInfo::debug_bytecode_array_with_isolate((*this).debug_info.arrow().arrow(), isolate);
        let original = DebugInfo::original_bytecode_array_isolate((*this).debug_info.arrow().arrow(), isolate);
        BytecodeArray::set(
            bytecode_array.arrow(),
            Self::code_offset(this),
            BytecodeArray::get(original.arrow(), Self::code_offset(this)),
        );
    }

    pub unsafe fn get_break_location(this: *mut Self) -> BreakLocation {
        let isolate = Isolate::Current();
        let code = Handle::<AbstractCode>::with_object(
            cast::<Tagged<BytecodeArray>, Tagged<AbstractCode>, AbstractCode, BytecodeArray>(
                DebugInfo::debug_bytecode_array_with_isolate((*this).debug_info.arrow().arrow(), isolate),
            ),
            isolate,
        );
        let type_ = Self::get_debug_break_type(this);
        let mut generator_object_reg_index: i32 = -1;
        let mut generator_suspend_id: i32 = -1;
        if matches!(type_, DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND) {
            // For suspend break, we'll need the generator object to be able to step
            // over the suspend as if it didn't return. We get the interpreter register
            // index that holds the generator object by reading it directly off the
            // bytecode array, and we'll read the actual generator object off the
            // interpreter stack frame in get_generator_object_for_suspended_frame.
            let generator_obj_reg =
                BytecodeArrayIterator::get_register_operand(&raw const (*this).bytecode_iterator, 0);
            generator_object_reg_index = generator_obj_reg.index();
            // Also memorize the suspend ID, to be able to decide whether
            // we are paused on the implicit initial yield later.
            generator_suspend_id =
                BytecodeArrayIterator::get_unsigned_immediate_operand(&raw const (*this).bytecode_iterator, 3) as i32;
        }
        BreakLocation::with_abstract_code(
            code,
            type_,
            Self::code_offset(this),
            (*this).position,
            generator_object_reg_index,
            generator_suspend_id,
        )
    }
}

impl Debug {
    /// Threading support.
    pub unsafe fn thread_init(this: *mut Self) {
        (*this).thread_local.break_frame_id = NO_ID;
        (*this).thread_local.last_step_action = StepAction::StepNone;
        (*this).thread_local.last_statement_position = NO_SOURCE_POSITION;
        (*this).thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
        (*this).thread_local.last_frame_count = -1;
        (*this).thread_local.fast_forward_to_return = false;
        (*this).thread_local.step_over_enters_functions = false;
        TaggedObject::assign(&raw mut (*this).thread_local.ignore_step_into_function, Smi::zero().base);
        (*this).thread_local.target_frame_count = -1;
        TaggedObject::assign(&raw mut (*this).thread_local.return_value, Smi::zero().base);
        (*this).thread_local.last_breakpoint_id = 0;
        Self::clear_restart_frame(this);
        Self::clear_suspended_generator(this);
        relaxed_store_isize(&raw mut (*this).thread_local.current_debug_scope, 0);
        (*this).thread_local.break_on_next_function_call = false;
        (*this).thread_local.scheduled_break_on_next_function_call = <EnumSet<BreakReason>>::new();
        Self::update_hook_on_function_call(this);
        TaggedObject::assign(&raw mut (*this).thread_local.muted_function, Smi::zero().base);
        (*this).thread_local.muted_position = -1;
    }

    /// Threading support.
    pub unsafe fn archive_debug(this: *mut Self, storage: *mut i8) -> *mut i8 {
        mem_copy(
            storage as *mut rt::c_void,
            &raw mut (*this).thread_local as *const rt::c_void,
            Self::archive_space_per_thread() as usize,
        );
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn restore_debug(this: *mut Self, storage: *mut i8) -> *mut i8 {
        mem_copy(
            &raw mut (*this).thread_local as *mut rt::c_void,
            storage as *const rt::c_void,
            Self::archive_space_per_thread() as usize,
        );
        // Enter the isolate.
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate as *mut v8_isolate::Isolate));
        // Enter the debugger.
        rt::object!(debug_scope = DebugScope::construct(this));
        // Clear any one-shot breakpoints that may have been set by the other
        // thread, and reapply breakpoints for this thread.
        Self::clear_one_shot(this);
        if !matches!((*this).thread_local.last_step_action, StepAction::StepNone) {
            let mut current_frame_count = Self::current_frame_count(this);
            let target_frame_count = (*this).thread_local.target_frame_count;
            rt::local!(frames_it = DebuggableStackFrameIterator::construct((*this).isolate));
            while current_frame_count > target_frame_count {
                current_frame_count =
                    current_frame_count.wrapping_sub(DebuggableStackFrameIterator::frame_function_count(frames_it));
                DebuggableStackFrameIterator::advance(frames_it);
            }
            // Set frame to what it was at Step break
            (*this).thread_local.break_frame_id =
                StackFrame::id(DebuggableStackFrameIterator::frame(frames_it) as *const StackFrame);
            // Reset the previous step action for this thread.
            Self::prepare_step(this, (*this).thread_local.last_step_action);
        }
        storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<DebugThreadLocal>() as i32 }

    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        Self::iterate_with_thread_local_data(v, &raw mut (*this).thread_local);
    }

    pub unsafe fn iterate_with_thread_storage(v: *mut RootVisitor, thread_storage: *mut i8) -> *mut i8 {
        let thread_local_data = thread_storage as *mut DebugThreadLocal;
        Self::iterate_with_thread_local_data(v, thread_local_data);
        thread_storage.offset(Self::archive_space_per_thread() as isize)
    }

    pub unsafe fn iterate_with_thread_local_data(v: *mut RootVisitor, thread_local_data: *mut DebugThreadLocal) {
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::Debug as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut (*thread_local_data).return_value
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::Debug as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut (*thread_local_data).suspended_generator
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::Debug as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut (*thread_local_data).ignore_step_into_function
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::Debug as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(
                &raw mut (*thread_local_data).muted_function
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            )),
        );
    }
}

impl DebugInfoCollection {
    pub unsafe fn insert(this: *mut Self, sfi: Tagged<SharedFunctionInfo>, debug_info: Tagged<DebugInfo>) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access((*this).isolate)));
        let mut location =
            GlobalHandles::create_2::<DebugInfo>(Isolate::global_handles((*this).isolate), debug_info).base.location();
        VectorUsizePtrAllocator::push_back(&raw mut (*this).list, location);
        let inserted = UnorderedMapUsizePtr::emplace_move_2::<i32, *mut *mut usize>(
            &raw mut (*this).map,
            &mut SharedFunctionInfo::unique_id(sfi.arrow()),
            &raw mut location,
        )
        .second;
        sbxcheck!(inserted, c"inserted");
    }

    pub unsafe fn contains(this: *const Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let it = UnorderedMapUsizePtr::find_const(
            &raw const (*this).map,
            &(SharedFunctionInfo::unique_id(sfi.arrow()) as u32),
        );
        if eq_hash_const_iterator::<u32, *mut usize>(it, UnorderedMapUsizePtr::end_const(&raw const (*this).map)) {
            return false;
        }
        let _cmp = cmp_eq_impl_tagged_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
            DebugInfo::shared(
                trusted_cast::<TaggedObject, Tagged<DebugInfo>, DebugInfo, Object>(TaggedObject::with_o(
                    *(*it.arrow()).second,
                ))
                .arrow(),
            ),
            sfi,
        );
        rt::check!(_cmp, v8_fatal, c"TrustedCast<DebugInfo>(Tagged<Object>(*it->second))->shared() == sfi");
        true
    }

    pub unsafe fn find(this: *const Self, sfi: Tagged<SharedFunctionInfo>) -> optional<Tagged<DebugInfo>> {
        let it = UnorderedMapUsizePtr::find_const(
            &raw const (*this).map,
            &(SharedFunctionInfo::unique_id(sfi.arrow()) as u32),
        );
        if eq_hash_const_iterator::<u32, *mut usize>(it, UnorderedMapUsizePtr::end_const(&raw const (*this).map)) {
            return optional::new();
        }
        let di = trusted_cast::<TaggedObject, Tagged<DebugInfo>, DebugInfo, Object>(TaggedObject::with_o(
            *(*it.arrow()).second,
        ));
        let _cmp =
            cmp_eq_impl_tagged_tagged::<SharedFunctionInfo, SharedFunctionInfo>(DebugInfo::shared(di.arrow()), sfi);
        rt::check!(_cmp, v8_fatal, c"di->shared() == sfi");
        optional::from_v(di)
    }

    pub unsafe fn delete_slow(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) {
        let mut it = DebugInfoCollectionIterator::new(this);
        while it.has_next() {
            'next: {
                let debug_info = it.next();
                if DebugInfo::shared(debug_info.arrow()).base.base.ne(sfi.base.base) {
                    break 'next;
                }
                DebugInfoCollectionIterator::delete_next(&raw mut it);
                return;
            }
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
        unreachable!()
    }

    pub unsafe fn entry_as_debug_info(this: *const Self, index: usize) -> Tagged<DebugInfo> {
        trusted_cast::<TaggedObject, Tagged<DebugInfo>, DebugInfo, Object>(TaggedObject::with_o(
            **VectorUsizePtrAllocator::index_const(&raw const (*this).list, index),
        ))
    }

    pub unsafe fn delete_index(this: *mut Self, index: usize) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access((*this).isolate)));
        let debug_info = Self::entry_as_debug_info(this, index);
        let sfi = DebugInfo::shared(debug_info.arrow());
        let it = UnorderedMapUsizePtr::find(&raw mut (*this).map, &(SharedFunctionInfo::unique_id(sfi.arrow()) as u32));
        sbxcheck!(!eq::<u32, *mut usize>(it, UnorderedMapUsizePtr::end(&raw mut (*this).map)), c"it != map_.end()");
        let location = (*it.arrow()).second;
        let _cmp = cmp_eq_impl_ptr_5::<usize>(location, *VectorUsizePtrAllocator::index(&raw mut (*this).list, index));
        rt::check!(_cmp, v8_fatal, c"location == list_[index]");
        UnorderedMapUsizePtr::erase(&raw mut (*this).map, it);
        *VectorUsizePtrAllocator::index(&raw mut (*this).list, index) =
            *VectorUsizePtrAllocator::back(&raw mut (*this).list);
        VectorUsizePtrAllocator::pop_back(&raw mut (*this).list);
        GlobalHandles::destroy_with_location(location);
    }
}

impl Debug {
    pub unsafe fn unload(this: *mut Self) {
        Self::clear_all_break_points(this);
        Self::clear_stepping(this);
        Self::remove_all_coverage_infos(this);
        Self::clear_all_debugger_hints(this);
        Self::clear_script_scope_infos(this);
        (*this).debug_delegate = std::ptr::null_mut::<DebugDelegate>();
    }

    pub unsafe fn on_instrumentation_break(this: *mut Self) -> ActionAfterInstrumentation {
        if (*this).debug_delegate.is_null() {
            return ActionAfterInstrumentation::PauseIfBreakpointsHit;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        ActionAfterInstrumentation::action_after_instrumentation(((**((*this).debug_delegate
            as *const *const DebugDelegateVtable))
            .break_on_instrumentation)(
            (*this).debug_delegate,
            rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(Isolate::native_context(
                (*this).isolate,
            ))),
            Self::INSTRUMENTATION_ID,
        ))
    }

    /// The break target may not be the top-most frame, since we may be
    /// breaking before entering a function that cannot contain break points.
    pub unsafe fn break_(this: *mut Self, frame: *mut JavaScriptFrame, break_target: DirectHandle<JSFunction>) {
        // Just continue if breaks are disabled or debugger cannot be loaded.
        if Self::break_disabled(this) || Self::is_restart_frame_scheduled(this) {
            return;
        }
        // Enter the debugger.
        rt::object!(debug_scope = DebugScope::construct(this));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(break_target.arrow().arrow().arrow()),
            (*this).isolate,
        );
        if !Self::ensure_break_info(this, shared) {
            return;
        }
        let debug_info = Handle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
            (*this).isolate,
        );
        if !DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            sbxcheck!(StackFrame::is_unoptimized_js(frame as *const StackFrame), c"frame->is_unoptimized_js()");
            let active_bytecode =
                SharedFunctionInfo::get_active_bytecode_array(shared.arrow().arrow(), (*this).isolate);
            let frame_bytecode =
                UnoptimizedJSFrame::get_bytecode_array(UnoptimizedJSFrame::cast(frame as *mut StackFrame));
            sbxcheck_eq!(active_bytecode, frame_bytecode, c"active_bytecode == frame_bytecode");
        }
        Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            sbxcheck!(DebugInfo::break_at_entry(debug_info.arrow().arrow()), c"debug_info->BreakAtEntry()");
        } else {
            sbxcheck!(
                DebugInfo::has_instrumented_bytecode_array(debug_info.arrow().arrow()),
                c"debug_info->HasInstrumentedBytecodeArray()"
            );
            let debug_bytecode =
                DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow().arrow(), (*this).isolate);
            let frame_bytecode =
                UnoptimizedJSFrame::get_bytecode_array(UnoptimizedJSFrame::cast(frame as *mut StackFrame));
            sbxcheck_eq!(debug_bytecode, frame_bytecode, c"debug_bytecode == frame_bytecode");
        }
        // Find the break location where execution has stopped.
        let mut location = BreakLocation::from_frame(debug_info, frame);
        let hit_instrumentation_break = Self::is_break_on_instrumentation(this, debug_info, &raw const location);
        let mut should_pause_after_instrumentation = false;
        if hit_instrumentation_break {
            let action = Self::on_instrumentation_break(this);
            if Self::has_scheduled_restart_frame(this) {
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
        Self::clear_muted_location(this);
        let mut has_break_points = false;
        let scheduled_break = Self::scheduled_break_on_function_call(this) || should_pause_after_instrumentation;
        let break_points_hit = Self::check_break_points(this, debug_info, &raw mut location, &raw mut has_break_points);
        if !break_points_hit.base.is_null() || Self::break_on_next_function_call(this) || scheduled_break {
            let last_step_action = Self::last_step_action(this);
            let mut break_reasons = (*this).thread_local.scheduled_break_on_next_function_call;
            if should_pause_after_instrumentation {
                <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::Scheduled);
            }
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let is_debugger_statement = BreakLocation::is_debugger_statement(&raw const location);
            if is_debugger_statement {
                <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::DebuggerStatement);
            }
            // Clear all current stepping setup.
            Self::clear_stepping(this);
            // Notify the debug event listeners.
            Self::on_debug_break(
                this,
                DirectHandle::<FixedArray>::from_handle(if !break_points_hit.base.is_null() {
                    break_points_hit.to_handle_checked()
                } else {
                    FactoryBase::<Factory>::empty_fixed_array(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                    )
                }),
                last_step_action,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                Self::set_muted_location(
                    this,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &raw const location,
                );
            }
            return;
        }
        // Debug break at function entry, do not worry about stepping.
        if BreakLocation::is_debug_break_at_entry(&raw const location) {
            return;
        }
        // No break point. Check for stepping.
        let step_action = Self::last_step_action(this);
        let current_frame_count = Self::current_frame_count(this);
        let target_frame_count = (*this).thread_local.target_frame_count;
        let last_frame_count = (*this).thread_local.last_frame_count;
        // StepOut at not return position was requested and return break locations
        // were flooded with one shots.
        if (*this).thread_local.fast_forward_to_return {
            // We might hit an instrumentation breakpoint before running into a
            // return/suspend location.
            // We have to ignore recursive calls to function.
            if current_frame_count > target_frame_count {
                return;
            }
            Self::clear_stepping(this);
            Self::prepare_step(this, StepAction::StepOut);
            return;
        }
        let mut step_break = false;
        match step_action {
            StepAction::StepNone => {
                if has_break_points {
                    Self::set_muted_location(
                        this,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                        &raw const location,
                    );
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
                        && !(Self::step_over_enters_functions(this)
                            && Self::should_enter_function(
                                this,
                                DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                            ))
                    {
                        return;
                    }
                }
                // StepInto and StepOver should enter "generator stepping" mode, except
                // for the implicit initial yield in generators, where it should simply
                // step out of the generator function.
                if BreakLocation::is_suspend(&raw const location) {
                    Self::clear_stepping(this);
                    if !is_generator_function(SharedFunctionInfo::kind(shared.arrow().arrow()))
                        || BreakLocation::generator_suspend_id(&raw mut location) > 0
                    {
                        TaggedObject::assign(
                            &raw mut (*this).thread_local.suspended_generator,
                            BreakLocation::get_generator_object_for_suspended_frame(&raw const location, frame)
                                .base
                                .base,
                        );
                    } else {
                        Self::prepare_step(this, StepAction::StepOut);
                    }
                    return;
                }
                rt::object!(summary = FrameSummary::get_innermost(frame as *const CommonFrame));
                let frame_or_statement_changed = current_frame_count != last_frame_count
                    || (*this).thread_local.last_statement_position != FrameSummary::source_statement_position(summary);
                // If we stayed on the same frame and reached the same bytecode offset
                // since the last step, we are in a loop and should pause. Otherwise
                // we keep "stepping" through the loop without ever actually pausing.
                let potential_single_statement_loop = current_frame_count == last_frame_count
                    && (*this).thread_local.last_bytecode_offset == FrameSummary::code_offset(summary);
                step_break = step_break
                    || BreakLocation::is_return(&raw const location)
                    || potential_single_statement_loop
                    || frame_or_statement_changed;
            }
        }
        let last_step_action = Self::last_step_action(this);
        // Clear all current stepping setup.
        Self::clear_stepping(this);
        if step_break {
            // If it's a debugger statement, add the reason and then mute the location
            // so we don't stop a second time.
            let mut break_reasons = <EnumSet<BreakReason>>::new();
            let is_debugger_statement = BreakLocation::is_debugger_statement(&raw const location);
            if is_debugger_statement {
                <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::DebuggerStatement);
            } else if Self::continue_stepping_if_skipped(this, last_step_action) {
                return;
            }
            // Notify the debug event listeners.
            Self::on_debug_break(
                this,
                DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(
                    (*this).isolate,
                )
                    as *mut FactoryBase<Factory>)),
                last_step_action,
                break_reasons,
            );
            if is_debugger_statement {
                // Don't pause here a second time
                Self::set_muted_location(
                    this,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &raw const location,
                );
            }
        } else {
            // Re-prepare to continue.
            Self::prepare_step(this, step_action);
        }
    }

    pub unsafe fn is_break_on_instrumentation(
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        location: *const BreakLocation,
    ) -> bool {
        let has_break_points_to_check =
            (*this).break_points_active && BreakLocation::has_break_point(location, (*this).isolate, debug_info);
        if !has_break_points_to_check {
            return false;
        }
        let break_points =
            DebugInfo::get_break_points(debug_info.arrow().arrow(), (*this).isolate, BreakLocation::position(location));
        if !is_fixed_array(break_points.deref_object()) {
            let break_point = cast::<DirectHandle<Object>, DirectHandle<BreakPoint>, BreakPoint, Object>(break_points);
            return BreakPoint::id(break_point.arrow().arrow().arrow()) == Self::INSTRUMENTATION_ID;
        }
        let array = DirectHandle::<FixedArray>::with_object(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(break_points.deref_object()),
            (*this).isolate,
        );
        let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..array_len {
            let break_point =
                cast::<DirectHandle<Object>, DirectHandle<BreakPoint>, BreakPoint, Object>(direct_handle_tagged::<
                    TaggedObject,
                    Object,
                >(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    (*this).isolate,
                ));
            if BreakPoint::id(break_point.arrow().arrow().arrow()) == Self::INSTRUMENTATION_ID {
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
        this: *mut Self,
        debug_info: Handle<DebugInfo>,
        location: *mut BreakLocation,
        has_break_points: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let has_break_points_to_check =
            (*this).break_points_active && BreakLocation::has_break_point(location, (*this).isolate, debug_info);
        if !has_break_points_to_check {
            *has_break_points = false;
            return MaybeHandle::new();
        }
        Self::get_hit_break_points(
            this,
            DirectHandle::<DebugInfo>::from_handle(debug_info),
            BreakLocation::position(location),
            has_break_points,
        )
    }

    pub unsafe fn is_muted_at_any_break_location(
        this: *mut Self,
        function: DirectHandle<SharedFunctionInfo>,
        locations: *const VectorBreakLocationAllocator_2,
    ) -> bool {
        // A break location is considered muted if break locations on the current
        // statement have at least one break point, and all of these break points
        // evaluate to false. Aside from not triggering a debug break event at the
        // break location, we also do not trigger one for debugger statements, nor
        // an exception event on exception at this location.
        // This should have been computed at last break, and we should just
        // check that we are not at that location.

        if is_smi_object((*this).thread_local.muted_function)
            || function.deref().base.base.ne((*this).thread_local.muted_function.base)
        {
            return false;
        }
        for location in rt::each(
            VectorBreakLocationAllocator_2::begin_const(locations).__i,
            VectorBreakLocationAllocator_2::end_const(locations).__i,
        ) {
            if BreakLocation::position(location) == (*this).thread_local.muted_position {
                return true;
            }
        }
        false
    }

    /// Mute additional pauses from this Wasm location.
    pub unsafe fn set_muted_wasm_location(this: *mut Self, script: DirectHandle<Script>, position: i32) {
        TaggedObject::assign(&raw mut (*this).thread_local.muted_function, script.deref().base.base);
        (*this).thread_local.muted_position = position;
    }

    pub unsafe fn is_muted_at_wasm_location(this: *mut Self, script: Tagged<Script>, position: i32) -> bool {
        script.base.base.eq((*this).thread_local.muted_function.base) && position == (*this).thread_local.muted_position
    }
}

/// Convenience helper for easier std::optional translation.
pub unsafe fn to_handle(
    isolate: *mut Isolate,
    mut debug_info: optional<Tagged<DebugInfo>>,
    out: *mut Handle<DebugInfo>,
) -> bool {
    if !debug_info.base.base.base.base.base.has_value() {
        return false;
    }
    *out =
        handle::<Tagged<DebugInfo>, DebugInfo>(*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info), isolate);
    true
}

impl Debug {
    /// Check whether a BreakPoint object is hit. Evaluate condition depending
    /// on whether this is a regular break location or a break at function entry.
    /// Check whether a single break point object is triggered.
    pub unsafe fn check_break_point(
        this: *mut Self,
        break_point: DirectHandle<BreakPoint>,
        is_break_at_entry: bool,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Instrumentation breakpoints are handled separately.
        if BreakPoint::id(break_point.arrow().arrow().arrow()) == Self::INSTRUMENTATION_ID {
            return false;
        }
        // The condition of another break point at the same location might have
        // disabled the debugger (see below). Don't evaluate any further conditions
        // in that case, debug-evaluate requires an active debugger.
        if (*this).debug_delegate.is_null() {
            return false;
        }
        if String::length(BreakPoint::condition(break_point.arrow().arrow().arrow()).arrow()) == 0 {
            return true;
        }
        let condition = DirectHandle::<String>::with_object(
            BreakPoint::condition(break_point.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let mut result = DirectHandle::<Object>::new();
        let maybe_result: MaybeDirectHandle<Object> = if is_break_at_entry {
            DebugEvaluate::with_topmost_arguments((*this).isolate, condition)
        } else {
            // Since we call CheckBreakpoint only for deoptimized frame on top of stack,
            // we can use 0 as index of inlined frame.
            let inlined_jsframe_index: i32 = 0;
            let throw_on_side_effect = false;
            DebugEvaluate::local(
                (*this).isolate,
                Self::break_frame_id(this),
                inlined_jsframe_index,
                condition,
                throw_on_side_effect,
                0,
            )
        };
        let mut maybe_exception = DirectHandle::<Object>::new();
        let mut exception_thrown = true;
        if maybe_result.to_handle(&raw mut result) {
            exception_thrown = false;
        } else if Isolate::has_exception((*this).isolate) {
            maybe_exception =
                direct_handle_tagged::<TaggedObject, Object>(Isolate::exception((*this).isolate), (*this).isolate);
            Isolate::clear_exception((*this).isolate);
        }
        check!(Self::in_debug_scope(this), c"in_debug_scope()");
        // Evaluating the condition might have disabled the debugger (e.g. an
        // embedder that dispatches `debugger.disable` synchronously from within the
        // condition), in which case there is no delegate anymore and the break point
        // has been cleared.
        if (*this).debug_delegate.is_null() {
            return false;
        }
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).breakpoint_condition_evaluated)(
            (*this).debug_delegate,
            rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(Isolate::native_context(
                (*this).isolate,
            ))),
            BreakPoint::id(break_point.arrow().arrow().arrow()),
            exception_thrown,
            rt::same_bytes(Utils::to_local_object(maybe_exception)),
        );
        if !result.is_null() { Object::boolean_value::<Isolate>(result.deref_object(), (*this).isolate) } else { false }
    }

    pub unsafe fn set_breakpoint(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        break_point: DirectHandle<BreakPoint>,
        source_position: *mut i32,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Make sure the function is compiled and has set up the debug info.
        if !Self::ensure_break_info(this, shared) {
            return false;
        }
        Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        let debug_info = Handle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
            (*this).isolate,
        );
        // Source positions starts with zero.
        // Find the break point and change it.
        *source_position = Self::find_breakable_position(this, debug_info, *source_position);
        DebugInfo::set_break_point(
            (*this).isolate,
            DirectHandle::<DebugInfo>::from_handle(debug_info),
            *source_position,
            break_point,
        );
        // At least one active break point now.
        Self::clear_break_points(this, debug_info);
        Self::apply_break_points(this, debug_info);
        true
    }

    pub unsafe fn set_break_point_for_script(
        this: *mut Self,
        script: Handle<Script>,
        condition: DirectHandle<String>,
        source_position: *mut i32,
        id: *mut i32,
    ) -> bool {
        (*this).thread_local.last_breakpoint_id = (*this).thread_local.last_breakpoint_id.wrapping_add(1);
        *id = (*this).thread_local.last_breakpoint_id;
        let break_point = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
            Isolate::factory((*this).isolate),
            *id,
            condition,
        ));
        if matches!(Script::type_(script.arrow().arrow()), ScriptType::Wasm) {
            return WasmScript::set_break_point(
                DirectHandle::<Script>::from_handle(script),
                source_position,
                break_point,
            );
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Obtain shared function info for the innermost function containing this
        // position.
        let result = Self::find_innermost_containing_function_info(this, script, *source_position);
        if is_undefined_object(result.deref_object()) {
            return false;
        }
        let mut shared = cast::<Handle<Object>, Handle<SharedFunctionInfo>, SharedFunctionInfo, Object>(result);
        if !Self::ensure_break_info(this, shared) {
            return false;
        }
        Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        // Find the nested shared function info that is closest to the position within
        // the containing function.
        shared = Self::find_closest_shared_function_info_from_position(this, *source_position, script, shared);
        // Set the breakpoint in the function.
        Self::set_breakpoint(this, shared, break_point, source_position)
    }

    /// Find the closest source position for a break point for a given position.
    pub unsafe fn find_breakable_position(this: *mut Self, debug_info: Handle<DebugInfo>, source_position: i32) -> i32 {
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            Self::BREAK_AT_ENTRY_POSITION
        } else {
            rt::object!(it = BreakIterator::construct(debug_info));
            BreakIterator::skip_to_position(it, source_position);
            BreakIterator::position(it)
        }
    }

    /// Instrument code to break at break points.
    pub unsafe fn apply_break_points(this: *mut Self, debug_info: Handle<DebugInfo>) {
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            DebugInfo::set_break_at_entry(debug_info.arrow().arrow());
        } else {
            if !DebugInfo::has_instrumented_bytecode_array(debug_info.arrow().arrow()) {
                return;
            }
            let break_points = DebugInfo::break_points(debug_info.arrow().arrow());
            let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                break_points.arrow() as *const FixedArrayBase,
            ));
            for i in 0..break_points_len {
                if is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                    break_points.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )) {
                    continue;
                }
                let info = cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                    FixedArray,
                    Object,
                >>::get(
                    break_points.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ));
                if BreakPointInfo::get_break_point_count(info.arrow(), (*this).isolate) == 0 {
                    continue;
                }
                rt::object!(it = BreakIterator::construct(debug_info));
                BreakIterator::skip_to_position(it, BreakPointInfo::source_position(info.arrow()));
                if BreakIterator::done(it) {
                    continue;
                }
                BreakIterator::set_debug_break(it);
            }
        }
        DebugInfo::set_debug_execution_mode(debug_info.arrow().arrow(), ExecutionMode::Breakpoints);
    }

    /// Clear code from instrumentation.
    pub unsafe fn clear_break_points(this: *mut Self, debug_info: Handle<DebugInfo>) {
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow()) {
            DebugInfo::clear_break_at_entry(debug_info.arrow().arrow());
        } else {
            // If we attempt to clear breakpoints but none exist, simply return. This
            // can happen e.g. CoverageInfos exist but no breakpoints are set.
            if !DebugInfo::has_instrumented_bytecode_array(debug_info.arrow().arrow())
                || !DebugInfo::has_break_info(debug_info.arrow().arrow())
            {
                return;
            }
            {
                rt::object!(it = BreakIterator::construct(debug_info));
                while !BreakIterator::done(it) {
                    BreakIterator::clear_debug_break(it);
                    BreakIterator::next(it);
                }
            }
        }
    }

    pub unsafe fn clear_break_point(this: *mut Self, break_point: DirectHandle<BreakPoint>) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut it = DebugInfoCollectionIterator::new(&raw mut (*this).debug_infos);
        while it.has_next() {
            'next: {
                let debug_info = Handle::<DebugInfo>::with_object(it.next(), (*this).isolate);
                if !DebugInfo::has_break_info(debug_info.arrow().arrow()) {
                    break 'next;
                }
                let result = DebugInfo::find_break_point_info(
                    (*this).isolate,
                    DirectHandle::<DebugInfo>::from_handle(debug_info),
                    break_point,
                );
                if is_undefined_object(result.deref_object()) {
                    break 'next;
                }
                if DebugInfo::clear_break_point(
                    (*this).isolate,
                    DirectHandle::<DebugInfo>::from_handle(debug_info),
                    break_point,
                ) {
                    Self::clear_break_points(this, debug_info);
                    if DebugInfo::get_break_point_count(debug_info.arrow().arrow(), (*this).isolate) == 0 {
                        DebugInfo::clear_break_info(debug_info.arrow().arrow(), (*this).isolate);
                        if DebugInfo::is_empty(debug_info.arrow().arrow()) {
                            DebugInfoCollectionIterator::delete_next(&raw mut it);
                        }
                    } else {
                        Self::apply_break_points(this, debug_info);
                    }
                    return;
                }
            }
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
    }

    pub unsafe fn get_function_debugging_id(this: *mut Self, function: DirectHandle<JSFunction>) -> i32 {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let debug_info = DirectHandle::<DebugInfo>::from_handle(Self::get_or_create_debug_info(this, shared));
        let mut id = DebugInfo::debugging_id(debug_info.arrow().arrow().arrow());
        if id == DebugInfo::NO_DEBUGGING_ID {
            id = Heap::next_debugging_id(Isolate::heap((*this).isolate));
            DebugInfo::set_debugging_id(debug_info.arrow().arrow().arrow(), id);
        }
        id
    }

    pub unsafe fn set_breakpoint_for_function(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        condition: DirectHandle<String>,
        id: *mut i32,
        kind: BreakPointKind,
    ) -> bool {
        if matches!(kind, BreakPointKind::Instrumentation) {
            *id = Self::INSTRUMENTATION_ID;
        } else {
            (*this).thread_local.last_breakpoint_id = (*this).thread_local.last_breakpoint_id.wrapping_add(1);
            *id = (*this).thread_local.last_breakpoint_id;
        }
        let breakpoint = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
            Isolate::factory((*this).isolate),
            *id,
            condition,
        ));
        let mut source_position: i32 = 0;
        if SharedFunctionInfo::has_wasm_exported_function_data(
            shared.arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        ) {
            let function_data = SharedFunctionInfo::wasm_exported_function_data(shared.arrow().arrow());
            let func_index = WasmExportedFunctionData::function_index(function_data.arrow());
            // TODO(42204563): Avoid crashing if the instance object is not available.
            check!(
                WasmTrustedInstanceData::has_instance_object(
                    WasmExportedFunctionData::instance_data(function_data.arrow()).arrow()
                ),
                c"function_data->instance_data()->has_instance_object()"
            );
            let module_obj = WasmInstanceObject::module_object(
                WasmTrustedInstanceData::instance_object(
                    WasmExportedFunctionData::instance_data(function_data.arrow()).arrow(),
                )
                .arrow(),
            );
            let script =
                DirectHandle::<Script>::with_object(WasmModuleObject::script(module_obj.arrow()), (*this).isolate);
            return WasmScript::set_break_point_on_first_breakable_for_function(script, func_index, breakpoint);
        }
        Self::set_breakpoint(this, shared, breakpoint, &raw mut source_position)
    }

    pub unsafe fn remove_breakpoint(this: *mut Self, id: i32) {
        let breakpoint = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
            Isolate::factory((*this).isolate),
            id,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
        ));
        Self::clear_break_point(this, breakpoint);
    }

    pub unsafe fn set_instrumentation_breakpoint_for_wasm_script(
        this: *mut Self,
        script: DirectHandle<Script>,
        id: *mut i32,
    ) {
        *id = Self::INSTRUMENTATION_ID;
        let break_point = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
            Isolate::factory((*this).isolate),
            *id,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            )),
        ));
        WasmScript::set_instrumentation_breakpoint(script, break_point);
    }

    pub unsafe fn remove_breakpoint_for_wasm_script(this: *mut Self, script: DirectHandle<Script>, id: i32) {
        if matches!(Script::type_(script.arrow().arrow().arrow()), ScriptType::Wasm) {
            WasmScript::clear_break_point_by_id(script, id);
        }
    }

    pub unsafe fn record_wasm_script_with_breakpoints(this: *mut Self, script: DirectHandle<Script>) {
        if (*this).wasm_scripts_with_break_points.base.is_null() {
            let new_list = Factory::new_weak_array_list(Isolate::factory((*this).isolate), 4, AllocationType::Young);
            (*this).wasm_scripts_with_break_points =
                GlobalHandles::create::<WeakArrayList>(Isolate::global_handles((*this).isolate), new_list.deref());
        }
        let wasm_scripts_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
            (*this).wasm_scripts_with_break_points.arrow().arrow(),
        ));
        let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
        while idx >= 0 {
            let mut wasm_script = TaggedHeapObject::new();
            if WeakArrayList::get((*this).wasm_scripts_with_break_points.arrow().arrow(), idx as u32)
                .base
                .get_heap_object_with_result(&raw mut wasm_script)
                && wasm_script.base.eq(script.deref().base.base)
            {
                return;
            }
            idx -= 1;
        }
        let new_list = WeakArrayList::append(
            (*this).isolate,
            DirectHandle::<WeakArrayList>::from_handle((*this).wasm_scripts_with_break_points),
            MaybeObjectDirectHandle::with_object(DirectHandle::<Object>::from_direct_handle_script(script)),
            AllocationType::Young,
        );
        if new_list.deref().base.base.ne((*this).wasm_scripts_with_break_points.deref().base.base) {
            GlobalHandles::destroy_with_location((*this).wasm_scripts_with_break_points.base.location());
            (*this).wasm_scripts_with_break_points =
                GlobalHandles::create::<WeakArrayList>(Isolate::global_handles((*this).isolate), new_list.deref());
        }
    }

    /// Clear all code from instrumentation.
    /// Clear out all the debug break code.
    pub unsafe fn clear_all_break_points(this: *mut Self) {
        {
            rt::temp!(t, function_84);
            function_84::construct::<ClearAllBreakPointsClosure>(t.p(), ClearAllBreakPointsClosure { this_: this });
            Self::clear_all_debug_infos(this, t.live());
        }
        // Clear all wasm breakpoints.
        if !(*this).wasm_scripts_with_break_points.base.is_null() {
            let wasm_scripts_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(
                (*this).wasm_scripts_with_break_points.arrow().arrow(),
            ));
            let mut idx = (wasm_scripts_len as i32).wrapping_sub(1);
            while idx >= 0 {
                let mut raw_wasm_script = TaggedHeapObject::new();
                if WeakArrayList::get((*this).wasm_scripts_with_break_points.arrow().arrow(), idx as u32)
                    .base
                    .get_heap_object_with_result(&raw mut raw_wasm_script)
                {
                    let wasm_script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(raw_wasm_script);
                    WasmScript::clear_all_breakpoints(wasm_script);
                    wasm_debug::DebugInfo::remove_isolate(
                        NativeModule::get_debug_info(CppGCManagedPtr::<NativeModule>::arrow(
                            &mut rt::scoped(Script::wasm_native_module(wasm_script.arrow())).0,
                        )),
                        (*this).isolate,
                    );
                }
                idx -= 1;
            }
            (*this).wasm_scripts_with_break_points = Handle::<WeakArrayList>::new();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearAllBreakPointsClosure {
    pub this_: *mut Debug,
}

impl ClearAllBreakPointsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, info: Handle<DebugInfo>) {
        Debug::clear_break_points((*this).this_, info);
        DebugInfo::clear_break_info(info.arrow().arrow(), (*(*this).this_).isolate);
    }
}

impl Call<Handle<DebugInfo>, ()> for ClearAllBreakPointsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, info: Handle<DebugInfo>) { ClearAllBreakPointsClosure::call(this, info) }
}

impl Debug {
    /// Instrument a function with one-shots. Blackboxed functions are ignored.
    pub unsafe fn flood_with_one_shot(this: *mut Self, shared: Handle<SharedFunctionInfo>, returns_only: bool) {
        if Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared)) {
            return;
        }
        Self::flood_with_one_shot_including_blackboxed(this, shared, returns_only);
    }

    /// Same as {flood_with_one_shot}, but also instruments blackboxed functions.
    pub unsafe fn flood_with_one_shot_including_blackboxed(
        this: *mut Self,
        shared: Handle<SharedFunctionInfo>,
        returns_only: bool,
    ) {
        // Make sure the function is compiled and has set up the debug info.
        if !Self::ensure_break_info(this, shared) {
            return;
        }
        Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        let debug_info = Handle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
            (*this).isolate,
        );
        // Flood the function with break points.
        {
            rt::object!(it = BreakIterator::construct(debug_info));
            while !BreakIterator::done(it) {
                'next: {
                    if returns_only && !BreakLocation::is_return_or_suspend(&BreakIterator::get_break_location(it)) {
                        break 'next;
                    }
                    BreakIterator::set_debug_break(it);
                }
                BreakIterator::next(it);
            }
        }
    }

    pub unsafe fn change_break_on_exception(this: *mut Self, type_: ExceptionBreakType, enable: bool) {
        if matches!(type_, ExceptionBreakType::BreakUncaughtException) {
            (*this).break_on_uncaught_exception = enable;
        } else {
            (*this).break_on_caught_exception = enable;
        }
    }

    pub unsafe fn is_break_on_exception(this: *mut Self, type_: ExceptionBreakType) -> bool {
        if matches!(type_, ExceptionBreakType::BreakUncaughtException) {
            (*this).break_on_uncaught_exception
        } else {
            (*this).break_on_caught_exception
        }
    }

    /// Find breakpoints from the debug info and the break location and check
    /// whether they are hit. Return an empty handle if not, or a FixedArray with
    /// hit BreakPoint objects. has_break_points is set to true if position has
    /// any non-instrumentation breakpoint.
    pub unsafe fn get_hit_break_points(
        this: *mut Self,
        debug_info: DirectHandle<DebugInfo>,
        position: i32,
        has_break_points: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let break_points = DebugInfo::get_break_points(debug_info.arrow().arrow().arrow(), (*this).isolate, position);
        let is_break_at_entry = DebugInfo::break_at_entry(debug_info.arrow().arrow().arrow());
        if !is_fixed_array(break_points.deref_object()) {
            let break_point = cast::<DirectHandle<Object>, DirectHandle<BreakPoint>, BreakPoint, Object>(break_points);
            *has_break_points = BreakPoint::id(break_point.arrow().arrow().arrow()) != Self::INSTRUMENTATION_ID;
            if !Self::check_break_point(this, break_point, is_break_at_entry) {
                return MaybeHandle::new();
            }
            let break_points_hit = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                break_points_hit.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                break_points.deref_object(),
                DEFAULT_MODE,
            );
            return MaybeHandle::from_handle::<FixedArray>(break_points_hit);
        }
        let array = DirectHandle::<FixedArray>::with_object(
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(break_points.deref_object()),
            (*this).isolate,
        );
        let num_objects = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let break_points_hit = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            num_objects,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let mut break_points_hit_count: u32 = 0;
        *has_break_points = false;
        for i in 0..num_objects {
            let break_point =
                cast::<DirectHandle<Object>, DirectHandle<BreakPoint>, BreakPoint, Object>(direct_handle_tagged::<
                    TaggedObject,
                    Object,
                >(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    (*this).isolate,
                ));
            *has_break_points |= BreakPoint::id(break_point.arrow().arrow().arrow()) != Self::INSTRUMENTATION_ID;
            if Self::check_break_point(this, break_point, is_break_at_entry) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    break_points_hit.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
        FixedArray::right_trim(break_points_hit.arrow().arrow(), (*this).isolate, break_points_hit_count);
        MaybeHandle::from_handle::<FixedArray>(break_points_hit)
    }

    pub unsafe fn set_break_on_next_function_call(this: *mut Self) {
        // This method forces V8 to break on next function call regardless current
        // last_step_action. If any break happens between set_break_on_next_function_call
        // and clear_break_on_next_function_call, we will clear this flag and stepping. If
        // break does not happen, e.g. all called functions are blackboxed or no
        // function is called, then we will clear this flag and let stepping continue
        // its normal business.
        (*this).thread_local.break_on_next_function_call = true;
        Self::update_hook_on_function_call(this);
    }

    pub unsafe fn clear_break_on_next_function_call(this: *mut Self) {
        (*this).thread_local.break_on_next_function_call = false;
        Self::update_hook_on_function_call(this);
    }

    pub unsafe fn prepare_step_in(this: *mut Self, function: DirectHandle<JSFunction>) {
        let step_in = Self::last_step_action(this) as i32 >= StepAction::StepInto as i32
            || Self::break_on_next_function_call(this)
            || Self::scheduled_break_on_function_call(this);
        check!(step_in || Self::step_over_enters_functions(this), c"step_in || step_over_enters_functions()");
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            (*this).isolate,
        );
        if Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared)) {
            return;
        }
        if !step_in && !Self::should_enter_function(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared)) {
            return;
        }
        if function.deref().base.base.eq((*this).thread_local.ignore_step_into_function.base) {
            return;
        }
        TaggedObject::assign(&raw mut (*this).thread_local.ignore_step_into_function, Smi::zero().base);
        Self::flood_with_one_shot(this, shared, false);
    }

    pub unsafe fn prepare_step_in_suspended_generator(this: *mut Self) {
        check!(Self::has_suspended_generator(this), c"has_suspended_generator()");
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        (*this).thread_local.last_step_action = StepAction::StepInto;
        Self::update_hook_on_function_call(this);
        let function = DirectHandle::<JSFunction>::with_object(
            JSGeneratorObject::function(
                cast::<TaggedObject, Tagged<JSGeneratorObject>, JSGeneratorObject, Object>(
                    (*this).thread_local.suspended_generator,
                )
                .arrow(),
            ),
            (*this).isolate,
        );
        Self::flood_with_one_shot(
            this,
            handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                JSFunction::shared(function.arrow().arrow().arrow()),
                (*this).isolate,
            ),
            false,
        );
        Self::clear_suspended_generator(this);
    }

    pub unsafe fn prepare_step_on_throw(this: *mut Self) {
        if matches!(Self::last_step_action(this), StepAction::StepNone) {
            return;
        }
        if Self::ignore_events(this) {
            return;
        }
        if Self::in_debug_scope(this) {
            return;
        }
        if Self::break_disabled(this) {
            return;
        }
        Self::clear_one_shot(this);
        let mut current_frame_count = Self::current_frame_count(this);
        // Iterate through the stack looking for handlers.
        // To keep current_frame_count consistent with current_frame_count() and
        // target_frame_count, iterate with DebuggableStackFrameIterator and
        // decrement by it.frame_function_count() for every frame visited (including
        // Wasm frames, which cannot contain JS catch handlers).
        rt::local!(it = DebuggableStackFrameIterator::construct((*this).isolate));
        while !DebuggableStackFrameIterator::done(it) {
            if DebuggableStackFrameIterator::is_javascript(it) {
                let frame = DebuggableStackFrameIterator::javascript_frame(it);
                if ((**(frame as *const *const CommonFrameWithJSLinkageVtable)).lookup_exception_handler_in_table)(
                    frame as *mut CommonFrameWithJSLinkage,
                    std::ptr::null_mut::<i32>(),
                    std::ptr::null_mut::<CatchPrediction>(),
                ) > 0
                {
                    break;
                }
            }
            current_frame_count =
                current_frame_count.wrapping_sub(DebuggableStackFrameIterator::frame_function_count(it));
            DebuggableStackFrameIterator::advance(it);
        }
        // No handler found. Nothing to instrument.
        if DebuggableStackFrameIterator::done(it) {
            return;
        }
        let mut found_handler = false;
        // Iterate frames, including inlined frames. First, find the handler frame.
        // Then skip to the frame we want to break in, then instrument for stepping.
        while !DebuggableStackFrameIterator::done(it) {
            'next: {
                if !DebuggableStackFrameIterator::is_javascript(it) {
                    current_frame_count =
                        current_frame_count.wrapping_sub(DebuggableStackFrameIterator::frame_function_count(it));
                    break 'next;
                }
                let frame = DebuggableStackFrameIterator::javascript_frame(it);
                if matches!(Self::last_step_action(this), StepAction::StepInto)
                    || Self::step_over_enters_functions(this)
                {
                    // Deoptimize frame to ensure calls are checked for step-in.
                    Deoptimizer::deoptimize_function(
                        JavaScriptFrame::function(frame),
                        LazyDeoptimizeReason::Debugger,
                        StackFrame::lookup_code(frame as *const StackFrame),
                    );
                }
                rt::local!(summaries, FrameSummaries);
                ((**(frame as *const *const CommonFrameWithJSLinkageVtable)).summarize)(
                    summaries,
                    frame as *const CommonFrameWithJSLinkage,
                    rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
                );
                let _summaries = rt::guard(summaries);
                let mut i = FrameSummaries::size(summaries) as usize;
                while i != 0 {
                    'next2: {
                        let summary = <SmallVector<FrameSummary, 3>>::index(&raw mut (*summaries).frames, i - 1)
                            as *const FrameSummary;
                        if !found_handler {
                            // We have yet to find the handler. If the frame inlines multiple
                            // functions, we have to check each one for the handler.
                            // If it only contains one function, we already found the handler.
                            if FrameSummaries::size(summaries) > 1 {
                                if !FrameSummary::is_java_script(summary) {
                                    break 'next2;
                                }
                                let code = DirectHandle::<AbstractCode>::from_handle(
                                    JavaScriptFrameSummary::abstract_code(FrameSummary::as_java_script(summary)),
                                );
                                if matches!(AbstractCode::kind(code.arrow().arrow().arrow()), CodeKind::BUILTIN) {
                                    break 'next2;
                                }
                                let _cmp = cmp_eq_impl_code_kind(
                                    CodeKind::INTERPRETED_FUNCTION,
                                    AbstractCode::kind(code.arrow().arrow().arrow()),
                                );
                                rt::check!(_cmp, v8_fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
                                rt::local!(
                                    table = HandlerTable::construct_from_bytecode_array(
                                        AbstractCode::get_bytecode_array(code.arrow().arrow().arrow())
                                    )
                                );
                                let code_offset = FrameSummary::code_offset(summary);
                                found_handler = HandlerTable::lookup_handler_index_for_range(table, code_offset)
                                    != HandlerTable::NO_HANDLER_FOUND;
                            } else {
                                found_handler = true;
                            }
                        }
                        if found_handler {
                            // We found the handler. If we are stepping next or out, we need to
                            // iterate until we found the suitable target frame to break in.
                            if (matches!(Self::last_step_action(this), StepAction::StepOver)
                                || matches!(Self::last_step_action(this), StepAction::StepOut))
                                && current_frame_count > (*this).thread_local.target_frame_count
                            {
                                break 'next2;
                            }
                            if !FrameSummary::is_java_script(summary) {
                                break 'next2;
                            }
                            let info = Handle::<SharedFunctionInfo>::with_object(
                                JSFunction::shared(
                                    JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary))
                                        .arrow()
                                        .arrow(),
                                ),
                                (*this).isolate,
                            );
                            if !SharedFunctionInfo::is_subject_to_debugging(info.arrow().arrow()) {
                                break 'next2;
                            }
                            if Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(info)) {
                                break 'next2;
                            }
                            Self::flood_with_one_shot(this, info, false);
                            return;
                        }
                    }
                    i -= 1;
                    current_frame_count = current_frame_count.wrapping_sub(1);
                }
            }
            DebuggableStackFrameIterator::advance(it);
        }
    }

    /// Stepping handling.
    pub unsafe fn prepare_step(this: *mut Self, mut step_action: StepAction) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Get the frame where the execution has stopped and skip the debug frame if
        // any. The debug frame will only be present if execution was stopped due to
        // hitting a break point. In other situations (e.g. unhandled exception) the
        // debug frame is not present.
        let frame_id = Self::break_frame_id(this);
        // If there is no JavaScript stack don't do anything.
        if frame_id == NO_ID {
            return;
        }
        (*this).thread_local.last_step_action = step_action;
        rt::local!(frames_it = DebuggableStackFrameIterator::construct_with_id((*this).isolate, frame_id));
        let frame = DebuggableStackFrameIterator::frame(frames_it);
        let mut location = BreakLocation::invalid();
        let mut shared = Handle::<SharedFunctionInfo>::new();
        let mut current_frame_count = Self::current_frame_count(this);
        if StackFrame::is_javascript(frame as *const StackFrame) {
            // Get the debug info (create it if it does not exist).
            let summary: JavaScriptFrameSummary = {
                rt::temp!(t, FrameSummary);
                FrameSummary::get_innermost(t.p(), frame);
                *FrameSummary::as_java_script(t.live())
            };
            let function =
                DirectHandle::<JSFunction>::from_handle(JavaScriptFrameSummary::function(&raw const summary));
            shared = Handle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(function.arrow().arrow().arrow()),
                (*this).isolate,
            );
            if !Self::ensure_break_info(this, shared) {
                return;
            }
            Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
            // prepare_function_for_debug_execution can invalidate Baseline frames
            let js_frame = JavaScriptFrame::cast(DebuggableStackFrameIterator::reframe(frames_it) as *mut StackFrame);
            let debug_info = Handle::<DebugInfo>::with_object(
                *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
                (*this).isolate,
            );
            location = BreakLocation::from_frame(debug_info, js_frame);
            // Any step at a return is a step-out, and a step-out at a suspend behaves
            // like a return.
            if BreakLocation::is_return(&raw const location)
                || (BreakLocation::is_suspend(&raw const location) && matches!(step_action, StepAction::StepOut))
            {
                // On StepOut we'll ignore our further calls to current function in
                // prepare_step_in callback.
                if matches!(Self::last_step_action(this), StepAction::StepOut) {
                    TaggedObject::assign(
                        &raw mut (*this).thread_local.ignore_step_into_function,
                        function.deref().base.base,
                    );
                }
                step_action = StepAction::StepOut;
                if !Self::step_over_enters_functions(this) {
                    (*this).thread_local.last_step_action = StepAction::StepInto;
                }
            }
            // We need to schedule DebugOnFunction call callback
            Self::update_hook_on_function_call(this);
            // A step-next in blackboxed function is a step-out.
            if matches!(step_action, StepAction::StepOver)
                && Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared))
            {
                step_action = StepAction::StepOut;
            }
            (*this).thread_local.last_statement_position =
                JavaScriptFrameSummary::source_statement_position(&raw const summary);
            (*this).thread_local.last_bytecode_offset = JavaScriptFrameSummary::code_offset(&raw const summary);
            (*this).thread_local.last_frame_count = current_frame_count;
            // No longer perform the current async step.
            Self::clear_suspended_generator(this);
        } else if StackFrame::is_wasm(frame as *const StackFrame) && !matches!(step_action, StepAction::StepOut) {
            // Handle stepping in wasm.
            let wasm_frame = WasmFrame::cast(frame as *mut StackFrame);
            let native_module = WasmFrame::native_module(wasm_frame);
            let debug_info = NativeModule::get_debug_info(native_module);
            if wasm_debug::DebugInfo::prepare_step(debug_info, wasm_frame) {
                Self::update_hook_on_function_call(this);
                return;
            }
            // If the wasm code is not debuggable or will return after this step
            // (indicated by {prepare_step} returning false), then step out of that frame
            // instead.
            step_action = StepAction::StepOut;
            Self::update_hook_on_function_call(this);
        }
        match step_action {
            StepAction::StepNone => {
                unreachable!();
            }
            StepAction::StepOut => {
                // Clear last position info. For stepping out it does not matter.
                (*this).thread_local.last_statement_position = NO_SOURCE_POSITION;
                (*this).thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
                (*this).thread_local.last_frame_count = -1;
                if !shared.base.is_null() {
                    if !BreakLocation::is_return_or_suspend(&raw const location)
                        && !Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared))
                    {
                        // At not return position we flood return positions with one shots and
                        // will repeat StepOut automatically at next break.
                        (*this).thread_local.target_frame_count = current_frame_count;
                        (*this).thread_local.fast_forward_to_return = true;
                        Self::flood_with_one_shot(this, shared, true);
                        return;
                    }
                    if is_async_function(SharedFunctionInfo::kind(shared.arrow().arrow())) {
                        // Stepping out of an async function whose implicit promise is awaited
                        // by some other async function, should resume the latter. The return
                        // value here is either a JSPromise or a JSGeneratorObject (for the
                        // initial yield of async generators).
                        // It's possible to change the return value to something else though
                        // via the Chrome DevTools Protocol, so double-check first.
                        if is_js_receiver((*this).thread_local.return_value) {
                            let return_value = DirectHandle::<JSReceiver>::with_object(
                                cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(
                                    (*this).thread_local.return_value,
                                ),
                                (*this).isolate,
                            );
                            let awaited_by_holder =
                                DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
                                    (*this).isolate,
                                    return_value,
                                    DirectHandle::<Name>::from_handle_symbol(
                                        FactoryBase::<Factory>::promise_awaited_by_symbol::<Isolate>(Isolate::factory(
                                            (*this).isolate,
                                        )
                                            as *mut FactoryBase<Factory>),
                                    ),
                                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                                ));
                            if is_weak_fixed_array(awaited_by_holder.deref_object()) {
                                let weak_fixed_array =
                                    cast::<DirectHandle<Object>, DirectHandle<WeakFixedArray>, WeakFixedArray, Object>(
                                        awaited_by_holder,
                                    );
                                if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                                    weak_fixed_array.arrow().arrow().arrow() as *const FixedArrayBase,
                                )) == 1
                                    && <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                                        weak_fixed_array.arrow().arrow().arrow()
                                            as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                                        0,
                                    )
                                    .base
                                    .is_weak()
                                {
                                    let awaited_by = DirectHandle::<HeapObject>::with_object_heap_object(
                                        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                                            weak_fixed_array.arrow().arrow().arrow()
                                                as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                                            0,
                                        )
                                        .base
                                        .get_heap_object_assume_weak_with_isolate((*this).isolate),
                                        (*this).isolate,
                                    );
                                    if is_js_generator_object_heap_object(awaited_by.deref_heap_object()) {
                                        TaggedObject::assign(
                                            &raw mut (*this).thread_local.suspended_generator,
                                            awaited_by.deref_heap_object().base,
                                        );
                                        Self::clear_stepping(this);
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
                while !DebuggableStackFrameIterator::done(frames_it) {
                    'next: {
                        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(frames_it) as *const StackFrame) {
                            if in_current_frame {
                                in_current_frame = false;
                                break 'next;
                            }
                            // Handle stepping out into Wasm.
                            let wasm_frame =
                                WasmFrame::cast(DebuggableStackFrameIterator::frame(frames_it) as *mut StackFrame);
                            let native_module = WasmFrame::native_module(wasm_frame);
                            let debug_info = NativeModule::get_debug_info(native_module);
                            if wasm_debug::DebugInfo::is_frame_blackboxed(debug_info, wasm_frame) {
                                break 'next;
                            }
                            wasm_debug::DebugInfo::prepare_step_out_to(debug_info, wasm_frame);
                            return;
                        }
                        let js_frame =
                            JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(frames_it) as *mut StackFrame);
                        if matches!(Self::last_step_action(this), StepAction::StepInto)
                            || Self::step_over_enters_functions(this)
                        {
                            // Deoptimize frame to ensure calls are checked for step-in.
                            Deoptimizer::deoptimize_function(
                                JavaScriptFrame::function(js_frame),
                                LazyDeoptimizeReason::Debugger,
                                StackFrame::lookup_code(js_frame as *const StackFrame),
                            );
                        }
                        let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                        rt::scoped!(
                            VectorSharedFunctionInfoHandleAllocator,
                            infos = VectorSharedFunctionInfoHandleAllocator::new()
                        );
                        JavaScriptFrame::get_functions_handle(js_frame, &raw mut infos);
                        while !VectorSharedFunctionInfoHandleAllocator::empty(&raw const infos) {
                            'next2: {
                                let info = *VectorSharedFunctionInfoHandleAllocator::back(&raw mut infos);
                                VectorSharedFunctionInfoHandleAllocator::pop_back(&raw mut infos);
                                if in_current_frame {
                                    // We want to step out, so skip the current frame.
                                    in_current_frame = false;
                                    break 'next2;
                                }
                                if Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(info)) {
                                    break 'next2;
                                }
                                Self::flood_with_one_shot(this, info, false);
                                (*this).thread_local.target_frame_count = current_frame_count;
                                return;
                            }
                            current_frame_count = current_frame_count.wrapping_sub(1);
                        }
                    }
                    DebuggableStackFrameIterator::advance(frames_it);
                }
            }
            StepAction::StepOver | StepAction::StepInto => {
                if step_action == StepAction::StepOver {
                    (*this).thread_local.target_frame_count = current_frame_count;
                }
                Self::flood_with_one_shot(this, shared, false);
            }
        }
    }

    /// Simple function for returning the source positions for active break points.
    /// static
    pub unsafe fn get_source_break_locations(
        isolate: *mut Isolate,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> DirectHandle<Object> {
        if !SharedFunctionInfo::has_break_info(shared.arrow().arrow().arrow(), isolate) {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let debug_info = DirectHandle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(
                Isolate::debug(isolate),
                shared.deref(),
            )),
            isolate,
        );
        if DebugInfo::get_break_point_count(debug_info.arrow().arrow().arrow(), isolate) == 0 {
            return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        let locations = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DebugInfo::get_break_point_count(debug_info.arrow().arrow().arrow(), isolate),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut count: u32 = 0;
        let break_points_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            DebugInfo::break_points(debug_info.arrow().arrow().arrow()).arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_len {
            if !is_undefined_object(<TaggedArrayBase<FixedArray, Object>>::get(
                DebugInfo::break_points(debug_info.arrow().arrow().arrow()).arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )) {
                let break_point_info =
                    cast::<TaggedObject, Tagged<BreakPointInfo>, BreakPointInfo, Object>(<TaggedArrayBase<
                        FixedArray,
                        Object,
                    >>::get(
                        DebugInfo::break_points(debug_info.arrow().arrow().arrow()).arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ));
                let break_points = BreakPointInfo::get_break_point_count(break_point_info.arrow(), isolate);
                if break_points == 0 {
                    continue;
                }
                for _ in 0..break_points {
                    <TaggedArrayBase<FixedArray, Object>>::set(
                        locations.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        count,
                        Smi::from_int(BreakPointInfo::source_position(break_point_info.arrow())),
                    );
                    count = count.wrapping_add(1);
                }
            }
        }
        DirectHandle::from_direct_handle_fixed_array(locations)
    }

    pub unsafe fn clear_stepping(this: *mut Self) {
        // Clear the various stepping setup.
        Self::clear_one_shot(this);
        Self::clear_muted_location(this);
        (*this).thread_local.last_step_action = StepAction::StepNone;
        (*this).thread_local.last_statement_position = NO_SOURCE_POSITION;
        (*this).thread_local.last_bytecode_offset = FUNCTION_ENTRY_BYTECODE_OFFSET;
        TaggedObject::assign(&raw mut (*this).thread_local.ignore_step_into_function, Smi::zero().base);
        (*this).thread_local.fast_forward_to_return = false;
        (*this).thread_local.last_frame_count = -1;
        (*this).thread_local.target_frame_count = -1;
        (*this).thread_local.break_on_next_function_call = false;
        (*this).thread_local.scheduled_break_on_next_function_call = <EnumSet<BreakReason>>::new();
        Self::clear_restart_frame(this);
        Self::update_hook_on_function_call(this);
    }

    /// Clear all one-shot instrumentations, but restore break points.
    /// Clears all the one-shot break points that are currently set. Normally this
    /// function is called each time a break point is hit as one shot break points
    /// are used to support stepping.
    pub unsafe fn clear_one_shot(this: *mut Self) {
        // The current implementation just runs through all the breakpoints. When the
        // last break point for a function is removed that function is automatically
        // removed from the list.
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut it = DebugInfoCollectionIterator::new(&raw mut (*this).debug_infos);
        while it.has_next() {
            let debug_info = Handle::<DebugInfo>::with_object(it.next(), (*this).isolate);
            Self::clear_break_points(this, debug_info);
            Self::apply_break_points(this, debug_info);
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
    }

    /// Clear information pertaining to break location muting.
    pub unsafe fn clear_muted_location(this: *mut Self) {
        TaggedObject::assign(&raw mut (*this).thread_local.muted_function, Smi::zero().base);
        (*this).thread_local.muted_position = -1;
    }

    /// Mute additional pauses from this JavaScript location.
    pub unsafe fn set_muted_location(
        this: *mut Self,
        function: DirectHandle<SharedFunctionInfo>,
        location: *const BreakLocation,
    ) {
        TaggedObject::assign(&raw mut (*this).thread_local.muted_function, function.deref().base.base);
        (*this).thread_local.muted_position = BreakLocation::position(location);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardBaselineCodeVisitor {
    pub base: ThreadVisitor,
    pub shared: Tagged<SharedFunctionInfo>,
}

impl DiscardBaselineCodeVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadVisitor::destroy(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn with_shared(shared: Tagged<SharedFunctionInfo>) -> Self {
        let mut this = Self { base: ThreadVisitor::new(), shared };
        this.base.vptr = &raw const DISCARD_BASELINE_CODE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadVisitor::new(), shared: <Tagged<SharedFunctionInfo>>::new() };
        this.base.vptr = &raw const DISCARD_BASELINE_CODE_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_thread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        let deopt_all = (*this).shared.base.base.eq(<Tagged<SharedFunctionInfo>>::new().base.base);
        {
            rt::local!(it = JavaScriptStackFrameIterator::construct_with_top(isolate, top));
            while !JavaScriptStackFrameIterator::done(it) {
                'next: {
                    if !deopt_all
                        && JSFunction::shared(
                            ({
                                let object = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                                JavaScriptFrame::function(object)
                            })
                            .arrow(),
                        )
                        .base
                        .base
                        .ne((*this).shared.base.base)
                    {
                        break 'next;
                    }
                    let object = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                    if ((**(object as *const *const JavaScriptFrameVtable)).type_)(object) != StackFrame::BASELINE && {
                        let object_2 = JavaScriptStackFrameIterator::frame(it) as *const JavaScriptFrame;
                        ((**(object_2 as *const *const JavaScriptFrameVtable)).type_)(object_2)
                    }
                        != StackFrame::INTERPRETED
                    {
                        break 'next;
                    }
                    let code = StackFrame::lookup_code(JavaScriptStackFrameIterator::frame(it) as *const StackFrame);
                    // We need to check CodeKind rather than StackFrame type here since
                    // previous iterations might already patched this baseline code,
                    // but we need to update remaining baseline stack frames as well.
                    if matches!(Code::kind(code.arrow()), CodeKind::BASELINE) {
                        let frame =
                            UnoptimizedJSFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
                        if (*V8_FLAGS.p()).trace_baseline.to_bool() {
                            print_f(c"[Sparkplug] discarding on-stack ".as_ptr(), rt::va!());
                            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(code.base.base, *stdout.p());
                            print_f(c"\n".as_ptr(), rt::va!());
                        }
                        let bytecode_offset = Code::get_bytecode_offset_for_baseline_pc(
                            code.arrow(),
                            StackFrame::pc(frame as *const StackFrame),
                            UnoptimizedJSFrame::get_bytecode_array(frame),
                        );
                        let pc_addr = StackFrame::pc_address(frame as *const StackFrame);
                        let advance: usize = if bytecode_offset == FUNCTION_ENTRY_BYTECODE_OFFSET {
                            Code::instruction_start(
                                Builtins::code_handle(
                                    Isolate::builtins(isolate),
                                    builtin::BaselineOutOfLinePrologueDeopt,
                                )
                                .arrow()
                                .arrow(),
                            )
                        } else {
                            Code::instruction_start(
                                Builtins::code_handle(
                                    Isolate::builtins(isolate),
                                    builtin::InterpreterEnterAtNextBytecode,
                                )
                                .arrow()
                                .arrow(),
                            )
                        };
                        if FlagValues::CET_COMPATIBLE.to_bool() {
                            Code::set_marked_for_deoptimization_isolate(
                                StackFrame::lookup_code(frame as *const StackFrame).arrow(),
                                isolate,
                                LazyDeoptimizeReason::Debugger,
                            );
                            Deoptimizer::patch_to_jump(*pc_addr, advance);
                        } else {
                            PointerAuthentication::replace_pc(pc_addr, advance, SYSTEM_POINTER_SIZE);
                        }
                        InterpretedFrame::patch_bytecode_offset(
                            InterpretedFrame::cast(JavaScriptStackFrameIterator::reframe(it) as *mut StackFrame),
                            bytecode_offset,
                        );
                    }
                }
                JavaScriptStackFrameIterator::advance(it);
            }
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
        type_info: std::ptr::null(),
        slots: DiscardBaselineCodeVisitorVtable {
            visit_thread: DiscardBaselineCodeVisitor::visit_thread,
            destroy: DiscardBaselineCodeVisitor::destroy,
            delete: |p0| unsafe {
                DiscardBaselineCodeVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Debug {
    pub unsafe fn discard_baseline_code(this: *mut Self, shared: Tagged<SharedFunctionInfo>) {
        if (*V8_FLAGS.p()).trace_baseline.to_bool() {
            print_f(c"[Sparkplug] discarding baseline code for ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(shared.base.base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::with_shared(shared);
        DiscardBaselineCodeVisitor::visit_thread(
            &raw mut visitor,
            (*this).isolate,
            Isolate::thread_local_top((*this).isolate),
        );
        ThreadManager::iterate_archived_threads(
            Isolate::thread_manager((*this).isolate),
            &raw mut visitor as *mut ThreadVisitor,
        );
        // TODO(v8:11429): Avoid this heap walk somehow.
        rt::object!(
            iterator = HeapObjectIterator::construct(Isolate::heap((*this).isolate), HeapObjectsFiltering::NoFiltering)
        );
        let trampoline = Builtins::code_handle(Isolate::builtins((*this).isolate), builtin::InterpreterEntryTrampoline);
        SharedFunctionInfo::flush_baseline_code(shared.arrow());
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            if is_js_function_heap_object(obj) {
                let fun = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(obj);
                if JSFunction::shared(fun.arrow()).base.base.eq(shared.base.base)
                    && JSFunction::active_tier_is_baseline(
                        fun.arrow(),
                        IsolateForSandbox::new::<Isolate>((*this).isolate),
                    )
                {
                    JSFunction::update_code(
                        fun.arrow(),
                        (*this).isolate,
                        trampoline.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            obj = HeapObjectIterator::next(iterator);
        }
    }

    pub unsafe fn discard_all_baseline_code(this: *mut Self) {
        if (*V8_FLAGS.p()).trace_baseline.to_bool() {
            print_f(c"[Sparkplug] discarding all baseline code\n".as_ptr(), rt::va!());
        }
        let mut visitor = DiscardBaselineCodeVisitor::new();
        DiscardBaselineCodeVisitor::visit_thread(
            &raw mut visitor,
            (*this).isolate,
            Isolate::thread_local_top((*this).isolate),
        );
        rt::object!(
            iterator = HeapObjectIterator::construct(Isolate::heap((*this).isolate), HeapObjectsFiltering::NoFiltering)
        );
        let trampoline = Builtins::code_handle(Isolate::builtins((*this).isolate), builtin::InterpreterEntryTrampoline);
        ThreadManager::iterate_archived_threads(
            Isolate::thread_manager((*this).isolate),
            &raw mut visitor as *mut ThreadVisitor,
        );
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            if is_js_function_heap_object(obj) {
                let fun = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(obj);
                if JSFunction::active_tier_is_baseline(fun.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate))
                {
                    JSFunction::update_code(
                        fun.arrow(),
                        (*this).isolate,
                        trampoline.deref(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            } else if is_shared_function_info_heap_object(obj) {
                let shared = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj);
                if SharedFunctionInfo::has_baseline_code(shared.arrow()) {
                    SharedFunctionInfo::flush_baseline_code(shared.arrow());
                }
            }
            obj = HeapObjectIterator::next(iterator);
        }
    }

    pub unsafe fn deoptimize_function(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) {
        if SharedFunctionInfo::has_baseline_code(shared.arrow().arrow().arrow()) {
            Self::discard_baseline_code(this, shared.deref());
        }
        Deoptimizer::deoptimize_all_optimized_code_with_function((*this).isolate, shared);
    }

    pub unsafe fn prepare_function_for_debug_execution(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) {
        // To prepare bytecode for debugging, we already need to have the debug
        // info (containing the debug copy) upfront, but since we do not recompile,
        // preparing for break points cannot fail.
        let debug_info = DirectHandle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
            (*this).isolate,
        );
        let flags = DebugInfo::flags(debug_info.arrow().arrow().arrow(), RELAXED_LOAD);
        let needs_deopt_for_break_info =
            DebugInfo::has_break_info(debug_info.arrow().arrow().arrow()) && !flags.deoptimized_for_break_info();
        if flags.prepared_for_debug_execution() && !needs_deopt_for_break_info {
            return;
        }
        // Ensure all optimized code (and inlined callers) are deoptimized. We only
        // mark deoptimized_for_break_info when has_break_info() is true so that an
        // earlier side-effect check does not prevent subsequent deoptimization when
        // break info is added later.
        if !flags.deoptimized_for_break_info() {
            if DebugInfo::can_break_at_entry(debug_info.arrow().arrow().arrow()) {
                // Deopt everything in case the function is inlined anywhere.
                Deoptimizer::deoptimize_all((*this).isolate);
                Self::discard_all_baseline_code(this);
            } else {
                Self::deoptimize_function(this, shared);
            }
            if DebugInfo::has_break_info(debug_info.arrow().arrow().arrow()) {
                DebugInfo::set_flags(
                    debug_info.arrow().arrow().arrow(),
                    DebugInfo::flags(debug_info.arrow().arrow().arrow(), RELAXED_LOAD)
                        .with_deoptimized_for_break_info(true),
                    RELAXED_STORE,
                );
            }
        }
        if flags.prepared_for_debug_execution() {
            return;
        }
        if SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow()) {
            SharedFunctionInfo::install_debug_bytecode(shared, (*this).isolate);
        }
        if DebugInfo::can_break_at_entry(debug_info.arrow().arrow().arrow()) {
            Self::install_debug_break_trampoline(this);
        } else {
            // Update PCs on the stack to point to recompiled code.
            rt::local!(
                redirect_visitor = RedirectActiveFunctions::construct(
                    (*this).isolate,
                    shared.deref(),
                    RedirectActiveFunctionsMode::UseDebugBytecode
                )
            );
            RedirectActiveFunctions::visit_thread(
                redirect_visitor,
                (*this).isolate,
                Isolate::thread_local_top((*this).isolate),
            );
            ThreadManager::iterate_archived_threads(
                Isolate::thread_manager((*this).isolate),
                redirect_visitor as *mut ThreadVisitor,
            );
        }
        DebugInfo::set_flags(
            debug_info.arrow().arrow().arrow(),
            DebugInfo::flags(debug_info.arrow().arrow().arrow(), RELAXED_LOAD).with_prepared_for_debug_execution(true),
            RELAXED_STORE,
        );
    }
}

pub unsafe fn is_js_function_and_needs_trampoline(isolate: *mut Isolate, maybe_function: TaggedObject) -> bool {
    if !is_js_function(maybe_function) {
        return false;
    }
    let mut debug_info = Debug::try_get_debug_info(
        Isolate::debug(isolate),
        JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(maybe_function).arrow()),
    );
    debug_info.base.base.base.base.base.has_value()
        && DebugInfo::can_break_at_entry((*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow())
}

impl Debug {
    pub unsafe fn install_debug_break_trampoline(this: *mut Self) {
        // Check the list of debug infos whether the debug break trampoline needs to
        // be installed. If that's the case, iterate the heap for functions to rewire
        // to the trampoline.
        // If there is a breakpoint at function entry, we need to install trampoline.
        let mut needs_to_use_trampoline = false;
        // If there we break at entry to an api callback, we need to clear ICs.
        let mut needs_to_clear_ic = false;
        let mut it = DebugInfoCollectionIterator::new(&raw mut (*this).debug_infos);
        while it.has_next() {
            let debug_info = it.next();
            if DebugInfo::can_break_at_entry(debug_info.arrow()) {
                needs_to_use_trampoline = true;
                if SharedFunctionInfo::is_api_function(DebugInfo::shared(debug_info.arrow()).arrow()) {
                    needs_to_clear_ic = true;
                    break;
                }
            }
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
        if !needs_to_use_trampoline {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let trampoline = DirectHandle::<Code>::from_handle(Builtins::code_handle(
            Isolate::builtins((*this).isolate),
            builtin::DebugBreakTrampoline,
        ));
        rt::scoped!(VectorJSFunctionHandleAllocator, needs_compile = VectorJSFunctionHandleAllocator::new());
        rt::scoped!(
            VectorAccessorPairHandlePairAllocator,
            needs_instantiate = VectorAccessorPairHandlePairAllocator::new()
        );
        {
            // Deduplicate {needs_instantiate} by recording all collected AccessorPairs.
            rt::object!(recorded = SetAccessorPair::construct());
            rt::object!(
                iterator =
                    HeapObjectIterator::construct(Isolate::heap((*this).isolate), HeapObjectsFiltering::NoFiltering)
            );
            let mut obj = HeapObjectIterator::next(iterator);
            while !obj.is_null() {
                if needs_to_clear_ic && is_feedback_vector_heap_object(obj) {
                    FeedbackVector::clear_slots(
                        cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(obj).arrow(),
                        (*this).isolate,
                    );
                } else if is_js_function_and_needs_trampoline((*this).isolate, TaggedObject::from_tagged_impl(obj.base))
                {
                    let fun = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(obj);
                    if !JSFunction::is_compiled(fun.arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)) {
                        VectorJSFunctionHandleAllocator::push_back_move_move(
                            &raw mut needs_compile,
                            handle::<Tagged<JSFunction>, JSFunction>(fun, (*this).isolate),
                        );
                    } else {
                        JSFunction::update_code(
                            fun.arrow(),
                            (*this).isolate,
                            trampoline.deref(),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                } else if is_js_object_heap_object(obj) {
                    let object = cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(obj);
                    let descriptors = Map::instance_descriptors_with_acquire_load_tag(
                        HeapObject::map(object.arrow() as *const HeapObject).arrow(),
                        ACQUIRE_LOAD,
                    );
                    let mut range =
                        Map::iterate_own_descriptors(HeapObject::map(object.arrow() as *const HeapObject).arrow());
                    let mut begin = InternalIndexRange::begin(&raw mut range);
                    let end = InternalIndexRange::end(&raw mut range);
                    while begin.ne(end) {
                        'next: {
                            let i = InternalIndex::deref(&raw mut begin);
                            if matches!(
                                DescriptorArray::get_details(descriptors.arrow(), i).kind(),
                                PropertyKind::Accessor
                            ) {
                                let value = DescriptorArray::get_strong_value(descriptors.arrow(), i);
                                if !is_accessor_pair(value) {
                                    break 'next;
                                }
                                let accessor_pair =
                                    cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                                if !is_function_template_info(AccessorPair::getter(accessor_pair.arrow()))
                                    && !is_function_template_info(AccessorPair::setter(accessor_pair.arrow()))
                                {
                                    break 'next;
                                }
                                if tree::ne_tree_const_iterator::<Tagged<AccessorPair>, TreeNodeAccessorPair>(
                                    SetAccessorPair::find::<TreeNodeAccessorPair, (), ()>(
                                        recorded,
                                        &raw const accessor_pair,
                                    ),
                                    SetAccessorPair::end(recorded),
                                ) {
                                    break 'next;
                                }
                                VectorAccessorPairHandlePairAllocator::emplace_back::<
                                    Handle<AccessorPair>,
                                    Handle<NativeContext>,
                                    Handle<AccessorPair>,
                                    Handle<NativeContext>,
                                >(
                                    &raw mut needs_instantiate,
                                    handle::<Tagged<AccessorPair>, AccessorPair>(accessor_pair, (*this).isolate),
                                    handle::<Tagged<NativeContext>, NativeContext>(
                                        *optional::<Tagged<NativeContext>>::value_mut_3(
                                            &mut JSReceiver::get_creation_context(object.arrow() as *const JSReceiver),
                                        ),
                                        (*this).isolate,
                                    ),
                                );
                                SetAccessorPair::insert_2(recorded, &raw const accessor_pair);
                            }
                        }
                        InternalIndex::inc(&raw mut begin);
                    }
                }
                obj = HeapObjectIterator::next(iterator);
            }
        }
        // Forcibly instantiate all lazy accessor pairs to make sure that they
        // properly hit the debug break trampoline.
        for tuple in rt::values(
            VectorAccessorPairHandlePairAllocator::begin(&raw mut needs_instantiate).__i,
            VectorAccessorPairHandlePairAllocator::end(&raw mut needs_instantiate).__i,
        ) {
            let accessor_pair = DirectHandle::<AccessorPair>::from_handle(tuple.first);
            let native_context = DirectHandle::<NativeContext>::from_handle(tuple.second);
            let getter = DirectHandle::<Object>::from_handle_js_any(AccessorPair::get_component(
                (*this).isolate,
                native_context,
                accessor_pair,
                AccessorComponent::ACCESSOR_GETTER,
            ));
            if is_js_function_and_needs_trampoline((*this).isolate, getter.deref_object()) {
                JSFunction::update_code(
                    cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(getter)
                        .arrow()
                        .arrow()
                        .arrow(),
                    (*this).isolate,
                    trampoline.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            let setter = DirectHandle::<Object>::from_handle_js_any(AccessorPair::get_component(
                (*this).isolate,
                native_context,
                accessor_pair,
                AccessorComponent::ACCESSOR_SETTER,
            ));
            if is_js_function_and_needs_trampoline((*this).isolate, setter.deref_object()) {
                JSFunction::update_code(
                    cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(setter)
                        .arrow()
                        .arrow()
                        .arrow(),
                    (*this).isolate,
                    trampoline.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        // By overwriting the function code with DebugBreakTrampoline, which tailcalls
        // to shared code, we bypass compile_lazy. Perform compile_lazy here instead.
        let mut begin = VectorJSFunctionHandleAllocator::begin(&raw mut needs_compile);
        let end = VectorJSFunctionHandleAllocator::end(&raw mut needs_compile);
        while !eq_wrap_iter::<Handle<JSFunction>>(begin, end) {
            let fun = DirectHandle::<JSFunction>::from_handle(*begin.deref());
            let mut is_compiled_scope = IsCompiledScope::new();
            Compiler::compile((*this).isolate, fun, ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope);
            JSFunction::update_code(
                fun.arrow().arrow().arrow(),
                (*this).isolate,
                trampoline.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut Handle<JSFunction>>::inc_2(&raw mut begin);
        }
    }
}

pub unsafe fn find_breakable_positions(
    debug_info: Handle<DebugInfo>,
    start_position: i32,
    end_position: i32,
    locations: *mut VectorBreakLocationAllocator_2,
) {
    rt::object!(it = BreakIterator::construct(debug_info));
    while !BreakIterator::done(it) {
        if !matches!(BreakIterator::get_debug_break_type(it), DebugBreakType::DEBUG_BREAK_SLOT_AT_SUSPEND)
            && BreakIterator::position(it) >= start_position
            && BreakIterator::position(it) < end_position
        {
            VectorBreakLocationAllocator_2::push_back_move_move_2(
                locations,
                &mut BreakIterator::get_break_location(it),
            );
        }
        BreakIterator::next(it);
    }
}

pub unsafe fn compile_top_level(
    isolate: *mut Isolate,
    script: Handle<Script>,
    result: *mut MaybeHandle<SharedFunctionInfo>,
) -> bool {
    if !Script::is_host(script.arrow().arrow()) {
        return false;
    }
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    let mut flags = UnoptimizedCompileFlags::for_script_compile(isolate, script.deref());
    UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
    let mut is_compiled_scope = IsCompiledScope::new();
    let maybe_result = Compiler::compile_toplevel(parse_info, script, isolate, &raw mut is_compiled_scope);
    if maybe_result.base.is_null() {
        if Isolate::has_exception(isolate) {
            Isolate::clear_exception(isolate);
        }
        return false;
    }
    if !result.is_null() {
        *result = maybe_result;
    }
    true
}

impl Debug {
    pub unsafe fn get_possible_breakpoints(
        this: *mut Self,
        script: Handle<Script>,
        start_position: i32,
        end_position: i32,
        restrict_to_function: bool,
        locations: *mut VectorBreakLocationAllocator_2,
    ) -> bool {
        if restrict_to_function {
            let result = Self::find_innermost_containing_function_info(this, script, start_position);
            if is_undefined_object(result.deref_object()) {
                return false;
            }
            // Make sure the function has set up the debug info.
            let shared = cast::<Handle<Object>, Handle<SharedFunctionInfo>, SharedFunctionInfo, Object>(result);
            if !Self::ensure_break_info(this, shared) {
                return false;
            }
            Self::prepare_function_for_debug_execution(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
            let debug_info = Handle::<DebugInfo>::with_object(
                *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, shared.deref())),
                (*this).isolate,
            );
            find_breakable_positions(debug_info, start_position, end_position, locations);
            return true;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::scoped!(
            VectorSharedFunctionInfoHandleAllocator,
            candidates = VectorSharedFunctionInfoHandleAllocator::new()
        );
        if !Self::find_shared_function_infos_intersecting_range(
            this,
            script,
            start_position,
            end_position,
            &raw mut candidates,
        ) {
            return false;
        }
        for candidate in rt::each(
            VectorSharedFunctionInfoHandleAllocator::begin(&raw mut candidates).__i,
            VectorSharedFunctionInfoHandleAllocator::end(&raw mut candidates).__i,
        ) {
            check!(
                SharedFunctionInfo::has_break_info((*candidate).arrow().arrow(), (*this).isolate),
                c"candidate->HasBreakInfo(isolate_)"
            );
            let debug_info = Handle::<DebugInfo>::with_object(
                *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, (*candidate).deref())),
                (*this).isolate,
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
            current_candidate: <Tagged<SharedFunctionInfo>>::new(),
            current_candidate_closure: <Tagged<JSFunction>>::new(),
            current_start_position: NO_SOURCE_POSITION,
            target_position,
        }
    }

    #[inline]
    pub unsafe fn new_candidate(this: *mut Self, shared: Tagged<SharedFunctionInfo>, closure: Tagged<JSFunction>) {
        if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow()) {
            return;
        }
        let mut start_position = SharedFunctionInfo::function_token_position(shared.arrow());
        if start_position == NO_SOURCE_POSITION {
            start_position = SharedFunctionInfo::start_position(shared.arrow());
        }
        if start_position > (*this).target_position {
            return;
        }
        if (*this).target_position >= SharedFunctionInfo::end_position(shared.arrow()) {
            // The SharedFunctionInfo::end_position() is generally exclusive, but there
            // are assumptions in various places in the debugger that for script level
            // (toplevel function) there's an end position that is technically outside
            // the script. It might be worth revisiting the overall design here at
            // some point in the future.
            if !SharedFunctionInfo::is_toplevel(shared.arrow())
                || (*this).target_position > SharedFunctionInfo::end_position(shared.arrow())
            {
                return;
            }
        }
        if !(*this).current_candidate.base.is_null() {
            if (*this).current_start_position == start_position
                && SharedFunctionInfo::end_position(shared.arrow())
                    == SharedFunctionInfo::end_position((*this).current_candidate.arrow())
            {
                // If we already have a matching closure, do not throw it away.
                if !(*this).current_candidate_closure.base.is_null() && closure.base.is_null() {
                    return;
                }
                // If a top-level function contains only one function
                // declaration the source for the top-level and the function
                // is the same. In that case prefer the non top-level function.
                if !SharedFunctionInfo::is_toplevel((*this).current_candidate.arrow())
                    && SharedFunctionInfo::is_toplevel(shared.arrow())
                {
                    return;
                }
            } else if start_position < (*this).current_start_position
                || SharedFunctionInfo::end_position((*this).current_candidate.arrow())
                    < SharedFunctionInfo::end_position(shared.arrow())
            {
                return;
            }
        }
        (*this).current_start_position = start_position;
        (*this).current_candidate = shared;
        (*this).current_candidate_closure = closure;
    }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> Tagged<SharedFunctionInfo> { (*this).current_candidate }
}

pub unsafe fn find_shared_function_info_candidate(
    position: i32,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
) -> Tagged<SharedFunctionInfo> {
    let mut finder = SharedFunctionInfoFinder::new(position);
    rt::local!(iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = SharedFunctionInfoScriptIterator::next(iterator);
    while !info.base.is_null() {
        SharedFunctionInfoFinder::new_candidate(&raw mut finder, info, <Tagged<JSFunction>>::new());
        info = SharedFunctionInfoScriptIterator::next(iterator);
    }
    SharedFunctionInfoFinder::result(&raw mut finder)
}

impl Debug {
    pub unsafe fn find_closest_shared_function_info_from_position(
        this: *mut Self,
        position: i32,
        script: Handle<Script>,
        outer_shared: Handle<SharedFunctionInfo>,
    ) -> Handle<SharedFunctionInfo> {
        let outer_debug_info = Handle::<DebugInfo>::with_object(
            *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, outer_shared.deref())),
            (*this).isolate,
        );
        check!(DebugInfo::has_break_info(outer_debug_info.arrow().arrow()), c"outer_debug_info->HasBreakInfo()");
        let mut closest_position = Self::find_breakable_position(this, outer_debug_info, position);
        let mut closest_candidate = outer_shared;
        if closest_position == position {
            return outer_shared;
        }
        let start_position = SharedFunctionInfo::start_position(outer_shared.arrow().arrow());
        let end_position = SharedFunctionInfo::end_position(outer_shared.arrow().arrow());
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
        rt::scoped!(
            VectorSharedFunctionInfoHandleAllocator,
            candidates = VectorSharedFunctionInfoHandleAllocator::new()
        );
        // Find all shared function infos of functions that are intersecting from
        // the requested position until the end of the enclosing function.
        if !Self::find_shared_function_infos_intersecting_range(
            this,
            script,
            position,
            closest_position,
            &raw mut candidates,
        ) {
            return outer_shared;
        }
        for candidate in rt::values(
            VectorSharedFunctionInfoHandleAllocator::begin(&raw mut candidates).__i,
            VectorSharedFunctionInfoHandleAllocator::end(&raw mut candidates).__i,
        ) {
            let debug_info = Handle::<DebugInfo>::with_object(
                *optional::<Tagged<DebugInfo>>::value_mut_3(&mut Self::try_get_debug_info(this, candidate.deref())),
                (*this).isolate,
            );
            check!(DebugInfo::has_break_info(debug_info.arrow().arrow()), c"debug_info->HasBreakInfo()");
            let candidate_position = Self::find_breakable_position(this, debug_info, position);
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
        this: *mut Self,
        script: Handle<Script>,
        start_position: i32,
        end_position: i32,
        intersecting_shared: *mut VectorSharedFunctionInfoHandleAllocator,
    ) -> bool {
        let mut candidate_subsumes_range = false;
        let mut tried_top_level_compile = false;
        loop {
            rt::scoped!(
                VectorSharedFunctionInfoHandleAllocator,
                candidates = VectorSharedFunctionInfoHandleAllocator::new()
            );
            rt::scoped!(VectorIsCompiledScope, compiled_scopes = VectorIsCompiledScope::new());
            {
                rt::local!(
                    iterator =
                        SharedFunctionInfoScriptIterator::construct_with_isolate((*this).isolate, script.deref())
                );
                let mut info = SharedFunctionInfoScriptIterator::next(iterator);
                while !info.base.is_null() {
                    'next: {
                        if SharedFunctionInfo::end_position(info.arrow()) < start_position
                            || SharedFunctionInfo::start_position(info.arrow()) >= end_position
                        {
                            break 'next;
                        }
                        candidate_subsumes_range |= SharedFunctionInfo::start_position(info.arrow()) <= start_position
                            && SharedFunctionInfo::end_position(info.arrow()) >= end_position;
                        if !SharedFunctionInfo::is_subject_to_debugging(info.arrow()) {
                            break 'next;
                        }
                        if !SharedFunctionInfo::is_compiled(info.arrow())
                            && !SharedFunctionInfo::allows_lazy_compilation(info.arrow())
                        {
                            break 'next;
                        }
                        VectorSharedFunctionInfoHandleAllocator::push_back_move_move(
                            &raw mut candidates,
                            handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(info, (*this).isolate),
                        );
                    }
                    info = SharedFunctionInfoScriptIterator::next(iterator);
                }
            }
            if !tried_top_level_compile
                && !candidate_subsumes_range
                && *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                    Script::infos(script.arrow().arrow()).arrow() as *const FixedArrayBase,
                )) > 0
            {
                let shared = Self::get_top_level_with_recompile(this, script, &raw mut tried_top_level_compile);
                if shared.is_null() {
                    return false;
                }
                if tried_top_level_compile {
                    continue;
                }
            }
            let mut was_compiled = false;
            for candidate in rt::each(
                VectorSharedFunctionInfoHandleAllocator::begin(&raw mut candidates).__i,
                VectorSharedFunctionInfoHandleAllocator::end(&raw mut candidates).__i,
            ) {
                let mut is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate((*candidate).arrow().arrow(), (*this).isolate);
                if !is_compiled_scope.is_compiled() {
                    // InstructionStream that cannot be compiled lazily are internal and not
                    // debuggable.
                    if !Compiler::compile_shared_function_info(
                        (*this).isolate,
                        *candidate,
                        ClearExceptionFlag::CLEAR_EXCEPTION,
                        &raw mut is_compiled_scope,
                        StrongAlias::<CreateSourcePositionsTag, bool>::from_move(false),
                    ) {
                        return false;
                    } else {
                        was_compiled = true;
                    }
                }
                VectorIsCompiledScope::push_back(&raw mut compiled_scopes, is_compiled_scope);
                if !Self::ensure_break_info(this, *candidate) {
                    return false;
                }
                Self::prepare_function_for_debug_execution(
                    this,
                    DirectHandle::<SharedFunctionInfo>::from_handle(*candidate),
                );
            }
            if was_compiled {
                continue;
            }
            VectorSharedFunctionInfoHandleAllocator::assign_move(intersecting_shared, &raw mut candidates);
            return true;
        }
    }

    pub unsafe fn get_top_level_with_recompile(
        this: *mut Self,
        script: Handle<Script>,
        did_compile: *mut bool,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        let maybe_toplevel = <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
            Script::infos(script.arrow().arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            FUNCTION_LITERAL_ID_TOP_LEVEL as u32,
        );
        let mut heap_object = TaggedHeapObject::new();
        let top_level_info_exists =
            maybe_toplevel.base.get_heap_object_with_result(&raw mut heap_object) && !is_undefined(heap_object);
        if top_level_info_exists {
            if !did_compile.is_null() {
                *did_compile = false;
            }
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
            >(
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(heap_object),
                (*this).isolate,
            ));
        }
        let mut shared = MaybeHandle::<SharedFunctionInfo>::new();
        compile_top_level((*this).isolate, script, &raw mut shared);
        if !did_compile.is_null() {
            *did_compile = true;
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
        this: *mut Self,
        script: Handle<Script>,
        position: i32,
    ) -> Handle<Object> {
        let mut iteration: i32 = 0;
        'outer: loop {
            'next: {
                // Go through all shared function infos associated with this script to
                // find the innermost function containing this position.
                // If there is no shared function info for this script at all, there is
                // no point in looking for it by walking the heap.

                let shared = find_shared_function_info_candidate(
                    position,
                    DirectHandle::<Script>::from_handle(script),
                    (*this).isolate,
                );
                if shared.base.is_null() {
                    if iteration > 0 {
                        break 'outer;
                    }
                    // It might be that the shared function info is not available as the
                    // top level functions are removed due to the GC. Try to recompile
                    // the top level functions.
                    let success = compile_top_level(
                        (*this).isolate,
                        script,
                        std::ptr::null_mut::<MaybeHandle<SharedFunctionInfo>>(),
                    );
                    if !success {
                        break 'outer;
                    }
                    break 'next;
                }
                // We found it if it's already compiled.
                let mut is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow(), (*this).isolate);
                if is_compiled_scope.is_compiled() {
                    let shared_handle = Handle::<SharedFunctionInfo>::with_object(shared, (*this).isolate);
                    // If the iteration count is larger than 1, we had to compile the outer
                    // function in order to create this shared function info. So there can
                    // be no JSFunction referencing it. We can anticipate creating a debug
                    // info while bypassing prepare_function_for_debug_execution.
                    if iteration > 1 {
                        Self::create_break_info(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared_handle));
                    }
                    return Handle::from_handle::<SharedFunctionInfo>(shared_handle);
                }
                // If not, compile to reveal inner functions.
                let _scope = rt::scoped(HandleScope::new((*this).isolate));
                // InstructionStream that cannot be compiled lazily are internal and not
                // debuggable.
                if !Compiler::compile_shared_function_info(
                    (*this).isolate,
                    handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(shared, (*this).isolate),
                    ClearExceptionFlag::CLEAR_EXCEPTION,
                    &raw mut is_compiled_scope,
                    StrongAlias::<CreateSourcePositionsTag, bool>::from_move(false),
                ) {
                    break 'outer;
                }
            }
            iteration = iteration.wrapping_add(1);
        }
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    /// Returns whether the operation succeeded.
    /// Ensures the debug information is present for shared.
    pub unsafe fn ensure_break_info(this: *mut Self, shared: Handle<SharedFunctionInfo>) -> bool {
        // Return if we already have the break info for shared.
        if SharedFunctionInfo::has_break_info(shared.arrow().arrow(), (*this).isolate) {
            return true;
        }
        if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow())
            && !Self::can_break_at_entry(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared))
        {
            return false;
        }
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow(), (*this).isolate);
        if !is_compiled_scope.is_compiled()
            && !Compiler::compile_shared_function_info(
                (*this).isolate,
                shared,
                ClearExceptionFlag::CLEAR_EXCEPTION,
                &raw mut is_compiled_scope,
                StrongAlias::<CreateSourcePositionsTag, bool>::from_move(true),
            )
        {
            return false;
        }
        Self::create_break_info(this, DirectHandle::<SharedFunctionInfo>::from_handle(shared))
    }

    pub unsafe fn create_break_info(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        SharedFunctionInfo::ensure_source_positions_available((*this).isolate, shared);
        if SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow())
            && !BytecodeArray::has_source_position_table(
                SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow().arrow(), (*this).isolate).arrow(),
            )
        {
            return false;
        }
        let debug_info = DirectHandle::<DebugInfo>::from_handle(Self::get_or_create_debug_info(this, shared));
        // Initialize with break information.

        let factory = Isolate::factory((*this).isolate);
        let break_points = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            DebugInfo::ESTIMATED_NOF_BREAK_POINTS_IN_FUNCTION as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut flags = DebugInfo::flags(debug_info.arrow().arrow().arrow(), RELAXED_LOAD).with_has_break_info(true);
        if Self::can_break_at_entry(this, shared) {
            flags = flags.with_can_break_at_entry(true);
        }
        DebugInfo::set_flags(debug_info.arrow().arrow().arrow(), flags, RELAXED_STORE);
        DebugInfo::set_break_points(
            debug_info.arrow().arrow().arrow(),
            break_points.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        true
    }

    pub unsafe fn get_or_create_debug_info(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
    ) -> Handle<DebugInfo> {
        let mut di = DebugInfoCollection::find(&raw const (*this).debug_infos, shared.deref());
        if di.to_bool() {
            return handle::<Tagged<DebugInfo>, DebugInfo>(
                *optional::<Tagged<DebugInfo>>::value_mut(&raw mut di),
                (*this).isolate,
            );
        }
        let debug_info = Factory::new_debug_info(Isolate::factory((*this).isolate), shared);
        DebugInfoCollection::insert(&raw mut (*this).debug_infos, shared.deref(), debug_info.deref());
        debug_info
    }

    pub unsafe fn install_coverage_info(
        this: *mut Self,
        shared: DirectHandle<SharedFunctionInfo>,
        coverage_info: DirectHandle<CoverageInfo>,
    ) {
        let debug_info = DirectHandle::<DebugInfo>::from_handle(Self::get_or_create_debug_info(this, shared));
        DebugInfo::set_flags(
            debug_info.arrow().arrow().arrow(),
            DebugInfo::flags(debug_info.arrow().arrow().arrow(), RELAXED_LOAD).with_has_coverage_info(true),
            RELAXED_STORE,
        );
        DebugInfo::set_coverage_info(
            debug_info.arrow().arrow().arrow(),
            TaggedCoverageInfo::from_tagged::<CoverageInfo>(coverage_info.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn remove_all_coverage_infos(this: *mut Self) {
        {
            rt::temp!(t, function_84);
            function_84::construct::<RemoveAllCoverageInfosClosure>(
                t.p(),
                RemoveAllCoverageInfosClosure { this_: this },
            );
            Self::clear_all_debug_infos(this, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveAllCoverageInfosClosure {
    pub this_: *mut Debug,
}

impl RemoveAllCoverageInfosClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) {
        DebugInfo::clear_coverage_info(info.arrow().arrow().arrow(), (*(*this).this_).isolate);
    }
}

impl Call_2<DirectHandle<DebugInfo>> for RemoveAllCoverageInfosClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) { RemoveAllCoverageInfosClosure::call(this, info) }
}

impl Debug {
    pub unsafe fn clear_all_debugger_hints(this: *mut Self) {
        {
            rt::temp!(t, function_84);
            function_84::construct::<ClearAllDebuggerHintsClosure>(t.p(), ClearAllDebuggerHintsClosure { _empty: 0 });
            Self::clear_all_debug_infos(this, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearAllDebuggerHintsClosure {
    pub _empty: u8,
}

impl ClearAllDebuggerHintsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) {
        DebugInfo::set_debugger_hints(info.arrow().arrow().arrow(), DebuggerHints::new(0));
    }
}

impl Call_2<DirectHandle<DebugInfo>> for ClearAllDebuggerHintsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, info: DirectHandle<DebugInfo>) { ClearAllDebuggerHintsClosure::call(this, info) }
}

impl Debug {
    pub unsafe fn clear_all_debug_infos(this: *mut Self, clear_function: *const function_84) {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut it = DebugInfoCollectionIterator::new(&raw mut (*this).debug_infos);
        while it.has_next() {
            let debug_info = Handle::<DebugInfo>::with_object(it.next(), (*this).isolate);
            function_84::call(clear_function, debug_info);
            if DebugInfo::is_empty(debug_info.arrow().arrow()) {
                DebugInfoCollectionIterator::delete_next(&raw mut it);
            }
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
    }

    pub unsafe fn remove_break_info_and_maybe_free(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        DebugInfo::clear_break_info(debug_info.arrow().arrow().arrow(), (*this).isolate);
        if DebugInfo::is_empty(debug_info.arrow().arrow().arrow()) {
            DebugInfoCollection::delete_slow(
                &raw mut (*this).debug_infos,
                DebugInfo::shared(debug_info.arrow().arrow().arrow()),
            );
        }
    }

    /// Check whether this frame is just about to return.
    pub unsafe fn is_break_at_return(this: *mut Self, frame: *mut JavaScriptFrame) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        // Get the executing function in which the debug break occurred.
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(JavaScriptFrame::function(frame).arrow()),
            (*this).isolate,
        );
        // With no debug info there are no break points, so we can't be at a return.
        let mut debug_info = Handle::<DebugInfo>::new();
        if !to_handle((*this).isolate, Self::try_get_debug_info(this, shared.deref()), &raw mut debug_info)
            || !DebugInfo::has_break_info(debug_info.arrow().arrow())
        {
            return false;
        }
        let location = BreakLocation::from_frame(debug_info, frame);
        BreakLocation::is_return(&raw const location)
    }

    /// Scripts handling.
    pub unsafe fn get_loaded_scripts(this: *mut Self) -> DirectHandle<FixedArray> {
        Heap::collect_all_garbage(
            Isolate::heap((*this).isolate),
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Debugger,
            NO_GC_CALLBACK_FLAGS,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        );
        let factory = Isolate::factory((*this).isolate);
        if !is_weak_array_list_heap_object(Factory::script_list(factory).deref().base) {
            return DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                factory as *mut FactoryBase<Factory>,
            ));
        }
        let array = cast::<Handle<WeakArrayList>, Handle<WeakArrayList>, WeakArrayList, WeakArrayList>(
            Factory::script_list(factory),
        );
        let array_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(array.arrow().arrow()));
        let results = FactoryBase::<Factory>::new_fixed_array(
            factory as *mut FactoryBase<Factory>,
            array_length,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let mut length: i32 = 0;
        {
            rt::local!(iterator = ScriptIterator::construct((*this).isolate));
            let mut script = ScriptIterator::next(iterator);
            while !script.base.is_null() {
                if Script::has_valid_source(script.arrow()) {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        results.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        length as u32,
                        TaggedObject::from_tagged_impl(script.base.base),
                        DEFAULT_MODE,
                    );
                    length = length.wrapping_add(1);
                }
                script = ScriptIterator::next(iterator);
            }
        }
        DirectHandle::from_handle(FixedArray::right_trim_or_empty_handle((*this).isolate, results, length as u32))
    }

    /// DebugInfo accessors.
    pub unsafe fn try_get_debug_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> optional<Tagged<DebugInfo>> {
        DebugInfoCollection::find(&raw const (*this).debug_infos, sfi)
    }

    pub unsafe fn has_debug_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        Self::try_get_debug_info(this, sfi).base.base.base.base.base.has_value()
    }

    pub unsafe fn has_coverage_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let mut debug_info = Self::try_get_debug_info(this, sfi);
        if debug_info.to_bool() {
            return DebugInfo::has_coverage_info(
                (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
            );
        }
        false
    }

    pub unsafe fn has_break_info(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let mut debug_info = Self::try_get_debug_info(this, sfi);
        if debug_info.to_bool() {
            return DebugInfo::has_break_info((*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow());
        }
        false
    }

    pub unsafe fn break_at_entry(this: *mut Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        let mut debug_info = Self::try_get_debug_info(this, sfi);
        if debug_info.to_bool() {
            return DebugInfo::break_at_entry((*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow());
        }
        false
    }

    pub unsafe fn on_throw(
        this: *mut Self,
        exception: DirectHandle<Object>,
        is_stack_overflow: bool,
    ) -> optional<TaggedObject> {
        if Self::in_debug_scope(this) || Self::ignore_events(this) {
            return optional::new();
        }
        // Temporarily clear any exception to allow evaluating
        // JavaScript from the debug event handler.
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        {
            rt::scoped!(optional_2<ExceptionScope, OptionalMoveBaseExceptionScope>, exception_scope = optional_2::<ExceptionScope, OptionalMoveBaseExceptionScope>::new());
            if Isolate::has_exception((*this).isolate) {
                optional_2::<ExceptionScope, OptionalMoveBaseExceptionScope>::emplace::<Isolate>(
                    &raw mut exception_scope,
                    &raw mut (*this).isolate,
                );
            }
            let catch_type = Isolate::predict_exception_catcher((*this).isolate);
            Self::on_exception(
                this,
                exception,
                MaybeDirectHandle::<JSPromise>::new(),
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
        if Self::is_restart_frame_scheduled(this) {
            return optional::from_v(Isolate::terminate_execution((*this).isolate));
        }
        if StackGuard::check_terminate_execution(Isolate::stack_guard((*this).isolate)) {
            StackGuard::clear_terminate_execution(Isolate::stack_guard((*this).isolate));
            return optional::from_v(Isolate::terminate_execution((*this).isolate));
        }
        Self::prepare_step_on_throw(this);
        optional::new()
    }

    pub unsafe fn on_promise_reject(this: *mut Self, promise: DirectHandle<Object>, value: DirectHandle<Object>) {
        if Self::in_debug_scope(this) || Self::ignore_events(this) {
            return;
        }
        let mut maybe_promise = MaybeDirectHandle::<JSPromise>::new();
        if is_js_promise(promise.deref_object()) {
            let js_promise = cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(promise);
            if JSPromise::is_silent(js_promise.arrow().arrow().arrow()) {
                return;
            }
            maybe_promise = MaybeDirectHandle::<JSPromise>::from_direct_handle(js_promise);
        }
        Self::on_exception(this, value, maybe_promise, ExceptionType::PromiseRejection, false);
    }

    pub unsafe fn is_frame_blackboxed(this: *mut Self, frame: *mut JavaScriptFrame) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::scoped!(VectorSharedFunctionInfoHandleAllocator, infos = VectorSharedFunctionInfoHandleAllocator::new());
        JavaScriptFrame::get_functions_handle(frame, &raw mut infos);
        for info in rt::each(
            VectorSharedFunctionInfoHandleAllocator::begin(&raw mut infos).__i,
            VectorSharedFunctionInfoHandleAllocator::end(&raw mut infos).__i,
        ) {
            if !Self::is_blackboxed(this, DirectHandle::<SharedFunctionInfo>::from_handle(*info)) {
                return false;
            }
        }
        true
    }

    pub unsafe fn on_exception(
        this: *mut Self,
        exception: DirectHandle<Object>,
        promise: MaybeDirectHandle<JSPromise>,
        exception_type: ExceptionType,
        is_stack_overflow: bool,
    ) {
        // Do not trigger exception event on stack overflow. We cannot perform
        // anything useful for debugging in that situation.
        if is_stack_overflow {
            return;
        }
        // Return if the event has nowhere to go.
        if (*this).debug_delegate.is_null() {
            return;
        }
        // Return if we are not interested in exception events.
        if !(*this).break_on_caught_exception && !(*this).break_on_uncaught_exception {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut all_frames_ignored = true;
        let mut is_debuggable = false;
        let uncaught: bool = {
            rt::temp!(t, function<*const __policy_storage, *mut PromiseHandler>);
            !Isolate::walk_call_stack_and_promise_tree((*this).isolate, promise, {
                function::<*const __policy_storage, *mut PromiseHandler>::construct::<OnExceptionClosure>(
                    t.p(),
                    OnExceptionClosure {
                        this_: this,
                        all_frames_ignored: &raw mut all_frames_ignored,
                        is_debuggable: &raw mut is_debuggable,
                    },
                );
                t.live()
            })
        };
        if all_frames_ignored || !is_debuggable {
            return;
        }
        if !uncaught {
            if !(*this).break_on_caught_exception {
                return;
            }
        } else if !(*this).break_on_uncaught_exception {
            return;
        }
        {
            rt::local!(it = StackFrameIterator::construct((*this).isolate));
            'outer: while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                'next: {
                    if StackFrame::is_javascript(StackFrameIterator::frame(it)) {
                        let frame = JavaScriptFrame::cast(StackFrameIterator::frame(it));
                        rt::local!(summaries, FrameSummaries);
                        ((**(frame as *const *const CommonFrameWithJSLinkageVtable)).summarize)(
                            summaries,
                            frame as *const CommonFrameWithJSLinkage,
                            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::from_move(true)),
                        );
                        let _summaries = rt::guard(summaries);
                        if FrameSummaries::size(summaries) == 0 {
                            break 'next;
                        }
                        let summary = <SmallVector<FrameSummary, 3>>::back(&raw mut (*summaries).frames);
                        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                            JSFunction::shared(
                                JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                            ),
                            (*this).isolate,
                        );
                        if SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow().arrow()) {
                            let mut debug_info = Handle::<DebugInfo>::new();
                            rt::scoped!(
                                VectorBreakLocationAllocator_2,
                                break_locations = VectorBreakLocationAllocator_2::new()
                            );
                            if to_handle(
                                (*this).isolate,
                                Self::try_get_debug_info(this, shared.deref()),
                                &raw mut debug_info,
                            ) && DebugInfo::has_break_info(debug_info.arrow().arrow())
                            {
                                // Enter the debugger.
                                rt::object!(debug_scope = DebugScope::construct(this));
                                BreakLocation::all_at_current_statement(debug_info, frame, &raw mut break_locations);
                            }
                            if Self::is_muted_at_any_break_location(this, shared, &raw const break_locations) {
                                return;
                            }
                            // Stop at first debuggable function
                            break 'outer;
                        }
                    } else if StackFrame::is_wasm(StackFrameIterator::frame(it)) {
                        let frame = WasmFrame::cast(StackFrameIterator::frame(it)) as *const WasmFrame;
                        let top_wasm_position: i32 = {
                            rt::temp!(t, FrameSummary);
                            FrameSummary::get_innermost(t.p(), frame as *const CommonFrame);
                            WasmFrameSummary::source_position(FrameSummary::as_wasm(t.live()))
                        };
                        if Self::is_muted_at_wasm_location(this, WasmFrame::script(frame), top_wasm_position) {
                            return;
                        }
                        // Wasm is always subject to debugging
                        break 'outer;
                    }
                }
                StackFrameIterator::advance(it);
            }
            if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                // Do not trigger an event with an empty stack.
                return;
            }
        }
        rt::object!(debug_scope = DebugScope::construct(this));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        // An API call inside a restricted API_INTERRUPT (e.g. v8::Script::Compile
        // syntax error) can throw with JS frames on the stack and pause here when
        // pause-on-exceptions is active. All optimized JS frames were already
        // lazy-deoptimized above, so re-allow side effects for exception_thrown /
        // pause inspection.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate((*this).isolate));
        let mut promise_object = DirectHandle::<Object>::new();
        if !promise.to_handle_2::<Object>(&raw mut promise_object) {
            promise_object = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        (*this).thread_local.step_over_enters_functions = false;
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).exception_thrown)(
            (*this).debug_delegate,
            rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(Isolate::native_context(
                (*this).isolate,
            ))),
            rt::same_bytes(Utils::to_local_object(exception)),
            rt::same_bytes(Utils::to_local_object(promise_object)),
            uncaught,
            exception_type as u32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnExceptionClosure {
    pub this_: *mut Debug,
    pub all_frames_ignored: *mut bool,
    pub is_debuggable: *mut bool,
}

impl OnExceptionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, handler: PromiseHandler) {
        if !handler.async_ {
            *(*this).is_debuggable = true;
        } else if !*(*this).is_debuggable {
            // Don't bother checking ignore listing if there are no debuggable
            // frames on the callstack
            return;
        }
        *(*this).all_frames_ignored = *(*this).all_frames_ignored
            && Debug::is_blackboxed(
                (*this).this_,
                direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    handler.function_info,
                    (*(*this).this_).isolate,
                ),
            );
    }
}

impl Call<PromiseHandler, ()> for OnExceptionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, handler: PromiseHandler) { OnExceptionClosure::call(this, handler) }
}

impl Debug {
    /// Debug event triggers.
    pub unsafe fn on_debug_break(
        this: *mut Self,
        break_points_hit: DirectHandle<FixedArray>,
        last_step_action: StepAction,
        mut break_reasons: EnumSet<BreakReason>,
    ) {
        // The caller provided for DebugScope.
        // Bail out if there is no listener for this event
        if Self::ignore_events(this) {
            return;
        }
        if (*this).debug_delegate.is_null() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        rt::scoped!(VectorI32Allocator, inspector_break_points_hit = VectorI32Allocator::new());
        // This array contains breakpoints installed using JS debug API.
        let break_points_hit_count = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            break_points_hit.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..break_points_hit_count {
            let break_point = cast::<TaggedObject, Tagged<BreakPoint>, BreakPoint, Object>(<TaggedArrayBase<
                FixedArray,
                Object,
            >>::get(
                break_points_hit.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ));
            VectorI32Allocator::push_back_move_move(
                &raw mut inspector_break_points_hit,
                BreakPoint::id(break_point.arrow()),
            );
        }
        if !matches!(last_step_action, StepAction::StepNone) {
            <EnumSet<BreakReason>>::add(&raw mut break_reasons, BreakReason::Step);
        }
        (*this).thread_local.step_over_enters_functions = false;
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).break_program_requested)(
            (*this).debug_delegate,
            rt::same_bytes(Utils::to_local::<NativeContext, v8_context::Context>(Isolate::native_context(
                (*this).isolate,
            ))),
            &raw const inspector_break_points_hit,
            rt::same_bytes(break_reasons),
        );
    }

    /// Must only be called for breaks that are caused purely by stepping (i.e.
    /// not by breakpoints, debugger statements, scheduled pauses, asserts, ...)
    /// after stepping was cleared. If the current location is covered by the skip
    /// list of the last StepInto/StepOver, stepping is re-armed and true is
    /// returned. In that case the caller must not pause.
    pub unsafe fn continue_stepping_if_skipped(this: *mut Self, last_step_action: StepAction) -> bool {
        // The skip list only applies to StepInto and StepOver.
        if !matches!(last_step_action, StepAction::StepOver | StepAction::StepInto) {
            return false;
        }
        if Self::ignore_events(this) || (*this).debug_delegate.is_null() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        if !Self::should_be_skipped(this) {
            return false;
        }
        Self::prepare_step(this, last_step_action);
        true
    }
}

pub unsafe fn get_debug_location(script: DirectHandle<Script>, source_position: i32) -> Location {
    let mut info = ScriptPositionInfo::new();
    Script::get_position_info_script(script, source_position, &raw mut info, OffsetFlag::WithOffset);
    // V8 provides ScriptCompiler::compile_function method which takes
    // expression and compile it as anonymous function like (function() ..
    // expression ..). To produce correct locations for stmts inside of this
    // expression V8 compile this function with negative offset. Instead of stmt
    // position blackboxing use function start position which is negative in
    // described case.
    {
        rt::local!(v = Location::construct_with_line_number(info.line.max(0), info.column.max(0)));
        *v
    }
}

impl Debug {
    pub unsafe fn is_function_blackboxed(this: *mut Self, script: DirectHandle<Script>, start: i32, end: i32) -> bool {
        let start_location = get_debug_location(script, start);
        let end_location = get_debug_location(script, end);
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).is_function_blackboxed)(
            (*this).debug_delegate,
            rt::same_bytes(to_api_handle::<debug_interface::Script>(
                DirectHandle::<Object>::from_direct_handle_script(script),
            )),
            &raw const start_location,
            &raw const end_location,
        )
    }

    pub unsafe fn should_enter_function(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).debug_delegate.is_null()
            || !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow().arrow())
            || !is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow()))
        {
            return false;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(no_interrupts = PostponeInterruptsScope::construct((*this).isolate, StackGuard::ALL_INTERRUPTS));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared.arrow().arrow().arrow(),
            )),
            (*this).isolate,
        );
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).should_enter_function)(
            (*this).debug_delegate,
            rt::same_bytes(to_api_handle::<debug_interface::Script>(
                DirectHandle::<Object>::from_direct_handle_script(script),
            )),
            &get_debug_location(script, SharedFunctionInfo::start_position(shared.arrow().arrow().arrow())),
            &get_debug_location(script, SharedFunctionInfo::end_position(shared.arrow().arrow().arrow())),
        )
    }

    pub unsafe fn is_blackboxed(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).debug_delegate.is_null() {
            return !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow().arrow());
        }
        let debug_info = DirectHandle::<DebugInfo>::from_handle(Self::get_or_create_debug_info(this, shared));
        if !DebugInfo::computed_debug_is_blackboxed(debug_info.arrow().arrow().arrow()) {
            let mut is_blackboxed = !SharedFunctionInfo::is_subject_to_debugging(shared.arrow().arrow().arrow())
                || !is_script_heap_object(SharedFunctionInfo::script(shared.arrow().arrow().arrow()));
            if !is_blackboxed {
                let _while_processing = rt::scoped(SuppressDebug::new(this));
                let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
                rt::object!(
                    no_interrupts = PostponeInterruptsScope::construct((*this).isolate, StackGuard::ALL_INTERRUPTS)
                );
                let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
                let script = DirectHandle::<Script>::with_object(
                    cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                        shared.arrow().arrow().arrow(),
                    )),
                    (*this).isolate,
                );
                is_blackboxed = Self::is_function_blackboxed(
                    this,
                    script,
                    SharedFunctionInfo::start_position(shared.arrow().arrow().arrow()),
                    SharedFunctionInfo::end_position(shared.arrow().arrow().arrow()),
                );
            }
            DebugInfo::set_debug_is_blackboxed(debug_info.arrow().arrow().arrow(), is_blackboxed);
            DebugInfo::set_computed_debug_is_blackboxed(debug_info.arrow().arrow().arrow(), true);
        }
        DebugInfo::debug_is_blackboxed(debug_info.arrow().arrow().arrow())
    }

    pub unsafe fn should_be_skipped(this: *mut Self) -> bool {
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        rt::object!(no_interrupts = PostponeInterruptsScope::construct((*this).isolate, StackGuard::ALL_INTERRUPTS));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        rt::local!(iterator = DebuggableStackFrameIterator::construct((*this).isolate));
        rt::object!(FrameSummary, summary = DebuggableStackFrameIterator::get_top_valid_frame(iterator));
        let script_obj = DirectHandle::<Object>::from_handle(FrameSummary::script(summary));
        if !is_script(script_obj.deref_object()) {
            return false;
        }
        let script = cast::<DirectHandle<Object>, DirectHandle<Script>, Script, Object>(script_obj);
        FrameSummary::ensure_source_positions_available(summary);
        let source_position = FrameSummary::source_position(summary);
        let mut info = ScriptPositionInfo::new();
        Script::get_position_info_script(script, source_position, &raw mut info, OffsetFlag::WithOffset);
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).should_be_skipped)(
            (*this).debug_delegate,
            rt::same_bytes(to_api_handle::<debug_interface::Script>(
                DirectHandle::<Object>::from_direct_handle_script(script),
            )),
            info.line,
            info.column,
        )
    }

    /// Walks the call stack to see if any frames are not ignore listed.
    pub unsafe fn all_frames_on_stack_are_blackboxed(this: *mut Self) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        {
            rt::local!(
                it = StackFrameIterator::construct_with_t((*this).isolate, Isolate::thread_local_top((*this).isolate))
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let frame = StackFrameIterator::frame(it);
                if StackFrame::is_javascript(frame) && !Self::is_frame_blackboxed(this, JavaScriptFrame::cast(frame)) {
                    return false;
                }
                StackFrameIterator::advance(it);
            }
        }
        true
    }

    pub unsafe fn can_break_at_entry(this: *mut Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        // Allow break at entry for builtin functions.
        if SharedFunctionInfo::native(shared.arrow().arrow().arrow())
            || SharedFunctionInfo::is_api_function(shared.arrow().arrow().arrow())
        {
            // Functions that are subject to debugging can have regular breakpoints.
            return true;
        }
        false
    }

    pub unsafe fn on_compile_error(this: *mut Self, script: DirectHandle<Script>) {
        Self::process_compile_event(this, true, script);
    }

    pub unsafe fn on_after_compile(this: *mut Self, script: DirectHandle<Script>) {
        Self::process_compile_event(this, false, script);
    }

    pub unsafe fn process_compile_event(this: *mut Self, has_compile_error: bool, script: DirectHandle<Script>) {
        // Ignore temporary scripts.
        if Script::id(script.arrow().arrow().arrow()) == Script::TEMPORARY_SCRIPT_ID {
            return;
        }
        if !Script::is_subject_to_debugging(script.arrow().arrow().arrow()) {
            return;
        }
        if !Isolate::context((*this).isolate).base.is_null() {
            let debug_context_id =
                Context::debug_context_id(Isolate::raw_native_context((*this).isolate).arrow() as *const Context).base;
            if is_smi_object(debug_context_id) && Smi::to_int(debug_context_id) > 0 {
                Self::record_script_context(this, script);
            }
        }
        if Self::ignore_events(this) {
            return;
        }
        if (*this).debug_delegate.is_null() {
            return;
        }
        let _while_processing = rt::scoped(SuppressDebug::new(this));
        rt::object!(debug_scope = DebugScope::construct(this));
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let _no_recursive_break = rt::scoped(DisableBreak::new(this, true));
        rt::object!(allow_script = AllowJavascriptExecution::construct_with_isolate((*this).isolate));
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate((*this).isolate));
        ((**((*this).debug_delegate as *const *const DebugDelegateVtable)).script_compiled)(
            (*this).debug_delegate,
            rt::same_bytes(to_api_handle::<debug_interface::Script>(
                DirectHandle::<Object>::from_direct_handle_script(script),
            )),
            has_compile_error,
        );
    }

    /// Return the number of virtual frames below debugger entry.
    pub unsafe fn current_frame_count(this: *mut Self) -> i32 {
        rt::local!(it = DebuggableStackFrameIterator::construct((*this).isolate));
        if Self::break_frame_id(this) != NO_ID {
            // Skip to break frame.
            while !DebuggableStackFrameIterator::done(it)
                && StackFrame::id(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
                    != Self::break_frame_id(this)
            {
                DebuggableStackFrameIterator::advance(it);
            }
        }
        let mut counter: i32 = 0;
        while !DebuggableStackFrameIterator::done(it) {
            counter = counter.wrapping_add(DebuggableStackFrameIterator::frame_function_count(it));
            DebuggableStackFrameIterator::advance(it);
        }
        counter
    }

    pub unsafe fn set_debug_delegate(this: *mut Self, delegate: *mut DebugDelegate) {
        (*this).debug_delegate = delegate;
        Self::update_state(this);
    }

    pub unsafe fn update_state(this: *mut Self) {
        let mut is_active = !(*this).debug_delegate.is_null();
        if is_active == AtomicBaseBool::to_bool(&raw const (*this).is_active.base) {
            return;
        }
        if is_active {
            // Note that the debug context could have already been loaded to
            // bootstrap test cases.
            CompilationCache::disable_script_and_eval(Isolate::compilation_cache((*this).isolate));
            Isolate::collect_source_positions_for_all_bytecode_arrays((*this).isolate);
            is_active = true;
        } else {
            CompilationCache::enable_script_and_eval(Isolate::compilation_cache((*this).isolate));
            Self::unload(this);
        }
        atomic::<bool, AtomicBaseBool>::assign(&raw mut (*this).is_active, is_active);
        Isolate::promise_hook_state_updated((*this).isolate);
    }

    pub unsafe fn update_hook_on_function_call(this: *mut Self) {
        const { assert!(StepAction::LastStepAction as i32 == StepAction::StepInto as i32) };
        (*this).hook_on_function_call = matches!((*this).thread_local.last_step_action, StepAction::StepInto)
            || Self::step_over_enters_functions(this)
            || matches!(Isolate::debug_execution_mode((*this).isolate), ExecutionMode::SideEffects)
            || (*this).thread_local.break_on_next_function_call;
    }

    /// Breaks execution at the current statement if possible, or schedules a break
    /// on function entry / next function call. Returns true if the break was
    /// delivered or scheduled; false if it was dropped (e.g. breaks disabled,
    /// ignore_events, or stack overflow).
    pub unsafe fn handle_debug_break(
        this: *mut Self,
        ignore_break_mode: IgnoreBreakMode,
        break_reasons: EnumSet<BreakReason>,
    ) -> bool {
        // Ignore debug break during bootstrapping.
        if Bootstrapper::is_active(Isolate::bootstrapper((*this).isolate)) {
            return false;
        }
        // Just continue if breaks are disabled.
        if Self::break_disabled(this) || Self::is_restart_frame_scheduled(this) {
            return false;
        }
        // Ignore debug break if debugger is not active.
        if !Self::is_active(this) {
            return false;
        }
        let check = StackLimitCheck::new((*this).isolate);
        if check.has_overflowed() {
            return false;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let break_points = MaybeHandle::<FixedArray>::new();
        {
            rt::local!(it = DebuggableStackFrameIterator::construct((*this).isolate));
            // We can get here when the early steps of processing microtasks find
            // a pending interrupt request for an OOM callback; in that case there
            // is no debuggable frame on the stack.
            let frame: *mut JavaScriptFrame = if !DebuggableStackFrameIterator::done(it)
                && StackFrame::is_javascript(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
            {
                JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame)
            } else {
                std::ptr::null_mut::<JavaScriptFrame>()
            };
            if !frame.is_null() && is_js_function_heap_object(JavaScriptFrame::function(frame).base) {
                let function =
                    DirectHandle::<JSFunction>::with_object(JavaScriptFrame::function(frame), (*this).isolate);
                let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                    JSFunction::shared(function.arrow().arrow().arrow()),
                    (*this).isolate,
                );
                // If the top frame is optimized, deoptimize it. A debugger pause can
                // execute arbitrary JS (e.g. via evaluation or inspector listeners),
                // which can modify heap state (like detaching typed arrays). We must
                // deoptimize the execution stack to discard any load-eliminated values
                // (like backing store pointers or array lengths) that could be
                // invalidated. We only need to deoptimize the topmost frame because any
                // caller frames are at a call site, which acts as a memory serialization
                // barrier, forcing them to reload all heap state upon return anyway.
                if JavaScriptFrame::is_optimized(frame) {
                    Deoptimizer::deoptimize_function(
                        function.deref(),
                        LazyDeoptimizeReason::Debugger,
                        StackFrame::lookup_code(frame as *const StackFrame),
                    );
                }
                // Don't stop in builtin and blackboxed functions. The exception are OOM
                // breaks: They are a last resort before the process dies and the
                // inspector relies on them to happen (see
                // V8Debugger::nearHeapLimitCallback). This mirrors the inspector, where
                // OOM breaks also override "skip all pauses".
                let ignore_break = !break_reasons.contains_2(BreakReason::OOM)
                    && if matches!(ignore_break_mode, IgnoreBreakMode::IgnoreIfTopFrameBlackboxed) {
                        Self::is_blackboxed(this, shared)
                    } else {
                        Self::all_frames_on_stack_are_blackboxed(this)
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
                if (break_reasons.contains_2(BreakReason::Scheduled) || break_reasons.contains_2(BreakReason::OOM))
                    && BreakLocation::is_paused_in_js_function_entry(frame)
                {
                    if Self::ignore_events(this) {
                        return false;
                    }
                    <EnumSet<BreakReason>>::add_2(
                        &raw mut (*this).thread_local.scheduled_break_on_next_function_call,
                        break_reasons,
                    );
                    Self::flood_with_one_shot_including_blackboxed(
                        this,
                        handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(shared.deref(), (*this).isolate),
                        false,
                    );
                    return true;
                }
                let mut debug_info = Handle::<DebugInfo>::new();
                if to_handle((*this).isolate, Self::try_get_debug_info(this, shared.deref()), &raw mut debug_info)
                    && DebugInfo::has_break_info(debug_info.arrow().arrow())
                {
                    // Enter the debugger.
                    rt::object!(debug_scope = DebugScope::construct(this));
                    rt::scoped!(
                        VectorBreakLocationAllocator_2,
                        break_locations = VectorBreakLocationAllocator_2::new()
                    );
                    BreakLocation::all_at_current_statement(debug_info, frame, &raw mut break_locations);
                    if !break_reasons.contains_2(BreakReason::OOM)
                        && Self::is_muted_at_any_break_location(this, shared, &raw const break_locations)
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
            } else if !DebuggableStackFrameIterator::done(it)
                && StackFrame::is_wasm(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
            {
                {
                    let wasm_frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
                    // Optimized Wasm frames cannot be deoptimized on-stack at loop stack
                    // checks. Defer the pause to the next function call (or return to a
                    // debuggable caller frame) so that JavaScript executed during the
                    // pause cannot invalidate load-eliminated state in the optimized Wasm
                    // frame.
                    if !WasmCode::is_liftoff(WasmFrame::wasm_code(wasm_frame)) {
                        if Self::ignore_events(this) {
                            return false;
                        }
                        <EnumSet<BreakReason>>::add_2(
                            &raw mut (*this).thread_local.scheduled_break_on_next_function_call,
                            break_reasons,
                        );
                        Self::set_break_on_next_function_call(this);
                        DebuggableStackFrameIterator::advance(it);
                        'outer: while !DebuggableStackFrameIterator::done(it) {
                            'next: {
                                if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(it) as *const StackFrame) {
                                    let caller_wasm =
                                        WasmFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                                    if !WasmCode::is_inspectable(WasmFrame::wasm_code(caller_wasm)) {
                                        break 'next;
                                    }
                                    let mut debug_info =
                                        NativeModule::get_debug_info(WasmFrame::native_module(caller_wasm));
                                    if wasm_debug::DebugInfo::is_frame_blackboxed(debug_info, caller_wasm) {
                                        break 'next;
                                    }
                                    wasm_debug::DebugInfo::prepare_step_out_to(debug_info, caller_wasm);
                                    break 'outer;
                                }
                                let js_frame =
                                    JavaScriptFrame::cast(DebuggableStackFrameIterator::frame(it) as *mut StackFrame);
                                if JavaScriptFrame::is_optimized(js_frame) {
                                    Deoptimizer::deoptimize_function(
                                        JavaScriptFrame::function(js_frame),
                                        LazyDeoptimizeReason::Debugger,
                                        StackFrame::lookup_code(js_frame as *const StackFrame),
                                    );
                                }
                                let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                                rt::scoped!(
                                    VectorSharedFunctionInfoHandleAllocator,
                                    infos = VectorSharedFunctionInfoHandleAllocator::new()
                                );
                                JavaScriptFrame::get_functions_handle(js_frame, &raw mut infos);
                                let mut flooded = false;
                                'outer2: while !VectorSharedFunctionInfoHandleAllocator::empty(&raw const infos) {
                                    'next2: {
                                        let info = *VectorSharedFunctionInfoHandleAllocator::back(&raw mut infos);
                                        if Self::is_blackboxed(
                                            this,
                                            DirectHandle::<SharedFunctionInfo>::from_handle(info),
                                        ) {
                                            break 'next2;
                                        }
                                        Self::flood_with_one_shot(this, info, false);
                                        flooded = true;
                                        break 'outer2;
                                    }
                                    VectorSharedFunctionInfoHandleAllocator::pop_back(&raw mut infos);
                                }
                                if flooded {
                                    break 'outer;
                                }
                            }
                            DebuggableStackFrameIterator::advance(it);
                        }
                        return true;
                    }
                }
            }
        }
        let last_step_action = Self::last_step_action(this);
        // Clear stepping to avoid duplicate breaks.
        Self::clear_stepping(this);
        rt::object!(debug_scope = DebugScope::construct(this));
        // Breaks scheduled through an API interrupt (Debugger.pause, OOM) arrive here
        // with interrupt-handler side effects disallowed. DeoptimizeTopmostFrame
        // above has already invalidated the interrupted frame's optimized
        // assumptions, so re-allow side effects for on_debug_break.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate((*this).isolate));
        Self::on_debug_break(
            this,
            DirectHandle::<FixedArray>::from_handle(if break_points.base.is_null() {
                FactoryBase::<Factory>::empty_fixed_array(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>)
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
    pub unsafe fn construct(this: *mut Self, debug: *mut Debug) {
        (*this).debug = debug;
        (*this).prev = relaxed_load_isize(&raw const (*debug).thread_local.current_debug_scope) as usize as *mut Self;
        PostponeInterruptsScope::construct(
            &raw mut (*this).no_interrupts,
            (*(*this).debug).isolate,
            StackGuard::ALL_INTERRUPTS,
        );
        (*this).terminate_on_resume = false;
        // Link recursive debugger entry.
        relaxed_store_isize(&raw mut (*(*this).debug).thread_local.current_debug_scope, this as usize as isize);
        // Store the previous frame id and return value.
        (*this).break_frame_id = Debug::break_frame_id((*this).debug);
        // Create the new break info. If there is no proper frames there is no break
        // frame id.
        rt::local!(it = DebuggableStackFrameIterator::construct(Isolate::Current()));
        let has_frames = !DebuggableStackFrameIterator::done(it);
        (*(*this).debug).thread_local.break_frame_id = if has_frames {
            StackFrame::id(DebuggableStackFrameIterator::frame(it) as *const StackFrame)
        } else {
            NO_ID
        };
        Debug::update_state((*this).debug);
    }

    pub unsafe fn set_terminate_on_resume(this: *mut Self) { (*this).terminate_on_resume = true; }

    pub unsafe fn destroy(this: *mut Self) {
        // Terminate on resume must have been handled by retrieving it, if this is
        // the outer scope.
        if (*this).terminate_on_resume {
            if (*this).prev.is_null() {
                StackGuard::request_terminate_execution(Isolate::stack_guard((*(*this).debug).isolate));
            } else {
                Self::set_terminate_on_resume((*this).prev);
            }
        }
        // Leaving this debugger entry.
        relaxed_store_isize(&raw mut (*(*this).debug).thread_local.current_debug_scope, (*this).prev as usize as isize);
        // Restore to the previous break state.
        (*(*this).debug).thread_local.break_frame_id = (*this).break_frame_id;
        Debug::update_state((*this).debug);
        PostponeInterruptsScope::destroy(&raw mut (*this).no_interrupts);
    }
}

impl ReturnValueScope {
    pub unsafe fn construct(this: *mut Self, debug: *mut Debug) {
        (*this).debug = debug;
        (*this).return_value = Handle::<Object>::new();
        (*this).return_value = Debug::return_value_handle((*this).debug);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Debug::set_return_value((*this).debug, (*this).return_value.deref_object());
    }
}

impl Debug {
    pub unsafe fn update_debug_infos_for_execution_mode(this: *mut Self) {
        // Walk all debug infos and update their execution mode if it is different
        // from the isolate execution mode.
        let current_debug_execution_mode = Isolate::debug_execution_mode((*this).isolate);
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let mut it = DebugInfoCollectionIterator::new(&raw mut (*this).debug_infos);
        while it.has_next() {
            let debug_info = Handle::<DebugInfo>::with_object(it.next(), (*this).isolate);
            if DebugInfo::has_instrumented_bytecode_array(debug_info.arrow().arrow())
                && DebugInfo::debug_execution_mode(debug_info.arrow().arrow()) != current_debug_execution_mode
            {
                if matches!(current_debug_execution_mode, ExecutionMode::Breakpoints) {
                    Self::clear_side_effect_checks(this, DirectHandle::<DebugInfo>::from_handle(debug_info));
                    Self::apply_break_points(this, debug_info);
                } else {
                    Self::clear_break_points(this, debug_info);
                    Self::apply_side_effect_checks(this, DirectHandle::<DebugInfo>::from_handle(debug_info));
                }
            }
            DebugInfoCollectionIterator::advance(&raw mut it);
        }
    }

    pub unsafe fn set_terminate_on_resume(this: *mut Self) {
        let scope = acquire_load_isize(&raw const (*this).thread_local.current_debug_scope) as usize as *mut DebugScope;
        check_not_null!(scope, c"(scope) != nullptr");
        DebugScope::set_terminate_on_resume(scope);
    }

    pub unsafe fn start_side_effect_check_mode(this: *mut Self) {
        Isolate::set_debug_execution_mode((*this).isolate, ExecutionMode::SideEffects);
        Self::update_hook_on_function_call(this);
        (*this).side_effect_check_failed = false;
        let p = rt::operator_new(size_of::<TemporaryObjectsTracker>()) as *mut TemporaryObjectsTracker;
        *p = rt::zeroed!(TemporaryObjectsTracker);
        TemporaryObjectsTracker::construct(p);
        UniquePtrTemporaryObjectsTracker::reset_temporary_objects_tracker(&raw mut (*this).temporary_objects, p);
        Heap::add_heap_object_allocation_tracker(
            Isolate::heap((*this).isolate),
            (*this).temporary_objects.get() as *mut HeapObjectAllocationTracker,
        );
        let current_match_info = DirectHandle::<RegExpMatchInfo>::with_object(
            Context::regexp_last_match_info(Isolate::native_context((*this).isolate).arrow().arrow() as *const Context),
            (*this).isolate,
        );
        let register_count = RegExpMatchInfo::number_of_capture_registers(current_match_info.arrow().arrow().arrow());
        (*this).regexp_match_info = indirect_handle_with_isolate::<RegExpMatchInfo>(
            RegExpMatchInfo::make(
                (*this).isolate,
                JSRegExp::capture_count_for_registers(register_count),
                AllocationType::Young,
            ),
            (*this).isolate,
        );
        RegExpMatchInfo::set_last_subject(
            (*this).regexp_match_info.arrow().arrow(),
            RegExpMatchInfo::last_subject(current_match_info.arrow().arrow().arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        RegExpMatchInfo::set_last_input(
            (*this).regexp_match_info.arrow().arrow(),
            RegExpMatchInfo::last_input(current_match_info.arrow().arrow().arrow()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        <TaggedArrayBase<RegExpMatchInfo, Smi>>::copy_elements::<CompressedObjectSlot>(
            (*this).isolate,
            (*this).regexp_match_info.deref(),
            0,
            current_match_info.deref(),
            0,
            register_count as u32,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        // Update debug infos to have correct execution mode.
        Self::update_debug_infos_for_execution_mode(this);
    }

    pub unsafe fn stop_side_effect_check_mode(this: *mut Self) {
        if (*this).side_effect_check_failed {
            // Convert the termination exception into a regular exception.
            Isolate::cancel_terminate_execution((*this).isolate);
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_eval_error(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::NoSideEffectDebugEvaluate,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Isolate::set_debug_execution_mode((*this).isolate, ExecutionMode::Breakpoints);
        Self::update_hook_on_function_call(this);
        (*this).side_effect_check_failed = false;
        Heap::remove_heap_object_allocation_tracker(
            Isolate::heap((*this).isolate),
            (*this).temporary_objects.get() as *mut HeapObjectAllocationTracker,
        );
        UniquePtrTemporaryObjectsTracker::reset_temporary_objects_tracker(
            &raw mut (*this).temporary_objects,
            std::ptr::null_mut::<TemporaryObjectsTracker>(),
        );
        Context::set_regexp_last_match_info(
            Isolate::native_context((*this).isolate).arrow().arrow() as *mut Context,
            (*this).regexp_match_info.deref(),
        );
        (*this).regexp_match_info = Handle::<RegExpMatchInfo>::null();
        // Update debug infos to have correct execution mode.
        Self::update_debug_infos_for_execution_mode(this);
    }

    pub unsafe fn apply_side_effect_checks(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        let debug_bytecode = Handle::<BytecodeArray>::with_object(
            DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow().arrow().arrow(), (*this).isolate),
            (*this).isolate,
        );
        DebugEvaluate::apply_side_effect_checks(debug_bytecode);
        DebugInfo::set_debug_execution_mode(debug_info.arrow().arrow().arrow(), ExecutionMode::SideEffects);
    }

    pub unsafe fn clear_side_effect_checks(this: *mut Self, debug_info: DirectHandle<DebugInfo>) {
        let debug_bytecode = Handle::<BytecodeArray>::with_object(
            DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow().arrow().arrow(), (*this).isolate),
            (*this).isolate,
        );
        let original = DirectHandle::<BytecodeArray>::with_object(
            DebugInfo::original_bytecode_array_isolate(debug_info.arrow().arrow().arrow(), (*this).isolate),
            (*this).isolate,
        );
        {
            rt::object!(it = BytecodeArrayIterator::construct(debug_bytecode, 0));
            while !BytecodeArrayIterator::done(it) {
                // Restore from original. This may copy only the scaling prefix, which is
                // correct, since we patch scaling prefixes to debug breaks if exists.
                BytecodeArray::set(
                    debug_bytecode.arrow().arrow(),
                    BytecodeArrayIterator::current_offset(it),
                    BytecodeArray::get(original.arrow().arrow().arrow(), BytecodeArrayIterator::current_offset(it)),
                );
                BytecodeArrayIterator::advance(it);
            }
        }
    }

    pub unsafe fn perform_side_effect_check(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        receiver: DirectHandle<Object>,
    ) -> bool {
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate((*this).isolate));
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            (*this).isolate,
        );
        if !JSFunction::is_compiled(
            function.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        ) && !Compiler::compile(
            (*this).isolate,
            function,
            ClearExceptionFlag::KEEP_EXCEPTION,
            &raw mut is_compiled_scope,
        ) {
            return false;
        }
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let debug_info = DirectHandle::<DebugInfo>::from_handle(Self::get_or_create_debug_info(this, shared));
        let side_effect_state = DebugInfo::get_side_effect_state(debug_info.arrow().arrow().arrow(), (*this).isolate);
        if SharedFunctionInfo::has_builtin_id(shared.arrow().arrow().arrow()) {
            Self::prepare_builtin_for_side_effect_check(
                this,
                (*this).isolate,
                SharedFunctionInfo::builtin_id(shared.arrow().arrow().arrow()),
            );
        }
        match side_effect_state {
            SideEffectState::HasSideEffects => {
                if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                    print_f(
                        c"[debug-evaluate] Function %s failed side effect check.\n".as_ptr(),
                        rt::va!(
                            rt::scoped(SharedFunctionInfo::debug_name_c_str(
                                JSFunction::shared(function.arrow().arrow().arrow()).arrow()
                            ))
                            .0
                            .get()
                        ),
                    );
                }
                (*this).side_effect_check_failed = true;
                // Throw an uncatchable termination exception.
                Isolate::terminate_execution((*this).isolate);
                false
            }
            SideEffectState::RequiresRuntimeChecks => {
                if !SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow()) {
                    return Self::perform_side_effect_check_for_object(this, receiver);
                }
                // If function has bytecode array then prepare function for debug
                // execution to perform runtime side effect checks.
                Self::prepare_function_for_debug_execution(this, shared);
                Self::apply_side_effect_checks(this, debug_info);
                true
            }
            SideEffectState::HasNoSideEffect => true,
            SideEffectState::NotComputed => unreachable!(),
        }
    }

    pub unsafe fn return_value_handle(this: *mut Self) -> Handle<Object> {
        handle::<TaggedObject, Object>((*this).thread_local.return_value, (*this).isolate)
    }

    pub unsafe fn prepare_builtin_for_side_effect_check(this: *mut Self, isolate: *mut Isolate, id: Builtin) {
        match id {
            builtin::StringPrototypeMatch
            | builtin::StringPrototypeSearch
            | builtin::StringPrototypeSplit
            | builtin::StringPrototypeMatchAll
            | builtin::StringPrototypeReplace
            | builtin::StringPrototypeReplaceAll => {
                if Protectors::is_regexp_species_lookup_chain_intact((*this).isolate) {
                    // Force RegExps to go slow path so that we have a chance to perform
                    // side-effect checks for the functions for Symbol.match,
                    // Symbol.matchAll, Symbol.search, Symbol.split and Symbol.replace.
                    if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
                        print_f(c"[debug-evaluate] invalidating protector cell for RegExps\n".as_ptr(), rt::va!());
                    }
                    Protectors::invalidate_regexp_species_lookup_chain((*this).isolate);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn perform_side_effect_check_for_accessor(
        this: *mut Self,
        accessor_info: DirectHandle<AccessorInfo>,
        holder: DirectHandle<Object>,
        component: AccessorComponent,
    ) -> bool {
        // List of allowlisted internal accessors can be found in accessors.h.
        let side_effect_type: SideEffectType = if matches!(component, AccessorComponent::ACCESSOR_SETTER) {
            AccessorInfo::setter_side_effect_type(accessor_info.arrow().arrow().arrow())
        } else {
            AccessorInfo::getter_side_effect_type(accessor_info.arrow().arrow().arrow())
        };
        match side_effect_type {
            SideEffectType::HasNoSideEffect => {
                // We do not support setter accessors with no side effects, since
                // calling set accessors go through a store bytecode. Store bytecodes
                // are considered to cause side effects (to non-temporary objects).
                return true;
            }
            SideEffectType::HasSideEffectToReceiver => {
                // For the setter case receiver is the holder but for the getter case
                // the actual receiver is not available. So, for getters we treat this
                // side effect type as "has side effect to holder".
                if Self::perform_side_effect_check_for_object(this, holder) {
                    return true;
                }
                return false;
            }
            SideEffectType::HasSideEffect => {}
        }
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(
                c"[debug-evaluate] API Native Accessor Callback (%s) '".as_ptr(),
                rt::va!(if matches!(component, AccessorComponent::ACCESSOR_GETTER) {
                    rt::literal(b"getter\0")
                } else {
                    rt::literal(b"setter\0")
                } as *const i8),
            );
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
                AccessorInfo::name(accessor_info.arrow().arrow().arrow()).base.base,
                *stdout.p(),
            );
            print_f(c"' may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        Isolate::terminate_execution((*this).isolate);
        false
    }

    /// Make a one-time exception for a next call to given side-effectful API
    /// function.
    pub unsafe fn ignore_side_effects_on_next_call_to(this: *mut Self, function: Handle<FunctionTemplateInfo>) {
        // There must be only one such call handler info.
        check!(
            (*this).ignore_side_effects_for_function_template_info.base.is_null(),
            c"ignore_side_effects_for_function_template_info_.is_null()"
        );
        (*this).ignore_side_effects_for_function_template_info = function;
    }

    pub unsafe fn perform_side_effect_check_for_callback(
        this: *mut Self,
        function: Handle<FunctionTemplateInfo>,
    ) -> bool {
        // If an empty |function| handle is passed here then it means that
        // the callback IS side-effectful (see CallApiCallbackWithSideEffects
        // builtin).
        if !function.base.is_null() && !FunctionTemplateInfo::has_side_effects(function.arrow().arrow()) {
            return true;
        }
        if !(*this).ignore_side_effects_for_function_template_info.base.is_null() {
            // If the |ignore_side_effects_for_function_template_info| is set then
            // the next API callback call must be made to this function.
            check!(
                (*this).ignore_side_effects_for_function_template_info.base.is_identical_to_handle_base(function.base),
                c"ignore_side_effects_for_function_template_info_.is_identical_to( function)"
            );
            (*this).ignore_side_effects_for_function_template_info = Handle::<FunctionTemplateInfo>::new();
            return true;
        }
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(c"[debug-evaluate] FunctionTemplateInfo may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        Isolate::terminate_execution((*this).isolate);
        false
    }

    pub unsafe fn perform_side_effect_check_for_interceptor(
        this: *mut Self,
        interceptor_info: DirectHandle<InterceptorInfo>,
    ) -> bool {
        // Empty InterceptorInfo represents operations that do produce side effects.
        if !interceptor_info.is_null() {
            if InterceptorInfo::has_no_side_effect(interceptor_info.arrow().arrow().arrow()) {
                return true;
            }
        }
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(c"[debug-evaluate] API Interceptor may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        Isolate::terminate_execution((*this).isolate);
        false
    }

    pub unsafe fn fail_side_effect_check_for_deferred_module_evaluation(this: *mut Self) {
        // Evaluating a deferred module mutates the module graph (status, top-level
        // capability) before any of its code runs, so it has to be rejected before
        // Module::evaluate is called. Terminating later, from inside the module
        // body, would be recorded as the module's evaluation error.
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(c"[debug-evaluate] Deferred module evaluation may cause side effect.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        Isolate::terminate_execution((*this).isolate);
    }

    pub unsafe fn perform_side_effect_check_at_bytecode(this: *mut Self, frame: *mut InterpretedFrame) -> bool {
        let shared = JSFunction::shared(JavaScriptFrame::function(frame as *const JavaScriptFrame).arrow());
        let mut debug_info = Self::try_get_debug_info(this, shared);
        sbxcheck!(
            debug_info.base.base.base.base.base.has_value()
                && DebugInfo::has_instrumented_bytecode_array(
                    (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow()
                ),
            c"debug_info.has_value() && debug_info.value()->HasInstrumentedBytecodeArray()"
        );
        let debug_bytecode = DebugInfo::debug_bytecode_array_with_isolate(
            (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
            (*this).isolate,
        );
        sbxcheck_eq!(
            debug_bytecode,
            UnoptimizedJSFrame::get_bytecode_array(frame as *const UnoptimizedJSFrame),
            c"debug_bytecode == frame->GetBytecodeArray()"
        );
        let bytecode_array = DebugInfo::original_bytecode_array_isolate(
            (*optional::<Tagged<DebugInfo>>::value_mut(&raw mut debug_info)).arrow(),
            (*this).isolate,
        );
        let offset: i32 = InterpretedFrame::get_bytecode_offset(frame);
        rt::object!(
            bytecode_iterator = BytecodeArrayIterator::construct(
                handle::<Tagged<BytecodeArray>, BytecodeArray>(bytecode_array, (*this).isolate),
                offset
            )
        );
        let bytecode = BytecodeArrayIterator::current_bytecode(bytecode_iterator);
        if Bytecodes::is_call_runtime(bytecode) {
            let id: FunctionId = if matches!(bytecode, Bytecode::InvokeIntrinsic) {
                BytecodeArrayIterator::get_intrinsic_id_operand(bytecode_iterator, 0)
            } else {
                BytecodeArrayIterator::get_runtime_id_operand(bytecode_iterator, 0)
            };
            if DebugEvaluate::is_side_effect_free_intrinsic(id) {
                return true;
            }
            (*this).side_effect_check_failed = true;
            // Throw an uncatchable termination exception.
            Isolate::terminate_execution((*this).isolate);
            return false;
        }
        let reg: Register = match bytecode {
            Bytecode::StaCurrentContextSlotNoCell => Register::current_context(),
            _ => BytecodeArrayIterator::get_register_operand(bytecode_iterator, 0),
        };
        let object = DirectHandle::<Object>::with_object_object(
            UnoptimizedJSFrame::read_interpreter_register(frame as *const UnoptimizedJSFrame, reg.index()),
            (*this).isolate,
        );
        Self::perform_side_effect_check_for_object(this, object)
    }

    pub unsafe fn perform_side_effect_check_for_object(this: *mut Self, object: DirectHandle<Object>) -> bool {
        // We expect no side-effects for primitives.
        if is_number(object.deref_object()) {
            return true;
        }
        if is_name(object.deref_object()) {
            return true;
        }
        if TemporaryObjectsTracker::has_object(
            (*this).temporary_objects.arrow(),
            cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(object),
        ) {
            return true;
        }
        if (*V8_FLAGS.p()).trace_side_effect_free_debug_evaluate.to_bool() {
            print_f(c"[debug-evaluate] failed runtime side effect check.\n".as_ptr(), rt::va!());
        }
        (*this).side_effect_check_failed = true;
        // Throw an uncatchable termination exception.
        Isolate::terminate_execution((*this).isolate);
        false
    }

    pub unsafe fn set_temporary_object_tracking_disabled(this: *mut Self, disabled: bool) {
        if (*this).temporary_objects.to_bool() {
            (*(*this).temporary_objects.arrow()).disabled = disabled;
        }
    }

    pub unsafe fn get_temporary_object_tracking_disabled(this: *const Self) -> bool {
        if (*this).temporary_objects.to_bool() {
            return (*(*this).temporary_objects.arrow()).disabled;
        }
        false
    }

    pub unsafe fn is_temporary_object(this: *const Self, object: DirectHandle<HeapObject>) -> bool {
        if (*this).temporary_objects.to_bool() {
            return TemporaryObjectsTracker::has_object((*this).temporary_objects.arrow(), object);
        }
        false
    }

    pub unsafe fn prepare_restart_frame(this: *mut Self, frame: *mut JavaScriptFrame, inlined_frame_index: i32) {
        if JavaScriptFrame::is_optimized(frame) {
            Deoptimizer::deoptimize_function(
                JavaScriptFrame::function(frame),
                LazyDeoptimizeReason::Debugger,
                StackFrame::lookup_code(frame as *const StackFrame),
            );
        }
        (*this).thread_local.restart_frame_id = StackFrame::id(frame as *const StackFrame);
        (*this).thread_local.restart_inline_frame_index = inlined_frame_index;
        // TODO(crbug.com/1303521): A full "StepInto" is probably not needed. Get the
        // necessary bits out of PrepareSTep into a separate method or fold them
        // into Debug::prepare_restart_frame.
        Self::prepare_step(this, StepAction::StepInto);
    }
}
