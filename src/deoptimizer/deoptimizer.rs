// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimizer.cc, src/deoptimizer/deoptimizer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::deque::deque;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalDestructBaseTrue, OptionalFnFunction_4, optional};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::stack::stack;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapFunctionTypeFeedback, UnorderedMapU32U32, eq};
use crate::lib::utility::PairWasmCode;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::{
    check, check_3, check_eq, check_eq_2, check_eq_4, check_ge, check_ge_2, check_ge_4, check_gt, check_gt_2,
    check_gt_3, check_le_2, check_le_3, check_lt_3, check_null, check_with_msg, cmp_eq_impl_i32_lhs, fatal,
    unimplemented, unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, read_unaligned_value};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::PerformHeapLimitCheck;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineType, is_any_tagged};
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointEntry, MaglevSafepointTable};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase};
use crate::src::codegen::safepoint_table::SafepointTable;
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
    JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, RETURN_REGISTER0,
    RETURN_REGISTER1, ROOT_REGISTER, Register, argument_padding_slots, register_name,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, BlockingBehavior, CachedTieringDecision, ConcurrencyMode, DeoptimizeKind, FP_ON_STACK_SIZE,
    GarbageCollectionReason, HeapObjectReferenceType, LAST_DEOPTIMIZE_KIND, MAX_UINT32, NO_DEOPTIMIZATION_ID,
    NO_SOURCE_POSITION, PC_ON_STACK_SIZE, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE,
    js_parameter_count, kJSArgcReceiverSlots,
};
use crate::src::common::simd128::Simd128;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    cmp_eq_impl_deoptimize_kind, cmp_eq_impl_translated_frame_iterator, cmp_eq_impl_translated_frame_kind,
    cmp_eq_impl_translated_value_kind, cmp_eq_impl_value_kind, cmp_eq_impl_wasm_code_kind, cmp_ge_impl_u32_2,
};
use crate::src::copies::lib::memory::make_unique_safepoint_scope;
use crate::src::copies::lib::optional::eq_v_code_kind;
use crate::src::debug::debug::Debug;
use crate::src::deoptimizer::deoptimize_reason::{
    DeoptimizeReason, LazyDeoptimizeReason, deoptimize_reason_to_string,
    deoptimize_reason_to_string_lazy_deoptimize_reason, is_deoptimization_without_code_invalidation,
};
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::frame_description::{FrameDescription, RegisterValues};
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::deoptimizer::translated_state::{
    DeoptimizationLiteralProvider, TranslatedFrame, TranslatedFrameIterator, TranslatedFrameKind, TranslatedState,
    TranslatedValue, TranslatedValueKind,
};
use crate::src::deoptimizer::x64::deoptimizer_x64::{
    ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT, EAGER_DEOPT_EXIT_SIZE, LAZY_DEOPT_EXIT_SIZE,
};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::frame_constants::{
    BuiltinContinuationFrameConstants, CommonFrameConstants, StandardFrameConstants, TypedFrameConstants,
};
use crate::src::execution::frames::{
    BuiltinContinuationFrameInfo, BuiltinContinuationMode, ConstructStubFrameInfo, FastConstructStubFrameInfo,
    JavaScriptFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameType, UnoptimizedFrameInfo,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::safepoint::{SafepointKind, SafepointScope};
use crate::src::heap::spaces::ObjectIterator;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter};
use crate::src::logging::log::{TimerEventDeoptimizeCode, TimerEventScope};
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::tagged_impl;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize};
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslationIterator, DeoptimizationLiteral,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::ProtectedFixedArray;
use crate::src::objects::heap_object::{HeapObject, is_feedback_vector, is_js_function_heap_object};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsInstructionStream, Object, short_print};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{BytecodeOffset, print_f, print_f_io_file};
use crate::src::wasm::baseline::liftoff_assembler::print_liftoff_var_state;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::baseline::liftoff_varstate::{LiftoffVarState, LiftoffVarStateLocation};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::signature_hashing::{AddParamAt, AddReturnAt, iterate_signature_impl};
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_code_manager::{
    NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeKind, WasmCodeManager, WasmCodeRefScope,
};
use crate::src::wasm::wasm_debug::DebugSideTable;
use crate::src::wasm::wasm_deopt_data::{LiftoffFrameDescriptionForDeopt, WasmDeoptView};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::FP_RETURN_REGISTERS;
use crate::src::wasm::wasm_module::{FunctionTypeFeedback, WasmFunction, WasmModule, declared_function_index};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_tier::ForDebugging;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer {
    pub isolate: *mut Isolate,
    pub function: Tagged<JSFunction>,
    pub compiled_code: Tagged<Code>,
    pub compiled_optimized_wasm_code: *mut WasmCode,
    pub deopt_exit_index: u32,
    pub bytecode_offset_in_outermost_frame: BytecodeOffset,
    pub deopt_kind: DeoptimizeKind,
    pub from: usize,
    pub fp_to_sp_delta: i32,
    pub deoptimizing_throw: bool,
    pub catch_handler_data: i32,
    pub catch_handler_pc_offset: i32,
    pub restart_frame_index: i32,
    /// Input frame description.
    pub input: *mut FrameDescription,
    /// Number of output frames.
    pub output_count: i32,
    /// Array of output frame descriptions.
    pub output: *mut *mut FrameDescription,
    /// Caller frame details computed from input frame.
    pub caller_frame_top: isize,
    pub caller_fp: isize,
    pub caller_pc: isize,
    pub caller_constant_pool: isize,
    /// The argument count of the bottom most frame.
    pub actual_argument_count: i32,
    /// Key for lookup of previously materialized objects.
    pub stack_fp: isize,
    pub deopt_info: DeoptimizerDeoptInfo,
    pub code_validity: CodeValidity,
    pub translated_state: TranslatedState,
    pub values_to_materialize: vector<ValueToMaterialize, allocator<ValueToMaterialize>>,
    pub feedback_vector_to_materialize: vector<ValueToMaterialize, allocator<ValueToMaterialize>>,
    /// Use a DisallowSandboxAccess scope for most of the deoptimizer to prevent
    /// the deoptimizer from accessing untrusted data in the sandbox. This way, we
    /// get some level of assurance that actions taken by the deoptimizer cannot
    /// be influenced by untrusted in-sandbox data but purely rely on trusted data.
    pub disallow_sandbox_access: optional<DisallowSandboxAccess>,
    /// Note: This is intentionally not a unique_ptr s.t. the Deoptimizer
    /// satisfies is_standard_layout, needed for offsetof().
    pub trace_scope: *mut CodeTracerScope,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeValidity {
    Unknown,
    Invalidated,
    InvalidatedOsr,
    Unaffected,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizerDeoptInfo {
    pub position: SourcePosition,
    pub deopt_id: i32,
    pub deopt_reason: DeoptimizeReason,
}

impl DeoptimizerDeoptInfo {
    pub const UNINITILIZED_DEOPT_ID: i32 = i32::MIN;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueToMaterialize {
    pub output_slot_address: usize,
    pub value: TranslatedFrameIterator,
}

impl DeoptimizerDeoptInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            position: SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED),
            deopt_id: Self::UNINITILIZED_DEOPT_ID,
            deopt_reason: DeoptimizeReason::OutOfBounds,
        }
    }
}

impl Deoptimizer {
    #[inline]
    pub unsafe fn get_deopt_info(this: *mut Self) -> DeoptimizerDeoptInfo {
        if (*this).deopt_info.deopt_id == DeoptimizerDeoptInfo::UNINITILIZED_DEOPT_ID {
            (*this).deopt_info = Self::compute_deopt_info((*this).compiled_code, (*this).from);
        }
        (*this).deopt_info
    }

    #[inline]
    pub unsafe fn deopt_kind(this: *const Self) -> DeoptimizeKind { (*this).deopt_kind }

    #[inline]
    pub unsafe fn code_validity(this: *const Self) -> CodeValidity { (*this).code_validity }

    #[inline]
    pub unsafe fn output_count(this: *const Self) -> i32 { (*this).output_count }

    /// Where the deopt exit occurred *in the outermost frame*, i.e in the
    /// function we generated OSR'd code for. If the deopt occurred in an inlined
    /// function, this would point at the corresponding outermost Call bytecode.
    #[inline]
    pub unsafe fn bytecode_offset_in_outermost_frame(this: *const Self) -> BytecodeOffset {
        (*this).bytecode_offset_in_outermost_frame
    }

    pub unsafe fn make_plain(p0: usize, p1: u8, p2: usize, p3: i32, p4: *mut Isolate) -> *mut Self {
        Self::make(p0, DeoptimizeKind::from_raw(p1), p2, p3, p4)
    }

    /// InstructionStream generation support.
    #[inline]
    pub unsafe fn input_offset() -> i32 { offset_of!(Self, input) as i32 }

    #[inline]
    pub unsafe fn output_count_offset() -> i32 { offset_of!(Self, output_count) as i32 }

    #[inline]
    pub unsafe fn output_offset() -> i32 { offset_of!(Self, output) as i32 }

    #[inline]
    pub unsafe fn caller_frame_top_offset() -> i32 { offset_of!(Self, caller_frame_top) as i32 }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    pub const MAX_NUMBER_OF_ENTRIES: i32 = 16384;

    /// This marker is passed to Deoptimizer::New as {deopt_exit_index} on
    /// platforms that have fixed deopt sizes. The actual deoptimization id is then
    /// calculated from the return address.
    pub const FIXED_EXIT_SIZE_MARKER: u32 = MAX_UINT32;

    /// Tracing.
    #[inline]
    pub unsafe fn tracing_enabled(this: *const Self) -> bool { !(*this).trace_scope.is_null() }

    #[inline]
    pub unsafe fn verbose_tracing_enabled(this: *const Self) -> bool {
        V8_FLAGS.trace_deopt_verbose.to_bool() && Self::tracing_enabled(this)
    }

    #[inline]
    pub unsafe fn trace_scope(this: *const Self) -> *mut CodeTracerScope { (*this).trace_scope }

    #[inline]
    pub unsafe fn verbose_trace_scope(this: *const Self) -> *mut CodeTracerScope {
        if V8_FLAGS.trace_deopt_verbose.to_bool() {
            Self::trace_scope(this)
        } else {
            std::ptr::null_mut::<CodeTracerScope>()
        }
    }

    #[inline]
    pub unsafe fn is_restart_frame(this: *const Self) -> bool { (*this).restart_frame_index >= 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizableCodeIterator {
    pub isolate: *mut Isolate,
    pub safepoint_scope: unique_ptr<SafepointScope, default_delete<SafepointScope>>,
    pub object_iterator: unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub state: DeoptimizableCodeIteratorEnum,
}

impl DeoptimizableCodeIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ObjectIterator, default_delete<ObjectIterator>>::destroy::<(), (), ()>(
            &raw mut (*this).object_iterator,
        );
        unique_ptr::<SafepointScope, default_delete<SafepointScope>>::destroy_2::<()>(&raw mut (*this).safepoint_scope);
    }
}

pub type DeoptimizableCodeIteratorEnum = u32;
impl DeoptimizableCodeIterator {
    pub const ITERATING_CODE_SPACE: DeoptimizableCodeIteratorEnum = 0;
    pub const ITERATING_CODE_LO_SPACE: DeoptimizableCodeIteratorEnum = 1;
    pub const DONE: DeoptimizableCodeIteratorEnum = 2;
}

impl rt::Destroy for DeoptimizableCodeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizableCodeIterator) { DeoptimizableCodeIterator::destroy(this) }
}

impl DeoptimizableCodeIterator {
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate,
            safepoint_scope: make_unique_safepoint_scope(
                isolate,
                if Isolate::is_shared_space_isolate(isolate) { SafepointKind::Global } else { SafepointKind::Isolate },
            ),
            object_iterator: PagedSpaceBase::get_object_iterator(
                Heap::code_space(Isolate::heap_mut(isolate)) as *mut PagedSpaceBase,
                Isolate::heap_mut(isolate),
            ),
            state: Self::ITERATING_CODE_SPACE,
        }
    }

    pub unsafe fn next(this: *mut Self) -> Tagged<Code> {
        loop {
            let object = ObjectIterator::next((*this).object_iterator.arrow());
            if object.is_null() {
                // No objects left in the current iterator, try to move to the next space
                // based on the state.
                let on = (*this).state;
                match on {
                    Self::ITERATING_CODE_SPACE => {
                        unique_ptr::<ObjectIterator, default_delete<ObjectIterator>>::assign_move::<(), (), ()>(
                            &raw mut (*this).object_iterator,
                            &mut rt::scoped(LargeObjectSpace::get_object_iterator(
                                Heap::code_lo_space(Isolate::heap_mut((*this).isolate)) as *mut LargeObjectSpace,
                                Isolate::heap_mut((*this).isolate),
                            ))
                            .0,
                        );
                        (*this).state = Self::ITERATING_CODE_LO_SPACE;
                        continue;
                    }
                    Self::ITERATING_CODE_LO_SPACE | Self::DONE => {
                        if on == Self::ITERATING_CODE_LO_SPACE {
                            // No other spaces to iterate, so clean up and we're done. Keep the
                            // object iterator so that it keeps returning null on Next(), to avoid
                            // needing to branch on state before the while loop, but drop the
                            // safepoint scope since we no longer need to stop the heap from
                            // moving.
                            unique_ptr::<SafepointScope, default_delete<SafepointScope>>::reset::<()>(
                                &raw mut (*this).safepoint_scope,
                                std::ptr::null_mut::<SafepointScope>(),
                            );
                            (*this).state = Self::DONE;
                        }
                        return <Tagged<Code>>::new();
                    }
                    _ => {}
                }
            }
            let istream =
                sbx_cast::<TrustedObject, InstructionStream, CastTraitsInstructionStream>(trusted_cast::<
                    TaggedHeapObject,
                    Tagged<TrustedObject>,
                    TrustedObject,
                    HeapObject,
                >(object));
            let mut code = <Tagged<Code>>::new();
            if !InstructionStream::try_get_code(istream.arrow(), &raw mut code, ACQUIRE_LOAD) {
                continue;
            }
            if !code_kind_can_deoptimize(Code::kind(code.arrow())) {
                continue;
            }
            return code;
        }
    }
}

/// {FrameWriter} offers a stack writer abstraction for writing
/// FrameDescriptions. The main service the class provides is managing
/// {top_offset}, i.e. the offset of the next slot to write to.
///
/// Note: Not in an anonymous namespace due to the friend class declaration
/// in Deoptimizer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameWriter {
    pub deoptimizer: *mut Deoptimizer,
    pub frame: *mut FrameDescription,
    pub trace_scope: *mut CodeTracerScope,
    pub top_offset: u32,
}

impl FrameWriter {
    #[inline]
    pub unsafe fn new(
        deoptimizer: *mut Deoptimizer,
        frame: *mut FrameDescription,
        trace_scope: *mut CodeTracerScope,
    ) -> Self {
        Self { deoptimizer, frame, trace_scope, top_offset: FrameDescription::get_frame_size(frame) }
    }

    #[inline]
    pub unsafe fn push_raw_value(this: *mut Self, value: isize, debug_hint: *const i8) {
        Self::push_value(this, value);
        if !(*this).trace_scope.is_null() {
            Self::debug_print_output_value(this, value, debug_hint);
        }
    }

    #[inline]
    pub unsafe fn push_raw_object(this: *mut Self, obj: TaggedObject, debug_hint: *const i8) {
        let value = obj.base.ptr() as isize;
        Self::push_value(this, value);
        if !(*this).trace_scope.is_null() {
            Self::debug_print_output_object(this, obj, (*this).top_offset, debug_hint);
        }
    }

    /// There is no check against the allowed addresses for bottommost frames, as
    /// the caller's pc could be anything. The caller's pc pushed here should never
    /// be re-signed.
    #[inline]
    pub unsafe fn push_bottommost_caller_pc(this: *mut Self, pc: isize) {
        (*this).top_offset = (*this).top_offset.wrapping_sub(PC_ON_STACK_SIZE as u32);
        FrameDescription::set_frame_slot((*this).frame, (*this).top_offset, pc);
        Self::debug_print_output_pc(this, pc, c"bottommost caller's pc\n".as_ptr());
    }

    #[inline]
    pub unsafe fn push_approved_caller_pc(this: *mut Self, pc: isize) {
        (*this).top_offset = (*this).top_offset.wrapping_sub(PC_ON_STACK_SIZE as u32);
        FrameDescription::set_caller_pc((*this).frame, (*this).top_offset, pc);
        Self::debug_print_output_pc(this, pc, c"caller's pc\n".as_ptr());
    }

    #[inline]
    pub unsafe fn push_caller_fp(this: *mut Self, fp: isize) {
        (*this).top_offset = (*this).top_offset.wrapping_sub(FP_ON_STACK_SIZE as u32);
        FrameDescription::set_caller_fp((*this).frame, (*this).top_offset, fp);
        Self::debug_print_output_value(this, fp, c"caller's fp\n".as_ptr());
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push_translated_value(
        this: *mut Self,
        iterator: *const TranslatedFrameIterator,
        debug_hint: *const i8,
    ) -> TaggedObject {
        let _cmp = cmp_ge_impl_u32_2((*this).top_offset, SYSTEM_POINTER_SIZE);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= kSystemPointerSize");
        (*this).top_offset = (*this).top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        Self::write_translated_value_at(this, (*this).top_offset, iterator, debug_hint)
    }

    #[inline]
    pub unsafe fn push_translated_context(this: *mut Self, iterator: *const TranslatedFrameIterator) {
        let obj = Self::push_translated_value(this, iterator, c"context".as_ptr());
        // The context slot of a StandardFrame shares its offset with the frame
        // type marker of a TypedFrame, so it must never contain a Smi marker.
        sbxcheck!(is_heap_object(obj), c"IsHeapObject(obj)");
    }

    #[inline]
    pub unsafe fn push_feedback_vector_for_materialization(this: *mut Self, iterator: *const TranslatedFrameIterator) {
        // Push a marker temporarily.
        Self::push_raw_object(
            this,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Deoptimizer::isolate((*this).deoptimizer))
                    .arguments_marker()
                    .base
                    .base
                    .base,
            ),
            c"feedback vector".as_ptr(),
        );
        Deoptimizer::queue_feedback_vector_for_materialization(
            (*this).deoptimizer,
            Self::output_address(this, (*this).top_offset),
            iterator,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push_stack_js_arguments(
        this: *mut Self,
        iterator: *mut TranslatedFrameIterator,
        parameters_count: i32,
    ) {
        // Walk values forward (receiver first, argN last) and write each into its
        // destination slot. The layout matches a reverse-push: receiver lands at
        // the lowest offset and argN at the highest. This avoids buffering
        // iterators in a temporary vector.
        let _cmp = cmp_ge_impl_u32_2((*this).top_offset, parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE));
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= parameters_count * kSystemPointerSize");
        let final_top_offset =
            (*this).top_offset.wrapping_sub(parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
        let mut i: i32 = 0;
        while i < parameters_count {
            let slot_offset = final_top_offset.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
            Self::write_translated_value_at(this, slot_offset, iterator, c"stack parameter".as_ptr());
            i += 1;
            TranslatedFrameIterator::inc(iterator);
        }
        (*this).top_offset = final_top_offset;
    }

    #[inline]
    pub unsafe fn top_offset(this: *const Self) -> u32 { (*this).top_offset }

    #[inline]
    pub unsafe fn frame(this: *mut Self) -> *mut FrameDescription { (*this).frame }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn push_value(this: *mut Self, value: isize) {
        let _cmp = cmp_ge_impl_u32_2((*this).top_offset, 0);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= 0");
        (*this).top_offset = (*this).top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        FrameDescription::set_frame_slot((*this).frame, (*this).top_offset, value);
    }

    #[inline]
    pub unsafe fn output_address(this: *mut Self, output_offset: u32) -> usize {
        let output_address = (FrameDescription::get_top((*this).frame) as usize).wrapping_add(output_offset as usize);
        output_address
    }

    #[inline]
    pub unsafe fn write_translated_value_at(
        this: *mut Self,
        offset: u32,
        iterator: *const TranslatedFrameIterator,
        debug_hint: *const i8,
    ) -> TaggedObject {
        let obj = TranslatedValue::get_raw_value((*iterator).arrow());
        FrameDescription::set_frame_slot((*this).frame, offset, obj.base.ptr() as isize);
        if !(*this).trace_scope.is_null() {
            Self::debug_print_output_object(this, obj, offset, debug_hint);
            print_f_io_file(
                CodeTracerScope::file((*this).trace_scope),
                c" (input #%d)\n".as_ptr(),
                rt::va!((*iterator).input_index()),
            );
        }
        Deoptimizer::queue_value_for_materialization(
            (*this).deoptimizer,
            Self::output_address(this, offset),
            obj,
            iterator,
        );
        obj
    }

    #[inline]
    pub unsafe fn debug_print_output_value(this: *mut Self, value: isize, debug_hint: *const i8) {
        if !(*this).trace_scope.is_null() {
            print_f_io_file(
                CodeTracerScope::file((*this).trace_scope),
                c"    0x%012lx: [top + %3d] <- 0x%012lx ;  %s".as_ptr(),
                rt::va!(Self::output_address(this, (*this).top_offset), (*this).top_offset, value, debug_hint),
            );
        }
    }

    #[inline]
    pub unsafe fn debug_print_output_pc(this: *mut Self, value: isize, debug_hint: *const i8) {
        Self::debug_print_output_value(this, value, debug_hint);
    }

    #[inline]
    pub unsafe fn debug_print_output_object(
        this: *mut Self,
        obj: TaggedObject,
        output_offset: u32,
        debug_hint: *const i8,
    ) {
        if !(*this).trace_scope.is_null() {
            print_f_io_file(
                CodeTracerScope::file((*this).trace_scope),
                c"    0x%012lx: [top + %3d] <- ".as_ptr(),
                rt::va!(Self::output_address(this, output_offset), output_offset),
            );
            if is_smi_object(obj) {
                print_f_io_file(
                    CodeTracerScope::file((*this).trace_scope),
                    c"0x%012lx <Smi %d>".as_ptr(),
                    rt::va!(obj.base.ptr(), cast::<TaggedObject, TaggedSmi, Smi, Object>(obj).value()),
                );
            } else {
                short_print(obj, CodeTracerScope::file((*this).trace_scope));
            }
            print_f_io_file(CodeTracerScope::file((*this).trace_scope), c" ;  %s".as_ptr(), rt::va!(debug_hint));
        }
    }
}

impl Deoptimizer {
    /// We rely on this function not causing a GC. It is called from generated code
    /// without having a real stack frame in place.
    pub unsafe fn make(
        raw_function: usize,
        kind: DeoptimizeKind,
        from: usize,
        fp_to_sp_delta: i32,
        isolate: *mut Isolate,
    ) -> *mut Self {
        // This is zero for wasm.
        let function: Tagged<JSFunction> = if raw_function != 0 {
            cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(TaggedObject::with_o(raw_function))
        } else {
            <Tagged<JSFunction>>::new()
        };
        let deoptimizer = Malloced::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(deoptimizer, isolate, function, kind, from, fp_to_sp_delta);
        Isolate::set_current_deoptimizer(isolate, deoptimizer);
        deoptimizer
    }

    pub unsafe fn grab(isolate: *mut Isolate) -> *mut Self {
        let result = Isolate::get_and_clear_current_deoptimizer(isolate);
        Self::delete_frame_descriptions(result);
        result
    }

    /// Delete and deregister the deoptimizer from the current isolate. Returns the
    /// count of output (liftoff) frames that were constructed by the deoptimizer.
    pub unsafe fn delete_for_wasm(isolate: *mut Isolate) -> usize {
        // The deoptimizer disallows garbage collections.
        let deoptimizer = Self::grab(isolate);
        let output_count = Self::output_count(deoptimizer);
        if !deoptimizer.is_null() {
            Self::destroy(deoptimizer);
            Malloced::operator_delete(deoptimizer as *mut rt::c_void);
        }
        // Now garbage collections are allowed again.
        output_count as usize
    }

    /// The returned object with information on the optimized frame needs to be
    /// freed before another one can be generated.
    pub unsafe fn debugger_inspectable_frame(
        frame: *mut JavaScriptFrame,
        jsframe_index: i32,
        isolate: *mut Isolate,
    ) -> *mut DeoptimizedFrameInfo {
        check!(StackFrame::is_optimized_js(frame as *const StackFrame), c"frame->is_optimized_js()");
        rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
        TranslatedState::prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let mut frame_it = TranslatedState::end(translated_values);
        let mut counter = jsframe_index;
        let mut it = TranslatedState::begin(translated_values);
        while it != TranslatedState::end(translated_values) {
            if TranslatedFrame::is_java_script_frame(TranslatedFrame::kind(it)) {
                if counter == 0 {
                    frame_it = it;
                    break;
                }
                counter = counter.wrapping_sub(1);
            }
            it = it.add(1);
        }
        check!(frame_it != TranslatedState::end(translated_values), c"frame_it != translated_values.end()");
        // We only include JavaScriptBuiltinContinuation frames above to get the
        // counting right.
        let _cmp = cmp_eq_impl_translated_frame_kind(
            TranslatedFrame::kind(frame_it),
            TranslatedFrameKind::UnoptimizedFunction,
        );
        rt::check!(_cmp, v8_fatal, c"frame_it->kind() == TranslatedFrame::kUnoptimizedFunction");
        let info = Malloced::operator_new(size_of::<DeoptimizedFrameInfo>()) as *mut DeoptimizedFrameInfo;
        DeoptimizedFrameInfo::construct(info, translated_values, frame_it, isolate);
        info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivationsFinder {
    pub base: ThreadVisitor,
}

impl ActivationsFinder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadVisitor::destroy(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn new(topmost_optimized_code: Tagged<GcSafeCode>, safe_to_deopt_topmost_optimized_code: bool) -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.base.vptr = rt::table!(ACTIVATIONS_FINDER_VTABLE);
        this
    }

    /// Find the frames with activations of codes marked for deoptimization, search
    /// for the trampoline to the deoptimizer call respective to each code, and use
    /// it to replace the current pc on the stack.
    #[inline]
    pub unsafe fn visit_thread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        {
            rt::local!(it = StackFrameIterator::construct_with_t(isolate, top));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                if StackFrame::is_optimized_js(StackFrameIterator::frame(it)) {
                    let code = StackFrame::gc_safe_lookup_code(StackFrameIterator::frame(it));
                    if code_kind_can_deoptimize(GcSafeCode::kind(code.arrow()))
                        && GcSafeCode::marked_for_deoptimization(code.arrow())
                    {
                        // Obtain the trampoline to the deoptimizer call.
                        let trampoline_pc: i32 = if GcSafeCode::is_maglevved(code.arrow()) {
                            let safepoint = MaglevSafepointTable::find_entry_isolate(
                                isolate,
                                code,
                                StackFrame::pc(StackFrameIterator::frame(it)),
                            );
                            safepoint.base.trampoline_pc()
                        } else {
                            let pc = StackFrame::maybe_unauthenticated_pc(StackFrameIterator::frame(it));
                            rt::object!(table = SafepointTable::construct_with_isolate_gc_safe_code(isolate, pc, code));
                            let safepoint = SafepointTable::find_entry_no_stack_slots(table, pc);
                            (*safepoint).base.trampoline_pc()
                        };
                        // TODO(saelo): currently we have to use full pointer comparison as
                        // builtin Code is still inside the sandbox while runtime-generated
                        // Code is in trusted space.
                        const { assert!(SafepointEntryBase::NO_TRAMPOLINE_PC == -1) };
                        check_ge!(trampoline_pc, 0, c"trampoline_pc >= 0");
                        let new_pc = GcSafeCode::instruction_start(code.arrow()).wrapping_add(trampoline_pc as usize);
                        if StackFrame::in_fast_c_call(StackFrameIterator::frame(it)) {
                            // Fast C calls call directly to C++, so there may not be a return
                            // address on the stack. Instead we patch the code after the call.
                            // For C calls the caller has to pop parameters off the stack. This
                            // has to happen before deoptimization. Therefore we add the offset
                            // here that is needed for popping the arguments.
                            let pc = *StackFrame::pc_address(StackFrameIterator::frame(it));
                            Deoptimizer::patch_to_jump(pc, new_pc);
                        } else if FlagValues::CET_COMPATIBLE.to_bool() {
                            let pc = *StackFrame::pc_address(StackFrameIterator::frame(it));
                            Deoptimizer::patch_to_jump(pc, new_pc);
                        } else {
                            // Replace the current pc on the stack with the trampoline.
                            // TODO(v8:10026): avoid replacing a signed pointer.
                            let pc_addr = StackFrame::pc_address(StackFrameIterator::frame(it));
                            PointerAuthentication::replace_pc(pc_addr, new_pc, SYSTEM_POINTER_SIZE);
                        }
                    }
                }
                StackFrameIterator::advance(it);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivationsFinderVtable {
    pub visit_thread: unsafe fn(*mut ActivationsFinder, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut ActivationsFinder),
    pub delete: unsafe fn(*mut ActivationsFinder),
}

pub static ACTIVATIONS_FINDER_VTABLE: rt::Const<(rt::VTable<ActivationsFinderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActivationsFinderVtable {
            visit_thread: ActivationsFinder::visit_thread,
            destroy: ActivationsFinder::destroy,
            delete: |p0| unsafe {
                ActivationsFinder::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Deoptimizer {
    /// Deoptimizes all optimized code that has been previously marked
    /// (via code->set_marked_for_deoptimization) and unlinks all functions that
    /// refer to that code.
    /// Replace pc on the stack for codes marked for deoptimization.
    pub unsafe fn deoptimize_marked_code(isolate: *mut Isolate) {
        let topmost_optimized_code = <Tagged<GcSafeCode>>::new();
        let safe_to_deopt_topmost_optimized_code = false;
        let mut visitor = ActivationsFinder::new(topmost_optimized_code, safe_to_deopt_topmost_optimized_code);
        // Iterate over the stack of this thread.
        ActivationsFinder::visit_thread(&raw mut visitor, isolate, Isolate::thread_local_top_mut(isolate));
        // In addition to iterate over the stack of this thread, we also
        // need to consider all the other threads as they may also use
        // the code currently beings deoptimized.
        ThreadManager::iterate_archived_threads(
            Isolate::thread_manager(isolate),
            &raw mut visitor as *mut ThreadVisitor,
        );
    }

    pub unsafe fn deoptimize_all(isolate: *mut Isolate) {
        rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
        Self::trace_deopt_all(isolate);
        Isolate::abort_concurrent_optimization(isolate, BlockingBehavior::Block);
        // Mark all code, then deoptimize.
        {
            rt::scoped!(DeoptimizableCodeIterator, it = DeoptimizableCodeIterator::new(isolate));
            let mut code = DeoptimizableCodeIterator::next(&raw mut it);
            while !code.base.is_null() {
                Code::set_marked_for_deoptimization_isolate(code.arrow(), isolate, LazyDeoptimizeReason::Debugger);
                code = DeoptimizableCodeIterator::next(&raw mut it);
            }
        }
        Self::deoptimize_marked_code(isolate);
    }

    /// Deoptimize the function now. Its current optimized code will never be run
    /// again and any activations of the optimized code will get deoptimized when
    /// execution returns. If {code} is specified then the given code is targeted
    /// instead of the function code (e.g. OSR code not installed on function).
    pub unsafe fn deoptimize_function(function: Tagged<JSFunction>, reason: LazyDeoptimizeReason, code: Tagged<Code>) {
        let isolate = Isolate::Current();
        rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
        JSFunction::reset_if_code_flushed(
            function.arrow(),
            isolate,
            &mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0,
        );
        if code_kind_can_deoptimize(Code::kind(code.arrow())) {
            // Mark the code for deoptimization and unlink any functions that also
            // refer to that code. The code cannot be shared across native contexts,
            // so we only need to search one.
            Code::set_marked_for_deoptimization_isolate(code.arrow(), isolate, reason);
            Self::deoptimize_marked_code(isolate);
        }
    }

    /// Deoptimizes all optimized code that implements the given function (whether
    /// directly or inlined).
    pub unsafe fn deoptimize_all_optimized_code_with_function(
        isolate: *mut Isolate,
        function: DirectHandle<SharedFunctionInfo>,
    ) {
        rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
        // Wait for ongoing compilation jobs to complete and finalize them. If we
        // aborted ongoing jobs, we would risk aborting unrelated jobs, and if we're
        // e.g. stepping a lot, this could lead to abort loops.
        if Isolate::concurrent_recompilation_enabled(isolate) {
            OptimizingCompileDispatcher::wait_until_compilation_jobs_done(Isolate::optimizing_compile_dispatcher(
                isolate,
            ));
            OptimizingCompileDispatcher::install_optimized_functions(Isolate::optimizing_compile_dispatcher(isolate));
            if MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
                MaglevConcurrentDispatcher::await_compile_jobs(Isolate::maglev_concurrent_dispatcher(isolate));
                MaglevConcurrentDispatcher::finalize_finished_jobs(Isolate::maglev_concurrent_dispatcher(isolate));
            }
        }
        // Mark all code that inlines this function, then deoptimize.
        let mut any_marked = false;
        {
            rt::scoped!(DeoptimizableCodeIterator, it = DeoptimizableCodeIterator::new(isolate));
            let mut code = DeoptimizableCodeIterator::next(&raw mut it);
            while !code.base.is_null() {
                if Code::inlines(code.arrow(), function.deref()) {
                    Code::set_marked_for_deoptimization_isolate(code.arrow(), isolate, LazyDeoptimizeReason::Debugger);
                    any_marked = true;
                }
                code = DeoptimizableCodeIterator::next(&raw mut it);
            }
        }
        if any_marked {
            Self::deoptimize_marked_code(isolate);
        }
    }

    /// Check the given address against a list of allowed addresses, to prevent a
    /// potential attacker from using the frame creation process in the
    /// deoptimizer, in particular the signing process, to gain control over the
    /// program.
    /// This function makes a crash if the address is not valid. If it's valid,
    /// it returns the given address.
    pub unsafe fn ensure_valid_return_address(isolate: *mut Isolate, address: usize) -> usize {
        // TODO(42201233): We should make sure everything here we use for validation
        // (builtins array, code object, and offset values) are not writable.
        let builtins = Isolate::builtins(isolate);
        let heap = Isolate::heap_mut(isolate);
        if Code::instruction_start(Builtins::code(builtins, builtin::InterpreterEnterAtBytecode).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::InterpreterEnterAtNextBytecode).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToCodeStubBuiltinWithResult).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToCodeStubBuiltin).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToJavaScriptBuiltinWithResult).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToJavaScriptBuiltin).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::RestartFrameTrampoline).arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::JSConstructStubGeneric).arrow())
            .wrapping_add(Heap::construct_stub_create_deopt_pc_offset(heap).value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(
            Builtins::code(builtins, builtin::InterpreterPushArgsThenFastConstructFunction).arrow(),
        )
        .wrapping_add(Heap::construct_stub_invoke_deopt_pc_offset(heap).value() as usize)
        .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        // NotifyDeoptimized is used for continuation.
        if Code::instruction_start(Builtins::code(builtins, builtin::NotifyDeoptimized).arrow()) == address {
            return address;
        }
        if V8_FLAGS.wasm_growable_stacks.to_bool()
            && Builtins::EntryOf(builtin::WasmReturnFromSegment, isolate) == address
        {
            return address;
        }
        if V8_FLAGS.wasm_deopt.to_bool()
            && !WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, address).is_null()
        {
            // TODO(42204618): This does not check for the PC being a valid "deopt
            // point" but could be any arbitrary address inside a wasm code object
            // (including pointing into the middle of an instruction).
            return address;
        }
        check_with_msg!(false, c"Not allowed return address");
        rt::unreachable()
    }

    pub unsafe fn compute_output_frames(deoptimizer: *mut Self) { Self::do_compute_output_frames(deoptimizer); }

    pub unsafe fn message_for(kind: DeoptimizeKind) -> *const i8 {
        match kind {
            DeoptimizeKind::Eager => c"deopt-eager".as_ptr(),
            DeoptimizeKind::LazyAfterFastCall => c"deopt-lazy-after-fastcall".as_ptr(),
            DeoptimizeKind::Lazy => c"deopt-lazy".as_ptr(),
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        kind: DeoptimizeKind,
        from: usize,
        fp_to_sp_delta: i32,
    ) {
        (*this).isolate = isolate;
        (*this).function = function;
        (*this).compiled_code = <Tagged<Code>>::new();
        (*this).compiled_optimized_wasm_code = std::ptr::null_mut::<WasmCode>();
        (*this).deopt_exit_index = Self::FIXED_EXIT_SIZE_MARKER;
        (*this).bytecode_offset_in_outermost_frame = BytecodeOffset::none();
        (*this).deopt_kind = kind;
        (*this).from = from;
        (*this).fp_to_sp_delta = fp_to_sp_delta;
        (*this).deoptimizing_throw = false;
        (*this).catch_handler_data = -1;
        (*this).catch_handler_pc_offset = -1;
        (*this).restart_frame_index = -1;
        (*this).input = std::ptr::null_mut::<FrameDescription>();
        (*this).output_count = 0;
        (*this).output = std::ptr::null_mut::<*mut FrameDescription>();
        (*this).caller_frame_top = 0;
        (*this).caller_fp = 0;
        (*this).caller_pc = 0;
        (*this).caller_constant_pool = 0;
        (*this).actual_argument_count = 0;
        (*this).stack_fp = 0;
        (*this).deopt_info = DeoptimizerDeoptInfo::new();
        (*this).code_validity = CodeValidity::Unknown;
        TranslatedState::construct(&raw mut (*this).translated_state);
        (*this).values_to_materialize = vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::new();
        (*this).feedback_vector_to_materialize = vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::new();
        (*this).disallow_sandbox_access = optional::<DisallowSandboxAccess>::new();
        (*this).trace_scope = if V8_FLAGS.trace_deopt.to_bool() {
            rt::new_at(
                rt::operator_new(size_of::<CodeTracerScope>()) as *mut CodeTracerScope,
                CodeTracerScope::new(Isolate::get_code_tracer(isolate)),
            )
        } else {
            std::ptr::null_mut::<CodeTracerScope>()
        };
        if Isolate::deoptimizer_lazy_throw(isolate) {
            let _cmp = cmp_eq_impl_deoptimize_kind(kind, DeoptimizeKind::Lazy);
            rt::check!(_cmp, v8_fatal, c"kind == DeoptimizeKind::kLazy");
            Isolate::set_deoptimizer_lazy_throw(isolate, false);
            (*this).deoptimizing_throw = true;
        }
        if Debug::is_restart_frame_scheduled(Isolate::debug(isolate)) {
            check!((*this).deoptimizing_throw, c"deoptimizing_throw_");
            (*this).restart_frame_index = Debug::restart_inline_frame_index(Isolate::debug(isolate));
            check_ge!((*this).restart_frame_index, 0, c"restart_frame_index_ >= 0");
            Debug::clear_restart_frame(Isolate::debug(isolate));
        }
        // From now on we should not be accessing any in-sandbox data as all deopt
        // data is trusted and so stored outside the heap.
        if !Self::tracing_enabled(this) {
            // When tracing is enabled, we will print a lot of in-sandbox objects. To
            // avoid needing many AllowSandboxAccess scopes for those, we disable
            // no-sandbox-access enforcement when tracing is enabled.
            optional::<DisallowSandboxAccess>::emplace_i8(
                &raw mut (*this).disallow_sandbox_access,
                rt::literal(b"No sandbox access during deopt\0"),
            );
        }
        if V8_FLAGS.wasm_deopt.to_bool() && function.base.is_null() {
            let code = WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, from);
            (*this).compiled_optimized_wasm_code = code;
            let _cmp = cmp_eq_impl_wasm_code_kind(WasmCode::kind(code), WasmCodeKind::WasmFunction);
            rt::check!(_cmp, v8_fatal, c"code->kind() == wasm::WasmCode::kWasmFunction");
            let deopt_view = WasmDeoptView::new(WasmCode::deopt_data(code));
            let deopt_data = WasmDeoptView::get_deopt_data(&raw const deopt_view);
            check_ge_4!(from, (*deopt_data).deopt_exit_start_offset, c"from >= deopt_data.deopt_exit_start_offset");
            let deopt_exit_offset = from.wrapping_sub(WasmCode::instruction_start(code));
            // All eager deopt exits are calls "at the end" of the code to the builtin
            // generated by DeoptimizationEntry_Eager. These calls have a fixed
            // size kEagerDeoptExitsSize and the deopt data contains the offset of the
            // first such call to the beginning of the code, so we can map any PC of
            // such call to a unique index for this deopt point.
            (*this).deopt_exit_index = rt::div(
                deopt_exit_offset
                    .wrapping_sub((*deopt_data).deopt_exit_start_offset as usize)
                    .wrapping_sub(*EAGER_DEOPT_EXIT_SIZE.p() as usize) as u32,
                *EAGER_DEOPT_EXIT_SIZE.p() as u32,
            );
            // Note: The parameter stack slots are not really part of the frame.
            // However, the deoptimizer needs access to the incoming parameter values
            // and therefore they need to be included in the FrameDescription. Between
            // the parameters and the actual frame there are 2 pointers (the caller's pc
            // and saved stack pointer) that therefore also need to be included. Both
            // pointers as well as the incoming parameter stack slots are going to be
            // copied into the outgoing FrameDescription which will "push" them back
            // onto the stack. (This is consistent with how JS handles this.)
            let sig = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
                WasmCode::index(code) as usize,
            ))
            .sig;
            let mut parameter_stack_slots: i32 = 0;
            let mut return_stack_slots: i32 = 0;
            Self::get_wasm_stack_slots_counts(this, sig, &raw mut parameter_stack_slots, &raw mut return_stack_slots);
            let input_frame_size = fp_to_sp_delta
                .wrapping_add(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE))
                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP)
                as u32;
            (*this).input = FrameDescription::create(input_frame_size, parameter_stack_slots, (*this).isolate);
            return;
        }
        (*this).compiled_code = Heap::find_code_for_inner_pointer(Isolate::heap_mut((*this).isolate), from);
        check!(
            code_kind_can_deoptimize(Code::kind((*this).compiled_code.arrow())),
            c"CodeKindCanDeoptimize(compiled_code_->kind())"
        );
        {
            // Logging the deopt event prints the name and source position of the
            // deoptimizing function, which are read from the in-sandbox
            // SharedFunctionInfo and Script. This only affects the log output and
            // cannot influence the deoptimization itself.
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            Logger::code_deopt_event(
                Isolate::logger((*this).isolate),
                direct_handle_tagged::<Tagged<Code>, Code>((*this).compiled_code, (*this).isolate),
                kind,
                (*this).from,
                (*this).fp_to_sp_delta,
            );
        }
        let size = Self::compute_input_frame_size(this);
        let parameter_count = Code::parameter_count((*this).compiled_code.arrow()) as i32;
        (*this).input = FrameDescription::create(size, parameter_count, (*this).isolate);
        // Calculate the deopt exit index from return address.
        let deopt_data = Code::deoptimization_data((*this).compiled_code.arrow());
        let deopt_start = Code::instruction_start((*this).compiled_code.arrow())
            .wrapping_add(DeoptimizationData::deopt_exit_start(deopt_data.arrow()).value() as usize);
        let eager_deopt_count = DeoptimizationData::eager_deopt_count(deopt_data.arrow()).value();
        let lazy_deopt_start =
            deopt_start.wrapping_add(eager_deopt_count.wrapping_mul(*EAGER_DEOPT_EXIT_SIZE.p()) as usize);
        // The deoptimization exits are sorted so that lazy deopt exits appear after
        // eager deopts.
        const {
            assert!(
                DeoptimizeKind::Lazy as i32 == LAST_DEOPTIMIZE_KIND as i32,
                "lazy deopts are expected to be emitted last"
            )
        };
        // from is the value of the link register after the call to the
        // deoptimizer, so for the last eager deopt, from points to the first
        // lazy deopt, so we use <=
        if (*this).from <= lazy_deopt_start {
            let offset =
                (*this).from.wrapping_sub(*EAGER_DEOPT_EXIT_SIZE.p() as usize).wrapping_sub(deopt_start) as i32;
            (*this).deopt_exit_index = rt::div(offset, *EAGER_DEOPT_EXIT_SIZE.p()) as u32;
        } else {
            let offset =
                (*this).from.wrapping_sub(*LAZY_DEOPT_EXIT_SIZE.p() as usize).wrapping_sub(lazy_deopt_start) as i32;
            (*this).deopt_exit_index =
                eager_deopt_count.wrapping_add(rt::div(offset, *LAZY_DEOPT_EXIT_SIZE.p())) as u32;
        }
    }

    pub unsafe fn function(this: *const Self) -> DirectHandle<JSFunction> {
        DirectHandle::with_object((*this).function, Self::isolate(this))
    }

    pub unsafe fn compiled_code(this: *const Self) -> DirectHandle<Code> {
        DirectHandle::with_object((*this).compiled_code, Self::isolate(this))
    }

    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).trace_scope.is_null() {
            CodeTracerScope::destroy((*this).trace_scope);
            rt::operator_delete((*this).trace_scope as *mut rt::c_void);
        }
        vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::destroy(
            &raw mut (*this).feedback_vector_to_materialize,
        );
        vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::destroy(&raw mut (*this).values_to_materialize);
        TranslatedState::destroy(&raw mut (*this).translated_state);
    }

    pub unsafe fn delete_frame_descriptions(this: *mut Self) {
        if !(*this).input.is_null() {
            FrameDescription::operator_delete((*this).input as *mut rt::c_void);
        }
        let mut i: i32 = 0;
        while i < (*this).output_count {
            if *(*this).output.offset(i as isize) != (*this).input {
                let p = *(*this).output.offset(i as isize);
                if !p.is_null() {
                    FrameDescription::operator_delete(p as *mut rt::c_void);
                }
            }
            i += 1;
        }
        if !(*this).output.is_null() {
            rt::operator_delete_array((*this).output as *mut rt::c_void);
        }
        (*this).input = std::ptr::null_mut::<FrameDescription>();
        (*this).output = std::ptr::null_mut::<*mut FrameDescription>();
        OptionalDestructBaseTrue::<DisallowSandboxAccess>::reset(
            &raw mut (*this).disallow_sandbox_access.base.base.base.base.base.base,
        );
    }

    pub unsafe fn get_deoptimization_entry(kind: DeoptimizeKind) -> Builtin {
        match kind {
            DeoptimizeKind::Eager => builtin::DeoptimizationEntry_Eager,
            DeoptimizeKind::LazyAfterFastCall => builtin::DeoptimizationEntry_LazyAfterFastCall,
            DeoptimizeKind::Lazy => builtin::DeoptimizationEntry_Lazy,
        }
    }
}

pub unsafe fn lookup_catch_handler(
    isolate: *mut Isolate,
    translated_frame: *mut TranslatedFrame,
    data_out: *mut i32,
) -> i32 {
    match TranslatedFrame::kind(translated_frame) {
        TranslatedFrameKind::UnoptimizedFunction => {
            let bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame).to_int();
            rt::local!(
                table =
                    HandlerTable::construct_from_bytecode_array(TranslatedFrame::raw_bytecode_array(translated_frame))
            );
            let handler_index = HandlerTable::lookup_handler_index_for_range(table, bytecode_offset);
            if handler_index == HandlerTable::NO_HANDLER_FOUND {
                return handler_index;
            }
            let index = handler_index as u32;
            *data_out = HandlerTable::get_range_data(table, index);
            HandlerTable::mark_handler_used(table, index);
            return HandlerTable::get_range_handler(table, index);
        }
        TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => return 0,
        _ => {}
    }
    -1
}

pub unsafe fn code_validity_to_string(code_validity: CodeValidity) -> *const i8 {
    match code_validity {
        CodeValidity::Unaffected => c"unaffected".as_ptr(),
        CodeValidity::Invalidated => c"invalidated".as_ptr(),
        CodeValidity::InvalidatedOsr => c"invalidated-osr".as_ptr(),
        CodeValidity::Unknown => c"unknown".as_ptr(),
    }
}

impl Deoptimizer {
    pub unsafe fn trace_deopt_begin(this: *mut Self, optimization_id: i32, bytecode_offset: BytecodeOffset) {
        let file = CodeTracerScope::file(Self::trace_scope(this));
        print_f_io_file(
            file,
            c"[bailout (kind: %s, reason: %s): begin. deoptimizing ".as_ptr(),
            rt::va!(
                Self::message_for((*this).deopt_kind),
                deoptimize_reason_to_string(Self::get_deopt_info(this).deopt_reason)
            ),
        );
        if is_js_function_heap_object((*this).function.base) {
            tagged_impl::short_print::<{ HeapObjectReferenceType::STRONG as i32 }>((*this).function.base.base, file);
            print_f_io_file(file, c", ".as_ptr(), rt::va!());
        }
        tagged_impl::short_print::<{ HeapObjectReferenceType::STRONG as i32 }>((*this).compiled_code.base.base, file);
        // DEBUG
        // DEBUG
        print_f_io_file(
            file,
            c", opt id %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, caller SP 0x%012lx, pc 0x%012lx]\n"
                .as_ptr(),
            rt::va!(
                optimization_id,
                bytecode_offset.to_int(),
                (*this).deopt_exit_index,
                (*this).fp_to_sp_delta,
                (*this).caller_frame_top,
                (*this).from
            ),
        );
        if Self::verbose_tracing_enabled(this) && !matches!((*this).deopt_kind, DeoptimizeKind::Lazy) {
            print_f_io_file(file, c"            ;;; deoptimize at ".as_ptr(), rt::va!());
            rt::object!(outstr = OFStream::construct(file));
            SourcePosition::print_code(
                &Self::get_deopt_info(this).position,
                outstr as *mut ostream,
                (*this).compiled_code,
            );
            print_f_io_file(file, c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn trace_deopt_end(this: *mut Self, deopt_duration: f64) {
        print_f_io_file(CodeTracerScope::file(Self::trace_scope(this)), c"[bailout end. ".as_ptr(), rt::va!());
        if !matches!((*this).code_validity, CodeValidity::Unknown) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"code_invalidation: %s, ".as_ptr(),
                rt::va!(code_validity_to_string(Self::code_validity(this))),
            );
        }
        print_f_io_file(
            CodeTracerScope::file(Self::trace_scope(this)),
            c"took %0.3f ms]\n".as_ptr(),
            rt::va!(deopt_duration),
        );
    }

    /// Tracing.
    pub unsafe fn trace_mark_for_deoptimization(
        isolate: *mut Isolate,
        code: Tagged<Code>,
        reason: LazyDeoptimizeReason,
    ) {
        // `DiscardBaselineCodeVisitor` can discard baseline code for debug purpose,
        // and it may use `MarkForDeoptimization` for interpreting the new stack
        // frame as an interpreter frame, but it does not have deoptimization data.
        if matches!(Code::kind(code.arrow()), CodeKind::BASELINE) {
            return;
        }
        if !V8_FLAGS.trace_deopt.to_bool() && !V8_FLAGS.log_deopt.to_bool() {
            return;
        }
        let deopt_data = Code::deoptimization_data(code.arrow());
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        if V8_FLAGS.trace_deopt.to_bool() {
            print_f_io_file(CodeTracerScope::file(&raw const scope), c"[marking dependent code ".as_ptr(), rt::va!());
            tagged_impl::short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
                code.base.base,
                CodeTracerScope::file(&raw const scope),
            );
            print_f_io_file(CodeTracerScope::file(&raw const scope), c" (".as_ptr(), rt::va!());
            tagged_impl::short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
                DeoptimizationData::get_shared_function_info(deopt_data.arrow()).base.base,
                CodeTracerScope::file(&raw const scope),
            );
            print_f(
                c") (opt id %d) for deoptimization, reason: %s]\n".as_ptr(),
                rt::va!(
                    DeoptimizationData::optimization_id(deopt_data.arrow()).value(),
                    deoptimize_reason_to_string_lazy_deoptimize_reason(reason)
                ),
            );
        }
        if !V8_FLAGS.log_deopt.to_bool() {
            return;
        }
        Logger::code_dependency_change_event(
            Isolate::logger(isolate),
            code,
            DeoptimizationData::get_shared_function_info(deopt_data.arrow()),
            deoptimize_reason_to_string_lazy_deoptimize_reason(reason),
        );
    }

    pub unsafe fn trace_evict_from_optimized_code_cache(
        isolate: *mut Isolate,
        sfi: Tagged<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        if !V8_FLAGS.trace_deopt_verbose.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[evicting optimized code marked for deoptimization (%s) for ".as_ptr(),
            rt::va!(reason),
        );
        tagged_impl::short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(
            sfi.base.base,
            CodeTracerScope::file(&raw const scope),
        );
        print_f_io_file(CodeTracerScope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn trace_deopt_all(isolate: *mut Isolate) {
        if !V8_FLAGS.trace_deopt_verbose.to_bool() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
        print_f_io_file(
            CodeTracerScope::file(&raw const scope),
            c"[deoptimize all code in all contexts]\n".as_ptr(),
            rt::va!(),
        );
    }
}

pub unsafe fn compile_with_liftoff_and_get_deopt_info(
    native_module: *mut NativeModule,
    function_index: i32,
    deopt_point: BytecodeOffset,
    is_topmost: bool,
) -> PairWasmCode {
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    // We only deopt after the NativeModule is finished, hence wire bytes do not
    // change any more. We can thus hold a non-owning vector here.
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let function = vector::<WasmFunction, allocator<WasmFunction>>::index(
        &raw const (*env.module).functions,
        function_index as usize,
    );
    let body = FunctionBody::new(
        (*function).sig,
        (*function).code.offset(),
        wire_bytes.begin().offset((*function).code.offset() as isize),
        wire_bytes.begin().offset((*function).code.end_offset() as isize),
    );
    let for_debugging: ForDebugging =
        if V8_FLAGS.wasm_code_coverage.to_bool() { ForDebugging::ForDebugging } else { ForDebugging::NotForDebugging };
    rt::object!(
        WasmCompilationResult,
        result = execute_liftoff_compilation(
            &raw mut env,
            &raw const body,
            &LiftoffOptions {
                func_index: function_index,
                for_debugging,
                counter_updates: NativeModule::counter_updates(native_module),
                detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                breakpoints: ConstVector::<i32>::new(),
                dead_breakpoints: ConstVector::<i32>::new(),
                debug_sidetable: std::ptr::null_mut::<unique_ptr<DebugSideTable, default_delete<DebugSideTable>>>(),
                max_steps: std::ptr::null_mut::<i32>(),
                deopt_info_bytecode_offset: deopt_point.to_int() as u32,
                deopt_location_kind: if is_topmost {
                    LocationKindForDeopt::EagerDeopt
                } else {
                    LocationKindForDeopt::InlinedCall
                }
            }
        )
    );
    // Replace the optimized code with the unoptimized code in the
    // WasmCodeManager as a deopt was reached.
    rt::scoped!(UnpublishedWasmCode, compiled_code = NativeModule::add_compiled_code(native_module, result));
    compiled_code.for_deopt = true;
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    // TODO(mliedtke): This might unoptimize functions because they were inlined
    // into a function that now needs to deopt them while the optimized function
    // might have taken different inlining decisions.
    // TODO(mliedtke): The code cache should also be invalidated.
    let wasm_code: *mut WasmCode = {
        rt::temp!(t, vector<*mut WasmCode, allocator<*mut WasmCode>>);
        CompilationState::publish_code(
            t.p(),
            NativeModule::compilation_state(native_module),
            vector_of_with_size::<*mut UnpublishedWasmCode, Vector<UnpublishedWasmCode>>(&raw mut compiled_code, 1),
        );
        *vector::<*mut WasmCode, allocator<*mut WasmCode>>::index_mut(t.live(), 0)
    };
    PairWasmCode::with_u1_4::<
        *mut unique_ptr<LiftoffFrameDescriptionForDeopt, default_delete<LiftoffFrameDescriptionForDeopt>>,
        (),
        false,
        (),
        (),
    >(wasm_code, &raw mut (*result).liftoff_frame_descriptions)
}

impl Deoptimizer {
    pub unsafe fn do_compute_wasm_liftoff_frame(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        native_module: *mut NativeModule,
        wasm_trusted_instance: Tagged<WasmTrustedInstanceData>,
        frame_index: i32,
        shadow_stack: *mut stack<isize, deque<isize>>,
    ) -> *mut FrameDescription {
        // Given inlined frames where function a calls b, b is considered the topmost
        // because b is on top of the call stack! This is aligned with the names used
        // by the JS deopt.
        let is_bottommost = frame_index == 0;
        let is_topmost = (*this).output_count.wrapping_sub(1) == frame_index;
        // Recompile the liftoff (unoptimized) wasm code for the input frame.
        // TODO(mliedtke): This recompiles every single function even if it never got
        // optimized and exists as a liftoff variant in the WasmCodeManager as we also
        // need to compute the deopt information. Can we avoid some of the extra work
        // here?
        rt::scoped!(
            PairWasmCode,
            parts = compile_with_liftoff_and_get_deopt_info(
                native_module,
                TranslatedFrame::wasm_function_index(frame),
                TranslatedFrame::bytecode_offset(frame),
                is_topmost
            )
        );
        let wasm_code = &raw mut parts.first;
        let liftoff_description = &raw mut parts.second;
        let mut parameter_stack_slots: i32 = 0;
        let mut return_stack_slots: i32 = 0;
        let sig = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*NativeModule::module(native_module)).functions,
            TranslatedFrame::wasm_function_index(frame) as usize,
        ))
        .sig;
        Self::get_wasm_stack_slots_counts(this, sig, &raw mut parameter_stack_slots, &raw mut return_stack_slots);
        // Allocate and populate the FrameDescription describing the output frame.
        let output_frame_size = (*(*liftoff_description).arrow()).total_frame_size as u32;
        let total_output_frame_size = output_frame_size
            .wrapping_add(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as u32)
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32);
        if Self::verbose_tracing_enabled(this) {
            rt::object!(outstream = ostringstream::construct());
            print_i8(
                ostream::shl_u32(
                    print_str(
                        ostream::shl_u32(
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        outstream as *mut ostream,
                                        c"  Liftoff stack & register state for function index ".as_ptr(),
                                    ),
                                    TranslatedFrame::wasm_function_index(frame),
                                ),
                                c", frame size ".as_ptr(),
                            ),
                            output_frame_size,
                        ),
                        c", total frame size ".as_ptr(),
                    ),
                    total_output_frame_size,
                ),
                b'\n' as i8,
            );
            let mut index: usize = 0;
            let range = &raw mut (*(*liftoff_description).arrow()).var_state;
            for state in rt::each(
                vector::<LiftoffVarState, allocator<LiftoffVarState>>::begin_mut(range).__i,
                vector::<LiftoffVarState, allocator<LiftoffVarState>>::end_mut(range).__i,
            ) {
                print_i8(
                    print_liftoff_var_state(
                        print_str(
                            ostream::shl_usize(print_str(outstream as *mut ostream, c"     ".as_ptr()), index),
                            c": ".as_ptr(),
                        ),
                        *state,
                    ),
                    b'\n' as i8,
                );
                index = index.wrapping_add(1);
            }
            let file = CodeTracerScope::file(Self::trace_scope(this));
            {
                rt::temp!(t, string);
                print_f_io_file(
                    file,
                    c"%s".as_ptr(),
                    rt::va!(string::c_str({
                        ostringstream::str(t.p(), outstream);
                        t.live()
                    })),
                );
            }
        }
        let output_frame =
            FrameDescription::create(total_output_frame_size, parameter_stack_slots, Self::isolate(this));
        // Copy the parameter stack slots.
        const { assert!(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP == 2 * SYSTEM_POINTER_SIZE) };
        let mut output_offset = total_output_frame_size;
        // Zero out the incoming parameter slots. This will make sure that tagged
        // values are safely ignored by the gc.
        // Note that zero is clearly not the correct value. Still, liftoff copies
        // all parameters into "its own" stack slots at the beginning and always
        // uses these slots to restore parameters from the stack.
        let mut i: i32 = 0;
        while i < parameter_stack_slots {
            output_offset = output_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
            FrameDescription::set_frame_slot(output_frame, output_offset, 0);
            i += 1;
        }
        // Calculate top and update previous caller's pc.
        let top = if is_bottommost {
            (*this).caller_frame_top.wrapping_sub(total_output_frame_size as isize)
        } else {
            FrameDescription::get_top(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
                .wrapping_sub(total_output_frame_size as isize)
        } as usize;
        FrameDescription::set_top(output_frame, top as isize);
        let pc =
            WasmCode::instruction_start(*wasm_code).wrapping_add((*(*liftoff_description).arrow()).pc_offset as usize);
        // Sign the PC. Note that for the non-topmost frames the stack pointer at
        // which the PC is stored as the "caller pc" / return address depends on the
        // amount of parameter stack slots of the callee. To simplify the code, we
        // just sign it as if there weren't any parameter stack slots.
        // When building up the next frame we can check and "move" the caller PC by
        // signing it again with the correct stack pointer.
        FrameDescription::set_pc(
            output_frame,
            PointerAuthentication::sign_and_check_pc(
                Self::isolate(this),
                pc,
                FrameDescription::get_top(output_frame) as usize,
            ) as isize,
        );
        // Sign the previous frame's PC.
        if is_bottommost {
            let old_context = (*this).caller_frame_top.wrapping_sub(
                FrameDescription::parameter_count((*this).input).wrapping_mul(SYSTEM_POINTER_SIZE) as isize,
            ) as usize;
            let new_context =
                (*this).caller_frame_top.wrapping_sub(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as isize)
                    as usize;
            (*this).caller_pc = PointerAuthentication::move_signed_pc(
                Self::isolate(this),
                (*this).caller_pc as usize,
                new_context,
                old_context,
            ) as isize;
        } else if parameter_stack_slots != 0 {
            // The previous frame's PC is stored at a different stack slot, so we need
            // to re-sign the PC for the new context (stack pointer).
            let previous_frame = *(*this).output.offset(frame_index.wrapping_sub(1) as isize);
            let old_context = FrameDescription::get_top(previous_frame) as usize;
            let new_context =
                old_context.wrapping_sub(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
            let signed_pc = PointerAuthentication::move_signed_pc(
                Self::isolate(this),
                FrameDescription::get_pc(previous_frame) as usize,
                new_context,
                old_context,
            );
            FrameDescription::set_pc(previous_frame, signed_pc as isize);
        }
        // Store the caller PC.
        output_offset = output_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        FrameDescription::set_frame_slot(
            output_frame,
            output_offset,
            if is_bottommost {
                (*this).caller_pc
            } else {
                FrameDescription::get_pc(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
            },
        );
        // Store the caller frame pointer.
        output_offset = output_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        FrameDescription::set_frame_slot(
            output_frame,
            output_offset,
            if is_bottommost {
                (*this).caller_fp
            } else {
                FrameDescription::get_fp(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
            },
        );
        check_eq_2!(output_frame_size, output_offset, c"output_frame_size == output_offset");
        let base_offset = output_frame_size as i32;
        // Set trusted instance data on output frame.
        FrameDescription::set_frame_slot(
            output_frame,
            base_offset.wrapping_sub(WasmLiftoffFrameConstants::INSTANCE_DATA_OFFSET) as u32,
            wasm_trusted_instance.base.base.ptr() as isize,
        );
        if (*(*liftoff_description).arrow()).trusted_instance.base.ne(NO_REG.base) {
            FrameDescription::set_register(
                output_frame,
                (*(*liftoff_description).arrow()).trusted_instance.base.code() as u32,
                wasm_trusted_instance.base.base.ptr() as isize,
            );
        }
        let mut liftoff_iter = vector::<LiftoffVarState, allocator<LiftoffVarState>>::begin_mut(
            &raw mut (*(*liftoff_description).arrow()).var_state,
        );
        // On 32 bit platforms int64s are represented as 2 values on Turbofan.
        // Liftoff on the other hand treats them as 1 value (a register pair).
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            vector::<LiftoffVarState, allocator<LiftoffVarState>>::size(
                &raw const (*(*liftoff_description).arrow()).var_state,
            ),
            TranslatedFrame::get_value_count(frame),
        );
        rt::check!(_cmp, v8_fatal, c"liftoff_description->var_state.size() == frame.GetValueCount()");
        let mut int64_lowering_is_low = true;
        let mut begin = TranslatedFrame::begin(frame);
        let end = TranslatedFrame::end(frame);
        while begin.ne(end) {
            let value = TranslatedFrameIterator::deref(&raw mut begin) as *const TranslatedValue;
            let mut skip_increase_liftoff_iter = false;
            match (*liftoff_iter.arrow()).loc() {
                LiftoffVarStateLocation::IntConst => {
                    if !is64() && matches!((*liftoff_iter.arrow()).kind(), ValueKind::I64) {
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    }
                }
                LiftoffVarStateLocation::Register => {
                    if (*liftoff_iter.arrow()).is_gp_reg() {
                        let reg_value: isize = match TranslatedValue::kind(value) {
                            TranslatedValueKind::Int32 => {
                                let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::I32);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI32");
                                // Ensure that the upper half is zeroed out.
                                TranslatedValue::int32_value(value) as u32 as isize
                            }
                            TranslatedValueKind::Tagged => {
                                check!(matches!((*liftoff_iter.arrow()).kind(), ValueKind::Ref) || matches!((*liftoff_iter.arrow()).kind(), ValueKind::RefNull), c"liftoff_iter->kind() == wasm::ValueKind::kRef || liftoff_iter->kind() == wasm::ValueKind::kRefNull");
                                TranslatedValue::raw_literal(value).base.ptr() as isize
                            }
                            TranslatedValueKind::Int64 => {
                                let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::I64);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                                TranslatedValue::int64_value(value)
                            }
                            _ => unimplemented!(),
                        };
                        FrameDescription::set_register(
                            output_frame,
                            (*liftoff_iter.arrow()).reg().gp().base.code() as u32,
                            reg_value,
                        );
                    } else if (*liftoff_iter.arrow()).is_fp_reg() {
                        match TranslatedValue::kind(value) {
                            TranslatedValueKind::Double => {
                                let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::F64);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF64");
                                FrameDescription::set_double_register(
                                    output_frame,
                                    (*liftoff_iter.arrow()).reg().fp().base.code() as u32,
                                    TranslatedValue::double_value(value),
                                );
                            }
                            TranslatedValueKind::Float => {
                                let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::F32);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF32");
                                // Liftoff doesn't have a concept of floating point registers.
                                // This is an important distinction as e.g. on arm s1 and d1 are
                                // two completely distinct registers.
                                FrameDescription::set_double_register(
                                    output_frame,
                                    (*liftoff_iter.arrow()).reg().fp().base.code() as u32,
                                    Float64::from_bits(TranslatedValue::float_value(value).get_bits() as usize),
                                );
                            }
                            TranslatedValueKind::Simd128 => {
                                let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::S128);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                                FrameDescription::set_simd128_register(
                                    output_frame,
                                    (*liftoff_iter.arrow()).reg().fp().base.code() as u32,
                                    TranslatedValue::simd_value(value),
                                );
                            }
                            _ => {
                                unimplemented!();
                            }
                        }
                    } else if (*liftoff_iter.arrow()).is_simd128_reg() {
                        let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::S128);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp = cmp_eq_impl_translated_value_kind(
                            TranslatedValueKind::Simd128,
                            TranslatedValue::kind(value),
                        );
                        rt::check!(_cmp, v8_fatal, c"TranslatedValue::Kind::kSimd128 == value.kind()");
                        FrameDescription::set_simd128_register(
                            output_frame,
                            (*liftoff_iter.arrow()).reg().simd128().base.code() as u32,
                            TranslatedValue::simd_value(value),
                        );
                    } else if !is64() && (*liftoff_iter.arrow()).is_gp_reg_pair() {
                        let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::I64);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                        let _cmp =
                            cmp_eq_impl_translated_value_kind(TranslatedValue::kind(value), TranslatedValueKind::Int32);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kInt32");
                        // Ensure that the upper half is zeroed out.
                        let reg_value = TranslatedValue::int32_value(value) as u32 as isize;
                        let reg: i8 = if int64_lowering_is_low {
                            (*liftoff_iter.arrow()).reg().low_gp().base.code()
                        } else {
                            (*liftoff_iter.arrow()).reg().high_gp().base.code()
                        };
                        FrameDescription::set_register(output_frame, reg as u32, reg_value);
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    } else if !is64() && (*liftoff_iter.arrow()).is_fp_reg_pair() {
                        let _cmp = cmp_eq_impl_value_kind((*liftoff_iter.arrow()).kind(), ValueKind::S128);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp = cmp_eq_impl_translated_value_kind(
                            TranslatedValue::kind(value),
                            TranslatedValueKind::Simd128,
                        );
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let mut simd_value = TranslatedValue::simd_value(value);
                        let val_ptr = &raw mut simd_value as usize;
                        FrameDescription::set_double_register(
                            output_frame,
                            (*liftoff_iter.arrow()).reg().low_fp().base.code() as u32,
                            Float64::from_bits(read_unaligned_value::<usize>(val_ptr)),
                        );
                        FrameDescription::set_double_register(
                            output_frame,
                            (*liftoff_iter.arrow()).reg().high_fp().base.code() as u32,
                            Float64::from_bits(read_unaligned_value::<usize>(val_ptr.wrapping_add(size_of::<f64>()))),
                        );
                    } else {
                        unreachable!();
                    }
                }
                LiftoffVarStateLocation::Stack => match (*liftoff_iter.arrow()).kind() {
                    ValueKind::I32 => {
                        check!(matches!(TranslatedValue::kind(value), TranslatedValueKind::Int32) || matches!(TranslatedValue::kind(value), TranslatedValueKind::Uint32), c"value.kind() == TranslatedValue::Kind::kInt32 || value.kind() == TranslatedValue::Kind::kUint32");
                        FrameDescription::set_liftoff_frame_slot32(
                            output_frame,
                            (base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) + LIFTOFF_STACK_BIAS) as u32,
                            *(*value).int32_value_value(),
                        );
                    }
                    ValueKind::F32 => {
                        let _cmp =
                            cmp_eq_impl_translated_value_kind(TranslatedValue::kind(value), TranslatedValueKind::Float);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kFloat");
                        FrameDescription::set_liftoff_frame_slot32(
                            output_frame,
                            (base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) + LIFTOFF_STACK_BIAS) as u32,
                            TranslatedValue::float_value(value).get_bits() as i32,
                        );
                    }
                    ValueKind::I64 => {
                        check!(matches!(TranslatedValue::kind(value), TranslatedValueKind::Int64) || matches!(TranslatedValue::kind(value), TranslatedValueKind::Uint64), c"value.kind() == TranslatedValue::Kind::kInt64 || value.kind() == TranslatedValue::Kind::kUint64");
                        FrameDescription::set_liftoff_frame_slot64(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            *(*value).int64_value_value(),
                        );
                    }
                    ValueKind::S128 => {
                        let _cmp = cmp_eq_impl_translated_value_kind(
                            TranslatedValue::kind(value),
                            TranslatedValueKind::Simd128,
                        );
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let mut values = Simd128::to_i64x2(&TranslatedValue::simd_value(value));
                        let offset = base_offset.wrapping_sub((*liftoff_iter.arrow()).offset());
                        FrameDescription::set_liftoff_frame_slot64(
                            output_frame,
                            offset as u32,
                            *array::<isize, 2>::index_mut(&raw mut values, 0),
                        );
                        FrameDescription::set_liftoff_frame_slot64(
                            output_frame,
                            (offset as usize).wrapping_add(size_of::<isize>()) as u32,
                            *array::<isize, 2>::index_mut(&raw mut values, 1),
                        );
                    }
                    ValueKind::F64 => {
                        let _cmp = cmp_eq_impl_translated_value_kind(
                            TranslatedValue::kind(value),
                            TranslatedValueKind::Double,
                        );
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kDouble");
                        FrameDescription::set_liftoff_frame_slot64(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            TranslatedValue::double_value(value).get_bits() as isize,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let _cmp = cmp_eq_impl_translated_value_kind(
                            TranslatedValue::kind(value),
                            TranslatedValueKind::Tagged,
                        );
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kTagged");
                        FrameDescription::set_liftoff_frame_slot_pointer(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            (*(*value).raw_literal_value()).base.ptr() as isize,
                        );
                    }
                    _ => {
                        unimplemented!();
                    }
                },
            }
            if !skip_increase_liftoff_iter {
                __wrap_iter::<*mut LiftoffVarState>::inc(&raw mut liftoff_iter);
            }
            TranslatedFrameIterator::inc(&raw mut begin);
        }
        // Store frame kind.
        let frame_type_offset = base_offset.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET) as u32;
        FrameDescription::set_frame_slot(
            output_frame,
            frame_type_offset,
            StackFrame::type_to_marker(StackFrame::WASM) as isize,
        );
        // Fill feedback vector stack slot.
        // Instead of storing the actual feedback vector, we simply store the declared
        // function index of the wasm function. This is done because the feedback
        // vector may not exist yet (in case of multiple instantiations of the same
        // wasm module) and heap allocations during a deoptimization aren't allowed.
        // The Smi in the feedback vector slot will be overwritten with the actual
        // feedback vector object in the runtime function WasmLiftoffDeoptFinish.
        let feedback_offset = base_offset.wrapping_sub(WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET) as u32;
        let fct_feedback_index =
            declared_function_index(NativeModule::module(native_module), TranslatedFrame::wasm_function_index(frame))
                as u32;
        FrameDescription::set_frame_slot(
            output_frame,
            feedback_offset,
            Smi::from_int(fct_feedback_index as i32).base.ptr() as isize,
        );
        // Instead of a builtin continuation for wasm the deopt builtin will
        // call a c function to destroy the Deoptimizer object and then directly
        // return to the liftoff code.
        FrameDescription::set_continuation(output_frame, 0);
        let fp_value = top.wrapping_add(output_frame_size as usize) as isize;
        FrameDescription::set_fp(output_frame, fp_value);
        let fp_reg = JavaScriptFrame::fp_register();
        FrameDescription::set_register(output_frame, fp_reg.base.code() as u32, fp_value);
        FrameDescription::set_register(
            output_frame,
            ROOT_REGISTER.base.code() as u32,
            Isolate::isolate_root(Self::isolate(this)) as isize,
        );
        FrameDescription::set_register(
            output_frame,
            PTR_COMPR_CAGE_BASE_REGISTER.base.code() as u32,
            Isolate::cage_base(Self::isolate(this)) as isize,
        );
        output_frame
    }
}

pub const LIFTOFF_STACK_BIAS: i32 = 0;

impl Deoptimizer {
    /// Build up the output frames for a wasm deopt. This creates the
    /// FrameDescription objects representing the output frames to be "materialized"
    /// on the stack.
    pub unsafe fn do_compute_output_frames_wasm_impl(this: *mut Self) {
        check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
        let mut timer = ElapsedTimer::new();
        // Lookup the deopt info for the input frame.
        let code = (*this).compiled_optimized_wasm_code;
        let mut deopt_view = WasmDeoptView::new(WasmCode::deopt_data(code));
        let deopt_entry = WasmDeoptView::get_deopt_entry(&raw const deopt_view, (*this).deopt_exit_index);
        if Self::tracing_enabled(this) {
            ElapsedTimer::start(&raw mut timer);
            let file = CodeTracerScope::file(Self::trace_scope(this));
            {
                rt::temp!(t, string);
                print_f_io_file(file, c"[bailout (kind: %s, reason: %s, type: Wasm): begin. deoptimizing %s, function index %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, pc 0x%012lx]\n".as_ptr(), rt::va!(Self::message_for((*this).deopt_kind), deoptimize_reason_to_string(DeoptimizeReason::WrongCallTarget), string::c_str({
                    WasmCode::debug_name(t.p(), code);
                    t.live()
                }), WasmCode::index(code), deopt_entry.bytecode_offset.to_int(), deopt_entry.translation_index, (*this).fp_to_sp_delta, (*this).from));
            }
        }
        let off_heap_translations = WasmDeoptView::get_translations_array(&raw const deopt_view);
        rt::local!(
            state_iterator = DeoptTranslationIterator::construct(off_heap_translations, deopt_entry.translation_index)
        );
        let native_module = WasmCode::native_module(code);
        let parameter_count = checked_cast_u32_usize(FunctionSig::parameter_count(
            (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module(native_module)).functions,
                WasmCode::index(code) as usize,
            ))
            .sig,
        ));
        rt::local!(literals, DeoptimizationLiteralProvider);
        {
            rt::temp!(t, vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>);
            WasmDeoptView::build_deoptimization_literal_array(t.p(), &raw mut deopt_view);
            DeoptimizationLiteralProvider::construct_from_deoptimization_literal(literals, t.live());
        }
        let _literals = rt::guard(literals);
        let fp_reg = JavaScriptFrame::fp_register();
        (*this).stack_fp = FrameDescription::get_register((*this).input, fp_reg.base.code() as u32);
        let fp_address = FrameDescription::get_frame_pointer_address((*this).input);
        (*this).caller_fp = *memory::<isize>(fp_address);
        (*this).caller_pc = *memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize));
        (*this).caller_frame_top = (*this)
            .stack_fp
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as isize)
            .wrapping_add(FrameDescription::parameter_count((*this).input).wrapping_mul(SYSTEM_POINTER_SIZE) as isize);
        let stack_guard = Isolate::stack_guard(Self::isolate(this));
        check_gt_2!(
            (*this).caller_frame_top as usize,
            StackGuard::real_jslimit(stack_guard),
            c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()"
        );
        let trace_file: *mut IOFILE = if Self::verbose_tracing_enabled(this) {
            CodeTracerScope::file(Self::trace_scope(this))
        } else {
            std::ptr::null_mut::<IOFILE>()
        };
        TranslatedState::init(
            &raw mut (*this).translated_state,
            (*this).isolate,
            FrameDescription::get_frame_pointer_address((*this).input),
            (*this).stack_fp as usize,
            state_iterator,
            <Tagged<ProtectedFixedArray>>::new(),
            literals,
            FrameDescription::get_register_values((*this).input),
            trace_file,
            parameter_count,
            parameter_count,
        );
        let output_frames =
            <SmallVector<TranslatedFrame, 3>>::size(TranslatedState::frames(&raw mut (*this).translated_state));
        check_gt_3!(output_frames, 0, c"output_frames > 0");
        (*this).output_count = output_frames as i32;
        let p = rt::operator_new_array(rt::array_size::<*mut FrameDescription>(output_frames, 0))
            as *mut *mut FrameDescription;
        rt::construct_array(p, output_frames, |e_4| *e_4 = std::ptr::null_mut::<FrameDescription>());
        (*this).output = p;
        // The top output function *should* be the same as the optimized function
        // with the deopt. However, this is not the case in case of inlined return
        // calls. The optimized function still needs to be invalidated.
        if TranslatedFrame::wasm_function_index(<SmallVector<TranslatedFrame, 3>>::index_mut(
            TranslatedState::frames(&raw mut (*this).translated_state),
            0,
        )) != WasmCode::index((*this).compiled_optimized_wasm_code)
        {
            &mut rt::scoped(compile_with_liftoff_and_get_deopt_info(
                native_module,
                WasmCode::index((*this).compiled_optimized_wasm_code),
                deopt_entry.bytecode_offset,
                false,
            ))
            .0 as *mut PairWasmCode;
        }
        // Read the trusted instance data from the input frame.
        let wasm_trusted_instance =
            trusted_cast::<TaggedObject, Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData, Object>(
                TaggedObject::with_o(FrameDescription::get_frame_slot(
                    (*this).input,
                    FrameDescription::get_frame_size((*this).input)
                        .wrapping_sub(
                            2i32.wrapping_add(FrameDescription::parameter_count((*this).input))
                                .wrapping_mul(SYSTEM_POINTER_SIZE) as u32,
                        )
                        .wrapping_sub(WasmLiftoffFrameConstants::INSTANCE_DATA_OFFSET as u32),
                ) as usize),
            );
        rt::scoped!(stack<isize, deque<isize>>, shadow_stack = stack::<isize, deque<isize>>::new());
        let mut total_output_frame_size: usize = 0;
        let mut i: i32 = 0;
        while i < (*this).output_count {
            let frame = <SmallVector<TranslatedFrame, 3>>::index_mut(
                TranslatedState::frames(&raw mut (*this).translated_state),
                i as usize,
            );
            *(*this).output.offset(i as isize) = Self::do_compute_wasm_liftoff_frame(
                this,
                frame,
                native_module,
                wasm_trusted_instance,
                i,
                &raw mut shadow_stack,
            );
            total_output_frame_size = total_output_frame_size
                .wrapping_add(FrameDescription::get_frame_size(*(*this).output.offset(i as isize)) as usize);
            i += 1;
        }
        {
            // Mark the cached feedback result produced by the
            // TransitiveTypeFeedbackProcessor as outdated.
            // This is required to prevent deopt loops as new feedback is ignored
            // otherwise.
            let feedback = &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).type_feedback;
            let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*feedback).mutex));
            for frame in rt::each(
                TranslatedState::begin(&raw mut (*this).translated_state),
                TranslatedState::end(&raw mut (*this).translated_state),
            ) {
                let index = TranslatedFrame::wasm_function_index(frame);
                let iter = UnorderedMapFunctionTypeFeedback::find_mut_u32(
                    &raw mut (*feedback).feedback_for_function,
                    &(index as u32),
                );
                if !eq::<u32, FunctionTypeFeedback>(
                    iter,
                    UnorderedMapFunctionTypeFeedback::end_mut(&raw mut (*feedback).feedback_for_function),
                ) {
                    (*iter.arrow()).second.set_needs_reprocessing_after_deopt(true);
                }
            }
            // Reset tierup priority. This is important as the tierup trigger will only
            // be taken into account if the tierup_priority is a power of two (to
            // prevent a hot function being enqueued too many times into the compilation
            // queue.)
            (*UnorderedMapFunctionTypeFeedback::index(
                &raw mut (*feedback).feedback_for_function,
                &mut (WasmCode::index(code) as u32),
            ))
            .tierup_priority = 0;
            // Add sample for how many times this function was deopted.
            {
                let mut t = rt::room!(u32);
                Histogram::add_sample(Counters::wasm_deopts_per_function(Isolate::counters(Self::isolate(this))), {
                    t = WasmCode::index(code) as u32;
                    let p_2 = UnorderedMapU32U32::index_u32(&raw mut (*feedback).deopt_count_for_function, &raw mut t);
                    *p_2 = (*p_2).wrapping_add(1);
                    *p_2
                }
                    as i32);
            }
        }
        // Reset tiering budget of the function that triggered the deopt.
        let declared_func_index = declared_function_index(NativeModule::module(native_module), WasmCode::index(code));
        // We're running under a DisallowSandboxAccess scope, which also removes
        // write access into the sandbox.
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*WasmTrustedInstanceData::tiering_budget_array(wasm_trusted_instance.arrow())
                .offset(declared_func_index as isize))
            .base
            .base,
            V8_FLAGS.wasm_tiering_budget.to_i32() as u32,
            MEMORY_ORDER_RELAXED,
        );
        Histogram::add_sample(
            Counters::wasm_deopts_executed(Isolate::counters(Self::isolate(this))),
            WasmEngine::increment_deopts_executed_count(get_wasm_engine()),
        );
        DelayedCounterUpdates::publish(NativeModule::counter_updates(native_module), Self::isolate(this));
        if Self::verbose_tracing_enabled(this) {
            Self::trace_deopt_end(this, TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer)));
        }
        // The following invariant is fairly tricky to guarantee, since the size of
        // an optimized frame and its deoptimized counterparts usually differs. We
        // thus need to consider the case in which deoptimized frames are larger than
        // the optimized frame in stack checks in optimized code. We do this by
        // applying an offset to stack checks (see ArchStackPointerGreaterThan in the
        // code generator).
        // Note that we explicitly allow deopts to exceed the limit by a certain
        // number of slack bytes.
        // GE and not GT because the runtime stack check allows SP == stack limit.
        check_ge_2!(((*this).caller_frame_top as usize).wrapping_sub(total_output_frame_size), StackGuard::real_jslimit(stack_guard).wrapping_sub(STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as usize), c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
    }

    pub unsafe fn get_wasm_stack_slots_counts(
        this: *mut Self,
        sig: *const FunctionSig,
        parameter_stack_slots: *mut i32,
        return_stack_slots: *mut i32,
    ) {
        let mut result_collector = rt::room!(GetWasmStackSlotsCountsDummyResultCollector);
        // untagged_slots
        // untagged_return_slots
        iterate_signature_impl::<GetWasmStackSlotsCountsDummyResultCollector>(
            sig,
            false,
            &raw mut result_collector,
            std::ptr::null_mut::<i32>(),
            parameter_stack_slots,
            std::ptr::null_mut::<i32>(),
            return_stack_slots,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetWasmStackSlotsCountsDummyResultCollector {
    pub _empty: u8,
}

impl GetWasmStackSlotsCountsDummyResultCollector {
    #[inline]
    pub unsafe fn add_param_at(this: *mut Self, index: usize, location: LinkageLocation) {}

    #[inline]
    pub unsafe fn add_return_at(this: *mut Self, index: usize, location: LinkageLocation) {}
}

rt::forward!(GetWasmStackSlotsCountsDummyResultCollector as AddParamAt: add_param_at(this: *mut Self, index: usize, location: LinkageLocation) = Self::add_param_at);
rt::forward!(GetWasmStackSlotsCountsDummyResultCollector as AddReturnAt: add_return_at(this: *mut Self, index: usize, location: LinkageLocation) = Self::add_return_at);

pub unsafe fn deoptimized_maglevved_code_early(
    isolate: *mut Isolate,
    function: Tagged<JSFunction>,
    code: Tagged<Code>,
) -> bool {
    if !Code::is_maglevved(code.arrow()) {
        return false;
    }
    if JSFunction::tiering_in_progress(function.arrow())
        || eq_v_code_kind(
            &JSFunction::get_requested_optimization_if_any(function.arrow(), isolate, ConcurrencyMode::Concurrent),
            &CodeKind::TURBOFAN_JS,
        )
    {
        // We request or start turbofan after consuming the
        // invocation_count_for_turbofan budget which is greater than
        // invocation_count_for_maglev_with_delay.
        return false;
    }
    let current_invocation_budget: i32 = rt::div(
        FeedbackCell::interrupt_budget(JSFunction::raw_feedback_cell(function.arrow()).arrow()),
        BytecodeArray::length(
            SharedFunctionInfo::get_bytecode_array_isolate(JSFunction::shared(function.arrow()).arrow(), isolate)
                .arrow(),
        ),
    );
    current_invocation_budget
        >= V8_FLAGS
            .invocation_count_for_turbofan
            .to_i32()
            .wrapping_sub(V8_FLAGS.invocation_count_for_maglev_with_delay.to_i32())
}

impl Deoptimizer {
    /// We rely on this function not causing a GC.  It is called from generated code
    /// without having a real stack frame in place.
    pub unsafe fn do_compute_output_frames(this: *mut Self) {
        // When we call this function, the return address of the previous frame has
        // been removed from the stack by the DeoptimizationEntry builtin, so the
        // stack is not iterable by the StackFrameIteratorForProfiler.

        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.wasm_deopt.to_bool() && (*this).function.base.is_null() {
            Self::do_compute_output_frames_wasm_impl(this);
            return;
        }
        // Determine basic deoptimization information.  The optimized frame is
        // described by the input data.
        let input_data = Code::deoptimization_data((*this).compiled_code.arrow());
        // Read caller's PC, caller's FP and caller's constant pool values
        // from input frame. Compute caller's frame top address.

        let fp_reg = JavaScriptFrame::fp_register();
        (*this).stack_fp = FrameDescription::get_register((*this).input, fp_reg.base.code() as u32);
        (*this).caller_frame_top =
            (*this).stack_fp.wrapping_add(Self::compute_input_frame_above_fp_fixed_size(this) as isize);
        let fp_address = FrameDescription::get_frame_pointer_address((*this).input);
        (*this).caller_fp = *memory::<isize>(fp_address);
        (*this).caller_pc = *memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize));
        (*this).actual_argument_count =
            *memory::<isize>(fp_address.wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize)) as i32;
        let stack_guard = Isolate::stack_guard(Self::isolate(this));
        check_gt_2!(
            (*this).caller_frame_top as usize,
            StackGuard::real_jslimit(stack_guard),
            c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()"
        );
        let bytecode_offset = DeoptimizationData::get_bytecode_offset_or_builtin_continuation_id(
            input_data.arrow(),
            (*this).deopt_exit_index as i32,
        );
        let translations = DeoptimizationData::frame_translation(input_data.arrow());
        let translation_index =
            DeoptimizationData::translation_index(input_data.arrow(), (*this).deopt_exit_index as i32).value() as u32;
        if Self::tracing_enabled(this) {
            ElapsedTimer::start(&raw mut timer);
            Self::trace_deopt_begin(
                this,
                DeoptimizationData::optimization_id(input_data.arrow()).value(),
                bytecode_offset,
            );
        }
        let trace_file: *mut IOFILE = if Self::verbose_tracing_enabled(this) {
            CodeTracerScope::file(Self::trace_scope(this))
        } else {
            std::ptr::null_mut::<IOFILE>()
        };
        rt::local!(
            state_iterator = DeoptimizationFrameTranslationIterator::construct(translations, translation_index as i32)
        );
        rt::object!(
            literals = DeoptimizationLiteralProvider::construct(DeoptimizationData::literal_array(input_data.arrow()))
        );
        TranslatedState::init(
            &raw mut (*this).translated_state,
            (*this).isolate,
            FrameDescription::get_frame_pointer_address((*this).input),
            (*this).stack_fp as usize,
            state_iterator as *mut DeoptTranslationIterator,
            DeoptimizationData::protected_literal_array(input_data.arrow()),
            literals,
            FrameDescription::get_register_values((*this).input),
            trace_file,
            Code::parameter_count_without_receiver((*this).compiled_code.arrow()) as u32,
            (*this).actual_argument_count.wrapping_sub(kJSArgcReceiverSlots) as u32,
        );
        (*this).bytecode_offset_in_outermost_frame = TranslatedFrame::bytecode_offset(
            <SmallVector<TranslatedFrame, 3>>::index_mut(TranslatedState::frames(&raw mut (*this).translated_state), 0),
        );
        // Do the input frame to output frame(s) translation.
        let mut count =
            <SmallVector<TranslatedFrame, 3>>::size(TranslatedState::frames(&raw mut (*this).translated_state));
        if Self::is_restart_frame(this) {
            // If the debugger requested to restart a particular frame, only materialize
            // up to that frame.
            count = (*this).restart_frame_index.wrapping_add(1) as usize;
        } else if (*this).deoptimizing_throw {
            // If we are supposed to go to the catch handler, find the catching frame
            // for the catch and make sure we only deoptimize up to that frame.
            let mut catch_handler_frame_index = count;
            let mut i = count;
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                (*this).catch_handler_pc_offset = lookup_catch_handler(
                    Self::isolate(this),
                    <SmallVector<TranslatedFrame, 3>>::index_mut(
                        TranslatedState::frames(&raw mut (*this).translated_state),
                        i,
                    ),
                    &raw mut (*this).catch_handler_data,
                );
                if (*this).catch_handler_pc_offset >= 0 {
                    catch_handler_frame_index = i;
                    break;
                }
            }
            check_lt_3!(catch_handler_frame_index, count, c"catch_handler_frame_index < count");
            count = catch_handler_frame_index.wrapping_add(1);
        }
        let p = rt::operator_new_array(rt::array_size::<*mut FrameDescription>(count, 0)) as *mut *mut FrameDescription;
        rt::construct_array(p, count, |e_3| *e_3 = std::ptr::null_mut::<FrameDescription>());
        (*this).output = p;
        (*this).output_count = count as i32;
        // Translate each output frame.
        let mut frame_index: i32 = 0;
        let mut total_output_frame_size: usize = 0;
        let mut i: usize = 0;
        while i < count {
            let translated_frame = <SmallVector<TranslatedFrame, 3>>::index_mut(
                TranslatedState::frames(&raw mut (*this).translated_state),
                i,
            );
            let handle_exception = (*this).deoptimizing_throw && i == count - 1;
            match TranslatedFrame::kind(translated_frame) {
                TranslatedFrameKind::UnoptimizedFunction => {
                    Self::do_compute_unoptimized_frame(this, translated_frame, frame_index, handle_exception);
                }
                TranslatedFrameKind::InlinedExtraArguments => {
                    Self::do_compute_inlined_extra_arguments(this, translated_frame, frame_index);
                }
                TranslatedFrameKind::ConstructCreateStub => {
                    Self::do_compute_construct_create_stub_frame(this, translated_frame, frame_index);
                }
                TranslatedFrameKind::ConstructInvokeStub => {
                    Self::do_compute_construct_invoke_stub_frame(this, translated_frame, frame_index);
                }
                TranslatedFrameKind::BuiltinContinuation | TranslatedFrameKind::JSToWasmBuiltinContinuation => {
                    Self::do_compute_builtin_continuation(
                        this,
                        translated_frame,
                        frame_index,
                        BuiltinContinuationMode::STUB,
                    );
                }
                TranslatedFrameKind::JavaScriptBuiltinContinuation => {
                    Self::do_compute_builtin_continuation(
                        this,
                        translated_frame,
                        frame_index,
                        BuiltinContinuationMode::JAVASCRIPT,
                    );
                }
                TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => {
                    Self::do_compute_builtin_continuation(
                        this,
                        translated_frame,
                        frame_index,
                        if handle_exception {
                            BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION
                        } else {
                            BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH
                        },
                    );
                }
                TranslatedFrameKind::WasmInlinedIntoJS => {
                    fatal!(c"inlined wasm frames may not appear in JS deopts");
                }
                TranslatedFrameKind::LiftoffFunction => {
                    fatal!(c"wasm liftoff frames may not appear in JS deopts");
                }
                TranslatedFrameKind::Invalid => {
                    fatal!(c"invalid frame");
                }
            }
            total_output_frame_size = total_output_frame_size
                .wrapping_add(FrameDescription::get_frame_size(*(*this).output.offset(frame_index as isize)) as usize);
            i += 1;
            frame_index = frame_index.wrapping_add(1);
        }
        let topmost = *(*this).output.add(count.wrapping_sub(1));
        RegisterValues::set_register(
            FrameDescription::get_register_values(topmost),
            ROOT_REGISTER.base.code() as u32,
            Isolate::isolate_root(Self::isolate(this)) as isize,
        );
        RegisterValues::set_register(
            FrameDescription::get_register_values(topmost),
            PTR_COMPR_CAGE_BASE_REGISTER.base.code() as u32,
            Isolate::cage_base(Self::isolate(this)) as isize,
        );
        // Determine if the code object must be replaced or not.
        if is_js_function_heap_object((*this).function.base) {
            (*this).code_validity = CodeValidity::Unaffected;
            // Lazy deopts don't invalidate the underlying optimized code since the
            // code object itself is still valid (as far as we know); the called
            // function caused the deopt, not the function we're currently looking at.
            if matches!((*this).deopt_kind, DeoptimizeKind::Eager)
                && !is_deoptimization_without_code_invalidation(Self::get_deopt_info(this).deopt_reason)
                && !Code::marked_for_deoptimization((*this).compiled_code.arrow())
            {
                if Code::osr_offset((*this).compiled_code.arrow()).is_none() {
                    // TODO(saelo): We have to use full pointer comparisons here while not
                    // all Code objects have been migrated into trusted space.
                    if JSFunction::code(
                        (*this).function.arrow(),
                        IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
                    )
                    .base
                    .base
                    .safe_equals((*this).compiled_code.base.base)
                    {
                        // Deopting code is the currently active tier.
                        (*this).code_validity = CodeValidity::Invalidated;
                    }
                } else if Self::deopt_exit_is_inside_osr_loop(
                    Self::isolate(this),
                    (*this).function,
                    (*this).bytecode_offset_in_outermost_frame,
                    Code::osr_offset((*this).compiled_code.arrow()),
                    Code::kind((*this).compiled_code.arrow()),
                ) {
                    // Deopting inside OSR loop.
                    // TODO(olivf): We should also check if this osr code is actually
                    // the active one.
                    (*this).code_validity = CodeValidity::InvalidatedOsr;
                }
            }
            // Only invalidated code affects tiering decisions.
            if !matches!((*this).code_validity, CodeValidity::Unaffected) {
                if V8_FLAGS.profile_guided_optimization.to_bool()
                    && !matches!(
                        SharedFunctionInfo::cached_tiering_decision(
                            JSFunction::shared((*this).function.arrow()).arrow()
                        ),
                        CachedTieringDecision::DelayMaglev
                    )
                {
                    if deoptimized_maglevved_code_early(Self::isolate(this), (*this).function, (*this).compiled_code) {
                        SharedFunctionInfo::set_cached_tiering_decision(
                            JSFunction::shared((*this).function.arrow()).arrow(),
                            CachedTieringDecision::DelayMaglev,
                        );
                    } else {
                        SharedFunctionInfo::set_cached_tiering_decision(
                            JSFunction::shared((*this).function.arrow()).arrow(),
                            CachedTieringDecision::Normal,
                        );
                    }
                }
                JSFunction::reset_tiering_requests((*this).function.arrow(), (*this).isolate);
                // This allows us to quickly re-spawn a new compilation request even if
                // there is already one running. In particular it helps to squeeze in a
                // maglev compilation when there is a long running turbofan one that
                // was started right before the deopt.
                JSFunction::set_tiering_in_progress(
                    (*this).function.arrow(),
                    (*this).isolate,
                    false,
                    BytecodeOffset::none(),
                );
                JSFunction::set_interrupt_budget(
                    (*this).function.arrow(),
                    (*this).isolate,
                    BudgetModification::Reset,
                    optional::<CodeKind>::from_v(CodeKind::INTERPRETED_FUNCTION),
                );
                StatsCounter::increment(Counters::deopts(Isolate::counters(Self::isolate(this))), 1);
            } else {
                StatsCounter::increment(Counters::utility_deopts(Isolate::counters(Self::isolate(this))), 1);
            }
        } else {
            StatsCounter::increment(Counters::deopts(Isolate::counters(Self::isolate(this))), 1);
        }
        // Print some helpful diagnostic information.
        if Self::verbose_tracing_enabled(this) {
            Self::trace_deopt_end(this, TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer)));
        }
        // The following invariant is fairly tricky to guarantee, since the size of
        // an optimized frame and its deoptimized counterparts usually differs. We
        // thus need to consider the case in which deoptimized frames are larger than
        // the optimized frame in stack checks in optimized code. We do this by
        // applying an offset to stack checks (see ArchStackPointerGreaterThan in the
        // code generator).
        // Note that we explicitly allow deopts to exceed the limit by a certain
        // number of slack bytes.
        // GE and not GT because the runtime stack check allows SP == stack limit.
        check_ge_2!(((*this).caller_frame_top as usize).wrapping_sub(total_output_frame_size), StackGuard::real_jslimit(stack_guard).wrapping_sub(STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as usize), c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
    }

    /// Whether the deopt exit is contained by the outermost loop containing the
    /// osr'd loop. For example:
    ///
    ///  for (;;) {
    ///    for (;;) {
    ///    }  // OSR is triggered on this backedge (osr_offset = JumpLoop's
    ///    offset).
    ///  }  // This is the outermost loop containing the osr'd loop.
    pub unsafe fn deopt_exit_is_inside_osr_loop(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        deopt_exit_offset: BytecodeOffset,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytecode_array = Handle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(JSFunction::shared(function.arrow()).arrow(), isolate),
            isolate,
        );
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, osr_offset.to_int()));
        check!(BytecodeArrayIterator::current_bytecode_is_valid_osr_entry(it), c"it.CurrentBytecodeIsValidOSREntry()");
        let osr_loop_nesting_level = BytecodeArrayIterator::get_immediate_operand(it, 1);
        while !BytecodeArrayIterator::done(it) {
            'next: {
                let current_offset = BytecodeArrayIterator::current_offset(it);
                // If we've reached the deopt exit, it's contained in the current loop
                // (this is covered by IsInRange below, but this check lets us avoid
                // useless iteration).
                if current_offset == deopt_exit_offset.to_int() {
                    return true;
                }
                // We're only interested in loop ranges.
                if !matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
                    break 'next;
                }
                // Is the deopt exit contained in the current loop?
                if is_in_range(
                    deopt_exit_offset.to_int(),
                    BytecodeArrayIterator::get_jump_target_offset(it),
                    current_offset,
                ) {
                    return true;
                }
                // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                // top-level loop.
                let loop_nesting_level = BytecodeArrayIterator::get_immediate_operand(it, 1);
                if loop_nesting_level == 0 {
                    return false;
                }
                // Maglev never jumps above the OSR loop.
                if matches!(code_kind, CodeKind::MAGLEV) && loop_nesting_level < osr_loop_nesting_level {
                    return false;
                }
            }
            BytecodeArrayIterator::advance(it);
        }
        unreachable!()
    }

    pub unsafe fn get_outermost_outer_loop_with_code_kind(
        isolate: *mut Isolate,
        function: Tagged<JSFunction>,
        osr_offset: BytecodeOffset,
        outer_loop_code_kind: CodeKind,
        outer_loop_osr_offset: *mut BytecodeOffset,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytecode_array = Handle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(JSFunction::shared(function.arrow()).arrow(), isolate),
            isolate,
        );
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, osr_offset.to_int()));
        check!(BytecodeArrayIterator::current_bytecode_is_valid_osr_entry(it), c"it.CurrentBytecodeIsValidOSREntry()");
        let mut loop_found = false;
        'outer: while !BytecodeArrayIterator::done(it) {
            'next: {
                // We're only interested in loop ranges.
                if !matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
                    break 'next;
                }
                let mut maybe_code = FeedbackVector::get_optimized_osr_code(
                    JSFunction::feedback_vector(function.arrow()).arrow(),
                    isolate,
                    Handle::<BytecodeArray>::new(),
                    BytecodeArrayIterator::get_slot_operand(it, 2),
                );
                if maybe_code.base.base.base.base.base.has_value()
                    && Code::kind((*optional::<Tagged<Code>>::deref_mut(&raw mut maybe_code)).arrow())
                        == outer_loop_code_kind
                {
                    *outer_loop_osr_offset = BytecodeOffset::new(BytecodeArrayIterator::current_offset(it));
                    loop_found = true;
                    // Keep iterating, maybe there's an outer loop of this loop with the
                    // suitable code kind.
                }
                let loop_nesting_level = BytecodeArrayIterator::get_immediate_operand(it, 1);
                if loop_nesting_level == 0 {
                    // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                    // top-level loop.
                    break 'outer;
                }
            }
            BytecodeArrayIterator::advance(it);
        }
        loop_found
    }
}

/// Get the dispatch builtin for unoptimized frames.
pub unsafe fn dispatch_builtin_for(advance_bc: bool, is_restart_frame: bool) -> Builtin {
    if is_restart_frame {
        return builtin::RestartFrameTrampoline;
    }
    if advance_bc { builtin::InterpreterEnterAtNextBytecode } else { builtin::InterpreterEnterAtBytecode }
}

impl Deoptimizer {
    pub unsafe fn do_compute_unoptimized_frame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
        goto_catch_handler: bool,
    ) {
        let mut bytecode_array = TranslatedFrame::raw_bytecode_array(translated_frame);
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_bottommost = 0 == frame_index;
        let is_topmost = (*this).output_count.wrapping_sub(1) == frame_index;
        let real_bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame).to_int();
        let bytecode_offset: i32 =
            if goto_catch_handler { (*this).catch_handler_pc_offset } else { real_bytecode_offset };
        let parameters_count = BytecodeArray::parameter_count(bytecode_array.arrow()) as i32;
        // If this is the bottom most frame or the previous frame was the inlined
        // extra arguments frame, then we already have extra arguments in the stack
        // (including any extra padding). Therefore we should not try to add any
        // padding.
        let should_pad_arguments = !is_bottommost
            && !matches!(
                TranslatedFrame::kind(<SmallVector<TranslatedFrame, 3>>::index_mut(
                    TranslatedState::frames(&raw mut (*this).translated_state),
                    frame_index.wrapping_sub(1) as usize
                )),
                TranslatedFrameKind::InlinedExtraArguments
            );
        let locals_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info =
            UnoptimizedFrameInfo::precise(parameters_count, locals_count, is_topmost, should_pad_arguments);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
        bytecode_array = TranslatedFrame::get_active_bytecode_array(translated_frame, Self::isolate(this));
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, parameters_count, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        check!(
            frame_index >= 0 && frame_index < (*this).output_count,
            c"frame_index >= 0 && frame_index < output_count_"
        );
        check_null!(*(*this).output.offset(frame_index as isize), c"(output_[frame_index]) == nullptr");
        *(*this).output.offset(frame_index as isize) = output_frame;
        // Compute this frame's PC and state.
        // For interpreted frames, the PC will be a special builtin that
        // continues the bytecode dispatch. Note that non-topmost and lazy-style
        // bailout handlers also advance the bytecode offset before dispatch, hence
        // simulating what normal handlers do upon completion of the operation.
        // For baseline frames, the PC will be a builtin to convert the interpreter
        // frame to a baseline frame before continuing execution of baseline code.
        // We can't directly continue into baseline code, because of CFI.
        let builtins = Isolate::builtins((*this).isolate);
        let advance_bc = (!is_topmost || matches!((*this).deopt_kind, DeoptimizeKind::Lazy)) && !goto_catch_handler;
        let restart_frame = goto_catch_handler && Self::is_restart_frame(this);
        let dispatch_builtin = Builtins::code(builtins, dispatch_builtin_for(advance_bc, restart_frame));
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"  translating interpreted frame ".as_ptr(),
                rt::va!(),
            );
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = SharedFunctionInfo::debug_name_c_str(TranslatedFrame::raw_shared_info(translated_frame).arrow()));
            print_f_io_file(CodeTracerScope::file(Self::trace_scope(this)), c"%s".as_ptr(), rt::va!(name.get()));
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c" => bytecode_offset=%d, ".as_ptr(),
                rt::va!(real_bytecode_offset),
            );
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"variable_frame_size=%d, frame_size=%d%s\n".as_ptr(),
                rt::va!(
                    frame_info.frame_size_in_bytes_without_fixed(),
                    output_frame_size,
                    if goto_catch_handler { c" (throw)".as_ptr() } else { rt::EMPTY.as_ptr() }
                ),
            );
        }
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address: isize = if is_bottommost {
            (*this).caller_frame_top.wrapping_sub(output_frame_size as isize)
        } else {
            FrameDescription::get_top(*(*this).output.offset((frame_index - 1) as isize))
                .wrapping_sub(output_frame_size as isize)
        };
        FrameDescription::set_top(output_frame, top_address);
        // Compute the incoming parameter translation.
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        if should_pad_arguments {
            for _ in 0..argument_padding_slots(parameters_count) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
        }
        if Self::verbose_tracing_enabled(this) && is_bottommost && (*this).actual_argument_count > parameters_count {
            print_f_io_file(
                CodeTracerScope::file((*this).trace_scope),
                c"    -- %d extra argument(s) already in the stack --\n".as_ptr(),
                rt::va!((*this).actual_argument_count.wrapping_sub(parameters_count)),
            );
        }
        FrameWriter::push_stack_js_arguments(&raw mut frame_writer, &raw mut value_iterator, parameters_count);
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"    -------------------------\n".as_ptr(),
                rt::va!(),
            );
        }
        // There are no translation commands for the caller's pc and fp, the
        // context, the function and the bytecode offset.  Synthesize
        // their values and set them up
        // explicitly.
        //
        // The caller's pc for the bottommost output frame is the same as in the
        // input frame. For all subsequent output frames, it can be read from the
        // previous one. This frame's pc can be computed from the non-optimized
        // function code and bytecode offset of the bailout.
        if is_bottommost {
            FrameWriter::push_bottommost_caller_pc(&raw mut frame_writer, (*this).caller_pc);
        } else {
            FrameWriter::push_approved_caller_pc(
                &raw mut frame_writer,
                FrameDescription::get_pc(*(*this).output.offset((frame_index - 1) as isize)),
            );
        }
        // The caller's frame pointer for the bottommost output frame is the same
        // as in the input frame.  For all subsequent output frames, it can be
        // read from the previous one.  Also compute and set this frame's frame
        // pointer.
        let caller_fp: isize = if is_bottommost {
            (*this).caller_fp
        } else {
            FrameDescription::get_fp(*(*this).output.offset((frame_index - 1) as isize))
        };
        FrameWriter::push_caller_fp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::set_fp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::set_register(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        // For the bottommost output frame the context can be gotten from the input
        // frame. For all subsequent output frames it can be gotten from the function
        // so long as we don't inline functions that need local contexts.

        // When deoptimizing into a catch block, we need to take the context
        // from a register that was specified in the handler table.
        let mut context_pos = TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
        if goto_catch_handler {
            // Skip to the translated value of the register specified
            // in the handler table.
            let mut i: i32 = 0;
            while i < (*this).catch_handler_data.wrapping_add(1) {
                TranslatedFrameIterator::post_inc(&raw mut context_pos, 0);
                i += 1;
            }
        }
        // Read the context from the translations.
        FrameWriter::push_translated_context(&raw mut frame_writer, &raw const context_pos);
        // The function was mentioned explicitly in the BEGIN_FRAME.
        FrameWriter::push_translated_value(&raw mut frame_writer, &raw const function_iterator, c"function".as_ptr());
        // Actual argument count.
        let argc: i32 = if is_bottommost {
            (*this).actual_argument_count
        } else {
            let previous_frame_kind = TranslatedFrame::kind(<SmallVector<TranslatedFrame, 3>>::index_mut(
                TranslatedState::frames(&raw mut (*this).translated_state),
                (frame_index - 1) as usize,
            ));
            if matches!(previous_frame_kind, TranslatedFrameKind::InlinedExtraArguments) {
                FrameDescription::parameter_count(*(*this).output.offset((frame_index - 1) as isize))
            } else {
                parameters_count
            }
        };
        FrameWriter::push_raw_value(&raw mut frame_writer, argc as isize, c"actual argument count\n".as_ptr());
        // Set the bytecode array pointer.
        FrameWriter::push_raw_object(
            &raw mut frame_writer,
            TaggedObject::from_tagged_impl(bytecode_array.base.base),
            c"bytecode array\n".as_ptr(),
        );
        // The bytecode offset was mentioned explicitly in the BEGIN_FRAME.
        let raw_bytecode_offset = (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG).wrapping_add(bytecode_offset);
        let smi_bytecode_offset = Smi::from_int(raw_bytecode_offset);
        FrameWriter::push_raw_object(
            &raw mut frame_writer,
            TaggedObject::from_tagged_impl(smi_bytecode_offset.base),
            c"bytecode offset\n".as_ptr(),
        );
        // We need to materialize the closure before getting the feedback vector.
        FrameWriter::push_feedback_vector_for_materialization(&raw mut frame_writer, &raw const function_iterator);
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"    -------------------------\n".as_ptr(),
                rt::va!(),
            );
        }
        // Translate the rest of the interpreter registers in the frame.
        // The return_value_offset is counted from the top. Here, we compute the
        // register index (counted from the start).
        let return_value_first_reg = locals_count.wrapping_sub(TranslatedFrame::return_value_offset(translated_frame));
        let return_value_count = TranslatedFrame::return_value_count(translated_frame);
        let mut i: i32 = 0;
        while i < locals_count {
            // Ensure we write the return value if we have one and we are returning
            // normally to a lazy deopt point.
            if is_topmost
                && !goto_catch_handler
                && matches!((*this).deopt_kind, DeoptimizeKind::Lazy)
                && i >= return_value_first_reg
                && i < return_value_first_reg.wrapping_add(return_value_count)
            {
                let return_index = i.wrapping_sub(return_value_first_reg);
                if return_index == 0 {
                    FrameWriter::push_raw_value(
                        &raw mut frame_writer,
                        FrameDescription::get_register((*this).input, RETURN_REGISTER0.base.code() as u32),
                        c"return value 0\n".as_ptr(),
                    );
                    // We do not handle the situation when one return value should go into
                    // the accumulator and another one into an ordinary register. Since
                    // the interpreter should never create such situation, just assert
                    // this does not happen.
                    check_le_2!(
                        return_value_first_reg.wrapping_add(return_value_count),
                        locals_count,
                        c"return_value_first_reg + return_value_count <= locals_count"
                    );
                } else {
                    check_eq!(return_index, 1, c"return_index == 1");
                    FrameWriter::push_raw_value(
                        &raw mut frame_writer,
                        FrameDescription::get_register((*this).input, RETURN_REGISTER1.base.code() as u32),
                        c"return value 1\n".as_ptr(),
                    );
                }
            } else {
                // This is not return value, just write the value from the translations.
                FrameWriter::push_translated_value(
                    &raw mut frame_writer,
                    &raw const value_iterator,
                    c"stack parameter".as_ptr(),
                );
            }
            i += 1;
            TranslatedFrameIterator::inc(&raw mut value_iterator);
        }
        let mut register_slots_written = locals_count as u32;
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned. Do this now.
        while register_slots_written < frame_info.register_stack_slot_count() {
            register_slots_written += 1;
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        // Translate the accumulator register (depending on frame position).
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // For topmost frame, put the accumulator on the stack. The
            // {NotifyDeoptimized} builtin pops it off the topmost frame (possibly
            // after materialization).
            if goto_catch_handler {
                // If we are lazy deopting to a catch handler, we set the accumulator to
                // the exception (which lives in the result register).
                let accumulator_value =
                    FrameDescription::get_register((*this).input, INTERPRETER_ACCUMULATOR_REGISTER.base.code() as u32);
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::with_o(accumulator_value as usize),
                    c"accumulator\n".as_ptr(),
                );
            } else {
                // If we are lazily deoptimizing make sure we store the deopt
                // return value into the appropriate slot.
                if matches!((*this).deopt_kind, DeoptimizeKind::Lazy)
                    && TranslatedFrame::return_value_offset(translated_frame) == 0
                    && TranslatedFrame::return_value_count(translated_frame) > 0
                {
                    check_eq!(
                        TranslatedFrame::return_value_count(translated_frame),
                        1,
                        c"translated_frame->return_value_count() == 1"
                    );
                    FrameWriter::push_raw_value(
                        &raw mut frame_writer,
                        FrameDescription::get_register((*this).input, RETURN_REGISTER0.base.code() as u32),
                        c"return value 0\n".as_ptr(),
                    );
                } else {
                    FrameWriter::push_translated_value(
                        &raw mut frame_writer,
                        &raw const value_iterator,
                        c"accumulator".as_ptr(),
                    );
                }
            }
            TranslatedFrameIterator::inc(&raw mut value_iterator); // Move over the accumulator.
        } else {
            // For non-topmost frames, skip the accumulator translation. For those
            // frames, the return value from the callee will become the accumulator.
            TranslatedFrameIterator::inc(&raw mut value_iterator);
        }
        let _cmp = cmp_eq_impl_translated_frame_iterator(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq_2!(0, FrameWriter::top_offset(&raw const frame_writer), c"0u == frame_writer.top_offset()");
        let pc = (Code::instruction_start(dispatch_builtin.arrow()) as isize).wrapping_add(
            Heap::deopt_pc_offset_after_adapt_shadow_stack(Isolate::heap_mut(Self::isolate(this))).value() as isize,
        );
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::sign_and_check_pc(
                Self::isolate(this),
                pc as usize,
                FrameDescription::get_top(FrameWriter::frame(&raw mut frame_writer)) as usize,
            ) as isize;
            FrameDescription::set_pc(output_frame, top_most_pc);
        } else {
            FrameDescription::set_pc(output_frame, pc);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::set_register(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(builtins, builtin::NotifyDeoptimized);
            FrameDescription::set_continuation(output_frame, Code::instruction_start(continuation.arrow()) as isize);
        }
    }

    pub unsafe fn do_compute_inlined_extra_arguments(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        // Inlined arguments frame can not be the topmost, nor the bottom most frame.
        check!(frame_index < (*this).output_count.wrapping_sub(1), c"frame_index < output_count_ - 1");
        check_gt!(frame_index, 0, c"frame_index > 0");
        check_null!(*(*this).output.offset(frame_index as isize), c"(output_[frame_index]) == nullptr");
        // During deoptimization we need push the extra arguments of inlined functions
        // (arguments with index greater than the formal parameter count).
        // For more info, see the design document:
        // https://docs.google.com/document/d/150wGaUREaZI6YWqOQFD5l2mWQXaPbbZjcAIJLOFrzMs

        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let argument_count_without_receiver = TranslatedFrame::height(translated_frame).wrapping_sub(1) as i32;
        let formal_parameter_count_without_receiver =
            TranslatedFrame::formal_parameter_count(translated_frame).wrapping_sub(1);
        sbxcheck_ge!(formal_parameter_count_without_receiver, 0, c"formal_parameter_count_without_receiver >= 0");
        let extra_argument_count =
            argument_count_without_receiver.wrapping_sub(formal_parameter_count_without_receiver);
        // The number of pushed arguments is the maximum of the actual argument count
        // and the formal parameter count + the receiver.
        let padding = argument_padding_slots(
            argument_count_without_receiver.max(formal_parameter_count_without_receiver).wrapping_add(1),
        );
        let output_frame_size = extra_argument_count.max(0).wrapping_add(padding).wrapping_mul(SYSTEM_POINTER_SIZE);
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file((*this).trace_scope),
                c"  translating inlined arguments frame => variable_size=%d\n".as_ptr(),
                rt::va!(output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(
            output_frame_size as u32,
            js_parameter_count(argument_count_without_receiver),
            Self::isolate(this),
        );
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::get_top(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::set_top(output_frame, top_address);
        // This is not a real frame, we take PC and FP values from the parent frame.
        FrameDescription::set_pc(
            output_frame,
            FrameDescription::get_pc(*(*this).output.offset(frame_index.wrapping_sub(1) as isize)),
        );
        FrameDescription::set_fp(
            output_frame,
            FrameDescription::get_fp(*(*this).output.offset(frame_index.wrapping_sub(1) as isize)),
        );
        *(*this).output.offset(frame_index as isize) = output_frame;
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        for _ in 0..padding {
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if extra_argument_count > 0 {
            // The receiver and arguments with index below the formal parameter
            // count are in the fake adaptor frame, because they are used to create the
            // arguments object. We should however not push them, since the interpreter
            // frame will do that.
            TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0); // Skip function.
            TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0); // Skip receiver.
            for _ in 0..formal_parameter_count_without_receiver {
                TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
            }
            FrameWriter::push_stack_js_arguments(&raw mut frame_writer, &raw mut value_iterator, extra_argument_count);
        }
    }

    pub unsafe fn do_compute_construct_create_stub_frame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_topmost = (*this).output_count.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::Lazy case.
        check!(
            !is_topmost || matches!((*this).deopt_kind, DeoptimizeKind::Lazy),
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        let parameters_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info = ConstructStubFrameInfo::precise(parameters_count, is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"  translating construct create stub => variable_frame_size=%d, frame_size=%d\n".as_ptr(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, parameters_count, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        *(*this).output.offset(frame_index as isize) = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::get_top(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::set_top(output_frame, top_address);
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        for _ in 0..argument_padding_slots(parameters_count) {
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        // Compute the incoming parameter translation.
        FrameWriter::push_stack_js_arguments(&raw mut frame_writer, &raw mut value_iterator, parameters_count);
        // Read caller's PC from the previous frame.
        let caller_pc = FrameDescription::get_pc(*(*this).output.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::push_approved_caller_pc(&raw mut frame_writer, caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = FrameDescription::get_fp(*(*this).output.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::push_caller_fp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::set_fp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::set_register(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        // A marker value is used to mark the frame.
        let marker = StackFrame::type_to_marker(StackFrame::CONSTRUCT) as isize;
        FrameWriter::push_raw_value(&raw mut frame_writer, marker, c"context (construct stub sentinel)\n".as_ptr());
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0),
            c"context".as_ptr(),
        );
        // Number of incoming arguments.
        let argc = parameters_count as u32;
        FrameWriter::push_raw_value(&raw mut frame_writer, argc as isize, c"argc\n".as_ptr());
        // The constructor function was mentioned explicitly in the
        // CONSTRUCT_STUB_FRAME.
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &raw const function_iterator,
            c"constructor function\n".as_ptr(),
        );
        // The deopt info contains the implicit receiver or the new target at the
        // position of the receiver. Copy it to the top of stack, with the hole value
        // as padding to maintain alignment.
        FrameWriter::push_raw_object(
            &raw mut frame_writer,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
            c"padding\n".as_ptr(),
        );
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &raw const receiver_iterator,
            c"new target\n".as_ptr(),
        );
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = RETURN_REGISTER0;
            let result = FrameDescription::get_register((*this).input, result_reg.base.code() as u32);
            FrameWriter::push_raw_value(&raw mut frame_writer, result, c"subcall result\n".as_ptr());
        }
        let _cmp = cmp_eq_impl_translated_frame_iterator(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq_2!(0, FrameWriter::top_offset(&raw const frame_writer), c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub = Builtins::code(Isolate::builtins((*this).isolate), builtin::JSConstructStubGeneric);
        let start = Code::instruction_start(construct_stub.arrow());
        let pc_offset = Heap::construct_stub_create_deopt_pc_offset(Isolate::heap_mut((*this).isolate)).value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            FrameDescription::set_pc(
                output_frame,
                PointerAuthentication::sign_and_check_pc(
                    Self::isolate(this),
                    pc_value as usize,
                    FrameDescription::get_top(FrameWriter::frame(&raw mut frame_writer)) as usize,
                ) as isize,
            );
        } else {
            FrameDescription::set_pc(output_frame, pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::set_register(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(Isolate::builtins((*this).isolate), builtin::NotifyDeoptimized);
            FrameDescription::set_continuation(output_frame, Code::instruction_start(continuation.arrow()) as isize);
        }
    }

    pub unsafe fn do_compute_construct_invoke_stub_frame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_topmost = (*this).output_count.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::Lazy case.
        check!(
            !is_topmost || matches!((*this).deopt_kind, DeoptimizeKind::Lazy),
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        let frame_info = FastConstructStubFrameInfo::precise(is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(
                CodeTracerScope::file(Self::trace_scope(this)),
                c"  translating construct invoke stub => variable_frame_size=%d, frame_size=%d\n".as_ptr(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, 0, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        *(*this).output.offset(frame_index as isize) = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::get_top(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::set_top(output_frame, top_address);
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
        // Read caller's PC from the previous frame.
        let caller_pc = FrameDescription::get_pc(*(*this).output.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::push_approved_caller_pc(&raw mut frame_writer, caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = FrameDescription::get_fp(*(*this).output.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::push_caller_fp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::set_fp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::set_register(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        let marker = StackFrame::type_to_marker(StackFrame::FAST_CONSTRUCT) as isize;
        FrameWriter::push_raw_value(&raw mut frame_writer, marker, c"fast construct stub sentinel\n".as_ptr());
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0),
            c"context".as_ptr(),
        );
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &raw const receiver_iterator,
            c"implicit receiver".as_ptr(),
        );
        // The FastConstructFrame needs to be aligned in some architectures.
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        for _ in 0..argument_padding_slots(1) {
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = RETURN_REGISTER0;
            let result = FrameDescription::get_register((*this).input, result_reg.base.code() as u32);
            FrameWriter::push_raw_value(&raw mut frame_writer, result, c"subcall result\n".as_ptr());
        }
        let _cmp = cmp_eq_impl_translated_frame_iterator(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq_2!(0, FrameWriter::top_offset(&raw const frame_writer), c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub =
            Builtins::code(Isolate::builtins((*this).isolate), builtin::InterpreterPushArgsThenFastConstructFunction);
        let start = Code::instruction_start(construct_stub.arrow());
        let pc_offset = Heap::construct_stub_invoke_deopt_pc_offset(Isolate::heap_mut((*this).isolate)).value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            FrameDescription::set_pc(
                output_frame,
                PointerAuthentication::sign_and_check_pc(
                    Self::isolate(this),
                    pc_value as usize,
                    FrameDescription::get_top(FrameWriter::frame(&raw mut frame_writer)) as usize,
                ) as isize,
            );
        } else {
            FrameDescription::set_pc(output_frame, pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::set_register(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(Isolate::builtins((*this).isolate), builtin::NotifyDeoptimized);
            FrameDescription::set_continuation(output_frame, Code::instruction_start(continuation.arrow()) as isize);
        }
    }
}

pub unsafe fn builtin_continuation_mode_is_java_script(mode: BuiltinContinuationMode) -> bool {
    match mode {
        BuiltinContinuationMode::STUB => false,
        BuiltinContinuationMode::JAVASCRIPT
        | BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH
        | BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => true,
    }
}

pub unsafe fn builtin_continuation_mode_to_frame_type(mode: BuiltinContinuationMode) -> StackFrameType {
    match mode {
        BuiltinContinuationMode::STUB => StackFrame::BUILTIN_CONTINUATION,
        BuiltinContinuationMode::JAVASCRIPT => StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION,
        BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH => StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH,
        BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH,
    }
}

impl Deoptimizer {
    pub unsafe fn trampoline_for_builtin_continuation(
        mode: BuiltinContinuationMode,
        must_handle_result: bool,
    ) -> Builtin {
        match mode {
            BuiltinContinuationMode::STUB => {
                if must_handle_result {
                    builtin::ContinueToCodeStubBuiltinWithResult
                } else {
                    builtin::ContinueToCodeStubBuiltin
                }
            }
            BuiltinContinuationMode::JAVASCRIPT
            | BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH
            | BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => {
                if must_handle_result {
                    builtin::ContinueToJavaScriptBuiltinWithResult
                } else {
                    builtin::ContinueToJavaScriptBuiltin
                }
            }
        }
    }

    pub unsafe fn translated_value_for_wasm_return_kind(
        this: *mut Self,
        mut wasm_call_return_kind: optional<ValueKind>,
    ) -> TranslatedValue {
        if wasm_call_return_kind.to_bool() {
            match *optional::<ValueKind>::value_mut(&raw mut wasm_call_return_kind) {
                ValueKind::I32 => {
                    return TranslatedValue::new_int32(
                        &raw mut (*this).translated_state,
                        FrameDescription::get_register((*this).input, RETURN_REGISTER0.base.code() as u32) as i32,
                    );
                }
                ValueKind::I64 => {
                    return TranslatedValue::new_int64_to_bigint(
                        &raw mut (*this).translated_state,
                        FrameDescription::get_register((*this).input, RETURN_REGISTER0.base.code() as u32),
                    );
                }
                ValueKind::F32 => {
                    return TranslatedValue::new_float(
                        &raw mut (*this).translated_state,
                        FrameDescription::get_float_register(
                            (*this).input,
                            (*FP_RETURN_REGISTERS.p())[0].base.code() as u32,
                        ),
                    );
                }
                ValueKind::F64 => {
                    return TranslatedValue::new_double(
                        &raw mut (*this).translated_state,
                        FrameDescription::get_double_register(
                            (*this).input,
                            (*FP_RETURN_REGISTERS.p())[0].base.code() as u32,
                        ),
                    );
                }
                ValueKind::RefNull | ValueKind::Ref => {
                    return TranslatedValue::new_tagged(
                        &raw mut (*this).translated_state,
                        TaggedObject::with_o(FrameDescription::get_register(
                            (*this).input,
                            RETURN_REGISTER0.base.code() as u32,
                        ) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        TranslatedValue::new_tagged(
            &raw mut (*this).translated_state,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
            ),
        )
    }

    /// BuiltinContinuationFrames capture the machine state that is expected as input
    /// to a builtin, including both input register values and stack parameters. When
    /// the frame is reactivated (i.e. the frame below it returns), a
    /// ContinueToBuiltin stub restores the register state from the frame and tail
    /// calls to the actual target builtin, making it appear that the stub had been
    /// directly called by the frame above it. The input values to populate the frame
    /// are taken from the deopt's FrameState.
    ///
    /// Frame translation happens in two modes, EAGER and LAZY. In EAGER mode, all of
    /// the parameters to the Builtin are explicitly specified in the TurboFan
    /// FrameState node. In LAZY mode, there is always one fewer parameters specified
    /// in the FrameState than expected by the Builtin. In that case, construction of
    /// BuiltinContinuationFrame adds the final missing parameter during
    /// deoptimization, and that parameter is always on the stack and contains the
    /// value returned from the callee of the call site triggering the LAZY deopt
    /// (e.g. rax on x64). This requires that continuation Builtins for LAZY deopts
    /// must have at least one stack parameter.
    ///
    ///                TO
    ///    |          ....           |
    ///    +-------------------------+
    ///    | arg padding (arch dept) |<- at most 1*SYSTEM_POINTER_SIZE
    ///    +-------------------------+
    ///    |     builtin param 0     |<- FrameState input value n becomes
    ///    +-------------------------+
    ///    |           ...           |
    ///    +-------------------------+
    ///    |     builtin param m     |<- FrameState input value n+m-1, or in
    ///    +-----needs-alignment-----+   the LAZY case, return LAZY result value
    ///    | ContinueToBuiltin entry |
    ///    +-------------------------+
    /// |  |    saved frame (FP)     |
    /// |  +=====needs=alignment=====+<- fpreg
    /// |  |constant pool (if ool_cp)|
    /// v  +-------------------------+
    ///    |BUILTIN_CONTINUATION mark|
    ///    +-------------------------+
    ///    |  JSFunction (or zero)   |<- only if JavaScript builtin
    ///    +-------------------------+
    ///    |  frame height above FP  |
    ///    +-------------------------+
    ///    |         context         |<- this non-standard context slot contains
    ///    +-------------------------+   the context, even for non-JS builtins.
    ///    |      builtin index      |
    ///    +-------------------------+
    ///    | builtin input GPR reg0  |<- populated from deopt FrameState using
    ///    +-------------------------+   the builtin's CallInterfaceDescriptor
    ///    |          ...            |   to map a FrameState's 0..n-1 inputs to
    ///    +-------------------------+   the builtin's n input register params.
    ///    | builtin input GPR regn  |
    ///    +-------------------------+
    ///    | reg padding (arch dept) |
    ///    +-----needs--alignment----+
    ///    | res padding (arch dept) |<- only if {is_topmost}; result is pop'd by
    ///    +-------------------------+<- kNotifyDeopt ASM stub and moved to acc
    ///    |      result  value      |<- reg, as ContinueToBuiltin stub expects.
    ///    +-----needs-alignment-----+<- spreg
    pub unsafe fn do_compute_builtin_continuation(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
        mode: BuiltinContinuationMode,
    ) {
        let result_iterator = TranslatedFrame::end(translated_frame);
        let is_js_to_wasm_builtin_continuation =
            matches!(TranslatedFrame::kind(translated_frame), TranslatedFrameKind::JSToWasmBuiltinContinuation);
        if is_js_to_wasm_builtin_continuation {
            // For JSToWasmBuiltinContinuations, add a TranslatedValue with the result
            // of the Wasm call, extracted from the input FrameDescription.
            // This TranslatedValue will be written in the output frame in place of the
            // hole and we'll use ContinueToCodeStubBuiltin in place of
            // ContinueToCodeStubBuiltinWithResult.
            let result = Self::translated_value_for_wasm_return_kind(
                this,
                TranslatedFrame::wasm_call_return_kind(translated_frame),
            );
            TranslatedFrame::add(translated_frame, &raw const result);
        }
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame);
        let builtin = Builtins::GetBuiltinFromBytecodeOffset(bytecode_offset);
        let continuation_descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
        let config = RegisterConfiguration::default();
        let is_bottommost = 0 == frame_index;
        let is_topmost = (*this).output_count.wrapping_sub(1) == frame_index;
        let parameters_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info = BuiltinContinuationFrameInfo::precise(
            parameters_count,
            &raw const continuation_descriptor,
            config,
            is_topmost,
            (*this).deopt_kind,
            mode,
        );
        let output_frame_size = BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const frame_info);
        let output_frame_size_above_fp =
            BuiltinContinuationFrameInfo::frame_size_in_bytes_above_fp(&raw const frame_info);
        // Validate types of parameters. They must all be tagged except for argc and
        // the dispatch handle for JS builtins.
        let mut has_argc = false;
        let register_parameter_count = continuation_descriptor.get_register_parameter_count();
        for i in 0..register_parameter_count {
            let type_ = continuation_descriptor.get_parameter_type(i);
            let code = continuation_descriptor.get_register_parameter(i).base.code() as i32;
            // Only tagged and int32 arguments are supported, and int32 only for the
            // arguments count and dispatch handle on JavaScript builtins.
            if type_.eq(MachineType::Int32()) {
                check!(code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.base.code() as i32 || code == JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER.base.code() as i32, c"code == kJavaScriptCallArgCountRegister.code() || code == kJavaScriptCallDispatchHandleRegister.code()");
                has_argc = true;
            } else {
                // Any other argument must be a tagged value.
                check!(is_any_tagged(type_.representation()), c"IsAnyTagged(type.representation())");
            }
        }
        check_eq_4!(
            builtin_continuation_mode_is_java_script(mode),
            has_argc,
            c"BuiltinContinuationModeIsJavaScript(mode) == has_argc"
        );
        if Self::verbose_tracing_enabled(this) {
            print_f_io_file(CodeTracerScope::file(Self::trace_scope(this)), c"  translating BuiltinContinuation to %s, => register_param_count=%d, stack_param_count=%d, frame_size=%d\n".as_ptr(), rt::va!(Builtins::name(builtin), register_parameter_count, BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info), output_frame_size));
        }
        let output_frame = FrameDescription::create(
            output_frame_size,
            BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info) as i32,
            Self::isolate(this),
        );
        *(*this).output.offset(frame_index as isize) = output_frame;
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address: isize = if is_bottommost {
            (*this).caller_frame_top.wrapping_sub(output_frame_size as isize)
        } else {
            FrameDescription::get_top(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
                .wrapping_sub(output_frame_size as isize)
        };
        FrameDescription::set_top(output_frame, top_address);
        // Get the possible JSFunction for the case that this is a
        // JavaScriptBuiltinContinuationFrame, which needs the JSFunction pointer
        // like a normal JavaScriptFrame.
        let maybe_function = TranslatedValue::get_raw_value(TranslatedFrameIterator::arrow_mut(&raw mut value_iterator))
            .base
            .ptr() as isize;
        TranslatedFrameIterator::inc(&raw mut value_iterator);
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let padding =
            argument_padding_slots(BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info) as i32);
        for _ in 0..padding {
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        rt::scoped!(vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>, register_values = vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::new());
        let total_registers = RegisterConfiguration::num_general_registers(config);
        vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::resize_with_x(
            &raw mut register_values,
            total_registers as usize,
            &raw const value_iterator,
        );
        if matches!(mode, BuiltinContinuationMode::STUB) {
            // Parameters into the stubs are stored with the register parameters first,
            // and stack parameters second, to match how builtin call descriptors are
            // defined.
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.get_register_parameter(i).base.code() as i32;
                TranslatedFrameIterator::assign(
                    vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::index_mut(
                        &raw mut register_values,
                        code as usize,
                    ),
                    &raw const value_iterator,
                );
                i += 1;
                TranslatedFrameIterator::inc(&raw mut value_iterator);
            }
            let mut i: u32 = 0;
            while i < BuiltinContinuationFrameInfo::translated_stack_parameter_count(&raw const frame_info) {
                FrameWriter::push_translated_value(
                    &raw mut frame_writer,
                    &raw const value_iterator,
                    c"stack parameter".as_ptr(),
                );
                i += 1;
                TranslatedFrameIterator::inc(&raw mut value_iterator);
            }
            if BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info) {
                if is_js_to_wasm_builtin_continuation {
                    FrameWriter::push_translated_value(
                        &raw mut frame_writer,
                        &raw const result_iterator,
                        c"return result on lazy deopt\n".as_ptr(),
                    );
                } else {
                    FrameWriter::push_raw_object(
                        &raw mut frame_writer,
                        TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                        c"placeholder for return result on lazy deopt\n".as_ptr(),
                    );
                }
            }
        } else {
            // JavaScript builtin.
            if BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"placeholder for return result on lazy deopt\n".as_ptr(),
                );
            }
            match mode {
                BuiltinContinuationMode::STUB => {
                    unreachable!();
                }
                BuiltinContinuationMode::JAVASCRIPT => {}
                BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH => {
                    FrameWriter::push_raw_object(
                        &raw mut frame_writer,
                        TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                        c"placeholder for exception on lazy deopt\n".as_ptr(),
                    );
                }
                BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => {
                    let accumulator_value = FrameDescription::get_register(
                        (*this).input,
                        INTERPRETER_ACCUMULATOR_REGISTER.base.code() as u32,
                    );
                    FrameWriter::push_raw_object(
                        &raw mut frame_writer,
                        TaggedObject::with_o(accumulator_value as usize),
                        c"exception (from accumulator)\n".as_ptr(),
                    );
                }
            }
            FrameWriter::push_stack_js_arguments(
                &raw mut frame_writer,
                &raw mut value_iterator,
                BuiltinContinuationFrameInfo::translated_stack_parameter_count(&raw const frame_info) as i32,
            );
            // Parameters into JS builtins are stored with the stack parameters first,
            // and the JS trampoline register parameters second, so that the first
            // parameter is always the receiver (for frame iteration).
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.get_register_parameter(i).base.code() as i32;
                TranslatedFrameIterator::assign(
                    vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::index_mut(
                        &raw mut register_values,
                        code as usize,
                    ),
                    &raw const value_iterator,
                );
                i += 1;
                TranslatedFrameIterator::inc(&raw mut value_iterator);
            }
        }
        // The context register is always implicit in the CallInterfaceDescriptor but
        // its register must be explicitly set when continuing to the builtin. Make
        // sure that it's harvested from the translation and copied into the register
        // set (it was automatically added at the end of the FrameState by the
        // instruction selector).
        let context = TranslatedValue::get_raw_value(TranslatedFrameIterator::arrow_mut(&raw mut value_iterator));
        let value = context.base.ptr() as isize;
        let context_register_value = TranslatedFrameIterator::post_inc(&raw mut value_iterator, 0);
        TranslatedFrameIterator::assign(
            vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::index_mut(
                &raw mut register_values,
                CONTEXT_REGISTER.base.code() as usize,
            ),
            &raw const context_register_value,
        );
        FrameDescription::set_register(output_frame, CONTEXT_REGISTER.base.code() as u32, value);
        // Set caller's PC (JSFunction continuation).
        if is_bottommost {
            FrameWriter::push_bottommost_caller_pc(&raw mut frame_writer, (*this).caller_pc);
        } else {
            FrameWriter::push_approved_caller_pc(
                &raw mut frame_writer,
                FrameDescription::get_pc(*(*this).output.offset(frame_index.wrapping_sub(1) as isize)),
            );
        }
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp: isize = if is_bottommost {
            (*this).caller_fp
        } else {
            FrameDescription::get_fp(*(*this).output.offset(frame_index.wrapping_sub(1) as isize))
        };
        FrameWriter::push_caller_fp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::set_fp(output_frame, fp_value);
        // A marker value is used in place of the context.
        let marker = StackFrame::type_to_marker(builtin_continuation_mode_to_frame_type(mode)) as isize;
        FrameWriter::push_raw_value(
            &raw mut frame_writer,
            marker,
            c"context (builtin continuation sentinel)\n".as_ptr(),
        );
        if builtin_continuation_mode_is_java_script(mode) {
            FrameWriter::push_raw_value(&raw mut frame_writer, maybe_function, c"JSFunction\n".as_ptr());
        } else {
            FrameWriter::push_raw_value(&raw mut frame_writer, 0, c"unused\n".as_ptr());
        }
        // The delta from the SP to the FP; used to reconstruct SP in
        // Isolate::unwind_and_find_handler.
        FrameWriter::push_raw_object(
            &raw mut frame_writer,
            TaggedObject::from_tagged_impl(Smi::from_int(output_frame_size_above_fp as i32).base),
            c"frame height at deoptimization\n".as_ptr(),
        );
        // The context even if this is a stub continuation frame. We can't use the
        // usual context slot, because we must store the frame marker there.
        FrameWriter::push_translated_value(
            &raw mut frame_writer,
            &raw const context_register_value,
            c"builtin JavaScript context\n".as_ptr(),
        );
        // The builtin to continue to.
        FrameWriter::push_raw_object(
            &raw mut frame_writer,
            TaggedObject::from_tagged_impl(Smi::from_int(builtin).base),
            c"builtin index\n".as_ptr(),
        );
        let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(config);
        for i in 0..allocatable_register_count {
            let code = RegisterConfiguration::get_allocatable_general_code(config, i);
            rt::local!(str_, array<i8, 128>);
            if Self::verbose_tracing_enabled(this) {
                if builtin_continuation_mode_is_java_script(mode)
                    && code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.base.code() as i32
                {
                    sn_print_f(
                        <span<i8>>::from_array_mut::<array<i8, 128>, 128>(str_),
                        c"tagged argument count %s (will be untagged by continuation)\n".as_ptr(),
                        rt::va!(register_name(RegisterBase::<Register>::from_code(code as i8))),
                    );
                } else {
                    sn_print_f(
                        <span<i8>>::from_array_mut::<array<i8, 128>, 128>(str_),
                        c"builtin register argument %s\n".as_ptr(),
                        rt::va!(register_name(RegisterBase::<Register>::from_code(code as i8))),
                    );
                }
            }
            FrameWriter::push_translated_value(
                &raw mut frame_writer,
                vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::index_mut(
                    &raw mut register_values,
                    code as usize,
                ),
                if Self::verbose_tracing_enabled(this) { array::<i8, 128>::data_mut(str_) } else { rt::EMPTY.as_ptr() },
            );
        }
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned.
        let padding_slot_count = BuiltinContinuationFrameConstants::padding_slot_count(allocatable_register_count);
        for _ in 0..padding_slot_count {
            FrameWriter::push_raw_object(
                &raw mut frame_writer,
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            // For JS-to-Wasm builtin continuations the returns are handled differently
            // and we can't push untagged return values onto the stack as they would be
            // visited during a GC and treated as tagged stack slots.
            if BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info)
                && !is_js_to_wasm_builtin_continuation
            {
                let result_reg = RETURN_REGISTER0;
                FrameWriter::push_raw_value(
                    &raw mut frame_writer,
                    FrameDescription::get_register((*this).input, result_reg.base.code() as u32),
                    c"callback result\n".as_ptr(),
                );
            } else {
                FrameWriter::push_raw_object(
                    &raw mut frame_writer,
                    TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                    c"callback result\n".as_ptr(),
                );
            }
        }
        let _cmp = cmp_eq_impl_translated_frame_iterator(result_iterator, value_iterator);
        rt::check!(_cmp, v8_fatal, c"result_iterator == value_iterator");
        check_eq_2!(0, FrameWriter::top_offset(&raw const frame_writer), c"0u == frame_writer.top_offset()");
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::set_register(output_frame, context_reg.base.code() as u32, context_value);
        }
        // Ensure the frame pointer register points to the callee's frame. The builtin
        // will build its own frame once we continue to it.
        let fp_reg = JavaScriptFrame::fp_register();
        FrameDescription::set_register(output_frame, fp_reg.base.code() as u32, fp_value);
        // For JSToWasmBuiltinContinuations use ContinueToCodeStubBuiltin, and not
        // ContinueToCodeStubBuiltinWithResult because we don't want to overwrite the
        // return value that we have already set.
        let continue_to_builtin = Builtins::code(
            Isolate::builtins(Self::isolate(this)),
            Self::trampoline_for_builtin_continuation(
                mode,
                BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info)
                    && !is_js_to_wasm_builtin_continuation,
            ),
        );
        let pc = (Code::instruction_start(continue_to_builtin.arrow()) as isize).wrapping_add(
            Heap::deopt_pc_offset_after_adapt_shadow_stack(Isolate::heap_mut(Self::isolate(this))).value() as isize,
        );
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::sign_and_check_pc(
                Self::isolate(this),
                pc as usize,
                FrameDescription::get_top(FrameWriter::frame(&raw mut frame_writer)) as usize,
            ) as isize;
            FrameDescription::set_pc(output_frame, top_most_pc);
        } else {
            FrameDescription::set_pc(output_frame, pc);
        }
        let continuation = Builtins::code(Isolate::builtins(Self::isolate(this)), builtin::NotifyDeoptimized);
        FrameDescription::set_continuation(output_frame, Code::instruction_start(continuation.arrow()) as isize);
    }

    pub unsafe fn materialize_heap_objects(this: *mut Self) {
        TranslatedState::prepare(&raw mut (*this).translated_state, (*this).stack_fp as usize);
        if V8_FLAGS.deopt_every_n_times.to_i32() > 0 {
            // Doing a GC here will find problems with the deoptimized frames.
            Heap::collect_all_garbage(
                Isolate::heap_mut((*this).isolate),
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        }
        for materialization in rt::each(
            vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::begin_mut(
                &raw mut (*this).values_to_materialize,
            )
            .__i,
            vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::end_mut(
                &raw mut (*this).values_to_materialize,
            )
            .__i,
        ) {
            let value = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(
                TranslatedFrameIterator::arrow_mut(&raw mut (*materialization).value),
            ));
            sbxcheck!(is_heap_object(value.deref_object()), c"IsHeapObject(*value)");
            if Self::verbose_tracing_enabled(this) {
                print_f_io_file(
                    CodeTracerScope::file(Self::trace_scope(this)),
                    c"Materialization [0x%012lx] <- 0x%012lx ;  ".as_ptr(),
                    rt::va!((*materialization).output_slot_address as isize, value.deref_object().base.ptr()),
                );
                short_print(value.deref_object(), CodeTracerScope::file(Self::trace_scope(this)));
                print_f_io_file(CodeTracerScope::file(Self::trace_scope(this)), c"\n".as_ptr(), rt::va!());
            }
            *((*materialization).output_slot_address as *mut usize) = value.deref_object().base.ptr();
        }
        for fbv_materialization in rt::each(
            vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::begin_mut(
                &raw mut (*this).feedback_vector_to_materialize,
            )
            .__i,
            vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::end_mut(
                &raw mut (*this).feedback_vector_to_materialize,
            )
            .__i,
        ) {
            let closure = DirectHandle::<Object>::from_handle(TranslatedValue::get_value(
                TranslatedFrameIterator::arrow_mut(&raw mut (*fbv_materialization).value),
            ));
            let feedback_vector = TaggedObject::from_tagged_impl(
                FeedbackCell::value(
                    JSFunction::raw_feedback_cell(
                        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(closure.deref_object()).arrow(),
                    )
                    .arrow(),
                )
                .base
                .base,
            );
            check!(is_feedback_vector(feedback_vector), c"IsFeedbackVector(feedback_vector)");
            *((*fbv_materialization).output_slot_address as *mut usize) = feedback_vector.base.ptr();
        }
        TranslatedState::verify_materialized_objects(&raw mut (*this).translated_state);
        MaterializedObjectStore::remove(Isolate::materialized_object_store((*this).isolate), (*this).stack_fp as usize);
    }

    pub unsafe fn process_deopt_reason(this: *mut Self, reason: DeoptimizeReason, optimized_code: DirectHandle<Code>) {
        let feedback_updated = TranslatedState::do_update_feedback(&raw mut (*this).translated_state, reason);
        if Self::verbose_tracing_enabled(this) && feedback_updated {
            let file = CodeTracerScope::file(Self::trace_scope(this));
            print_f_io_file(file, c"Feedback updated from deoptimization at ".as_ptr(), rt::va!());
            rt::object!(outstr = OFStream::construct(file));
            SourcePosition::print_code(
                &Self::get_deopt_info(this).position,
                outstr as *mut ostream,
                optimized_code.deref(),
            );
            print_f_io_file(
                file,
                c", %s\n".as_ptr(),
                rt::va!(deoptimize_reason_to_string(Self::get_deopt_info(this).deopt_reason)),
            );
        }
    }

    pub unsafe fn queue_value_for_materialization(
        this: *mut Self,
        output_address: usize,
        obj: TaggedObject,
        iterator: *const TranslatedFrameIterator,
    ) {
        if obj.base.eq(ReadOnlyRoots::from_isolate((*this).isolate).arguments_marker().base.base.base) {
            vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::push_back_move_4(
                &raw mut (*this).values_to_materialize,
                &mut ValueToMaterialize { output_slot_address: output_address, value: *iterator },
            );
        }
    }

    pub unsafe fn queue_feedback_vector_for_materialization(
        this: *mut Self,
        output_address: usize,
        iterator: *const TranslatedFrameIterator,
    ) {
        vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::push_back_move_4(
            &raw mut (*this).feedback_vector_to_materialize,
            &mut ValueToMaterialize { output_slot_address: output_address, value: *iterator },
        );
    }

    pub unsafe fn compute_input_frame_above_fp_fixed_size(this: *const Self) -> u32 {
        let mut fixed_size = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32;
        fixed_size = fixed_size.wrapping_add(Self::compute_incoming_argument_size((*this).compiled_code));
        fixed_size
    }
}

/// Get the actual deopt call PC from the return address of the deopt, which
/// points to immediately after the deopt call).
///
/// See also the Deoptimizer constructor.
pub unsafe fn get_deopt_call_pc_from_return_pc(return_pc: usize, code: Tagged<Code>) -> usize {
    let deopt_data = Code::deoptimization_data(code.arrow());
    let deopt_start = Code::instruction_start(code.arrow())
        .wrapping_add(DeoptimizationData::deopt_exit_start(deopt_data.arrow()).value() as usize);
    let eager_deopt_count = DeoptimizationData::eager_deopt_count(deopt_data.arrow()).value();
    let lazy_deopt_start =
        deopt_start.wrapping_add(eager_deopt_count.wrapping_mul(*EAGER_DEOPT_EXIT_SIZE.p()) as usize);
    // The deoptimization exits are sorted so that lazy deopt exits appear
    // after eager deopts.
    const {
        assert!(
            DeoptimizeKind::Lazy as i32 == LAST_DEOPTIMIZE_KIND as i32,
            "lazy deopts are expected to be emitted last"
        )
    };
    if return_pc <= lazy_deopt_start {
        return_pc.wrapping_sub(*EAGER_DEOPT_EXIT_SIZE.p() as usize)
    } else {
        return_pc.wrapping_sub(*LAZY_DEOPT_EXIT_SIZE.p() as usize)
    }
}

impl Deoptimizer {
    pub unsafe fn compute_input_frame_size(this: *const Self) -> u32 {
        // The fp-to-sp delta already takes the context, constant pool pointer and the
        // function into account so we have to avoid double counting them.
        let fixed_size_above_fp = Self::compute_input_frame_above_fp_fixed_size(this);
        let result = fixed_size_above_fp.wrapping_add((*this).fp_to_sp_delta as u32);
        let stack_slots = Code::stack_slots((*this).compiled_code.arrow());
        if Code::is_maglevved((*this).compiled_code.arrow()) && !(*this).deoptimizing_throw {
            // Maglev code can deopt in deferred code which has spilled registers across
            // the call. These will be included in the fp_to_sp_delta, but the expected
            // frame size won't include them, so we need to check for less-equal rather
            // than equal. For deoptimizing throws, these will have already been trimmed
            // off.
            check_le_3!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
            // With slow asserts we can check this exactly, by looking up the safepoint.
            if FlagValues::ENABLE_SLOW_ASSERTS.to_bool() {
                let deopt_call_pc = get_deopt_call_pc_from_return_pc((*this).from, (*this).compiled_code);
                rt::local!(
                    table = MaglevSafepointTable::construct_with_isolate(
                        (*this).isolate,
                        deopt_call_pc,
                        (*this).compiled_code
                    )
                );
                let safepoint = MaglevSafepointTable::find_entry(table, deopt_call_pc);
                let extra_spills = MaglevSafepointEntry::num_extra_spill_slots(&raw const safepoint) as u32;
                check_eq_2!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32).wrapping_add(extra_spills * SYSTEM_POINTER_SIZE as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp + extra_spills * kSystemPointerSize == result");
            }
        } else {
            // TurboFan code can be deopted right after fast API calls, when parameters
            // may still be on the stack.
            // TODO(422364570): Find a way to get the exact stack size here, and then
            // use the `CHECK_EQ` here instead of `CHECK_LE`, similar to what Maglev
            // does.
            check_le_3!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
        }
        result
    }

    pub unsafe fn compute_incoming_argument_size(code: Tagged<Code>) -> u32 {
        let parameter_slots = Code::parameter_count(code.arrow()) as i32;
        (parameter_slots * SYSTEM_POINTER_SIZE) as u32
    }

    pub unsafe fn compute_deopt_info(code: Tagged<Code>, pc: usize) -> DeoptimizerDeoptInfo {
        check!(
            Code::instruction_start(code.arrow()) <= pc && pc <= Code::instruction_end(code.arrow()),
            c"code->instruction_start() <= pc && pc <= code->instruction_end()"
        );
        let mut position = SourcePosition::unknown();
        let mut reason = DeoptimizeReason::Unknown;
        let mut deopt_id = NO_DEOPTIMIZATION_ID;
        let mask = RelocInfo::mode_mask(RelocInfoMode::DEOPT_REASON)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_ID)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_SCRIPT_OFFSET)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_INLINING_ID)
            | RelocInfo::mode_mask(RelocInfoMode::DEOPT_NODE_ID);
        rt::local!(it = RelocIterator::construct_with_code(code, mask));
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>)
            && RelocInfo::pc(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>)) < pc
        {
            RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>)
            && RelocInfo::pc(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>)) == pc
        {
            let info = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
            if matches!(RelocInfo::rmode(info), RelocInfoMode::DEOPT_SCRIPT_OFFSET) {
                let script_offset = RelocInfo::data(info) as i32;
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
                let inlining_id =
                    RelocInfo::data(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>))
                        as i32;
                position = SourcePosition::new(script_offset, inlining_id);
            } else if matches!(RelocInfo::rmode(info), RelocInfoMode::DEOPT_ID) {
                deopt_id = RelocInfo::data(info) as i32;
            } else if matches!(RelocInfo::rmode(info), RelocInfoMode::DEOPT_REASON) {
                reason = DeoptimizeReason::from_raw(RelocInfo::data(info) as u8);
            }
            RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
        {
            let mut v = rt::room!(DeoptimizerDeoptInfo);
            v.position = position;
            v.deopt_id = deopt_id;
            v.deopt_reason = reason;
            v
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/deoptimizer/deoptimizer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
