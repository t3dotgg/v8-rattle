// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/optimized-compilation-info.cc, src/codegen/optimized-compilation-info.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::Destroy;
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{BailoutReason, is_terminal_bailout_reason_for_turbofan};
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::js_heap_broker::{CanonicalHandles, DetachCanonicalHandles};
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::frames::{StackFrame, StackFrameType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{Handle, handle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_is_optimized_js_function};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::utils::utils::{BytecodeOffset, passes_filter};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

/// OptimizedCompilationInfo encapsulates the information needed to compile
/// optimized code for a given function, and the results of the optimized
/// compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationInfo {
    /// Compilation flags.
    pub flags: u32,
    /// Take care when accessing this on any background thread.
    pub isolate_unsafe: *mut Isolate,
    pub code_kind: CodeKind,
    pub builtin: Builtin,
    /// We retain a reference the bytecode array specifically to ensure it doesn't
    /// get flushed while we are optimizing the code.
    pub bytecode_array: Handle<BytecodeArray>,
    pub shared_info: Handle<SharedFunctionInfo>,
    pub closure: Handle<JSFunction>,
    /// The compiled code.
    pub code: Handle<Code>,
    /// Basic block profiling support.
    pub profiler_data: *mut BasicBlockProfilerData,
    /// Entry point when compiling for OSR, {BytecodeOffset::None} otherwise.
    pub osr_offset: BytecodeOffset,
    /// The zone from which the compilation pipeline working on this
    /// OptimizedCompilationInfo allocates.
    pub zone: *mut Zone,
    pub node_observer: *mut NodeObserver,
    pub bailout_reason: BailoutReason,
    pub inlined_functions: vector<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>,
    pub optimization_id: i32,
    pub inlined_bytecode_size: u32,
    pub debug_name: string,
    pub trace_turbo_filename: UniquePtrArray_2<[i8; 0], *mut i8>,
    pub tick_counter: TickCounter,
    pub was_cancelled: AtomicBool,
    /// 1) PersistentHandles created via PersistentHandlesScope inside of
    ///    CompilationHandleScope
    /// 2) Owned by OptimizedCompilationInfo
    /// 3) Owned by the broker's LocalHeap when entering the LocalHeapScope.
    /// 4) Back to OptimizedCompilationInfo when exiting the LocalHeapScope.
    ///
    /// In normal execution it gets destroyed when PipelineData gets destroyed.
    /// There is a special case in generate_code_for_testing where the JSHeapBroker
    /// will not be retired in that same method. In this case, we need to re-attach
    /// the PersistentHandles container to the JSHeapBroker.
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    /// Canonical handles follow the same path as described by the persistent
    /// handles above. The only difference is that is created in the
    /// CanonicalHandleScope(i.e step 1) is different).
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
}

pub type OptimizedCompilationInfoFlag = u32;
impl OptimizedCompilationInfo {
    pub const FUNCTION_CONTEXT_SPECIALIZING: OptimizedCompilationInfoFlag = 1 << 0;
    pub const INLINING: OptimizedCompilationInfoFlag = 1 << 1;
    pub const DISABLE_FUTURE_OPTIMIZATION: OptimizedCompilationInfoFlag = 1 << 2;
    pub const SPLITTING: OptimizedCompilationInfoFlag = 1 << 3;
    pub const SOURCE_POSITIONS: OptimizedCompilationInfoFlag = 1 << 4;
    pub const BAILOUT_ON_UNINITIALIZED: OptimizedCompilationInfoFlag = 1 << 5;
    pub const LOOP_PEELING: OptimizedCompilationInfoFlag = 1 << 6;
    pub const SWITCH_JUMP_TABLE: OptimizedCompilationInfoFlag = 1 << 7;
    pub const CALLED_WITH_CODE_START_REGISTER: OptimizedCompilationInfoFlag = 1 << 8;
    pub const ALLOCATION_FOLDING: OptimizedCompilationInfoFlag = 1 << 9;
    pub const ANALYZE_ENVIRONMENT_LIVENESS: OptimizedCompilationInfoFlag = 1 << 10;
    pub const TRACE_TURBO_JSON: OptimizedCompilationInfoFlag = 1 << 11;
    pub const TRACE_TURBO_GRAPH: OptimizedCompilationInfoFlag = 1 << 12;
    pub const TRACE_TURBO_SCHEDULED: OptimizedCompilationInfoFlag = 1 << 13;
    pub const TRACE_TURBO_ALLOCATION: OptimizedCompilationInfoFlag = 1 << 14;
    pub const TRACE_HEAP_BROKER: OptimizedCompilationInfoFlag = 1 << 15;
    pub const DISCARD_RESULT_FOR_TESTING: OptimizedCompilationInfoFlag = 1 << 16;
    pub const INLINE_JS_WASM_CALLS: OptimizedCompilationInfoFlag = 1 << 17;
    pub const TURBOSHAFT_TRACE_REDUCTION: OptimizedCompilationInfoFlag = 1 << 18;
    pub const COULD_NOT_INLINE_ALL_CANDIDATES: OptimizedCompilationInfoFlag = 1 << 19;
    pub const SHADOW_STACK_COMPLIANT_LAZY_DEOPT: OptimizedCompilationInfoFlag = 1 << 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedFunctionHolder {
    pub shared_info: Handle<SharedFunctionInfo>,
    /// Explicit to prevent flushing.
    pub bytecode_array: Handle<BytecodeArray>,
    pub position: InliningPosition,
}

impl InlinedFunctionHolder {
    #[inline]
    pub unsafe fn register_inlined_function_id(this: *mut Self, inlined_function_id: usize) {
        (*this).position.inlined_function_id = inlined_function_id as i32;
    }
}

impl OptimizedCompilationInfo {
    #[inline]
    pub unsafe fn allocation_folding(this: *const Self) -> bool { Self::get_flag(this, Self::ALLOCATION_FOLDING) }

    #[inline]
    pub unsafe fn analyze_environment_liveness(this: *const Self) -> bool {
        Self::get_flag(this, Self::ANALYZE_ENVIRONMENT_LIVENESS)
    }

    #[inline]
    pub unsafe fn bailout_on_uninitialized(this: *const Self) -> bool {
        Self::get_flag(this, Self::BAILOUT_ON_UNINITIALIZED)
    }

    #[inline]
    pub unsafe fn called_with_code_start_register(this: *const Self) -> bool {
        Self::get_flag(this, Self::CALLED_WITH_CODE_START_REGISTER)
    }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(this: *const Self) -> bool {
        Self::get_flag(this, Self::COULD_NOT_INLINE_ALL_CANDIDATES)
    }

    #[inline]
    pub unsafe fn disable_future_optimization(this: *const Self) -> bool {
        Self::get_flag(this, Self::DISABLE_FUTURE_OPTIMIZATION)
    }

    #[inline]
    pub unsafe fn discard_result_for_testing(this: *const Self) -> bool {
        Self::get_flag(this, Self::DISCARD_RESULT_FOR_TESTING)
    }

    #[inline]
    pub unsafe fn function_context_specializing(this: *const Self) -> bool {
        Self::get_flag(this, Self::FUNCTION_CONTEXT_SPECIALIZING)
    }

    #[inline]
    pub unsafe fn inline_js_wasm_calls(this: *const Self) -> bool { Self::get_flag(this, Self::INLINE_JS_WASM_CALLS) }

    #[inline]
    pub unsafe fn inlining(this: *const Self) -> bool { Self::get_flag(this, Self::INLINING) }

    #[inline]
    pub unsafe fn loop_peeling(this: *const Self) -> bool { Self::get_flag(this, Self::LOOP_PEELING) }

    #[inline]
    pub unsafe fn shadow_stack_compliant_lazy_deopt(this: *const Self) -> bool {
        Self::get_flag(this, Self::SHADOW_STACK_COMPLIANT_LAZY_DEOPT)
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> bool { Self::get_flag(this, Self::SOURCE_POSITIONS) }

    #[inline]
    pub unsafe fn splitting(this: *const Self) -> bool { Self::get_flag(this, Self::SPLITTING) }

    #[inline]
    pub unsafe fn switch_jump_table(this: *const Self) -> bool { Self::get_flag(this, Self::SWITCH_JUMP_TABLE) }

    #[inline]
    pub unsafe fn trace_heap_broker(this: *const Self) -> bool { Self::get_flag(this, Self::TRACE_HEAP_BROKER) }

    #[inline]
    pub unsafe fn trace_turbo_graph(this: *const Self) -> bool { Self::get_flag(this, Self::TRACE_TURBO_GRAPH) }

    #[inline]
    pub unsafe fn trace_turbo_json(this: *const Self) -> bool { Self::get_flag(this, Self::TRACE_TURBO_JSON) }

    #[inline]
    pub unsafe fn trace_turbo_scheduled(this: *const Self) -> bool { Self::get_flag(this, Self::TRACE_TURBO_SCHEDULED) }

    #[inline]
    pub unsafe fn set_allocation_folding(this: *mut Self) { Self::set_flag(this, Self::ALLOCATION_FOLDING); }

    #[inline]
    pub unsafe fn set_analyze_environment_liveness(this: *mut Self) {
        Self::set_flag(this, Self::ANALYZE_ENVIRONMENT_LIVENESS);
    }

    #[inline]
    pub unsafe fn set_bailout_on_uninitialized(this: *mut Self) {
        Self::set_flag(this, Self::BAILOUT_ON_UNINITIALIZED);
    }

    #[inline]
    pub unsafe fn set_called_with_code_start_register(this: *mut Self) {
        Self::set_flag(this, Self::CALLED_WITH_CODE_START_REGISTER);
    }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(this: *mut Self) {
        Self::set_flag(this, Self::COULD_NOT_INLINE_ALL_CANDIDATES);
    }

    #[inline]
    pub unsafe fn set_disable_future_optimization(this: *mut Self) {
        Self::set_flag(this, Self::DISABLE_FUTURE_OPTIMIZATION);
    }

    #[inline]
    pub unsafe fn set_discard_result_for_testing(this: *mut Self) {
        Self::set_flag(this, Self::DISCARD_RESULT_FOR_TESTING);
    }

    #[inline]
    pub unsafe fn set_function_context_specializing(this: *mut Self) {
        Self::set_flag(this, Self::FUNCTION_CONTEXT_SPECIALIZING);
    }

    #[inline]
    pub unsafe fn set_inline_js_wasm_calls(this: *mut Self) { Self::set_flag(this, Self::INLINE_JS_WASM_CALLS); }

    #[inline]
    pub unsafe fn set_inlining(this: *mut Self) { Self::set_flag(this, Self::INLINING); }

    #[inline]
    pub unsafe fn set_loop_peeling(this: *mut Self) { Self::set_flag(this, Self::LOOP_PEELING); }

    #[inline]
    pub unsafe fn set_shadow_stack_compliant_lazy_deopt(this: *mut Self) {
        Self::set_flag(this, Self::SHADOW_STACK_COMPLIANT_LAZY_DEOPT);
    }

    #[inline]
    pub unsafe fn set_source_positions(this: *mut Self) { Self::set_flag(this, Self::SOURCE_POSITIONS); }

    #[inline]
    pub unsafe fn set_splitting(this: *mut Self) { Self::set_flag(this, Self::SPLITTING); }

    #[inline]
    pub unsafe fn set_switch_jump_table(this: *mut Self) { Self::set_flag(this, Self::SWITCH_JUMP_TABLE); }

    #[inline]
    pub unsafe fn set_trace_heap_broker(this: *mut Self) { Self::set_flag(this, Self::TRACE_HEAP_BROKER); }

    #[inline]
    pub unsafe fn set_trace_turbo_allocation(this: *mut Self) { Self::set_flag(this, Self::TRACE_TURBO_ALLOCATION); }

    #[inline]
    pub unsafe fn set_trace_turbo_graph(this: *mut Self) { Self::set_flag(this, Self::TRACE_TURBO_GRAPH); }

    #[inline]
    pub unsafe fn set_trace_turbo_json(this: *mut Self) { Self::set_flag(this, Self::TRACE_TURBO_JSON); }

    #[inline]
    pub unsafe fn set_trace_turbo_scheduled(this: *mut Self) { Self::set_flag(this, Self::TRACE_TURBO_SCHEDULED); }

    #[inline]
    pub unsafe fn set_turboshaft_trace_reduction(this: *mut Self) {
        Self::set_flag(this, Self::TURBOSHAFT_TRACE_REDUCTION);
    }

    /// For testing.
    #[inline]
    pub unsafe fn construct_with_zone(
        this: *mut Self,
        zone: *mut Zone,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        closure: Handle<JSFunction>,
        code_kind: CodeKind,
    ) {
        Self::construct_with_zone_and_osr_offset(
            this,
            zone,
            isolate,
            shared,
            closure,
            code_kind,
            BytecodeOffset::none(),
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn reset_zone(this: *mut Self) { (*this).zone = std::ptr::null_mut::<Zone>(); }

    #[inline]
    pub unsafe fn is_osr(this: *const Self) -> bool { !(*this).osr_offset.is_none() }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_info }

    #[inline]
    pub unsafe fn has_shared_info(this: *const Self) -> bool { !Self::shared_info(this).base.is_null() }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> Handle<BytecodeArray> { (*this).bytecode_array }

    #[inline]
    pub unsafe fn has_bytecode_array(this: *const Self) -> bool { !(*this).bytecode_array.base.is_null() }

    #[inline]
    pub unsafe fn closure(this: *const Self) -> Handle<JSFunction> { (*this).closure }

    #[inline]
    pub unsafe fn code(this: *const Self) -> Handle<Code> { (*this).code }

    #[inline]
    pub unsafe fn code_kind(this: *const Self) -> CodeKind { (*this).code_kind }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin { (*this).builtin }

    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) { (*this).builtin = builtin; }

    #[inline]
    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset { (*this).osr_offset }

    #[inline]
    pub unsafe fn set_node_observer(this: *mut Self, observer: *mut NodeObserver) { (*this).node_observer = observer; }

    #[inline]
    pub unsafe fn node_observer(this: *const Self) -> *mut NodeObserver { (*this).node_observer }

    /// Accessors for the different compilation modes.
    #[inline]
    pub unsafe fn is_optimizing(this: *const Self) -> bool { code_kind_is_optimized_js_function(Self::code_kind(this)) }

    #[inline]
    pub unsafe fn is_wasm(this: *const Self) -> bool { matches!(Self::code_kind(this), CodeKind::WASM_FUNCTION) }

    #[inline]
    pub unsafe fn is_wasm_builtin(this: *const Self) -> bool {
        matches!(Self::code_kind(this), CodeKind::WASM_TO_JS_FUNCTION)
            || matches!(Self::code_kind(this), CodeKind::WASM_TO_CAPI_FUNCTION)
            || matches!(Self::code_kind(this), CodeKind::JS_TO_WASM_FUNCTION)
            || matches!(Self::code_kind(this), CodeKind::WASM_STACK_ENTRY)
            || (matches!(Self::code_kind(this), CodeKind::BUILTIN)
                && (Self::builtin(this) == builtin::JSToWasmWrapper
                    || Self::builtin(this) == builtin::JSToWasmHandleReturns
                    || Self::builtin(this) == builtin::WasmToJsWrapperCSA
                    || BuiltinLookup::is_wasm_builtin_id(Self::builtin(this))))
    }

    #[inline]
    pub unsafe fn set_persistent_handles(
        this: *mut Self,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).ph,
            &raw mut persistent_handles,
        );
    }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy>(this: *mut Self, object: Tagged<T>, isolate: *mut Isolate) -> Handle<T> {
        let find_result = CanonicalHandlesMap::find_or_insert_tagged(
            (*this).canonical_handles.arrow(),
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry = Handle::<T>::with_object(object, isolate).base.location();
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> BailoutReason { (*this).bailout_reason }

    #[inline]
    pub unsafe fn optimization_id(this: *const Self) -> i32 { (*this).optimization_id }

    #[inline]
    pub unsafe fn inlined_bytecode_size(this: *const Self) -> u32 { (*this).inlined_bytecode_size }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(this: *mut Self, size: u32) { (*this).inlined_bytecode_size = size; }

    #[inline]
    pub unsafe fn inlined_functions(
        this: *mut Self,
    ) -> *mut vector<InlinedFunctionHolder, allocator<InlinedFunctionHolder>> {
        &raw mut (*this).inlined_functions
    }

    #[inline]
    pub unsafe fn trace_turbo_filename(this: *const Self) -> *const i8 { (*this).trace_turbo_filename.get() }

    #[inline]
    pub unsafe fn set_trace_turbo_filename(this: *mut Self, mut filename: UniquePtrArray_2<[i8; 0], *mut i8>) {
        let _filename = rt::guard(&raw mut filename);
        UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(&raw mut (*this).trace_turbo_filename, &raw mut filename);
    }

    #[inline]
    pub unsafe fn set_debug_name(this: *mut Self, name: *mut string) {
        string::assign_move(&raw mut (*this).debug_name, name);
    }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const string { &raw const (*this).debug_name }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter }

    #[inline]
    pub unsafe fn was_cancelled(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).was_cancelled.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn profiler_data(this: *const Self) -> *mut BasicBlockProfilerData { (*this).profiler_data }

    #[inline]
    pub unsafe fn set_profiler_data(this: *mut Self, profiler_data: *mut BasicBlockProfilerData) {
        (*this).profiler_data = profiler_data;
    }

    #[inline]
    pub unsafe fn detach_persistent_handles(
        this: *mut Self,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut (*this).ph)
    }

    #[inline]
    pub unsafe fn detach_canonical_handles(
        this: *mut Self,
    ) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new_move(
            &raw mut (*this).canonical_handles,
        )
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, flag: OptimizedCompilationInfoFlag) { (*this).flags |= flag; }

    #[inline]
    pub unsafe fn get_flag(this: *const Self, flag: OptimizedCompilationInfoFlag) -> bool {
        ((*this).flags & flag) != 0
    }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use DetachCanonicalHandles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the OptimizedCompilationInfo's lifetime exceeds the
    /// lifetime of the broker.
    #[inline]
    pub unsafe fn canonical_handles(this: *mut Self) -> *mut CanonicalHandlesMap { (*this).canonical_handles.get() }

    pub const NO_OPTIMIZATION_ID: i32 = -1;
}

impl rt::Destroy for OptimizedCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizedCompilationInfo) { OptimizedCompilationInfo::destroy(this) }
}

rt::forward!(OptimizedCompilationInfo as DetachCanonicalHandles: detach_canonical_handles(this: *mut Self) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> = Self::detach_canonical_handles);
rt::forward!(OptimizedCompilationInfo as CanonicalHandles: canonical_handles(this: *mut Self) -> *mut CanonicalHandlesMap = Self::canonical_handles);

impl OptimizedCompilationInfo {
    /// Construct a compilation info for optimized compilation.
    pub unsafe fn construct_with_zone_and_osr_offset(
        this: *mut Self,
        zone: *mut Zone,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        closure: Handle<JSFunction>,
        code_kind: CodeKind,
        osr_offset: BytecodeOffset,
    ) {
        (*this).flags = 0;
        (*this).isolate_unsafe = isolate;
        (*this).code_kind = code_kind;
        (*this).builtin = builtin::NoBuiltinId;
        (*this).bytecode_array = Handle::<BytecodeArray>::new();
        (*this).shared_info = Handle::<SharedFunctionInfo>::new();
        (*this).closure = Handle::<JSFunction>::new();
        (*this).code = Handle::<Code>::new();
        (*this).profiler_data = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).osr_offset = osr_offset;
        (*this).zone = zone;
        (*this).node_observer = std::ptr::null_mut::<NodeObserver>();
        (*this).bailout_reason = BailoutReason::NoReason;
        (*this).inlined_functions = vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::new();
        (*this).optimization_id = Isolate::next_optimization_id(isolate);
        (*this).inlined_bytecode_size = 0;
        (*this).debug_name = string::new();
        (*this).trace_turbo_filename = UniquePtrArray_2::<[i8; 0], *mut i8>::new();
        (*this).tick_counter = TickCounter::new();
        (*this).was_cancelled = AtomicBool::from_d(false);
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        // TODO(dmercadier): get the BytecodeArray from a trusted place rather than
        // from the SharedFunctionInfo.
        (*this).bytecode_array = handle::<Tagged<BytecodeArray>, BytecodeArray>(
            SharedFunctionInfo::get_bytecode_array_isolate(shared.arrow().arrow(), isolate),
            isolate,
        );
        (*this).shared_info = shared;
        (*this).closure = closure;
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::assign_move::<(), (), ()>(
            &raw mut (*this).canonical_handles,
            &mut rt::scoped(make_unique::<
                CanonicalHandlesMap,
                unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
            >(CanonicalHandlesMap::new(
                Isolate::heap_mut(isolate),
                ZoneAllocationPolicy::with_zone(zone),
            )))
            .0,
        );
        // Collect source positions for optimized code when profiling or if debugger
        // is active, to be able to get more precise source positions at the price of
        // more memory consumption.
        if Isolate::needs_detailed_optimized_code_line_info(isolate) {
            // We might not have source positions if collection fails (e.g. because we
            // run out of stack space).
            if BytecodeArray::has_source_position_table((*this).bytecode_array.arrow().arrow()) {
                Self::set_source_positions(this);
            }
        }
        Self::set_tracing_flags(
            this,
            SharedFunctionInfo::passes_filter(shared.arrow().arrow(), V8_FLAGS.trace_turbo_filter.to_str()),
        );
        Self::configure_flags(this);
        if !Isolate::node_observer(isolate).is_null() {
            Self::set_node_observer(this, Isolate::node_observer(isolate));
        }
    }

    /// Construct a compilation info for stub compilation, Wasm, and testing.
    pub unsafe fn construct(
        this: *mut Self,
        debug_name: string_view,
        zone: *mut Zone,
        code_kind: CodeKind,
        builtin: Builtin,
    ) {
        (*this).flags = 0;
        (*this).isolate_unsafe = std::ptr::null_mut::<Isolate>();
        (*this).code_kind = code_kind;
        (*this).builtin = builtin;
        (*this).bytecode_array = Handle::<BytecodeArray>::new();
        (*this).shared_info = Handle::<SharedFunctionInfo>::new();
        (*this).closure = Handle::<JSFunction>::new();
        (*this).code = Handle::<Code>::new();
        (*this).profiler_data = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).osr_offset = BytecodeOffset::none();
        (*this).zone = zone;
        (*this).node_observer = std::ptr::null_mut::<NodeObserver>();
        (*this).bailout_reason = BailoutReason::NoReason;
        (*this).inlined_functions = vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::new();
        (*this).optimization_id = Self::NO_OPTIMIZATION_ID;
        (*this).inlined_bytecode_size = 0;
        (*this).debug_name = string::with_t(debug_name, rt::zeroed!(allocator<i8>));
        (*this).trace_turbo_filename = UniquePtrArray_2::<[i8; 0], *mut i8>::new();
        (*this).tick_counter = TickCounter::new();
        (*this).was_cancelled = AtomicBool::from_d(false);
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        Self::set_tracing_flags(
            this,
            passes_filter(debug_name, string_view::from_s(V8_FLAGS.trace_turbo_filter.value())),
        );
        Self::configure_flags(this);
    }

    pub unsafe fn configure_flags(this: *mut Self) {
        if V8_FLAGS.turbo_inline_js_wasm_calls.to_bool() {
            Self::set_inline_js_wasm_calls(this);
        }
        if FlagValues::CET_COMPATIBLE.to_bool() {
            Self::set_shadow_stack_compliant_lazy_deopt(this);
        }
        match (*this).code_kind {
            CodeKind::TURBOFAN_JS => {
                Self::set_called_with_code_start_register(this);
                Self::set_switch_jump_table(this);
                if V8_FLAGS.analyze_environment_liveness.to_bool() {
                    Self::set_analyze_environment_liveness(this);
                }
                if FlagValues::TURBO_SPLITTING.to_bool() {
                    Self::set_splitting(this);
                }
            }
            CodeKind::BYTECODE_HANDLER => {
                Self::set_called_with_code_start_register(this);
                Self::set_switch_jump_table(this);
                if FlagValues::TURBO_SPLITTING.to_bool() {
                    Self::set_splitting(this);
                }
                if FlagValues::ENABLE_ALLOCATION_FOLDING.to_bool() {
                    Self::set_allocation_folding(this);
                }
            }
            CodeKind::BUILTIN | CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS => {
                if (*this).code_kind == CodeKind::BUILTIN {
                    Self::set_switch_jump_table(this);
                }
                if FlagValues::TURBO_SPLITTING.to_bool() {
                    Self::set_splitting(this);
                }
                if FlagValues::ENABLE_ALLOCATION_FOLDING.to_bool() {
                    Self::set_allocation_folding(this);
                }
            }
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_CAPI_FUNCTION => {
                Self::set_switch_jump_table(this);
            }
            CodeKind::C_WASM_ENTRY
            | CodeKind::JS_TO_WASM_FUNCTION
            | CodeKind::WASM_TO_JS_FUNCTION
            | CodeKind::WASM_STACK_ENTRY => {}
            CodeKind::BASELINE | CodeKind::MAGLEV | CodeKind::INTERPRETED_FUNCTION | CodeKind::REGEXP => {
                unreachable!();
            }
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if Self::disable_future_optimization(this) && Self::has_shared_info(this) {
            SharedFunctionInfo::disable_optimization(
                Self::shared_info(this).arrow().arrow(),
                (*this).isolate_unsafe,
                Self::bailout_reason(this),
            );
        }
        unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::destroy::<(), (), ()>(
            &raw mut (*this).canonical_handles,
        );
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
        UniquePtrArray_2::<[i8; 0], *mut i8>::destroy(&raw mut (*this).trace_turbo_filename);
        string::destroy(&raw mut (*this).debug_name);
        vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::destroy(&raw mut (*this).inlined_functions);
    }
}

rt::forward!(OptimizedCompilationInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl OptimizedCompilationInfo {
    pub unsafe fn reopen_and_canonicalize_handles_in_new_scope(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).shared_info.base.is_null() {
            (*this).shared_info =
                Self::canonical_handle::<SharedFunctionInfo>(this, (*this).shared_info.deref(), isolate);
        }
        if !(*this).bytecode_array.base.is_null() {
            (*this).bytecode_array =
                Self::canonical_handle::<BytecodeArray>(this, (*this).bytecode_array.deref(), isolate);
        }
        if !(*this).closure.base.is_null() {
            (*this).closure = Self::canonical_handle::<JSFunction>(this, (*this).closure.deref(), isolate);
        }
    }

    pub unsafe fn abort_optimization(this: *mut Self, reason: BailoutReason) {
        if matches!((*this).bailout_reason, BailoutReason::NoReason) {
            (*this).bailout_reason = reason;
        }
        if is_terminal_bailout_reason_for_turbofan(reason) {
            Self::set_disable_future_optimization(this);
        }
    }

    pub unsafe fn retry_optimization(this: *mut Self, reason: BailoutReason) {
        if Self::disable_future_optimization(this) {
            return;
        }
        (*this).bailout_reason = reason;
    }

    pub unsafe fn get_debug_name(this: *const Self) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        if !Self::shared_info(this).base.is_null() {
            return SharedFunctionInfo::debug_name_c_str(Self::shared_info(this).arrow().arrow());
        }
        rt::scoped!(
            string,
            name_str = if string::empty(&raw const (*this).debug_name) {
                string::with_s(c"unknown".as_ptr(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(&raw const (*this).debug_name)
            }
        );
        let mut name = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(rt::array_size::<i8>(
            string::length(&raw const name_str).wrapping_add(1),
            0,
        )) as *mut i8);
        let _name = rt::guard(&raw mut name);
        rt::memcpy(
            name.get() as *mut rt::c_void,
            string::c_str(&raw const name_str) as *const rt::c_void,
            string::length(&raw const name_str).wrapping_add(1),
        );
        core::mem::forget(_name);
        name
    }

    pub unsafe fn get_output_stack_frame_type(this: *const Self) -> StackFrameType {
        match Self::code_kind(this) {
            CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS | CodeKind::BYTECODE_HANDLER | CodeKind::BUILTIN => {
                StackFrame::STUB
            }
            CodeKind::WASM_FUNCTION => StackFrame::WASM,
            CodeKind::WASM_TO_CAPI_FUNCTION => StackFrame::WASM_EXIT,
            CodeKind::JS_TO_WASM_FUNCTION => StackFrame::JS_TO_WASM,
            CodeKind::WASM_TO_JS_FUNCTION => StackFrame::WASM_TO_JS,
            CodeKind::C_WASM_ENTRY => StackFrame::C_WASM_ENTRY,
            CodeKind::WASM_STACK_ENTRY => StackFrame::WASM_STACK_ENTRY,
            CodeKind::REGEXP
            | CodeKind::INTERPRETED_FUNCTION
            | CodeKind::BASELINE
            | CodeKind::MAGLEV
            | CodeKind::TURBOFAN_JS => unimplemented!(),
        }
    }

    // Code getters and setters.

    pub unsafe fn set_code(this: *mut Self, code: Handle<Code>) { (*this).code = code; }

    pub unsafe fn has_context(this: *const Self) -> bool { !Self::closure(this).base.is_null() }

    pub unsafe fn context(this: *const Self) -> Tagged<Context> {
        JSFunction::context(Self::closure(this).arrow().arrow())
    }

    pub unsafe fn has_native_context(this: *const Self) -> bool {
        !Self::closure(this).base.is_null()
            && !JSFunction::native_context(Self::closure(this).arrow().arrow()).base.is_null()
    }

    pub unsafe fn native_context(this: *const Self) -> Tagged<NativeContext> {
        JSFunction::native_context(Self::closure(this).arrow().arrow())
    }

    pub unsafe fn has_global_object(this: *const Self) -> bool { Self::has_native_context(this) }

    pub unsafe fn global_object(this: *const Self) -> Tagged<JSGlobalObject> {
        NativeContext::global_object(Self::native_context(this).arrow())
    }

    /// Returns the inlining id for source position tracking.
    pub unsafe fn add_inlined_function(
        this: *mut Self,
        inlined_function: Handle<SharedFunctionInfo>,
        inlined_bytecode: Handle<BytecodeArray>,
        pos: SourcePosition,
    ) -> i32 {
        let id = vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::size(
            &raw const (*this).inlined_functions,
        ) as i32;
        {
            rt::local!(t = InlinedFunctionHolder::construct(inlined_function, inlined_bytecode, pos));
            vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::push_back_move_4(
                &raw mut (*this).inlined_functions,
                t,
            );
        }
        id
    }

    pub unsafe fn set_tracing_flags(this: *mut Self, passes_filter: bool) {
        if !passes_filter {
            return;
        }
        if V8_FLAGS.trace_turbo.to_bool() {
            Self::set_trace_turbo_json(this);
        }
        if V8_FLAGS.trace_turbo_graph.to_bool() {
            Self::set_trace_turbo_graph(this);
        }
        if V8_FLAGS.trace_turbo_scheduled.to_bool() {
            Self::set_trace_turbo_scheduled(this);
        }
        if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            Self::set_trace_turbo_allocation(this);
        }
        if V8_FLAGS.trace_heap_broker.to_bool() {
            Self::set_trace_heap_broker(this);
        }
        if FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_bool() {
            Self::set_turboshaft_trace_reduction(this);
        }
    }

    pub unsafe fn mark_cancelled(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).was_cancelled.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl InlinedFunctionHolder {
    pub unsafe fn construct(
        this: *mut Self,
        inlined_shared_info: Handle<SharedFunctionInfo>,
        inlined_bytecode: Handle<BytecodeArray>,
        pos: SourcePosition,
    ) {
        (*this).shared_info = inlined_shared_info;
        (*this).bytecode_array = inlined_bytecode;
        (*this).position = InliningPosition::new();
        (*this).position.position = pos;
        // initialized when generating the deoptimization literals
        (*this).position.inlined_function_id = DeoptimizationData::NOT_INLINED_INDEX;
    }
}
