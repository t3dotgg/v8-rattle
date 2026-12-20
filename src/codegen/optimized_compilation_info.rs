// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/optimized-compilation-info.cc, src/codegen/optimized-compilation-info.h

use crate::builtin_definitions::builtin;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_CanonicalHandlesMap, unique_ptr_PersistentHandles, unique_ptr_i8_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_InlinedFunctionHolder;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{BailoutReason, IsTerminalBailoutReasonForTurbofan, bailout_reason};
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfilerData;
use crate::src::execution::frames::{StackFrame, StackFrame_Type};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindIsOptimizedJSFunction, code_kind};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::utils::utils::{BytecodeOffset, PassesFilter};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

impl OptimizedCompilationInfo {
    /// Construct a compilation info for optimized compilation.
    pub unsafe fn internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__74ac4(
        this: *mut Self,
        zone: *mut Zone,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        closure: Handle<JSFunction>,
        code_kind: CodeKind,
        osr_offset: BytecodeOffset,
    ) {
        (*this).flags_ = 0;
        (*this).isolate_unsafe_ = isolate;
        (*this).code_kind_ = code_kind;
        (*this).builtin_ = builtin::NoBuiltinId;
        (*this).bytecode_array_ = Handle::<BytecodeArray>::new();
        (*this).shared_info_ = Handle::<SharedFunctionInfo>::new();
        (*this).closure_ = Handle::<JSFunction>::new();
        (*this).code_ = Handle::<Code>::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).osr_offset_ = osr_offset;
        (*this).zone_ = zone;
        (*this).node_observer_ = std::ptr::null_mut::<NodeObserver>();
        (*this).bailout_reason_ = bailout_reason::kNoReason;
        (*this).inlined_functions_ = vector_InlinedFunctionHolder::new();
        (*this).optimization_id_ = Isolate::NextOptimizationId(isolate);
        (*this).inlined_bytecode_size_ = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).debug_name_);
        (*this).trace_turbo_filename_ = unique_ptr_i8_array::__Cr_new_435_2f58f();
        (*this).tick_counter_ = TickCounter::new();
        (*this).was_cancelled_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).ph_ = unique_ptr_PersistentHandles::new_157();
        (*this).canonical_handles_ = unique_ptr_CanonicalHandlesMap::new_157();
        // TODO(dmercadier): get the BytecodeArray from a trusted place rather than
        // from the SharedFunctionInfo.
        (*this).bytecode_array_ = internal_handle_T_Isolate_ptr_72_3c72b::<BytecodeArray>(
            SharedFunctionInfo::GetBytecodeArray_Isolate(shared.internal_op_arrow_const_e867b().op_arrow(), isolate),
            isolate,
        );
        (*this).shared_info_ = shared;
        (*this).closure_ = closure;
        unique_ptr_CanonicalHandlesMap::op_assign_unique_ptr_CanonicalHandlesMap_ref(
            &raw mut (*this).canonical_handles_,
            &mut rt::scoped(make_unique_T_712::<internal_IdentityMap_77165<*mut usize>>(
                internal_IdentityMap_77165::<*mut usize>::internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::new_Zone_ptr(zone),
                ),
            ))
            .0,
        );
        // Collect source positions for optimized code when profiling or if debugger
        // is active, to be able to get more precise source positions at the price of
        // more memory consumption.
        if Isolate::NeedsDetailedOptimizedCodeLineInfo(isolate) {
            // We might not have source positions if collection fails (e.g. because we
            // run out of stack space).
            if BytecodeArray::HasSourcePositionTable((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow())
            {
                Self::set_source_positions(this);
            }
        }
        Self::SetTracingFlags(
            this,
            SharedFunctionInfo::PassesFilter(
                shared.internal_op_arrow_const_e867b().op_arrow(),
                (*v8_flags.p()).trace_turbo_filter.to_i8_ptr(),
            ),
        );
        Self::ConfigureFlags(this);
        if !Isolate::node_observer(isolate).is_null() {
            Self::SetNodeObserver(this, Isolate::node_observer(isolate));
        }
    }

    /// Construct a compilation info for stub compilation, Wasm, and testing.
    pub unsafe fn ctor(
        this: *mut Self,
        debug_name: basic_string_view<i8, char_traits_i8>,
        zone: *mut Zone,
        code_kind: CodeKind,
        builtin: Builtin,
    ) {
        (*this).flags_ = 0;
        (*this).isolate_unsafe_ = std::ptr::null_mut::<Isolate>();
        (*this).code_kind_ = code_kind;
        (*this).builtin_ = builtin;
        (*this).bytecode_array_ = Handle::<BytecodeArray>::new();
        (*this).shared_info_ = Handle::<SharedFunctionInfo>::new();
        (*this).closure_ = Handle::<JSFunction>::new();
        (*this).code_ = Handle::<Code>::new();
        (*this).profiler_data_ = std::ptr::null_mut::<BasicBlockProfilerData>();
        (*this).osr_offset_ = BytecodeOffset::None_();
        (*this).zone_ = zone;
        (*this).node_observer_ = std::ptr::null_mut::<NodeObserver>();
        (*this).bailout_reason_ = bailout_reason::kNoReason;
        (*this).inlined_functions_ = vector_InlinedFunctionHolder::new();
        (*this).optimization_id_ = Self::kNoOptimizationId;
        (*this).inlined_bytecode_size_ = 0;
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).debug_name_, debug_name, rt::zeroed!(allocator<i8>));
        (*this).trace_turbo_filename_ = unique_ptr_i8_array::__Cr_new_435_2f58f();
        (*this).tick_counter_ = TickCounter::new();
        (*this).was_cancelled_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).ph_ = unique_ptr_PersistentHandles::new_157();
        (*this).canonical_handles_ = unique_ptr_CanonicalHandlesMap::new_157();
        Self::SetTracingFlags(
            this,
            PassesFilter(
                debug_name,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    (*v8_flags.p()).trace_turbo_filter.value(),
                ),
            ),
        );
        Self::ConfigureFlags(this);
    }

    pub unsafe fn ConfigureFlags(this: *mut Self) {
        if (*v8_flags.p()).turbo_inline_js_wasm_calls.to_bool() {
            Self::set_inline_js_wasm_calls(this);
        }
        if FlagValues::cet_compatible.to_bool() {
            Self::set_shadow_stack_compliant_lazy_deopt(this);
        }
        match (*this).code_kind_ {
            code_kind::TURBOFAN_JS => {
                Self::set_called_with_code_start_register(this);
                Self::set_switch_jump_table(this);
                if (*v8_flags.p()).analyze_environment_liveness.to_bool() {
                    Self::set_analyze_environment_liveness(this);
                }
                if FlagValues::turbo_splitting.to_bool() {
                    Self::set_splitting(this);
                }
            }
            code_kind::BYTECODE_HANDLER => {
                Self::set_called_with_code_start_register(this);
                Self::set_switch_jump_table(this);
                if FlagValues::turbo_splitting.to_bool() {
                    Self::set_splitting(this);
                }
                if FlagValues::enable_allocation_folding.to_bool() {
                    Self::set_allocation_folding(this);
                }
            }
            code_kind::BUILTIN | code_kind::FOR_TESTING | code_kind::FOR_TESTING_JS => {
                if (*this).code_kind_ == code_kind::BUILTIN {
                    Self::set_switch_jump_table(this);
                }
                if FlagValues::turbo_splitting.to_bool() {
                    Self::set_splitting(this);
                }
                if FlagValues::enable_allocation_folding.to_bool() {
                    Self::set_allocation_folding(this);
                }
            }
            code_kind::WASM_FUNCTION | code_kind::WASM_TO_CAPI_FUNCTION => {
                Self::set_switch_jump_table(this);
            }
            code_kind::C_WASM_ENTRY
            | code_kind::JS_TO_WASM_FUNCTION
            | code_kind::WASM_TO_JS_FUNCTION
            | code_kind::WASM_STACK_ENTRY => {}
            code_kind::BASELINE | code_kind::MAGLEV | code_kind::INTERPRETED_FUNCTION | code_kind::REGEXP => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if Self::disable_future_optimization(this) && Self::has_shared_info(this) {
            SharedFunctionInfo::DisableOptimization(
                Self::shared_info(this).internal_op_arrow_const_e867b().op_arrow(),
                (*this).isolate_unsafe_,
                Self::bailout_reason(this),
            );
        }
        unique_ptr_CanonicalHandlesMap::__Cr_dtor_6edbe(&raw mut (*this).canonical_handles_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).trace_turbo_filename_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).debug_name_);
        vector_InlinedFunctionHolder::__Cr_dtor_6810b(&raw mut (*this).inlined_functions_);
    }

    pub unsafe fn ReopenAndCanonicalizeHandlesInNewScope(this: *mut Self, isolate: *mut Isolate) {
        if !(*this).shared_info_.base.is_null() {
            (*this).shared_info_ = Self::CanonicalHandle::<SharedFunctionInfo>(
                this,
                (*this).shared_info_.internal_op_deref_const_a21ff(),
                isolate,
            );
        }
        if !(*this).bytecode_array_.base.is_null() {
            (*this).bytecode_array_ = Self::CanonicalHandle::<BytecodeArray>(
                this,
                (*this).bytecode_array_.internal_op_deref_const_a21ff(),
                isolate,
            );
        }
        if !(*this).closure_.base.is_null() {
            (*this).closure_ =
                Self::CanonicalHandle::<JSFunction>(this, (*this).closure_.internal_op_deref_const_a21ff(), isolate);
        }
    }

    pub unsafe fn AbortOptimization(this: *mut Self, reason: BailoutReason) {
        if (*this).bailout_reason_ == bailout_reason::kNoReason {
            (*this).bailout_reason_ = reason;
        }
        if IsTerminalBailoutReasonForTurbofan(reason) {
            Self::set_disable_future_optimization(this);
        }
    }

    pub unsafe fn RetryOptimization(this: *mut Self, reason: BailoutReason) {
        if Self::disable_future_optimization(this) {
            return;
        }
        (*this).bailout_reason_ = reason;
    }

    pub unsafe fn GetDebugName(this: *const Self) -> unique_ptr_i8_array {
        if !Self::shared_info(this).base.is_null() {
            return SharedFunctionInfo::DebugNameCStr(
                Self::shared_info(this).internal_op_arrow_const_e867b().op_arrow(),
            );
        }
        let mut name_str = rt::room!(basic_string<i8>);
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).debug_name_) {
            <basic_string<i8>>::ctor_0(&raw mut name_str, c"unknown".as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut name_str, &raw const (*this).debug_name_);
        }
        let _name_str = rt::guard(&raw mut name_str);
        let mut name = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(
            <basic_string<i8>>::__Cr_length_const_f9999(&raw const name_str).wrapping_add(1),
            0,
        )) as *mut i8);
        let _name = rt::guard(&raw mut name);
        rt::memcpy(
            name.get() as *mut rt::c_void,
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const name_str) as *const rt::c_void,
            <basic_string<i8>>::__Cr_length_const_f9999(&raw const name_str).wrapping_add(1),
        );
        core::mem::forget(_name);
        name
    }

    pub unsafe fn GetOutputStackFrameType(this: *const Self) -> StackFrame_Type {
        match Self::code_kind(this) {
            code_kind::FOR_TESTING | code_kind::FOR_TESTING_JS | code_kind::BYTECODE_HANDLER | code_kind::BUILTIN => {
                return StackFrame::STUB;
            }
            code_kind::WASM_FUNCTION => return StackFrame::WASM,
            code_kind::WASM_TO_CAPI_FUNCTION => return StackFrame::WASM_EXIT,
            code_kind::JS_TO_WASM_FUNCTION => return StackFrame::JS_TO_WASM,
            code_kind::WASM_TO_JS_FUNCTION => return StackFrame::WASM_TO_JS,
            code_kind::C_WASM_ENTRY => return StackFrame::C_WASM_ENTRY,
            code_kind::WASM_STACK_ENTRY => return StackFrame::WASM_STACK_ENTRY,
            code_kind::REGEXP
            | code_kind::INTERPRETED_FUNCTION
            | code_kind::BASELINE
            | code_kind::MAGLEV
            | code_kind::TURBOFAN_JS => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // Code getters and setters.

    pub unsafe fn SetCode(this: *mut Self, code: Handle<Code>) { (*this).code_ = code; }

    pub unsafe fn has_context(this: *const Self) -> bool { !Self::closure(this).base.is_null() }

    pub unsafe fn context(this: *const Self) -> internal_Tagged_c3d49<Context> {
        JSFunction::context(Self::closure(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_native_context(this: *const Self) -> bool {
        !Self::closure(this).base.is_null()
            && !JSFunction::native_context(Self::closure(this).internal_op_arrow_const_e867b().op_arrow())
                .base
                .is_null()
    }

    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext> {
        JSFunction::native_context(Self::closure(this).internal_op_arrow_const_e867b().op_arrow())
    }

    pub unsafe fn has_global_object(this: *const Self) -> bool { Self::has_native_context(this) }

    pub unsafe fn global_object(this: *const Self) -> internal_Tagged_c3d49<JSGlobalObject> {
        NativeContext::global_object(Self::native_context(this).op_arrow())
    }

    /// Returns the inlining id for source position tracking.
    pub unsafe fn AddInlinedFunction(
        this: *mut Self,
        inlined_function: Handle<SharedFunctionInfo>,
        inlined_bytecode: Handle<BytecodeArray>,
        pos: SourcePosition,
    ) -> i32 {
        let id = vector_InlinedFunctionHolder::size(&raw const (*this).inlined_functions_) as i32;
        {
            rt::local!(t_1, OptimizedCompilationInfo_InlinedFunctionHolder);
            OptimizedCompilationInfo_InlinedFunctionHolder::ctor(t_1, inlined_function, inlined_bytecode, pos);
            vector_InlinedFunctionHolder::__Cr_push_back_T_6da8b(&raw mut (*this).inlined_functions_, t_1);
        }
        id
    }

    pub unsafe fn SetTracingFlags(this: *mut Self, passes_filter: bool) {
        if !passes_filter {
            return;
        }
        if (*v8_flags.p()).trace_turbo.to_bool() {
            Self::set_trace_turbo_json(this);
        }
        if (*v8_flags.p()).trace_turbo_graph.to_bool() {
            Self::set_trace_turbo_graph(this);
        }
        if (*v8_flags.p()).trace_turbo_scheduled.to_bool() {
            Self::set_trace_turbo_scheduled(this);
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            Self::set_trace_turbo_allocation(this);
        }
        if (*v8_flags.p()).trace_heap_broker.to_bool() {
            Self::set_trace_heap_broker(this);
        }
        if FlagValues::turboshaft_trace_reduction.to_bool() {
            Self::set_turboshaft_trace_reduction(this);
        }
    }

    pub unsafe fn mark_cancelled(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).was_cancelled_.base, true, memory_order_relaxed);
    }
}

impl OptimizedCompilationInfo_InlinedFunctionHolder {
    pub unsafe fn ctor(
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
        (*this).position.inlined_function_id = DeoptimizationData::kNotInlinedIndex;
    }
}

/// OptimizedCompilationInfo encapsulates the information needed to compile
/// optimized code for a given function, and the results of the optimized
/// compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationInfo {
    /// Compilation flags.
    pub flags_: u32,
    /// Take care when accessing this on any background thread.
    pub isolate_unsafe_: *mut Isolate,
    pub code_kind_: CodeKind,
    pub builtin_: Builtin,
    /// We retain a reference the bytecode array specifically to ensure it doesn't
    /// get flushed while we are optimizing the code.
    pub bytecode_array_: Handle<BytecodeArray>,
    pub shared_info_: Handle<SharedFunctionInfo>,
    pub closure_: Handle<JSFunction>,
    /// The compiled code.
    pub code_: Handle<Code>,
    /// Basic block profiling support.
    pub profiler_data_: *mut BasicBlockProfilerData,
    /// Entry point when compiling for OSR, {BytecodeOffset::None} otherwise.
    pub osr_offset_: BytecodeOffset,
    /// The zone from which the compilation pipeline working on this
    /// OptimizedCompilationInfo allocates.
    pub zone_: *mut Zone,
    pub node_observer_: *mut NodeObserver,
    pub bailout_reason_: BailoutReason,
    pub inlined_functions_: vector_InlinedFunctionHolder,
    pub optimization_id_: i32,
    pub inlined_bytecode_size_: u32,
    pub debug_name_: basic_string<i8>,
    pub trace_turbo_filename_: unique_ptr_i8_array,
    pub tick_counter_: TickCounter,
    pub was_cancelled_: __Cr_atomic_d82f7<bool>,
    /// 1) PersistentHandles created via PersistentHandlesScope inside of
    ///    CompilationHandleScope
    /// 2) Owned by OptimizedCompilationInfo
    /// 3) Owned by the broker's LocalHeap when entering the LocalHeapScope.
    /// 4) Back to OptimizedCompilationInfo when exiting the LocalHeapScope.
    ///
    /// In normal execution it gets destroyed when PipelineData gets destroyed.
    /// There is a special case in GenerateCodeForTesting where the JSHeapBroker
    /// will not be retired in that same method. In this case, we need to re-attach
    /// the PersistentHandles container to the JSHeapBroker.
    pub ph_: unique_ptr_PersistentHandles,
    /// Canonical handles follow the same path as described by the persistent
    /// handles above. The only difference is that is created in the
    /// CanonicalHandleScope(i.e step 1) is different).
    pub canonical_handles_: unique_ptr_CanonicalHandlesMap,
}

impl rt::Destroy for OptimizedCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizedCompilationInfo) { OptimizedCompilationInfo::dtor(this) }
}

pub type OptimizedCompilationInfo_Flag = u32;
impl OptimizedCompilationInfo {
    pub const kFunctionContextSpecializing: OptimizedCompilationInfo_Flag = 1 << 0;
    pub const kInlining: OptimizedCompilationInfo_Flag = 1 << 1;
    pub const kDisableFutureOptimization: OptimizedCompilationInfo_Flag = 1 << 2;
    pub const kSplitting: OptimizedCompilationInfo_Flag = 1 << 3;
    pub const kSourcePositions: OptimizedCompilationInfo_Flag = 1 << 4;
    pub const kBailoutOnUninitialized: OptimizedCompilationInfo_Flag = 1 << 5;
    pub const kLoopPeeling: OptimizedCompilationInfo_Flag = 1 << 6;
    pub const kSwitchJumpTable: OptimizedCompilationInfo_Flag = 1 << 7;
    pub const kCalledWithCodeStartRegister: OptimizedCompilationInfo_Flag = 1 << 8;
    pub const kAllocationFolding: OptimizedCompilationInfo_Flag = 1 << 9;
    pub const kAnalyzeEnvironmentLiveness: OptimizedCompilationInfo_Flag = 1 << 10;
    pub const kTraceTurboJson: OptimizedCompilationInfo_Flag = 1 << 11;
    pub const kTraceTurboGraph: OptimizedCompilationInfo_Flag = 1 << 12;
    pub const kTraceTurboScheduled: OptimizedCompilationInfo_Flag = 1 << 13;
    pub const kTraceTurboAllocation: OptimizedCompilationInfo_Flag = 1 << 14;
    pub const kTraceHeapBroker: OptimizedCompilationInfo_Flag = 1 << 15;
    pub const kDiscardResultForTesting: OptimizedCompilationInfo_Flag = 1 << 16;
    pub const kInlineJSWasmCalls: OptimizedCompilationInfo_Flag = 1 << 17;
    pub const kTurboshaftTraceReduction: OptimizedCompilationInfo_Flag = 1 << 18;
    pub const kCouldNotInlineAllCandidates: OptimizedCompilationInfo_Flag = 1 << 19;
    pub const kShadowStackCompliantLazyDeopt: OptimizedCompilationInfo_Flag = 1 << 20;

    #[inline]
    pub unsafe fn allocation_folding(this: *const Self) -> bool { Self::GetFlag(this, Self::kAllocationFolding) }

    #[inline]
    pub unsafe fn analyze_environment_liveness(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kAnalyzeEnvironmentLiveness)
    }

    #[inline]
    pub unsafe fn bailout_on_uninitialized(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kBailoutOnUninitialized)
    }

    #[inline]
    pub unsafe fn called_with_code_start_register(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kCalledWithCodeStartRegister)
    }

    #[inline]
    pub unsafe fn could_not_inline_all_candidates(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kCouldNotInlineAllCandidates)
    }

    #[inline]
    pub unsafe fn disable_future_optimization(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kDisableFutureOptimization)
    }

    #[inline]
    pub unsafe fn discard_result_for_testing(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kDiscardResultForTesting)
    }

    #[inline]
    pub unsafe fn function_context_specializing(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kFunctionContextSpecializing)
    }

    #[inline]
    pub unsafe fn inline_js_wasm_calls(this: *const Self) -> bool { Self::GetFlag(this, Self::kInlineJSWasmCalls) }

    #[inline]
    pub unsafe fn inlining(this: *const Self) -> bool { Self::GetFlag(this, Self::kInlining) }

    #[inline]
    pub unsafe fn loop_peeling(this: *const Self) -> bool { Self::GetFlag(this, Self::kLoopPeeling) }

    #[inline]
    pub unsafe fn shadow_stack_compliant_lazy_deopt(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kShadowStackCompliantLazyDeopt)
    }

    #[inline]
    pub unsafe fn source_positions(this: *const Self) -> bool { Self::GetFlag(this, Self::kSourcePositions) }

    #[inline]
    pub unsafe fn splitting(this: *const Self) -> bool { Self::GetFlag(this, Self::kSplitting) }

    #[inline]
    pub unsafe fn switch_jump_table(this: *const Self) -> bool { Self::GetFlag(this, Self::kSwitchJumpTable) }

    #[inline]
    pub unsafe fn trace_heap_broker(this: *const Self) -> bool { Self::GetFlag(this, Self::kTraceHeapBroker) }

    #[inline]
    pub unsafe fn trace_turbo_graph(this: *const Self) -> bool { Self::GetFlag(this, Self::kTraceTurboGraph) }

    #[inline]
    pub unsafe fn trace_turbo_json(this: *const Self) -> bool { Self::GetFlag(this, Self::kTraceTurboJson) }

    #[inline]
    pub unsafe fn trace_turbo_scheduled(this: *const Self) -> bool { Self::GetFlag(this, Self::kTraceTurboScheduled) }

    #[inline]
    pub unsafe fn turboshaft_trace_reduction(this: *const Self) -> bool {
        Self::GetFlag(this, Self::kTurboshaftTraceReduction)
    }

    #[inline]
    pub unsafe fn set_allocation_folding(this: *mut Self) { Self::SetFlag(this, Self::kAllocationFolding); }

    #[inline]
    pub unsafe fn set_analyze_environment_liveness(this: *mut Self) {
        Self::SetFlag(this, Self::kAnalyzeEnvironmentLiveness);
    }

    #[inline]
    pub unsafe fn set_bailout_on_uninitialized(this: *mut Self) { Self::SetFlag(this, Self::kBailoutOnUninitialized); }

    #[inline]
    pub unsafe fn set_called_with_code_start_register(this: *mut Self) {
        Self::SetFlag(this, Self::kCalledWithCodeStartRegister);
    }

    #[inline]
    pub unsafe fn set_could_not_inline_all_candidates(this: *mut Self) {
        Self::SetFlag(this, Self::kCouldNotInlineAllCandidates);
    }

    #[inline]
    pub unsafe fn set_disable_future_optimization(this: *mut Self) {
        Self::SetFlag(this, Self::kDisableFutureOptimization);
    }

    #[inline]
    pub unsafe fn set_discard_result_for_testing(this: *mut Self) {
        Self::SetFlag(this, Self::kDiscardResultForTesting);
    }

    #[inline]
    pub unsafe fn set_function_context_specializing(this: *mut Self) {
        Self::SetFlag(this, Self::kFunctionContextSpecializing);
    }

    #[inline]
    pub unsafe fn set_inline_js_wasm_calls(this: *mut Self) { Self::SetFlag(this, Self::kInlineJSWasmCalls); }

    #[inline]
    pub unsafe fn set_inlining(this: *mut Self) { Self::SetFlag(this, Self::kInlining); }

    #[inline]
    pub unsafe fn set_loop_peeling(this: *mut Self) { Self::SetFlag(this, Self::kLoopPeeling); }

    #[inline]
    pub unsafe fn set_shadow_stack_compliant_lazy_deopt(this: *mut Self) {
        Self::SetFlag(this, Self::kShadowStackCompliantLazyDeopt);
    }

    #[inline]
    pub unsafe fn set_source_positions(this: *mut Self) { Self::SetFlag(this, Self::kSourcePositions); }

    #[inline]
    pub unsafe fn set_splitting(this: *mut Self) { Self::SetFlag(this, Self::kSplitting); }

    #[inline]
    pub unsafe fn set_switch_jump_table(this: *mut Self) { Self::SetFlag(this, Self::kSwitchJumpTable); }

    #[inline]
    pub unsafe fn set_trace_heap_broker(this: *mut Self) { Self::SetFlag(this, Self::kTraceHeapBroker); }

    #[inline]
    pub unsafe fn set_trace_turbo_allocation(this: *mut Self) { Self::SetFlag(this, Self::kTraceTurboAllocation); }

    #[inline]
    pub unsafe fn set_trace_turbo_graph(this: *mut Self) { Self::SetFlag(this, Self::kTraceTurboGraph); }

    #[inline]
    pub unsafe fn set_trace_turbo_json(this: *mut Self) { Self::SetFlag(this, Self::kTraceTurboJson); }

    #[inline]
    pub unsafe fn set_trace_turbo_scheduled(this: *mut Self) { Self::SetFlag(this, Self::kTraceTurboScheduled); }

    #[inline]
    pub unsafe fn set_turboshaft_trace_reduction(this: *mut Self) {
        Self::SetFlag(this, Self::kTurboshaftTraceReduction);
    }

    /// For testing.
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
        this: *mut Self,
        zone: *mut Zone,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
        closure: Handle<JSFunction>,
        code_kind: CodeKind,
    ) {
        Self::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__74ac4(
            this,
            zone,
            isolate,
            shared,
            closure,
            code_kind,
            BytecodeOffset::None_(),
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn reset_zone(this: *mut Self) { (*this).zone_ = std::ptr::null_mut::<Zone>(); }

    #[inline]
    pub unsafe fn is_osr(this: *const Self) -> bool { !(*this).osr_offset_.IsNone() }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_info_ }

    #[inline]
    pub unsafe fn has_shared_info(this: *const Self) -> bool { !Self::shared_info(this).base.is_null() }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> Handle<BytecodeArray> { (*this).bytecode_array_ }

    #[inline]
    pub unsafe fn has_bytecode_array(this: *const Self) -> bool { !(*this).bytecode_array_.base.is_null() }

    #[inline]
    pub unsafe fn closure(this: *const Self) -> Handle<JSFunction> { (*this).closure_ }

    #[inline]
    pub unsafe fn code(this: *const Self) -> Handle<Code> { (*this).code_ }

    #[inline]
    pub unsafe fn code_kind(this: *const Self) -> CodeKind { (*this).code_kind_ }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin { (*this).builtin_ }

    #[inline]
    pub unsafe fn set_builtin(this: *mut Self, builtin: Builtin) { (*this).builtin_ = builtin; }

    #[inline]
    pub unsafe fn osr_offset(this: *const Self) -> BytecodeOffset { (*this).osr_offset_ }

    #[inline]
    pub unsafe fn SetNodeObserver(this: *mut Self, observer: *mut NodeObserver) { (*this).node_observer_ = observer; }

    #[inline]
    pub unsafe fn node_observer(this: *const Self) -> *mut NodeObserver { (*this).node_observer_ }

    /// Accessors for the different compilation modes.
    #[inline]
    pub unsafe fn IsOptimizing(this: *const Self) -> bool { CodeKindIsOptimizedJSFunction(Self::code_kind(this)) }

    #[inline]
    pub unsafe fn IsWasm(this: *const Self) -> bool { Self::code_kind(this) == code_kind::WASM_FUNCTION }

    #[inline]
    pub unsafe fn IsWasmBuiltin(this: *const Self) -> bool {
        Self::code_kind(this) == code_kind::WASM_TO_JS_FUNCTION
            || Self::code_kind(this) == code_kind::WASM_TO_CAPI_FUNCTION
            || Self::code_kind(this) == code_kind::JS_TO_WASM_FUNCTION
            || Self::code_kind(this) == code_kind::WASM_STACK_ENTRY
            || (Self::code_kind(this) == code_kind::BUILTIN
                && (Self::builtin(this) == builtin::JSToWasmWrapper
                    || Self::builtin(this) == builtin::JSToWasmHandleReturns
                    || Self::builtin(this) == builtin::WasmToJsWrapperCSA
                    || BuiltinLookup::IsWasmBuiltinId(Self::builtin(this))))
    }

    #[inline]
    pub unsafe fn set_persistent_handles(this: *mut Self, mut persistent_handles: unique_ptr_PersistentHandles) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*this).ph_,
            &raw mut persistent_handles,
        );
    }

    #[inline]
    pub unsafe fn CanonicalHandle<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<T>,
        isolate: *mut Isolate,
    ) -> Handle<T> {
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry = Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(object, isolate).base.location();
        }
        Handle::<T>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> BailoutReason { (*this).bailout_reason_ }

    #[inline]
    pub unsafe fn optimization_id(this: *const Self) -> i32 { (*this).optimization_id_ }

    #[inline]
    pub unsafe fn inlined_bytecode_size(this: *const Self) -> u32 { (*this).inlined_bytecode_size_ }

    #[inline]
    pub unsafe fn set_inlined_bytecode_size(this: *mut Self, size: u32) { (*this).inlined_bytecode_size_ = size; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedCompilationInfo_InlinedFunctionHolder {
    pub shared_info: Handle<SharedFunctionInfo>,
    /// Explicit to prevent flushing.
    pub bytecode_array: Handle<BytecodeArray>,
    pub position: InliningPosition,
}

impl OptimizedCompilationInfo_InlinedFunctionHolder {
    #[inline]
    pub unsafe fn RegisterInlinedFunctionId(this: *mut Self, inlined_function_id: usize) {
        (*this).position.inlined_function_id = inlined_function_id as i32;
    }
}

impl OptimizedCompilationInfo {
    #[inline]
    pub unsafe fn inlined_functions(this: *mut Self) -> *mut vector_InlinedFunctionHolder {
        &raw mut (*this).inlined_functions_
    }

    #[inline]
    pub unsafe fn trace_turbo_filename(this: *const Self) -> *const i8 { (*this).trace_turbo_filename_.get() }

    #[inline]
    pub unsafe fn set_trace_turbo_filename(this: *mut Self, mut filename: unique_ptr_i8_array) {
        let _filename = rt::guard(&raw mut filename);
        unique_ptr_i8_array::__Cr_op_assign_T_2ad63(&raw mut (*this).trace_turbo_filename_, &raw mut filename);
    }

    #[inline]
    pub unsafe fn set_debug_name(this: *mut Self, name: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).debug_name_, name);
    }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).debug_name_ }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { &raw mut (*this).tick_counter_ }

    #[inline]
    pub unsafe fn was_cancelled(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).was_cancelled_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn profiler_data(this: *const Self) -> *mut BasicBlockProfilerData { (*this).profiler_data_ }

    #[inline]
    pub unsafe fn set_profiler_data(this: *mut Self, profiler_data: *mut BasicBlockProfilerData) {
        (*this).profiler_data_ = profiler_data;
    }

    #[inline]
    pub unsafe fn DetachPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        unique_ptr_PersistentHandles::new(&raw mut (*this).ph_)
    }

    #[inline]
    pub unsafe fn DetachCanonicalHandles(this: *mut Self) -> unique_ptr_CanonicalHandlesMap {
        unique_ptr_CanonicalHandlesMap::new(&raw mut (*this).canonical_handles_)
    }

    #[inline]
    pub unsafe fn SetFlag(this: *mut Self, flag: OptimizedCompilationInfo_Flag) { (*this).flags_ |= flag; }

    #[inline]
    pub unsafe fn GetFlag(this: *const Self, flag: OptimizedCompilationInfo_Flag) -> bool {
        ((*this).flags_ & flag) != 0
    }

    /// Storing the raw pointer to the CanonicalHandlesMap is generally not safe.
    /// Use DetachCanonicalHandles() to transfer ownership instead.
    /// We explicitly allow the JSHeapBroker to store the raw pointer as it is
    /// guaranteed that the OptimizedCompilationInfo's lifetime exceeds the
    /// lifetime of the broker.
    #[inline]
    pub unsafe fn canonical_handles(this: *mut Self) -> *mut internal_IdentityMap_77165<*mut usize> {
        (*this).canonical_handles_.get()
    }

    pub const kNoOptimizationId: i32 = -1;
}
