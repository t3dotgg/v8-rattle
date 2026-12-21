// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/optimized-compilation-info.cc, src/codegen/optimized-compilation-info.h

use crate::builtin_definitions::builtin;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{BailoutReason, is_terminal_bailout_reason_for_turbofan};
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::frames::{StackFrame, StackFrameType};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{Handle_2, handle};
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

/// OptimizedCompilationInfo encapsulates the information needed to compile
/// optimized code for a given function, and the results of the optimized
/// compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationInfo {
    /// Compilation flags.
    pub flags: u32,
    /// Take care when accessing this on any background thread.
    pub isolate_unsafe: Ptr<Isolate>,
    pub code_kind: CodeKind,
    pub builtin: Builtin,
    /// We retain a reference the bytecode array specifically to ensure it doesn't
    /// get flushed while we are optimizing the code.
    pub bytecode_array: Handle_2<BytecodeArray>,
    pub shared_info: Handle_2<SharedFunctionInfo>,
    pub closure: Handle_2<JSFunction>,
    /// The compiled code.
    pub code: Handle_2<Code>,
    /// Basic block profiling support.
    pub profiler_data: Ptr<BasicBlockProfilerData>,
    /// Entry point when compiling for OSR, {BytecodeOffset::None} otherwise.
    pub osr_offset: BytecodeOffset,
    /// The zone from which the compilation pipeline working on this
    /// OptimizedCompilationInfo allocates.
    pub zone: Ptr<Zone>,
    pub node_observer: Ptr<NodeObserver>,
    pub bailout_reason: BailoutReason,
    pub inlined_functions: vector<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>,
    pub optimization_id: i32,
    pub inlined_bytecode_size: u32,
    pub debug_name: string,
    /// The name of a function can be empty, too.
    pub has_debug_name: bool,
    pub trace_turbo_filename: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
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
    pub shared_info: Handle_2<SharedFunctionInfo>,
    /// Explicit to prevent flushing.
    pub bytecode_array: Handle_2<BytecodeArray>,
    pub position: InliningPosition,
}

impl InlinedFunctionHolder {
    #[inline]
    pub unsafe fn register_inlined_function_id(&self, inlined_function_id: usize) {
        self.m().position.inlined_function_id = inlined_function_id as i32;
    }
}

impl OptimizedCompilationInfo {
    #[inline]
    pub unsafe fn allocation_folding(&self) -> bool { self.get_flag(Self::ALLOCATION_FOLDING) }

    #[inline]
    pub unsafe fn analyze_environment_liveness(&self) -> bool { self.get_flag(Self::ANALYZE_ENVIRONMENT_LIVENESS) }

    #[inline]
    pub unsafe fn bailout_on_uninitialized(&self) -> bool { self.get_flag(Self::BAILOUT_ON_UNINITIALIZED) }

    #[inline]
    pub unsafe fn called_with_code_start_register(&self) -> bool {
        self.get_flag(Self::CALLED_WITH_CODE_START_REGISTER)
    }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(&self) -> bool {
        self.get_flag(Self::COULD_NOT_INLINE_ALL_CANDIDATES)
    }

    #[inline]
    pub unsafe fn disable_future_optimization(&self) -> bool { self.get_flag(Self::DISABLE_FUTURE_OPTIMIZATION) }

    #[inline]
    pub unsafe fn discard_result_for_testing(&self) -> bool { self.get_flag(Self::DISCARD_RESULT_FOR_TESTING) }

    #[inline]
    pub unsafe fn function_context_specializing(&self) -> bool { self.get_flag(Self::FUNCTION_CONTEXT_SPECIALIZING) }

    #[inline]
    pub unsafe fn inline_js_wasm_calls(&self) -> bool { self.get_flag(Self::INLINE_JS_WASM_CALLS) }

    #[inline]
    pub unsafe fn inlining(&self) -> bool { self.get_flag(Self::INLINING) }

    #[inline]
    pub unsafe fn loop_peeling(&self) -> bool { self.get_flag(Self::LOOP_PEELING) }

    #[inline]
    pub unsafe fn shadow_stack_compliant_lazy_deopt(&self) -> bool {
        self.get_flag(Self::SHADOW_STACK_COMPLIANT_LAZY_DEOPT)
    }

    #[inline]
    pub unsafe fn source_positions(&self) -> bool { self.get_flag(Self::SOURCE_POSITIONS) }

    #[inline]
    pub unsafe fn splitting(&self) -> bool { self.get_flag(Self::SPLITTING) }

    #[inline]
    pub unsafe fn switch_jump_table(&self) -> bool { self.get_flag(Self::SWITCH_JUMP_TABLE) }

    #[inline]
    pub unsafe fn trace_heap_broker(&self) -> bool { self.get_flag(Self::TRACE_HEAP_BROKER) }

    #[inline]
    pub unsafe fn trace_turbo_graph(&self) -> bool { self.get_flag(Self::TRACE_TURBO_GRAPH) }

    #[inline]
    pub unsafe fn trace_turbo_json(&self) -> bool { self.get_flag(Self::TRACE_TURBO_JSON) }

    #[inline]
    pub unsafe fn trace_turbo_scheduled(&self) -> bool { self.get_flag(Self::TRACE_TURBO_SCHEDULED) }

    #[inline]
    pub unsafe fn set_allocation_folding(&self) { self.set_flag(Self::ALLOCATION_FOLDING); }

    #[inline]
    pub unsafe fn set_analyze_environment_liveness(&self) { self.set_flag(Self::ANALYZE_ENVIRONMENT_LIVENESS); }

    #[inline]
    pub unsafe fn set_bailout_on_uninitialized(&self) { self.set_flag(Self::BAILOUT_ON_UNINITIALIZED); }

    #[inline]
    pub unsafe fn set_called_with_code_start_register(&self) { self.set_flag(Self::CALLED_WITH_CODE_START_REGISTER); }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(&self) { self.set_flag(Self::COULD_NOT_INLINE_ALL_CANDIDATES); }

    #[inline]
    pub unsafe fn set_disable_future_optimization(&self) { self.set_flag(Self::DISABLE_FUTURE_OPTIMIZATION); }

    #[inline]
    pub unsafe fn set_discard_result_for_testing(&self) { self.set_flag(Self::DISCARD_RESULT_FOR_TESTING); }

    #[inline]
    pub unsafe fn set_function_context_specializing(&self) { self.set_flag(Self::FUNCTION_CONTEXT_SPECIALIZING); }

    #[inline]
    pub unsafe fn set_inline_js_wasm_calls(&self) { self.set_flag(Self::INLINE_JS_WASM_CALLS); }

    #[inline]
    pub unsafe fn set_inlining(&self) { self.set_flag(Self::INLINING); }

    #[inline]
    pub unsafe fn set_loop_peeling(&self) { self.set_flag(Self::LOOP_PEELING); }

    #[inline]
    pub unsafe fn set_shadow_stack_compliant_lazy_deopt(&self) {
        self.set_flag(Self::SHADOW_STACK_COMPLIANT_LAZY_DEOPT);
    }

    #[inline]
    pub unsafe fn set_source_positions(&self) { self.set_flag(Self::SOURCE_POSITIONS); }

    #[inline]
    pub unsafe fn set_splitting(&self) { self.set_flag(Self::SPLITTING); }

    #[inline]
    pub unsafe fn set_switch_jump_table(&self) { self.set_flag(Self::SWITCH_JUMP_TABLE); }

    #[inline]
    pub unsafe fn set_trace_heap_broker(&self) { self.set_flag(Self::TRACE_HEAP_BROKER); }

    #[inline]
    pub unsafe fn set_trace_turbo_allocation(&self) { self.set_flag(Self::TRACE_TURBO_ALLOCATION); }

    #[inline]
    pub unsafe fn set_trace_turbo_graph(&self) { self.set_flag(Self::TRACE_TURBO_GRAPH); }

    #[inline]
    pub unsafe fn set_trace_turbo_json(&self) { self.set_flag(Self::TRACE_TURBO_JSON); }

    #[inline]
    pub unsafe fn set_trace_turbo_scheduled(&self) { self.set_flag(Self::TRACE_TURBO_SCHEDULED); }

    #[inline]
    pub unsafe fn set_turboshaft_trace_reduction(&self) { self.set_flag(Self::TURBOSHAFT_TRACE_REDUCTION); }

    /// For testing.
    #[inline]
    pub unsafe fn construct_with_zone(
        &self,
        zone: Ptr<Zone>,
        isolate: Ptr<Isolate>,
        shared: Handle_2<SharedFunctionInfo>,
        closure: Handle_2<JSFunction>,
        code_kind: CodeKind,
    ) {
        self.construct_with_zone_and_osr_offset(zone, isolate, shared, closure, code_kind, BytecodeOffset::none());
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn reset_zone(&self) { self.m().zone = Ptr::null(); }

    #[inline]
    pub unsafe fn is_osr(&self) -> bool { !self.osr_offset.is_none() }

    #[inline]
    pub unsafe fn shared_info(&self) -> Handle_2<SharedFunctionInfo> { self.shared_info }

    #[inline]
    pub unsafe fn has_shared_info(&self) -> bool { !self.shared_info().base.is_null() }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> Handle_2<BytecodeArray> { self.bytecode_array }

    #[inline]
    pub unsafe fn has_bytecode_array(&self) -> bool { !self.bytecode_array.base.is_null() }

    #[inline]
    pub unsafe fn closure(&self) -> Handle_2<JSFunction> { self.closure }

    #[inline]
    pub unsafe fn code(&self) -> Handle_2<Code> { self.code }

    #[inline]
    pub unsafe fn code_kind(&self) -> CodeKind { self.code_kind }

    #[inline]
    pub unsafe fn builtin(&self) -> Builtin { self.builtin }

    #[inline]
    pub unsafe fn set_builtin(&self, builtin: Builtin) { self.m().builtin = builtin; }

    #[inline]
    pub unsafe fn osr_offset(&self) -> BytecodeOffset { self.osr_offset }

    #[inline]
    pub unsafe fn set_node_observer(&self, observer: Ptr<NodeObserver>) {
        rt::dcheck!(self.node_observer.is_null());
        self.m().node_observer = observer;
    }

    #[inline]
    pub unsafe fn node_observer(&self) -> Ptr<NodeObserver> { self.node_observer }

    /// Accessors for the different compilation modes.
    #[inline]
    pub unsafe fn is_optimizing(&self) -> bool { code_kind_is_optimized_js_function(self.code_kind()) }

    #[inline]
    pub unsafe fn is_wasm(&self) -> bool { matches!(self.code_kind(), CodeKind::WASM_FUNCTION) }

    #[inline]
    pub unsafe fn is_wasm_builtin(&self) -> bool {
        matches!(self.code_kind(), CodeKind::WASM_TO_JS_FUNCTION)
            || matches!(self.code_kind(), CodeKind::WASM_TO_CAPI_FUNCTION)
            || matches!(self.code_kind(), CodeKind::JS_TO_WASM_FUNCTION)
            || matches!(self.code_kind(), CodeKind::WASM_STACK_ENTRY)
            || (matches!(self.code_kind(), CodeKind::BUILTIN)
                && (self.builtin() == builtin::JSToWasmWrapper
                    || self.builtin() == builtin::JSToWasmHandleReturns
                    || self.builtin() == builtin::WasmToJsWrapperCSA
                    || BuiltinLookup::is_wasm_builtin_id(self.builtin())))
    }

    #[inline]
    pub unsafe fn set_persistent_handles(
        &self,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    ) {
        let _persistent_handles = rt::guard(persistent_handles.p());
        // DCHECK_NULL(ph);
        self.ph.assign_move::<(), (), ()>(persistent_handles.p());
        // DCHECK_NOT_NULL(ph);
    }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy>(&self, object: Tagged<T>, isolate: Ptr<Isolate>) -> Handle_2<T> {
        // DCHECK_NOT_NULL(canonical_handles);
        // DCHECK(PersistentHandlesScope::is_active(isolate));
        let find_result =
            self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base.base));
        if !find_result.already_exists {
            *find_result.entry.m() = Handle_2::with_object(object, isolate).base.location();
        }
        Handle_2::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn bailout_reason(&self) -> BailoutReason { self.bailout_reason }

    #[inline]
    // DCHECK(is_optimizing());
    pub unsafe fn optimization_id(&self) -> i32 { self.optimization_id }

    #[inline]
    pub unsafe fn inlined_bytecode_size(&self) -> u32 { self.inlined_bytecode_size }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(&self, size: u32) { self.m().inlined_bytecode_size = size; }

    #[inline]
    pub unsafe fn inlined_functions(&self) -> Ptr<vector<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>> {
        self.inlined_functions.p()
    }

    #[inline]
    pub unsafe fn trace_turbo_filename(&self) -> Ptr<i8> { self.trace_turbo_filename.get() }

    #[inline]
    pub unsafe fn set_trace_turbo_filename(&self, mut filename: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>) {
        let _filename = rt::guard(filename.p());
        self.trace_turbo_filename.assign_move(filename.p());
    }

    /// A background thread must not read names from the heap, so this has to
    /// happen on the main thread.
    #[inline]
    pub unsafe fn set_debug_name(&self, name: Ptr<string>) {
        self.debug_name.assign_move(name);
        self.m().has_debug_name = true;
    }

    #[inline]
    pub unsafe fn debug_name(&self) -> Ptr<string> { self.debug_name.p() }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter.p() }

    #[inline]
    pub unsafe fn was_cancelled(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.was_cancelled, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn profiler_data(&self) -> Ptr<BasicBlockProfilerData> { self.profiler_data }

    #[inline]
    pub unsafe fn set_profiler_data(&self, profiler_data: Ptr<BasicBlockProfilerData>) {
        self.m().profiler_data = profiler_data;
    }

    #[inline]
    // DCHECK_NOT_NULL(ph);
    pub unsafe fn detach_persistent_handles(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        unique_ptr::new_move(self.ph.p())
    }

    #[inline]
    pub unsafe fn detach_canonical_handles(
        &self,
    ) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
        unique_ptr::new_move(self.canonical_handles.p())
    }

    #[inline]
    pub unsafe fn set_flag(&self, flag: OptimizedCompilationInfoFlag) { self.m().flags |= flag; }

    #[inline]
    pub unsafe fn get_flag(&self, flag: OptimizedCompilationInfoFlag) -> bool { (self.flags & flag) != 0 }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use detach_canonical_handles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the OptimizedCompilationInfo's lifetime exceeds the
    /// lifetime of the broker.
    #[inline]
    pub unsafe fn canonical_handles(&self) -> Ptr<CanonicalHandlesMap> { self.canonical_handles.get() }

    pub const NO_OPTIMIZATION_ID: i32 = -1;
}

impl rt::Destroy for OptimizedCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizedCompilationInfo) { OptimizedCompilationInfo::destroy(&*this) }
}

impl OptimizedCompilationInfo {
    /// Construct a compilation info for optimized compilation.
    pub unsafe fn construct_with_zone_and_osr_offset(
        &self,
        zone: Ptr<Zone>,
        isolate: Ptr<Isolate>,
        shared: Handle_2<SharedFunctionInfo>,
        closure: Handle_2<JSFunction>,
        code_kind: CodeKind,
        osr_offset: BytecodeOffset,
    ) {
        self.m().flags = 0;
        self.m().isolate_unsafe = isolate;
        self.m().code_kind = code_kind;
        self.m().builtin = builtin::NoBuiltinId;
        self.m().bytecode_array = Handle_2::<BytecodeArray>::new();
        self.m().shared_info = Handle_2::<SharedFunctionInfo>::new();
        self.m().closure = Handle_2::<JSFunction>::new();
        self.m().code = Handle_2::<Code>::new();
        self.m().profiler_data = Ptr::null();
        self.m().osr_offset = osr_offset;
        self.m().zone = zone;
        self.m().node_observer = Ptr::null();
        self.m().bailout_reason = BailoutReason::NoReason;
        self.m().inlined_functions = vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::new();
        self.m().optimization_id = isolate.next_optimization_id();
        self.m().inlined_bytecode_size = 0;
        self.m().debug_name = string::new();
        self.m().has_debug_name = false;
        self.m().trace_turbo_filename = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new();
        self.m().tick_counter = TickCounter::new();
        self.m().was_cancelled = AtomicBool::from_value(false);
        self.m().ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        // DCHECK_EQ(*shared, closure->shared());
        // DCHECK(shared->is_compiled());
        rt::dcheck!(!self.is_osr() || self.is_optimizing());
        // TODO(dmercadier): get the BytecodeArray from a trusted place rather than
        // from the SharedFunctionInfo.
        self.m().bytecode_array =
            handle::<_, Handle_2<BytecodeArray>>(shared.get_bytecode_array_isolate(isolate), isolate);
        self.m().shared_info = shared;
        self.m().closure = closure;
        self.canonical_handles.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>>(
                CanonicalHandlesMap::new(isolate.heap_mut(), ZoneAllocationPolicy::with_zone(zone)),
            ))
            .0,
        ));
        // Collect source positions for optimized code when profiling or if debugger
        // is active, to be able to get more precise source positions at the price of
        // more memory consumption.
        if isolate.needs_detailed_optimized_code_line_info() {
            // We might not have source positions if collection fails (e.g. because we
            // run out of stack space).
            if self.bytecode_array.has_source_position_table() {
                self.set_source_positions();
            }
        }
        self.set_tracing_flags(shared.passes_filter(V8_FLAGS.trace_turbo_filter.to_value()));
        self.configure_flags();
        if !isolate.node_observer().is_null() {
            self.set_node_observer(isolate.node_observer());
        }
    }

    /// Construct a compilation info for stub compilation, Wasm, and testing.
    pub unsafe fn construct(&self, debug_name: string_view, zone: Ptr<Zone>, code_kind: CodeKind, builtin: Builtin) {
        self.m().flags = 0;
        self.m().isolate_unsafe = Ptr::null();
        self.m().code_kind = code_kind;
        self.m().builtin = builtin;
        self.m().bytecode_array = Handle_2::<BytecodeArray>::new();
        self.m().shared_info = Handle_2::<SharedFunctionInfo>::new();
        self.m().closure = Handle_2::<JSFunction>::new();
        self.m().code = Handle_2::<Code>::new();
        self.m().profiler_data = Ptr::null();
        self.m().osr_offset = BytecodeOffset::none();
        self.m().zone = zone;
        self.m().node_observer = Ptr::null();
        self.m().bailout_reason = BailoutReason::NoReason;
        self.m().inlined_functions = vector::<InlinedFunctionHolder, allocator<InlinedFunctionHolder>>::new();
        self.m().optimization_id = Self::NO_OPTIMIZATION_ID;
        self.m().inlined_bytecode_size = 0;
        self.m().debug_name = string::with_string_view(debug_name, rt::zeroed!(allocator<i8>));
        self.m().has_debug_name = false;
        self.m().trace_turbo_filename = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new();
        self.m().tick_counter = TickCounter::new();
        self.m().was_cancelled = AtomicBool::from_value(false);
        self.m().ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().canonical_handles = unique_ptr::<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>::new();
        rt::dcheck!(
            !(self.builtin != builtin::NoBuiltinId)
                || matches!(self.code_kind, CodeKind::BUILTIN | CodeKind::BYTECODE_HANDLER)
        );
        self.set_tracing_flags(passes_filter(debug_name, string_view::from_value(V8_FLAGS.trace_turbo_filter.value())));
        self.configure_flags();
        rt::dcheck!(!self.has_shared_info());
    }

    pub unsafe fn configure_flags(&self) {
        if V8_FLAGS.turbo_inline_js_wasm_calls.to_value() {
            self.set_inline_js_wasm_calls();
        }
        if FlagValues::CET_COMPATIBLE.to_value() {
            self.set_shadow_stack_compliant_lazy_deopt();
        }
        match self.code_kind {
            CodeKind::TURBOFAN_JS => {
                self.set_called_with_code_start_register();
                self.set_switch_jump_table();
                if V8_FLAGS.analyze_environment_liveness.to_value() {
                    self.set_analyze_environment_liveness();
                }
                if FlagValues::TURBO_SPLITTING.to_value() {
                    self.set_splitting();
                }
            }
            CodeKind::BYTECODE_HANDLER => {
                self.set_called_with_code_start_register();
                self.set_switch_jump_table();
                if FlagValues::TURBO_SPLITTING.to_value() {
                    self.set_splitting();
                }
                if FlagValues::ENABLE_ALLOCATION_FOLDING.to_value() {
                    self.set_allocation_folding();
                }
            }
            CodeKind::BUILTIN | CodeKind::FOR_TESTING | CodeKind::FOR_TESTING_JS => {
                if self.code_kind == CodeKind::BUILTIN {
                    self.set_switch_jump_table();
                }
                if FlagValues::TURBO_SPLITTING.to_value() {
                    self.set_splitting();
                }
                if FlagValues::ENABLE_ALLOCATION_FOLDING.to_value() {
                    self.set_allocation_folding();
                }
            }
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_CAPI_FUNCTION => {
                self.set_switch_jump_table();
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

    pub unsafe fn destroy(&self) {
        if self.disable_future_optimization() && self.has_shared_info() {
            rt::dcheck!(!self.isolate_unsafe.is_null());
            self.shared_info().disable_optimization(self.isolate_unsafe, self.bailout_reason());
        }
        self.canonical_handles.destroy::<(), (), (), ()>();
        self.ph.destroy::<(), (), (), ()>();
        self.trace_turbo_filename.destroy();
        self.debug_name.destroy();
        self.inlined_functions.destroy();
    }

    /// Does what the destructor could only do on the main thread. Afterwards it
    /// can run on any thread.
    pub unsafe fn dispose_on_main_thread(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        if self.disable_future_optimization() && self.has_shared_info() {
            self.shared_info().disable_optimization(isolate, self.bailout_reason());
            self.m().flags &= !Self::DISABLE_FUTURE_OPTIMIZATION;
        }
        // The garbage collector visits this map as long as it has entries.
        rt::scoped!(unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>, canonical_handles = self.detach_canonical_handles());
        if canonical_handles.to_bool() {
            canonical_handles.clear();
        }
    }

    pub unsafe fn reopen_and_canonicalize_handles_in_new_scope(&self, isolate: Ptr<Isolate>) {
        if !self.shared_info.base.is_null() {
            self.m().shared_info = self.canonical_handle(self.shared_info.deref(), isolate);
        }
        if !self.bytecode_array.base.is_null() {
            self.m().bytecode_array = self.canonical_handle(self.bytecode_array.deref(), isolate);
        }
        if !self.closure.base.is_null() {
            self.m().closure = self.canonical_handle(self.closure.deref(), isolate);
        }
        rt::dcheck!(self.code.base.is_null());
    }

    pub unsafe fn abort_optimization(&self, reason: BailoutReason) {
        rt::dcheck!(!matches!(reason, BailoutReason::NoReason));
        if matches!(self.bailout_reason, BailoutReason::NoReason) {
            self.m().bailout_reason = reason;
        }
        if is_terminal_bailout_reason_for_turbofan(reason) {
            self.set_disable_future_optimization();
        }
    }

    pub unsafe fn retry_optimization(&self, reason: BailoutReason) {
        rt::dcheck!(!matches!(reason, BailoutReason::NoReason));
        if self.disable_future_optimization() {
            return;
        }
        self.m().bailout_reason = reason;
    }

    /// Reads the function's name from the heap, unless it has been set before.
    pub unsafe fn get_debug_name(&self) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        if !self.has_debug_name && !self.shared_info().base.is_null() {
            return self.shared_info().debug_name_c_str();
        }
        rt::scoped!(
            string,
            name_str = if self.debug_name.empty() && !self.has_debug_name {
                string::with_value(c"unknown".p(), rt::zeroed!(allocator<i8>))
            } else {
                string::new_copy(self.debug_name.p())
            }
        );
        let mut name = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(name_str.length().wrapping_add(1), 0)).cast(),
        );
        let _name = rt::guard(name.p());
        rt::memcpy(
            name.get().cast::<rt::c_void>(),
            name_str.c_str().cast::<rt::c_void>(),
            name_str.length().wrapping_add(1),
        );
        core::mem::forget(_name);
        name
    }

    pub unsafe fn get_output_stack_frame_type(&self) -> StackFrameType {
        match self.code_kind() {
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

    pub unsafe fn set_code(&self, code: Handle_2<Code>) {
        // DCHECK_EQ(code->kind(), code_kind());
        self.m().code = code;
    }

    pub unsafe fn has_context(&self) -> bool { !self.closure().base.is_null() }

    // DCHECK(has_context());
    pub unsafe fn context(&self) -> Tagged<Context> { self.closure().context() }

    pub unsafe fn has_native_context(&self) -> bool {
        !self.closure().base.is_null() && !self.closure().native_context().base.is_null()
    }

    // DCHECK(has_native_context());
    pub unsafe fn native_context(&self) -> Tagged<NativeContext> { self.closure().native_context() }

    pub unsafe fn has_global_object(&self) -> bool { self.has_native_context() }

    // DCHECK(has_global_object());
    pub unsafe fn global_object(&self) -> Tagged<JSGlobalObject> { self.native_context().global_object() }

    /// Returns the inlining id for source position tracking.
    pub unsafe fn add_inlined_function(
        &self,
        inlined_function: Handle_2<SharedFunctionInfo>,
        inlined_bytecode: Handle_2<BytecodeArray>,
        pos: SourcePosition,
    ) -> i32 {
        let id = self.inlined_functions.size() as i32;
        {
            rt::local!(t, InlinedFunctionHolder);
            self.inlined_functions.push_back({
                t.construct(inlined_function, inlined_bytecode, pos);
                t
            });
        }
        id
    }

    pub unsafe fn set_tracing_flags(&self, passes_filter: bool) {
        if !passes_filter {
            return;
        }
        if V8_FLAGS.trace_turbo.to_value() {
            self.set_trace_turbo_json();
        }
        if V8_FLAGS.trace_turbo_graph.to_value() {
            self.set_trace_turbo_graph();
        }
        if V8_FLAGS.trace_turbo_scheduled.to_value() {
            self.set_trace_turbo_scheduled();
        }
        if FlagValues::TRACE_TURBO_ALLOC.to_value() {
            self.set_trace_turbo_allocation();
        }
        if V8_FLAGS.trace_heap_broker.to_value() {
            self.set_trace_heap_broker();
        }
        if FlagValues::TURBOSHAFT_TRACE_REDUCTION.to_value() {
            self.set_turboshaft_trace_reduction();
        }
    }

    pub unsafe fn mark_cancelled(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.was_cancelled, true, MEMORY_ORDER_RELAXED);
    }
}

impl InlinedFunctionHolder {
    pub unsafe fn construct(
        &self,
        inlined_shared_info: Handle_2<SharedFunctionInfo>,
        inlined_bytecode: Handle_2<BytecodeArray>,
        pos: SourcePosition,
    ) {
        self.m().shared_info = inlined_shared_info;
        self.m().bytecode_array = inlined_bytecode;
        self.m().position = InliningPosition::new();
        self.m().position.position = pos;
        // initialized when generating the deoptimization literals
        self.m().position.inlined_function_id = DeoptimizationData::NOT_INLINED_INDEX;
    }
}
