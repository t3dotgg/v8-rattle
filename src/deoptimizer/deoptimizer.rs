// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimizer.cc, src/deoptimizer/deoptimizer.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::lib::array::array;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::deque::deque;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, optional_2, optional_3};
use crate::lib::ostream::{print_i8, print_str};
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::stack::stack;
use crate::lib::string::string;
use crate::lib::unordered_map::eq;
use crate::lib::utility::PairWasmCode;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::bounds::is_in_range;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::{
    check, check_3, check_eq, check_eq_3, check_ge, check_ge_2, check_gt, check_gt_2, check_le, check_lt, check_null,
    check_with_msg, fatal, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::memory::{memory, read_unaligned_value};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::PerformHeapLimitCheck;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineType, is_any_tagged};
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTable;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator};
use crate::src::codegen::safepoint_table::SafepointTable;
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
    JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, RETURN_REGISTER0,
    RETURN_REGISTER1, ROOT_REGISTER, argument_padding_slots, register_name,
};
use crate::src::common::globals::{
    ACQUIRE_LOAD, BlockingBehavior, CachedTieringDecision, ConcurrencyMode, DeoptimizeKind, FP_ON_STACK_SIZE,
    GarbageCollectionReason, LAST_DEOPTIMIZE_KIND, MAX_UINT32, NO_DEOPTIMIZATION_ID, NO_SOURCE_POSITION,
    PC_ON_STACK_SIZE, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE, js_parameter_count,
    kJSArgcReceiverSlots,
};
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_translated_frame_iterator, cmp_ge_impl_u32};
use crate::src::copies::lib::memory::make_unique_safepoint_scope;
use crate::src::copies::lib::optional::eq_value_code_kind;
use crate::src::deoptimizer::deoptimize_reason::{
    DeoptimizeReason, LazyDeoptimizeReason, deoptimize_reason_to_string,
    deoptimize_reason_to_string_lazy_deoptimize_reason, is_deoptimization_without_code_invalidation,
};
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::frame_description::FrameDescription;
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
    JavaScriptFrame, StackFrame, StackFrameIterator, StackFrameType, UnoptimizedFrameInfo,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::heap::heap::GCFlag;
use crate::src::heap::safepoint::{SafepointKind, SafepointScope};
use crate::src::heap::spaces::ObjectIterator;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::log::{TimerEventDeoptimizeCode, TimerEventScope};
use crate::src::objects::tagged_impl;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize};
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationFrameTranslationIterator, DeoptimizationLiteral,
};
use crate::src::objects::heap_object::{HeapObject, is_feedback_vector, is_js_function_heap_object};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsInstructionStream, Object, short_print};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{BytecodeOffset, printf, printf_io_file};
use crate::src::wasm::baseline::liftoff_assembler::print_liftoff_var_state;
use crate::src::wasm::baseline::liftoff_compiler::{LiftoffOptions, LocationKindForDeopt, execute_liftoff_compilation};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarStateLocation;
use crate::src::wasm::compilation_environment::CompilationEnv;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_compiler::initial_tiering_budget;
use crate::src::wasm::signature_hashing::iterate_signature_impl_function_sig_dummy_result_collector;
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeKind, WasmCodeRefScope};
use crate::src::wasm::wasm_deopt_data::WasmDeoptView;
use crate::src::wasm::wasm_engine::{get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_linkage::FP_RETURN_REGISTERS;
use crate::src::wasm::wasm_module::declared_function_index;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_tier::ForDebugging;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::NULL_ADDRESS, src::codegen::interface_descriptors::StackArgumentOrder,
    src::objects::heap_object::is_code_heap_object, src::objects::heap_object::is_js_function,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer {
    pub isolate: Ptr<Isolate>,
    pub function: Tagged<JSFunction>,
    pub compiled_code: Tagged<Code>,
    pub compiled_optimized_wasm_code: Ptr<WasmCode>,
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
    pub input: Ptr<FrameDescription>,
    /// Number of output frames.
    pub output_count: i32,
    /// Array of output frame descriptions.
    pub output: Ptr<Ptr<FrameDescription>>,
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
    pub disallow_sandbox_access: optional_3<DisallowSandboxAccess>,
    /// Note: This is intentionally not a unique_ptr s.t. the Deoptimizer
    /// satisfies is_standard_layout, needed for offsetof().
    pub trace_scope: Ptr<CodeTracerScope>,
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
    pub unsafe fn get_deopt_info(&self) -> DeoptimizerDeoptInfo {
        if self.deopt_info.deopt_id == DeoptimizerDeoptInfo::UNINITILIZED_DEOPT_ID {
            self.m().deopt_info = Self::compute_deopt_info(self.compiled_code, self.from);
        }
        self.deopt_info
    }

    #[inline]
    pub unsafe fn deopt_kind(&self) -> DeoptimizeKind { self.deopt_kind }

    #[inline]
    // DCHECK_NE(code_validity, CodeValidity::kUnknown);
    pub unsafe fn code_validity(&self) -> CodeValidity { self.code_validity }

    #[inline]
    pub unsafe fn output_count(&self) -> i32 { self.output_count }

    /// Where the deopt exit occurred *in the outermost frame*, i.e in the
    /// function we generated OSR'd code for. If the deopt occurred in an inlined
    /// function, this would point at the corresponding outermost Call bytecode.
    #[inline]
    pub unsafe fn bytecode_offset_in_outermost_frame(&self) -> BytecodeOffset {
        self.bytecode_offset_in_outermost_frame
    }

    pub unsafe fn make_plain(p0: usize, p1: u8, p2: usize, p3: i32, p4: *mut Isolate) -> *mut Self {
        Self::make(p0, DeoptimizeKind::from_raw(p1), p2, p3, Ptr::new(p4)).raw()
    }

    pub unsafe fn compute_output_frames_plain(p0: *mut Self) { Self::compute_output_frames(Ptr::new(p0)) }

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
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    pub const MAX_NUMBER_OF_ENTRIES: i32 = 16384;

    /// This marker is passed to Deoptimizer::New as {deopt_exit_index} on
    /// platforms that have fixed deopt sizes. The actual deoptimization id is then
    /// calculated from the return address.
    pub const FIXED_EXIT_SIZE_MARKER: u32 = MAX_UINT32;

    /// Tracing.
    #[inline]
    pub unsafe fn tracing_enabled(&self) -> bool { !self.trace_scope.is_null() }

    #[inline]
    pub unsafe fn verbose_tracing_enabled(&self) -> bool {
        V8_FLAGS.trace_deopt_verbose.to_value() && self.tracing_enabled()
    }

    #[inline]
    pub unsafe fn trace_scope(&self) -> Ptr<CodeTracerScope> { self.trace_scope }

    #[inline]
    pub unsafe fn verbose_trace_scope(&self) -> Ptr<CodeTracerScope> {
        if V8_FLAGS.trace_deopt_verbose.to_value() { self.trace_scope() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn is_restart_frame(&self) -> bool { self.restart_frame_index >= 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizableCodeIterator {
    pub isolate: Ptr<Isolate>,
    pub safepoint_scope: unique_ptr<SafepointScope, default_delete<SafepointScope>>,
    pub object_iterator: unique_ptr<ObjectIterator, default_delete<ObjectIterator>>,
    pub state: DeoptimizableCodeIteratorEnum,
}

impl DeoptimizableCodeIterator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_iterator.destroy::<(), (), (), ()>();
        self.safepoint_scope.destroy::<(), (), (), ()>();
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
    unsafe fn destroy(this: *mut DeoptimizableCodeIterator) { DeoptimizableCodeIterator::destroy(&*this) }
}

impl DeoptimizableCodeIterator {
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        Self {
            isolate,
            safepoint_scope: make_unique_safepoint_scope(
                isolate,
                if isolate.is_shared_space_isolate() { SafepointKind::Global } else { SafepointKind::Isolate },
            ),
            object_iterator: isolate.heap_mut().code_space().get_object_iterator(isolate.heap_mut()),
            state: Self::ITERATING_CODE_SPACE,
        }
    }

    pub unsafe fn next(&self) -> Tagged<Code> {
        loop {
            let object = self.object_iterator.next();
            if object.is_null() {
                // No objects left in the current iterator, try to move to the next space
                // based on the state.
                let on = self.state;
                match on {
                    Self::ITERATING_CODE_SPACE => {
                        self.object_iterator.assign_move::<(), (), ()>(Ptr::to(
                            &mut rt::scoped(
                                self.isolate.heap_mut().code_lo_space().get_object_iterator(self.isolate.heap_mut()),
                            )
                            .0,
                        ));
                        self.m().state = Self::ITERATING_CODE_LO_SPACE;
                        continue;
                    }
                    Self::ITERATING_CODE_LO_SPACE | Self::DONE => {
                        if on == Self::ITERATING_CODE_LO_SPACE {
                            // No other spaces to iterate, so clean up and we're done. Keep the
                            // object iterator so that it keeps returning null on Next(), to avoid
                            // needing to branch on state before the while loop, but drop the
                            // safepoint scope since we no longer need to stop the heap from
                            // moving.
                            self.safepoint_scope.reset::<(), (), (), ()>(Ptr::null());
                            self.m().state = Self::DONE;
                        }
                        return Tagged::new();
                    }
                    _ => {}
                }
            }
            let istream = sbx_cast::<InstructionStream, _, CastTraitsInstructionStream>(trusted_cast::<
                TrustedObject,
                HeapObject,
                _,
                Tagged<TrustedObject>,
            >(object));
            let mut code = <Tagged<Code>>::new();
            if !istream.try_get_code(code.p(), ACQUIRE_LOAD) {
                continue;
            }
            if !code_kind_can_deoptimize(code.kind()) {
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
    pub deoptimizer: Ptr<Deoptimizer>,
    pub frame: Ptr<FrameDescription>,
    pub trace_scope: Ptr<CodeTracerScope>,
    pub top_offset: u32,
}

impl FrameWriter {
    #[inline]
    pub unsafe fn new(
        deoptimizer: Ptr<Deoptimizer>,
        frame: Ptr<FrameDescription>,
        trace_scope: Ptr<CodeTracerScope>,
    ) -> Self {
        Self { deoptimizer, frame, trace_scope, top_offset: frame.get_frame_size() }
    }

    #[inline]
    pub unsafe fn push_raw_value(&self, value: isize, debug_hint: Ptr<i8>) {
        self.push_value(value);
        if !self.trace_scope.is_null() {
            self.debug_print_output_value(value, debug_hint);
        }
    }

    #[inline]
    pub unsafe fn push_raw_object(&self, obj: TaggedObject, debug_hint: Ptr<i8>) {
        let value = obj.ptr() as isize;
        self.push_value(value);
        if !self.trace_scope.is_null() {
            self.debug_print_output_object(obj, self.top_offset, debug_hint);
        }
    }

    /// There is no check against the allowed addresses for bottommost frames, as
    /// the caller's pc could be anything. The caller's pc pushed here should never
    /// be re-signed.
    #[inline]
    pub unsafe fn push_bottommost_caller_pc(&self, pc: isize) {
        self.m().top_offset = self.top_offset.wrapping_sub(PC_ON_STACK_SIZE as u32);
        self.frame.set_frame_slot(self.top_offset, pc);
        self.debug_print_output_pc(pc, c"bottommost caller's pc\n".p());
    }

    #[inline]
    pub unsafe fn push_approved_caller_pc(&self, pc: isize) {
        self.m().top_offset = self.top_offset.wrapping_sub(PC_ON_STACK_SIZE as u32);
        self.frame.set_caller_pc(self.top_offset, pc);
        self.debug_print_output_pc(pc, c"caller's pc\n".p());
    }

    #[inline]
    pub unsafe fn push_caller_fp(&self, fp: isize) {
        self.m().top_offset = self.top_offset.wrapping_sub(FP_ON_STACK_SIZE as u32);
        self.frame.set_caller_fp(self.top_offset, fp);
        self.debug_print_output_value(fp, c"caller's fp\n".p());
    }

    #[inline]
    pub unsafe fn push_translated_value(
        &self,
        iterator: Ptr<TranslatedFrameIterator>,
        debug_hint: Ptr<i8>,
    ) -> TaggedObject {
        let _cmp = cmp_ge_impl_u32(self.top_offset, SYSTEM_POINTER_SIZE);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= kSystemPointerSize");
        self.m().top_offset = self.top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        self.write_translated_value_at(self.top_offset, iterator, debug_hint)
    }

    #[inline]
    pub unsafe fn push_translated_context(&self, iterator: Ptr<TranslatedFrameIterator>) {
        let obj = self.push_translated_value(iterator, c"context".p());
        // The context slot of a StandardFrame shares its offset with the frame
        // type marker of a TypedFrame, so it must never contain a Smi marker.
        sbxcheck!(is_heap_object(obj), c"IsHeapObject(obj)");
    }

    #[inline]
    pub unsafe fn push_feedback_vector_for_materialization(&self, iterator: Ptr<TranslatedFrameIterator>) {
        // Push a marker temporarily.
        self.push_raw_object(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.deoptimizer.isolate()).arguments_marker().base.base.base,
            ),
            c"feedback vector".p(),
        );
        self.deoptimizer.queue_feedback_vector_for_materialization(self.output_address(self.top_offset), iterator);
    }

    #[inline]
    pub unsafe fn push_stack_js_arguments(&self, iterator: Ptr<TranslatedFrameIterator>, parameters_count: i32) {
        // Walk values forward (receiver first, argN last) and write each into its
        // destination slot. The layout matches a reverse-push: receiver lands at
        // the lowest offset and argN at the highest. This avoids buffering
        // iterators in a temporary vector.
        let _cmp = cmp_ge_impl_u32(self.top_offset, parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE));
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= parameters_count * kSystemPointerSize");
        let final_top_offset = self.top_offset.wrapping_sub(parameters_count.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
        let mut i: i32 = 0;
        while i < parameters_count {
            let slot_offset = final_top_offset.wrapping_add(i.wrapping_mul(SYSTEM_POINTER_SIZE) as u32);
            self.write_translated_value_at(slot_offset, iterator, c"stack parameter".p());
            i += 1;
            iterator.inc();
        }
        self.m().top_offset = final_top_offset;
    }

    #[inline]
    pub unsafe fn top_offset(&self) -> u32 { self.top_offset }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<FrameDescription> { self.frame }

    #[inline]
    pub unsafe fn push_value(&self, value: isize) {
        let _cmp = cmp_ge_impl_u32(self.top_offset, 0);
        rt::check!(_cmp, v8_fatal, c"top_offset_ >= 0");
        self.m().top_offset = self.top_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        self.frame.set_frame_slot(self.top_offset, value);
    }

    #[inline]
    pub unsafe fn output_address(&self, output_offset: u32) -> usize {
        let output_address = (self.frame.get_top() as usize).wrapping_add(output_offset as usize);
        output_address
    }

    #[inline]
    pub unsafe fn write_translated_value_at(
        &self,
        offset: u32,
        iterator: Ptr<TranslatedFrameIterator>,
        debug_hint: Ptr<i8>,
    ) -> TaggedObject {
        let obj = iterator.get_raw_value();
        self.frame.set_frame_slot(offset, obj.ptr() as isize);
        if !self.trace_scope.is_null() {
            self.debug_print_output_object(obj, offset, debug_hint);
            printf_io_file(self.trace_scope.file(), c" (input #%d)\n".p(), rt::va!(iterator.input_index()));
        }
        self.deoptimizer.queue_value_for_materialization(self.output_address(offset), obj, iterator);
        obj
    }

    #[inline]
    pub unsafe fn debug_print_output_value(&self, value: isize, debug_hint: Ptr<i8>) {
        if !self.trace_scope.is_null() {
            printf_io_file(
                self.trace_scope.file(),
                c"    0x%012lx: [top + %3d] <- 0x%012lx ;  %s".p(),
                rt::va!(self.output_address(self.top_offset), self.top_offset, value, debug_hint),
            );
        }
    }

    #[inline]
    pub unsafe fn debug_print_output_pc(&self, value: isize, debug_hint: Ptr<i8>) {
        self.debug_print_output_value(value, debug_hint);
    }

    #[inline]
    pub unsafe fn debug_print_output_object(&self, obj: TaggedObject, output_offset: u32, debug_hint: Ptr<i8>) {
        if !self.trace_scope.is_null() {
            printf_io_file(
                self.trace_scope.file(),
                c"    0x%012lx: [top + %3d] <- ".p(),
                rt::va!(self.output_address(output_offset), output_offset),
            );
            if is_smi_object(obj) {
                printf_io_file(
                    self.trace_scope.file(),
                    c"0x%012lx <Smi %d>".p(),
                    rt::va!(obj.ptr(), cast::<Smi, Object, _, TaggedSmi>(obj).value()),
                );
            } else {
                short_print(obj, self.trace_scope.file());
            }
            printf_io_file(self.trace_scope.file(), c" ;  %s".p(), rt::va!(debug_hint));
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
        isolate: Ptr<Isolate>,
    ) -> Ptr<Self> {
        // This is zero for wasm.
        let function: Tagged<JSFunction> = if raw_function != 0 {
            cast::<JSFunction, Object, _, Tagged<JSFunction>>(TaggedObject::with_usize(raw_function))
        } else {
            <Tagged<JSFunction>>::new()
        };
        let deoptimizer = Malloced::operator_new(size_of::<Self>()).cast::<Self>();
        deoptimizer.construct(isolate, function, kind, from, fp_to_sp_delta);
        rt::dcheck!(!deoptimizer.is_null());
        isolate.set_current_deoptimizer(deoptimizer);
        deoptimizer
    }

    pub unsafe fn grab(isolate: Ptr<Isolate>) -> Ptr<Self> {
        let result = isolate.get_and_clear_current_deoptimizer();
        result.delete_frame_descriptions();
        result
    }

    /// Delete and deregister the deoptimizer from the current isolate. Returns the
    /// count of output (liftoff) frames that were constructed by the deoptimizer.
    pub unsafe fn delete_for_wasm(isolate: Ptr<Isolate>) -> usize {
        // The deoptimizer disallows garbage collections.
        // DCHECK(!AllowGarbageCollection::is_allowed());
        let deoptimizer = Self::grab(isolate);
        let output_count = deoptimizer.output_count();
        if !deoptimizer.is_null() {
            deoptimizer.destroy();
            Malloced::operator_delete(deoptimizer.cast());
        }
        // Now garbage collections are allowed again.
        // DCHECK(AllowGarbageCollection::is_allowed());
        output_count as usize
    }

    /// The returned object with information on the optimized frame needs to be
    /// freed before another one can be generated.
    pub unsafe fn debugger_inspectable_frame(
        frame: Ptr<JavaScriptFrame>,
        jsframe_index: i32,
        isolate: Ptr<Isolate>,
    ) -> Ptr<DeoptimizedFrameInfo> {
        check!(frame.is_optimized_js(), c"frame->is_optimized_js()");
        rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
        translated_values.prepare(frame.fp());
        let mut frame_it = translated_values.end();
        let mut counter = jsframe_index;
        let mut it = translated_values.begin();
        while it != translated_values.end() {
            if TranslatedFrame::is_java_script_frame(it.kind()) {
                if counter == 0 {
                    frame_it = it;
                    break;
                }
                counter = counter.wrapping_sub(1);
            }
            it = it.add(1);
        }
        check!(frame_it != translated_values.end(), c"frame_it != translated_values.end()");
        // We only include JavaScriptBuiltinContinuation frames above to get the
        // counting right.
        let _cmp = matches!(frame_it.kind(), TranslatedFrameKind::UnoptimizedFunction);
        rt::check!(_cmp, v8_fatal, c"frame_it->kind() == TranslatedFrame::kUnoptimizedFunction");
        let info = Malloced::operator_new(size_of::<DeoptimizedFrameInfo>()).cast::<DeoptimizedFrameInfo>();
        info.construct(translated_values, frame_it, isolate);
        info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivationsFinder {
    pub base: ThreadVisitor,
}

rt::derives!(ActivationsFinder, base: ThreadVisitor);

impl ActivationsFinder {
    #[inline]
    pub unsafe fn destroy(&self) { ThreadVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(topmost_optimized_code: Tagged<GcSafeCode>, safe_to_deopt_topmost_optimized_code: bool) -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.vptr = Ptr::new(rt::table!(ACTIVATIONS_FINDER_VTABLE));
        this
    }

    /// Find the frames with activations of codes marked for deoptimization, search
    /// for the trampoline to the deoptimizer call respective to each code, and use
    /// it to replace the current pc on the stack.
    #[inline]
    pub unsafe fn visit_thread(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        rt::local!(it = StackFrameIterator::construct_with_thread_local_top(isolate, top));
        while !it.done() {
            if it.frame().is_optimized_js() {
                let code = it.frame().gc_safe_lookup_code();
                if code_kind_can_deoptimize(code.kind()) && code.marked_for_deoptimization() {
                    // Obtain the trampoline to the deoptimizer call.
                    let trampoline_pc: i32 = if code.is_maglevved() {
                        let safepoint = MaglevSafepointTable::find_entry_isolate(isolate, code, it.frame().pc());
                        safepoint.trampoline_pc()
                    } else {
                        let pc = it.frame().maybe_unauthenticated_pc();
                        rt::object!(table = SafepointTable::construct_with_isolate_gc_safe_code(isolate, pc, code));
                        let safepoint = table.find_entry_no_stack_slots(pc);
                        safepoint.trampoline_pc()
                    };
                    // TODO(saelo): currently we have to use full pointer comparison as
                    // builtin Code is still inside the sandbox while runtime-generated
                    // Code is in trusted space.
                    // DCHECK_IMPLIES(code.safe_equals(topmost), safe_to_deopt);
                    const { assert!(SafepointEntryBase::NO_TRAMPOLINE_PC == -1) };
                    check_ge!(trampoline_pc, 0, c"trampoline_pc >= 0");
                    let new_pc = code.instruction_start().wrapping_add(trampoline_pc as usize);
                    if it.frame().in_fast_c_call() {
                        // Fast C calls call directly to C++, so there may not be a return
                        // address on the stack. Instead we patch the code after the call.
                        // For C calls the caller has to pop parameters off the stack. This
                        // has to happen before deoptimization. Therefore we add the offset
                        // here that is needed for popping the arguments.
                        let pc = *it.frame().pc_address();
                        Deoptimizer::patch_to_jump(pc, new_pc);
                    } else if FlagValues::CET_COMPATIBLE.to_value() {
                        let pc = *it.frame().pc_address();
                        Deoptimizer::patch_to_jump(pc, new_pc);
                    } else {
                        // Replace the current pc on the stack with the trampoline.
                        // TODO(v8:10026): avoid replacing a signed pointer.
                        let pc_addr = it.frame().pc_address();
                        PointerAuthentication::replace_pc(pc_addr, new_pc, SYSTEM_POINTER_SIZE);
                    }
                }
            }
            it.advance();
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
        type_info: ptr::null(),
        slots: ActivationsFinderVtable {
            visit_thread: |p0, p1, p2| unsafe { (*p0).visit_thread(Ptr::new(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl Deoptimizer {
    /// Deoptimizes all optimized code that has been previously marked
    /// (via code->set_marked_for_deoptimization) and unlinks all functions that
    /// refer to that code.
    /// Replace pc on the stack for codes marked for deoptimization.
    pub unsafe fn deoptimize_marked_code(isolate: Ptr<Isolate>) {
        let topmost_optimized_code = <Tagged<GcSafeCode>>::new();
        let safe_to_deopt_topmost_optimized_code = false;
        let mut visitor = ActivationsFinder::new(topmost_optimized_code, safe_to_deopt_topmost_optimized_code);
        // Iterate over the stack of this thread.
        visitor.visit_thread(isolate, isolate.thread_local_top_mut());
        // In addition to iterate over the stack of this thread, we also
        // need to consider all the other threads as they may also use
        // the code currently beings deoptimized.
        isolate.thread_manager().iterate_archived_threads(visitor.p().cast());
    }

    pub unsafe fn deoptimize_all(isolate: Ptr<Isolate>) {
        rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
        Self::trace_deopt_all(isolate);
        isolate.abort_concurrent_optimization(BlockingBehavior::Block);
        // Mark all code, then deoptimize.
        {
            rt::scoped!(DeoptimizableCodeIterator, it = DeoptimizableCodeIterator::new(isolate));
            let mut code = it.next();
            while !code.base.is_null() {
                code.set_marked_for_deoptimization_isolate(isolate, LazyDeoptimizeReason::Debugger);
                code = it.next();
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
        function
            .reset_if_code_flushed(isolate, Ptr::to(&mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0));
        rt::dcheck!(!code.base.is_null());
        if code_kind_can_deoptimize(code.kind()) {
            // Mark the code for deoptimization and unlink any functions that also
            // refer to that code. The code cannot be shared across native contexts,
            // so we only need to search one.
            code.set_marked_for_deoptimization_isolate(isolate, reason);
            Self::deoptimize_marked_code(isolate);
        }
    }

    /// Deoptimizes all optimized code that implements the given function (whether
    /// directly or inlined).
    pub unsafe fn deoptimize_all_optimized_code_with_function(
        isolate: Ptr<Isolate>,
        function: DirectHandle<SharedFunctionInfo>,
    ) {
        rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
        // Wait for ongoing compilation jobs to complete and finalize them. If we
        // aborted ongoing jobs, we would risk aborting unrelated jobs, and if we're
        // e.g. stepping a lot, this could lead to abort loops.
        if isolate.concurrent_recompilation_enabled() {
            isolate.optimizing_compile_dispatcher().wait_until_compilation_jobs_done();
            isolate.optimizing_compile_dispatcher().install_optimized_functions();
            if isolate.maglev_concurrent_dispatcher().is_enabled() {
                isolate.maglev_concurrent_dispatcher().await_compile_jobs();
                isolate.maglev_concurrent_dispatcher().finalize_finished_jobs();
            }
        }
        // Mark all code that inlines this function, then deoptimize.
        let mut any_marked = false;
        {
            rt::scoped!(DeoptimizableCodeIterator, it = DeoptimizableCodeIterator::new(isolate));
            let mut code = it.next();
            while !code.base.is_null() {
                if code.inlines(function.deref()) {
                    code.set_marked_for_deoptimization_isolate(isolate, LazyDeoptimizeReason::Debugger);
                    any_marked = true;
                }
                code = it.next();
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
    pub unsafe fn ensure_valid_return_address(isolate: Ptr<Isolate>, address: usize) -> usize {
        // TODO(42201233): We should make sure everything here we use for validation
        // (builtins array, code object, and offset values) are not writable.
        let builtins = isolate.builtins();
        let heap = isolate.heap_mut();
        if builtins
            .code(builtin::InterpreterEnterAtBytecode)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::InterpreterEnterAtNextBytecode)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::ContinueToCodeStubBuiltinWithResult)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::ContinueToCodeStubBuiltin)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::ContinueToJavaScriptBuiltinWithResult)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::ContinueToJavaScriptBuiltin)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::RestartFrameTrampoline)
            .instruction_start()
            .wrapping_add(heap.deopt_pc_offset_after_adapt_shadow_stack().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::JSConstructStubGeneric)
            .instruction_start()
            .wrapping_add(heap.construct_stub_create_deopt_pc_offset().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        if builtins
            .code(builtin::InterpreterPushArgsThenFastConstructFunction)
            .instruction_start()
            .wrapping_add(heap.construct_stub_invoke_deopt_pc_offset().value() as usize)
            .wrapping_sub(*ADAPT_SHADOW_STACK_OFFSET_TO_SUBTRACT.p() as usize)
            == address
        {
            return address;
        }
        // NotifyDeoptimized is used for continuation.
        if builtins.code(builtin::NotifyDeoptimized).instruction_start() == address {
            return address;
        }
        if V8_FLAGS.wasm_growable_stacks.to_value()
            && Builtins::EntryOf(builtin::WasmReturnFromSegment, isolate) == address
        {
            return address;
        }
        if V8_FLAGS.wasm_deopt.to_value() && !get_wasm_code_manager().lookup_code_isolate(isolate, address).is_null() {
            // TODO(42204618): This does not check for the PC being a valid "deopt
            // point" but could be any arbitrary address inside a wasm code object
            // (including pointing into the middle of an instruction).
            return address;
        }
        check_with_msg!(false, c"Not allowed return address");
        rt::unreachable()
    }

    pub unsafe fn compute_output_frames(deoptimizer: Ptr<Self>) { deoptimizer.do_compute_output_frames(); }

    pub unsafe fn message_for(kind: DeoptimizeKind) -> Ptr<i8> {
        match kind {
            DeoptimizeKind::Eager => c"deopt-eager".p(),
            DeoptimizeKind::LazyAfterFastCall => c"deopt-lazy-after-fastcall".p(),
            DeoptimizeKind::Lazy => c"deopt-lazy".p(),
        }
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        kind: DeoptimizeKind,
        from: usize,
        fp_to_sp_delta: i32,
    ) {
        self.m().isolate = isolate;
        self.m().function = function;
        self.m().compiled_code = <Tagged<Code>>::new();
        self.m().compiled_optimized_wasm_code = Ptr::null();
        self.m().deopt_exit_index = Self::FIXED_EXIT_SIZE_MARKER;
        self.m().bytecode_offset_in_outermost_frame = BytecodeOffset::none();
        self.m().deopt_kind = kind;
        self.m().from = from;
        self.m().fp_to_sp_delta = fp_to_sp_delta;
        self.m().deoptimizing_throw = false;
        self.m().catch_handler_data = -1;
        self.m().catch_handler_pc_offset = -1;
        self.m().restart_frame_index = -1;
        self.m().input = Ptr::null();
        self.m().output_count = 0;
        self.m().output = Ptr::null();
        self.m().caller_frame_top = 0;
        self.m().caller_fp = 0;
        self.m().caller_pc = 0;
        self.m().caller_constant_pool = 0;
        self.m().actual_argument_count = 0;
        self.m().stack_fp = 0;
        self.m().deopt_info = DeoptimizerDeoptInfo::new();
        self.m().code_validity = CodeValidity::Unknown;
        self.translated_state.construct();
        self.m().values_to_materialize = vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::new();
        self.m().feedback_vector_to_materialize = vector::<ValueToMaterialize, allocator<ValueToMaterialize>>::new();
        self.m().disallow_sandbox_access = optional_3::<DisallowSandboxAccess>::new();
        self.m().trace_scope = if V8_FLAGS.trace_deopt.to_value() {
            rt::new_at(
                rt::operator_new(size_of::<CodeTracerScope>()).cast::<CodeTracerScope>(),
                CodeTracerScope::new(isolate.get_code_tracer()),
            )
        } else {
            Ptr::null()
        };
        if isolate.deoptimizer_lazy_throw() {
            let _cmp = matches!(kind, DeoptimizeKind::Lazy);
            rt::check!(_cmp, v8_fatal, c"kind == DeoptimizeKind::kLazy");
            isolate.set_deoptimizer_lazy_throw(false);
            self.m().deoptimizing_throw = true;
        }
        if isolate.debug().is_restart_frame_scheduled() {
            check!(self.deoptimizing_throw, c"deoptimizing_throw_");
            self.m().restart_frame_index = isolate.debug().restart_inline_frame_index();
            check_ge!(self.restart_frame_index, 0, c"restart_frame_index_ >= 0");
            isolate.debug().clear_restart_frame();
        }
        rt::dcheck!(from != NULL_ADDRESS);
        // From now on we should not be accessing any in-sandbox data as all deopt
        // data is trusted and so stored outside the heap.
        if !self.tracing_enabled() {
            // When tracing is enabled, we will print a lot of in-sandbox objects. To
            // avoid needing many AllowSandboxAccess scopes for those, we disable
            // no-sandbox-access enforcement when tracing is enabled.
            self.disallow_sandbox_access
                .emplace_0::<[i8; 31]>(Ptr::new(rt::literal(b"No sandbox access during deopt\0")));
        }
        if V8_FLAGS.wasm_deopt.to_value() && function.base.is_null() {
            let code = get_wasm_code_manager().lookup_code_isolate(isolate, from);
            self.m().compiled_optimized_wasm_code = code;
            rt::dcheck!(!code.is_null());
            let _cmp = matches!(code.kind(), WasmCodeKind::WasmFunction);
            rt::check!(_cmp, v8_fatal, c"code->kind() == wasm::WasmCode::kWasmFunction");
            let deopt_view = WasmDeoptView::new(code.deopt_data());
            let deopt_data = deopt_view.get_deopt_data();
            rt::dcheck!(deopt_data.translation_array_size != 0);
            check_ge_2!(from, deopt_data.deopt_exit_start_offset, c"from >= deopt_data.deopt_exit_start_offset");
            let deopt_exit_offset = from.wrapping_sub(code.instruction_start());
            // All eager deopt exits are calls "at the end" of the code to the builtin
            // generated by DeoptimizationEntry_Eager. These calls have a fixed
            // size kEagerDeoptExitsSize and the deopt data contains the offset of the
            // first such call to the beginning of the code, so we can map any PC of
            // such call to a unique index for this deopt point.
            self.m().deopt_exit_index = rt::div(
                deopt_exit_offset
                    .wrapping_sub(deopt_data.deopt_exit_start_offset as usize)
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
            let sig = code.native_module().module().functions.index(code.index() as usize).sig;
            let mut parameter_stack_slots: i32 = 0;
            let mut return_stack_slots: i32 = 0;
            self.get_wasm_stack_slots_counts(sig, parameter_stack_slots.p(), return_stack_slots.p());
            let input_frame_size = fp_to_sp_delta
                .wrapping_add(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE))
                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP)
                as u32;
            self.m().input = FrameDescription::create(input_frame_size, parameter_stack_slots, self.isolate);
            return;
        }
        self.m().compiled_code = self.isolate.heap_mut().find_code_for_inner_pointer(from);
        rt::dcheck!(!self.compiled_code.base.is_null());
        rt::dcheck!(is_code_heap_object(self.compiled_code.base));
        check!(code_kind_can_deoptimize(self.compiled_code.kind()), c"CodeKindCanDeoptimize(compiled_code_->kind())");
        {
            // Logging the deopt event prints the name and source position of the
            // deoptimizing function, which are read from the in-sandbox
            // SharedFunctionInfo and Script. This only affects the log output and
            // cannot influence the deoptimization itself.
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            self.isolate.logger().code_deopt_event(
                direct_handle_tagged::<Code, _, Handle_2<Code>>(self.compiled_code, self.isolate),
                kind,
                self.from,
                self.fp_to_sp_delta,
            );
        }
        let size = self.compute_input_frame_size();
        let parameter_count = self.compiled_code.parameter_count() as i32;
        self.m().input = FrameDescription::create(size, parameter_count, self.isolate);
        rt::dcheck!(self.deopt_exit_index == Self::FIXED_EXIT_SIZE_MARKER);
        // Calculate the deopt exit index from return address.
        rt::dcheck!(*EAGER_DEOPT_EXIT_SIZE.p() > 0);
        rt::dcheck!(*LAZY_DEOPT_EXIT_SIZE.p() > 0);
        let deopt_data = self.compiled_code.deoptimization_data();
        let deopt_start =
            self.compiled_code.instruction_start().wrapping_add(deopt_data.deopt_exit_start().value() as usize);
        let eager_deopt_count = deopt_data.eager_deopt_count().value();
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
        if self.from <= lazy_deopt_start {
            rt::dcheck!(matches!(kind, DeoptimizeKind::Eager));
            let offset = self.from.wrapping_sub(*EAGER_DEOPT_EXIT_SIZE.p() as usize).wrapping_sub(deopt_start) as i32;
            rt::dcheck!(0 == rt::rem(offset, *EAGER_DEOPT_EXIT_SIZE.p()));
            self.m().deopt_exit_index = rt::div(offset, *EAGER_DEOPT_EXIT_SIZE.p()) as u32;
        } else {
            rt::dcheck!(matches!(kind, DeoptimizeKind::Lazy));
            let offset =
                self.from.wrapping_sub(*LAZY_DEOPT_EXIT_SIZE.p() as usize).wrapping_sub(lazy_deopt_start) as i32;
            rt::dcheck!(0 == rt::rem(offset, *LAZY_DEOPT_EXIT_SIZE.p()));
            self.m().deopt_exit_index =
                eager_deopt_count.wrapping_add(rt::div(offset, *LAZY_DEOPT_EXIT_SIZE.p())) as u32;
        }
    }

    pub unsafe fn function(&self) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(self.function, self.isolate())
    }

    pub unsafe fn compiled_code(&self) -> DirectHandle<Code> {
        <DirectHandle<Code>>::with_object(self.compiled_code, self.isolate())
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.input.is_null() && self.output.is_null());
        // DCHECK_NULL(disallow_garbage_collection);
        // DCHECK(!disallow_sandbox_access.has_value());
        if !self.trace_scope.is_null() {
            self.trace_scope.destroy();
            rt::operator_delete(self.trace_scope.cast::<rt::c_void>());
        }
        self.feedback_vector_to_materialize.destroy();
        self.values_to_materialize.destroy();
        self.translated_state.destroy();
    }

    pub unsafe fn delete_frame_descriptions(&self) {
        if !self.input.is_null() {
            FrameDescription::operator_delete(self.input.cast());
        }
        let mut i: i32 = 0;
        while i < self.output_count {
            if *self.output.offset(i as isize) != self.input {
                let p = *self.output.offset(i as isize);
                if !p.is_null() {
                    FrameDescription::operator_delete(p.cast());
                }
            }
            i += 1;
        }
        if !self.output.is_null() {
            rt::operator_delete_array(self.output.cast::<rt::c_void>());
        }
        self.m().input = Ptr::null();
        self.m().output = Ptr::null();
        self.disallow_sandbox_access.base.reset();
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
    isolate: Ptr<Isolate>,
    translated_frame: Ptr<TranslatedFrame>,
    data_out: Ptr<i32>,
) -> i32 {
    match translated_frame.kind() {
        TranslatedFrameKind::UnoptimizedFunction => {
            let bytecode_offset = translated_frame.bytecode_offset().to_int();
            rt::local!(table = HandlerTable::construct_from_bytecode_array(translated_frame.raw_bytecode_array()));
            let handler_index = table.lookup_handler_index_for_range(bytecode_offset);
            if handler_index == HandlerTable::NO_HANDLER_FOUND {
                return handler_index;
            }
            let index = handler_index as u32;
            *data_out.m() = table.get_range_data(index);
            table.mark_handler_used(index);
            return table.get_range_handler(index);
        }
        TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => return 0,
        _ => {}
    }
    -1
}

pub unsafe fn code_validity_to_string(code_validity: CodeValidity) -> Ptr<i8> {
    match code_validity {
        CodeValidity::Unaffected => c"unaffected".p(),
        CodeValidity::Invalidated => c"invalidated".p(),
        CodeValidity::InvalidatedOsr => c"invalidated-osr".p(),
        CodeValidity::Unknown => c"unknown".p(),
    }
}

impl Deoptimizer {
    pub unsafe fn trace_deopt_begin(&self, optimization_id: i32, bytecode_offset: BytecodeOffset) {
        rt::dcheck!(self.tracing_enabled());
        let file = self.trace_scope().file();
        printf_io_file(
            file,
            c"[bailout (kind: %s, reason: %s): begin. deoptimizing ".p(),
            rt::va!(
                Self::message_for(self.deopt_kind),
                deoptimize_reason_to_string(self.get_deopt_info().deopt_reason)
            ),
        );
        if is_js_function_heap_object(self.function.base) {
            tagged_impl::short_print(self.function.base.base, file);
            printf_io_file(file, c", ".p(), rt::va!());
        }
        tagged_impl::short_print(self.compiled_code.base.base, file);
        // DEBUG
        // DEBUG
        printf_io_file(
            file,
            c", opt id %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, caller SP 0x%012lx, pc 0x%012lx]\n"
                .p(),
            rt::va!(
                optimization_id,
                bytecode_offset.to_int(),
                self.deopt_exit_index,
                self.fp_to_sp_delta,
                self.caller_frame_top,
                self.from
            ),
        );
        if self.verbose_tracing_enabled() && !matches!(self.deopt_kind, DeoptimizeKind::Lazy) {
            printf_io_file(file, c"            ;;; deoptimize at ".p(), rt::va!());
            rt::object!(outstr = OFStream::construct(file));
            self.get_deopt_info().position.print_code(outstr.cast(), self.compiled_code);
            printf_io_file(file, c"\n".p(), rt::va!());
        }
    }

    pub unsafe fn trace_deopt_end(&self, deopt_duration: f64) {
        rt::dcheck!(self.verbose_tracing_enabled());
        printf_io_file(self.trace_scope().file(), c"[bailout end. ".p(), rt::va!());
        if !matches!(self.code_validity, CodeValidity::Unknown) {
            printf_io_file(
                self.trace_scope().file(),
                c"code_invalidation: %s, ".p(),
                rt::va!(code_validity_to_string(self.code_validity())),
            );
        }
        printf_io_file(self.trace_scope().file(), c"took %0.3f ms]\n".p(), rt::va!(deopt_duration));
    }

    /// Tracing.
    pub unsafe fn trace_mark_for_deoptimization(
        isolate: Ptr<Isolate>,
        code: Tagged<Code>,
        reason: LazyDeoptimizeReason,
    ) {
        // `DiscardBaselineCodeVisitor` can discard baseline code for debug purpose,
        // and it may use `MarkForDeoptimization` for interpreting the new stack
        // frame as an interpreter frame, but it does not have deoptimization data.
        if matches!(code.kind(), CodeKind::BASELINE) {
            return;
        }
        // DCHECK(code->uses_deoptimization_data());
        if !V8_FLAGS.trace_deopt.to_value() && !V8_FLAGS.log_deopt.to_value() {
            return;
        }
        let deopt_data = code.deoptimization_data();
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        if V8_FLAGS.trace_deopt.to_value() {
            printf_io_file(scope.file(), c"[marking dependent code ".p(), rt::va!());
            tagged_impl::short_print(code.base.base, scope.file());
            printf_io_file(scope.file(), c" (".p(), rt::va!());
            tagged_impl::short_print(deopt_data.get_shared_function_info().base.base, scope.file());
            printf(
                c") (opt id %d) for deoptimization, reason: %s]\n".p(),
                rt::va!(
                    deopt_data.optimization_id().value(),
                    deoptimize_reason_to_string_lazy_deoptimize_reason(reason)
                ),
            );
        }
        if !V8_FLAGS.log_deopt.to_value() {
            return;
        }
        isolate.logger().code_dependency_change_event(
            code,
            deopt_data.get_shared_function_info(),
            deoptimize_reason_to_string_lazy_deoptimize_reason(reason),
        );
    }

    pub unsafe fn trace_evict_from_optimized_code_cache(
        isolate: Ptr<Isolate>,
        sfi: Tagged<SharedFunctionInfo>,
        reason: Ptr<i8>,
    ) {
        if !V8_FLAGS.trace_deopt_verbose.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(
            scope.file(),
            c"[evicting optimized code marked for deoptimization (%s) for ".p(),
            rt::va!(reason),
        );
        tagged_impl::short_print(sfi.base.base, scope.file());
        printf_io_file(scope.file(), c"]\n".p(), rt::va!());
    }

    pub unsafe fn trace_deopt_all(isolate: Ptr<Isolate>) {
        if !V8_FLAGS.trace_deopt_verbose.to_value() {
            return;
        }
        rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(isolate.get_code_tracer()));
        printf_io_file(scope.file(), c"[deoptimize all code in all contexts]\n".p(), rt::va!());
    }
}

pub unsafe fn compile_with_liftoff_and_get_deopt_info(
    native_module: Ptr<NativeModule>,
    function_index: i32,
    deopt_point: BytecodeOffset,
    is_topmost: bool,
) -> PairWasmCode {
    rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module));
    // We only deopt after the NativeModule is finished, hence wire bytes do not
    // change any more. We can thus hold a non-owning vector here.
    let wire_bytes = native_module.wire_bytes();
    let function = env.module.functions.index(function_index as usize);
    let body = FunctionBody::new(
        function.sig,
        function.code.offset(),
        wire_bytes.begin().offset(function.code.offset() as isize),
        wire_bytes.begin().offset(function.code.end_offset() as isize),
    );
    let for_debugging: ForDebugging =
        if V8_FLAGS.wasm_code_coverage.to_value() { ForDebugging::ForDebugging } else { ForDebugging::NotForDebugging };
    rt::object!(
        WasmCompilationResult,
        result = execute_liftoff_compilation(
            env.p(),
            body.p(),
            Ptr::to(&mut LiftoffOptions {
                func_index: function_index,
                for_debugging,
                counter_updates: native_module.counter_updates(),
                detected_features: Ptr::null(),
                breakpoints: Vector::new(),
                dead_breakpoints: Vector::new(),
                debug_sidetable: Ptr::null(),
                max_steps: Ptr::null(),
                deopt_info_bytecode_offset: deopt_point.to_int() as u32,
                deopt_location_kind: if is_topmost {
                    LocationKindForDeopt::EagerDeopt
                } else {
                    LocationKindForDeopt::InlinedCall
                }
            })
        )
    );
    // Replace the optimized code with the unoptimized code in the
    // WasmCodeManager as a deopt was reached.
    rt::scoped!(UnpublishedWasmCode, compiled_code = native_module.add_compiled_code(result));
    compiled_code.for_deopt = true;
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    // TODO(mliedtke): This might unoptimize functions because they were inlined
    // into a function that now needs to deopt them while the optimized function
    // might have taken different inlining decisions.
    // TODO(mliedtke): The code cache should also be invalidated.
    let wasm_code: Ptr<WasmCode> = {
        rt::object!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            t = native_module.compilation_state().publish_code(vector_of_with_size(compiled_code.p(), 1))
        );
        *t.index_mut(0)
    };
    PairWasmCode::with_u1_4::<_, false, (), (), ()>(wasm_code, result.liftoff_frame_descriptions.p())
}

impl Deoptimizer {
    pub unsafe fn do_compute_wasm_liftoff_frame(
        &self,
        frame: Ptr<TranslatedFrame>,
        native_module: Ptr<NativeModule>,
        wasm_trusted_instance: Tagged<WasmTrustedInstanceData>,
        frame_index: i32,
        shadow_stack: Ptr<stack<isize, deque<isize>>>,
    ) -> Ptr<FrameDescription> {
        // Given inlined frames where function a calls b, b is considered the topmost
        // because b is on top of the call stack! This is aligned with the names used
        // by the JS deopt.
        let is_bottommost = frame_index == 0;
        let is_topmost = self.output_count.wrapping_sub(1) == frame_index;
        // Recompile the liftoff (unoptimized) wasm code for the input frame.
        // TODO(mliedtke): This recompiles every single function even if it never got
        // optimized and exists as a liftoff variant in the WasmCodeManager as we also
        // need to compute the deopt information. Can we avoid some of the extra work
        // here?
        rt::scoped!(
            PairWasmCode,
            parts = compile_with_liftoff_and_get_deopt_info(
                native_module,
                frame.wasm_function_index(),
                frame.bytecode_offset(),
                is_topmost
            )
        );
        let wasm_code = parts.first.p();
        let liftoff_description = parts.second.p();
        // DCHECK(liftoff_description);
        let mut parameter_stack_slots: i32 = 0;
        let mut return_stack_slots: i32 = 0;
        let sig = native_module.module().functions.index(frame.wasm_function_index() as usize).sig;
        self.get_wasm_stack_slots_counts(sig, parameter_stack_slots.p(), return_stack_slots.p());
        // Allocate and populate the FrameDescription describing the output frame.
        let output_frame_size = liftoff_description.total_frame_size as u32;
        let total_output_frame_size = output_frame_size
            .wrapping_add(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as u32)
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32);
        if self.verbose_tracing_enabled() {
            rt::object!(outstream = ostringstream::construct());
            print_i8(
                print_str(
                    print_str(
                        print_str(outstream.cast(), c"  Liftoff stack & register state for function index ".p())
                            .shl_i32(frame.wasm_function_index()),
                        c", frame size ".p(),
                    )
                    .shl_u32(output_frame_size),
                    c", total frame size ".p(),
                )
                .shl_u32(total_output_frame_size),
                b'\n' as i8,
            );
            let mut index: usize = 0;
            let range = liftoff_description.var_state.p();
            for state in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                print_i8(
                    print_liftoff_var_state(
                        print_str(print_str(outstream.cast(), c"     ".p()).shl_usize(index), c": ".p()),
                        *state,
                    ),
                    b'\n' as i8,
                );
                index = index.wrapping_add(1);
            }
            let file = self.trace_scope().file();
            rt::object!(string, t = outstream.str());
            printf_io_file(file, c"%s".p(), rt::va!(t.c_str()));
        }
        let output_frame = FrameDescription::create(total_output_frame_size, parameter_stack_slots, self.isolate());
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
            output_frame.set_frame_slot(output_offset, 0);
            i += 1;
        }
        // Calculate top and update previous caller's pc.
        let top = if is_bottommost {
            self.caller_frame_top.wrapping_sub(total_output_frame_size as isize)
        } else {
            (*self.output.offset(frame_index.wrapping_sub(1) as isize))
                .get_top()
                .wrapping_sub(total_output_frame_size as isize)
        } as usize;
        output_frame.set_top(top as isize);
        let pc = (*wasm_code).instruction_start().wrapping_add(liftoff_description.pc_offset as usize);
        // Sign the PC. Note that for the non-topmost frames the stack pointer at
        // which the PC is stored as the "caller pc" / return address depends on the
        // amount of parameter stack slots of the callee. To simplify the code, we
        // just sign it as if there weren't any parameter stack slots.
        // When building up the next frame we can check and "move" the caller PC by
        // signing it again with the correct stack pointer.
        output_frame.set_pc(PointerAuthentication::sign_and_check_pc(
            self.isolate(),
            pc,
            output_frame.get_top() as usize,
        ) as isize);
        // Sign the previous frame's PC.
        if is_bottommost {
            let old_context = self
                .caller_frame_top
                .wrapping_sub(self.input.parameter_count().wrapping_mul(SYSTEM_POINTER_SIZE) as isize)
                as usize;
            let new_context =
                self.caller_frame_top.wrapping_sub(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as isize)
                    as usize;
            self.m().caller_pc = PointerAuthentication::move_signed_pc(
                self.isolate(),
                self.caller_pc as usize,
                new_context,
                old_context,
            ) as isize;
        } else if parameter_stack_slots != 0 {
            // The previous frame's PC is stored at a different stack slot, so we need
            // to re-sign the PC for the new context (stack pointer).
            let previous_frame = *self.output.offset(frame_index.wrapping_sub(1) as isize);
            let old_context = previous_frame.get_top() as usize;
            let new_context =
                old_context.wrapping_sub(parameter_stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
            let signed_pc = PointerAuthentication::move_signed_pc(
                self.isolate(),
                previous_frame.get_pc() as usize,
                new_context,
                old_context,
            );
            previous_frame.set_pc(signed_pc as isize);
        }
        // Store the caller PC.
        output_offset = output_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        output_frame.set_frame_slot(
            output_offset,
            if is_bottommost {
                self.caller_pc
            } else {
                (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_pc()
            },
        );
        // Store the caller frame pointer.
        output_offset = output_offset.wrapping_sub(SYSTEM_POINTER_SIZE as u32);
        output_frame.set_frame_slot(
            output_offset,
            if is_bottommost {
                self.caller_fp
            } else {
                (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_fp()
            },
        );
        check_eq!(output_frame_size, output_offset, c"output_frame_size == output_offset");
        let base_offset = output_frame_size as i32;
        // Set trusted instance data on output frame.
        output_frame.set_frame_slot(
            base_offset.wrapping_sub(WasmLiftoffFrameConstants::INSTANCE_DATA_OFFSET) as u32,
            wasm_trusted_instance.base.base.ptr() as isize,
        );
        if liftoff_description.trusted_instance.ne(NO_REG.base) {
            output_frame.set_register(
                liftoff_description.trusted_instance.code() as u32,
                wasm_trusted_instance.base.base.ptr() as isize,
            );
        }
        // DCHECK_GE(translated_state.frames().size(), 1);
        let liftoff_iter = liftoff_description.var_state.begin_mut();
        // On 32 bit platforms int64s are represented as 2 values on Turbofan.
        // Liftoff on the other hand treats them as 1 value (a register pair).
        check_eq_3!(
            liftoff_description.var_state.size(),
            frame.get_value_count(),
            c"liftoff_description->var_state.size() == frame.GetValueCount()"
        );
        let mut int64_lowering_is_low = true;
        let begin = frame.begin();
        let end = frame.end();
        while begin.ne(end) {
            let value = begin.deref();
            let mut skip_increase_liftoff_iter = false;
            match liftoff_iter.loc() {
                LiftoffVarStateLocation::IntConst => {
                    if !is64() && matches!(liftoff_iter.kind(), ValueKind::I64) {
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    }
                }
                LiftoffVarStateLocation::Register => {
                    if liftoff_iter.is_gp_reg() {
                        let reg_value: isize = match value.kind() {
                            TranslatedValueKind::Int32 => {
                                let _cmp = matches!(liftoff_iter.kind(), ValueKind::I32);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI32");
                                // Ensure that the upper half is zeroed out.
                                value.int32_value() as u32 as isize
                            }
                            TranslatedValueKind::Tagged => {
                                check!(matches!(liftoff_iter.kind(), ValueKind::Ref) || matches!(liftoff_iter.kind(), ValueKind::RefNull), c"liftoff_iter->kind() == wasm::ValueKind::kRef || liftoff_iter->kind() == wasm::ValueKind::kRefNull");
                                value.raw_literal().ptr() as isize
                            }
                            TranslatedValueKind::Int64 => {
                                let _cmp = matches!(liftoff_iter.kind(), ValueKind::I64);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                                value.int64_value()
                            }
                            _ => unimplemented!(),
                        };
                        output_frame.set_register(liftoff_iter.reg().gp().code() as u32, reg_value);
                    } else if liftoff_iter.is_fp_reg() {
                        match value.kind() {
                            TranslatedValueKind::Double => {
                                let _cmp = matches!(liftoff_iter.kind(), ValueKind::F64);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF64");
                                output_frame
                                    .set_double_register(liftoff_iter.reg().fp().code() as u32, value.double_value());
                            }
                            TranslatedValueKind::Float => {
                                let _cmp = matches!(liftoff_iter.kind(), ValueKind::F32);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF32");
                                // Liftoff doesn't have a concept of floating point registers.
                                // This is an important distinction as e.g. on arm s1 and d1 are
                                // two completely distinct registers.
                                output_frame.set_double_register(
                                    liftoff_iter.reg().fp().code() as u32,
                                    Float64::from_bits(value.float_value().get_bits() as usize),
                                );
                            }
                            TranslatedValueKind::Simd128 => {
                                let _cmp = matches!(liftoff_iter.kind(), ValueKind::S128);
                                rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                                output_frame
                                    .set_simd128_register(liftoff_iter.reg().fp().code() as u32, value.simd_value());
                            }
                            _ => {
                                unimplemented!();
                            }
                        }
                    } else if liftoff_iter.is_simd128_reg() {
                        let _cmp = matches!(liftoff_iter.kind(), ValueKind::S128);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Simd128);
                        rt::check!(_cmp, v8_fatal, c"TranslatedValue::Kind::kSimd128 == value.kind()");
                        output_frame
                            .set_simd128_register(liftoff_iter.reg().simd128().code() as u32, value.simd_value());
                    } else if !is64() && liftoff_iter.is_gp_reg_pair() {
                        let _cmp = matches!(liftoff_iter.kind(), ValueKind::I64);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Int32);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kInt32");
                        // Ensure that the upper half is zeroed out.
                        let reg_value = value.int32_value() as u32 as isize;
                        let reg: i8 = if int64_lowering_is_low {
                            liftoff_iter.reg().low_gp().code()
                        } else {
                            liftoff_iter.reg().high_gp().code()
                        };
                        output_frame.set_register(reg as u32, reg_value);
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    } else if !is64() && liftoff_iter.is_fp_reg_pair() {
                        let _cmp = matches!(liftoff_iter.kind(), ValueKind::S128);
                        rt::check!(_cmp, v8_fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Simd128);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let mut simd_value = value.simd_value();
                        let val_ptr = simd_value.p().raw() as usize;
                        output_frame.set_double_register(
                            liftoff_iter.reg().low_fp().code() as u32,
                            Float64::from_bits(read_unaligned_value::<usize>(val_ptr)),
                        );
                        output_frame.set_double_register(
                            liftoff_iter.reg().high_fp().code() as u32,
                            Float64::from_bits(read_unaligned_value::<usize>(val_ptr.wrapping_add(size_of::<f64>()))),
                        );
                    } else {
                        unreachable!();
                    }
                }
                LiftoffVarStateLocation::Stack => match liftoff_iter.kind() {
                    ValueKind::I32 => {
                        check!(matches!(value.kind(), TranslatedValueKind::Int32) || matches!(value.kind(), TranslatedValueKind::Uint32), c"value.kind() == TranslatedValue::Kind::kInt32 || value.kind() == TranslatedValue::Kind::kUint32");
                        output_frame.set_liftoff_frame_slot32(
                            (base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) + LIFTOFF_STACK_BIAS) as u32,
                            *value.int32_value_value(),
                        );
                    }
                    ValueKind::F32 => {
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Float);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kFloat");
                        output_frame.set_liftoff_frame_slot32(
                            (base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) + LIFTOFF_STACK_BIAS) as u32,
                            value.float_value().get_bits() as i32,
                        );
                    }
                    ValueKind::I64 => {
                        check!(matches!(value.kind(), TranslatedValueKind::Int64) || matches!(value.kind(), TranslatedValueKind::Uint64), c"value.kind() == TranslatedValue::Kind::kInt64 || value.kind() == TranslatedValue::Kind::kUint64");
                        output_frame.set_liftoff_frame_slot64(
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            *value.int64_value_value(),
                        );
                    }
                    ValueKind::S128 => {
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Simd128);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let values = value.simd_value().to_i64x2();
                        let offset = base_offset.wrapping_sub((*liftoff_iter.arrow()).offset());
                        output_frame.set_liftoff_frame_slot64(offset as u32, *values.index_mut(0));
                        output_frame.set_liftoff_frame_slot64(
                            (offset as usize).wrapping_add(size_of::<isize>()) as u32,
                            *values.index_mut(1),
                        );
                    }
                    ValueKind::F64 => {
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Double);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kDouble");
                        output_frame.set_liftoff_frame_slot64(
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            value.double_value().get_bits() as isize,
                        );
                    }
                    ValueKind::Ref | ValueKind::RefNull => {
                        let _cmp = matches!(value.kind(), TranslatedValueKind::Tagged);
                        rt::check!(_cmp, v8_fatal, c"value.kind() == TranslatedValue::Kind::kTagged");
                        output_frame.set_liftoff_frame_slot_pointer(
                            base_offset.wrapping_sub((*liftoff_iter.arrow()).offset()) as u32,
                            value.raw_literal_value().ptr() as isize,
                        );
                    }
                    _ => {
                        unimplemented!();
                    }
                },
            }
            rt::dcheck!(!skip_increase_liftoff_iter || !is64());
            if !skip_increase_liftoff_iter {
                liftoff_iter.inc();
            }
            begin.inc();
        }
        // Store frame kind.
        let frame_type_offset = base_offset.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET) as u32;
        output_frame.set_frame_slot(frame_type_offset, StackFrame::type_to_marker(StackFrame::WASM) as isize);
        // Fill feedback vector stack slot.
        // Instead of storing the actual feedback vector, we simply store the declared
        // function index of the wasm function. This is done because the feedback
        // vector may not exist yet (in case of multiple instantiations of the same
        // wasm module) and heap allocations during a deoptimization aren't allowed.
        // The Smi in the feedback vector slot will be overwritten with the actual
        // feedback vector object in the runtime function WasmLiftoffDeoptFinish.
        let feedback_offset = base_offset.wrapping_sub(WasmLiftoffFrameConstants::FEEDBACK_VECTOR_OFFSET) as u32;
        let fct_feedback_index = declared_function_index(native_module.module(), frame.wasm_function_index()) as u32;
        output_frame.set_frame_slot(feedback_offset, Smi::from_int(fct_feedback_index as i32).ptr() as isize);
        // Instead of a builtin continuation for wasm the deopt builtin will
        // call a c function to destroy the Deoptimizer object and then directly
        // return to the liftoff code.
        output_frame.set_continuation(0);
        let fp_value = top.wrapping_add(output_frame_size as usize) as isize;
        output_frame.set_fp(fp_value);
        let fp_reg = JavaScriptFrame::fp_register();
        output_frame.set_register(fp_reg.code() as u32, fp_value);
        output_frame.set_register(ROOT_REGISTER.code() as u32, self.isolate().isolate_root() as isize);
        output_frame.set_register(PTR_COMPR_CAGE_BASE_REGISTER.code() as u32, self.isolate().cage_base() as isize);
        output_frame
    }
}

pub const LIFTOFF_STACK_BIAS: i32 = 0;

impl Deoptimizer {
    /// Build up the output frames for a wasm deopt. This creates the
    /// FrameDescription objects representing the output frames to be "materialized"
    /// on the stack.
    pub unsafe fn do_compute_output_frames_wasm_impl(&self) {
        check_3!(V8_FLAGS.wasm_deopt, c"v8_flags.wasm_deopt");
        let timer = ElapsedTimer::new();
        // Lookup the deopt info for the input frame.
        let code = self.compiled_optimized_wasm_code;
        rt::dcheck!(!code.is_null());
        rt::dcheck!(matches!(code.kind(), WasmCodeKind::WasmFunction));
        let deopt_view = WasmDeoptView::new(code.deopt_data());
        let deopt_entry = deopt_view.get_deopt_entry(self.deopt_exit_index);
        if self.tracing_enabled() {
            timer.start();
            let file = self.trace_scope().file();
            let a = Self::message_for(self.deopt_kind);
            let a_2 = deoptimize_reason_to_string(DeoptimizeReason::WrongCallTarget);
            rt::object!(string, t = code.debug_name());
            printf_io_file(file, c"[bailout (kind: %s, reason: %s, type: Wasm): begin. deoptimizing %s, function index %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, pc 0x%012lx]\n".p(), rt::va!(a, a_2, t.c_str(), code.index(), deopt_entry.bytecode_offset.to_int(), deopt_entry.translation_index, self.fp_to_sp_delta, self.from));
        }
        let off_heap_translations = deopt_view.get_translations_array();
        rt::local!(
            state_iterator = DeoptTranslationIterator::construct(off_heap_translations, deopt_entry.translation_index)
        );
        let native_module = code.native_module();
        let parameter_count =
            checked_cast_u32_usize(native_module.module().functions.index(code.index() as usize).sig.parameter_count());
        rt::local!(literals, DeoptimizationLiteralProvider);
        {
            rt::object!(vector<DeoptimizationLiteral, allocator<DeoptimizationLiteral>>, t = deopt_view.build_deoptimization_literal_array());
            literals.construct_from_deoptimization_literal(t);
        }
        let _literals = rt::guard(literals);
        let fp_reg = JavaScriptFrame::fp_register();
        self.m().stack_fp = self.input.get_register(fp_reg.code() as u32);
        let fp_address = self.input.get_frame_pointer_address();
        self.m().caller_fp = *memory::<isize>(fp_address);
        self.m().caller_pc = *memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize));
        self.m().caller_frame_top = self
            .stack_fp
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as isize)
            .wrapping_add(self.input.parameter_count().wrapping_mul(SYSTEM_POINTER_SIZE) as isize);
        let stack_guard = self.isolate().stack_guard();
        check_gt!(
            self.caller_frame_top as usize,
            stack_guard.real_jslimit(),
            c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()"
        );
        let trace_file: Ptr<IOFILE> =
            if self.verbose_tracing_enabled() { self.trace_scope().file() } else { Ptr::null() };
        self.translated_state.init(
            self.isolate,
            self.input.get_frame_pointer_address(),
            self.stack_fp as usize,
            state_iterator,
            Tagged::new(),
            literals,
            self.input.get_register_values(),
            trace_file,
            parameter_count,
            parameter_count,
        );
        let output_frames = self.translated_state.frames().size();
        check_gt_2!(output_frames, 0, c"output_frames > 0");
        self.m().output_count = output_frames as i32;
        let p = rt::operator_new_array(rt::array_size::<Ptr<FrameDescription>>(output_frames, 0))
            .cast::<Ptr<FrameDescription>>();
        rt::construct_array(p, output_frames, |e_4| *e_4.m() = Ptr::null());
        self.m().output = p;
        // The top output function *should* be the same as the optimized function
        // with the deopt. However, this is not the case in case of inlined return
        // calls. The optimized function still needs to be invalidated.
        if self.translated_state.frames().index_mut(0).wasm_function_index()
            != self.compiled_optimized_wasm_code.index()
        {
            Ptr::to(
                &mut rt::scoped(compile_with_liftoff_and_get_deopt_info(
                    native_module,
                    self.compiled_optimized_wasm_code.index(),
                    deopt_entry.bytecode_offset,
                    false,
                ))
                .0,
            );
        }
        // Read the trusted instance data from the input frame.
        let wasm_trusted_instance = trusted_cast::<WasmTrustedInstanceData, Object, _, Tagged<WasmTrustedInstanceData>>(
            TaggedObject::with_usize(
                self.input.get_frame_slot(
                    self.input
                        .get_frame_size()
                        .wrapping_sub(
                            2i32.wrapping_add(self.input.parameter_count()).wrapping_mul(SYSTEM_POINTER_SIZE) as u32
                        )
                        .wrapping_sub(WasmLiftoffFrameConstants::INSTANCE_DATA_OFFSET as u32),
                ) as usize,
            ),
        );
        rt::scoped!(stack<isize, deque<isize>>, shadow_stack = stack::<isize, deque<isize>>::new());
        let mut total_output_frame_size: usize = 0;
        let mut i: i32 = 0;
        while i < self.output_count {
            let frame = self.translated_state.frames().index_mut(i as usize);
            *self.output.offset(i as isize).m() =
                self.do_compute_wasm_liftoff_frame(frame, native_module, wasm_trusted_instance, i, shadow_stack.p());
            total_output_frame_size =
                total_output_frame_size.wrapping_add((*self.output.offset(i as isize)).get_frame_size() as usize);
            i += 1;
        }
        {
            // Mark the cached feedback result produced by the
            // TransitiveTypeFeedbackProcessor as outdated.
            // This is required to prevent deopt loops as new feedback is ignored
            // otherwise.
            let feedback = native_module.module().type_feedback.p();
            let _mutex_guard = rt::scoped(MutexGuard::new(feedback.mutex.p()));
            for frame in rt::each(self.translated_state.begin(), self.translated_state.end()) {
                let index = frame.wasm_function_index();
                let iter = feedback.feedback_for_function.find_mut_3(Ptr::to(&mut (index as u32)));
                if !eq(iter, feedback.feedback_for_function.end_mut()) {
                    iter.second.set_needs_reprocessing_after_deopt(true);
                }
            }
            // Reset tierup priority. This is important as the tierup trigger will only
            // be taken into account if the tierup_priority is a power of two (to
            // prevent a hot function being enqueued too many times into the compilation
            // queue.)
            feedback.feedback_for_function.index(Ptr::to(&mut (code.index() as u32))).m().tierup_priority = 0;
            // Add sample for how many times this function was deopted.
            let mut t = rt::room!(u32);
            self.isolate().counters().wasm_deopts_per_function().add_sample({
                let p_2 = feedback.deopt_count_for_function.index_move_2({
                    t = code.index() as u32;
                    t.p()
                });
                *p_2.m() = (*p_2).wrapping_add(1);
                *p_2
            } as i32);
        }
        // Reset tiering budget of the function that triggered the deopt.
        let declared_func_index = declared_function_index(native_module.module(), code.index());
        // We're running under a DisallowSandboxAccess scope, which also removes
        // write access into the sandbox.
        wasm_trusted_instance.tiering_budget_array().offset(declared_func_index as isize).store(
            initial_tiering_budget(native_module.module().functions.index(code.index() as usize)),
            MEMORY_ORDER_RELAXED,
        );
        self.isolate()
            .counters()
            .wasm_deopts_executed()
            .add_sample(get_wasm_engine().increment_deopts_executed_count());
        native_module.counter_updates().publish(self.isolate());
        if self.verbose_tracing_enabled() {
            self.trace_deopt_end(timer.elapsed().in_milliseconds_f());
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
        check_ge!((self.caller_frame_top as usize).wrapping_sub(total_output_frame_size), stack_guard.real_jslimit().wrapping_sub(STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as usize), c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
    }

    pub unsafe fn get_wasm_stack_slots_counts(
        &self,
        sig: Ptr<FunctionSig>,
        parameter_stack_slots: Ptr<i32>,
        return_stack_slots: Ptr<i32>,
    ) {
        let mut result_collector = rt::room!(GetWasmStackSlotsCountsDummyResultCollector);
        // untagged_slots
        // untagged_return_slots
        iterate_signature_impl_function_sig_dummy_result_collector(
            sig,
            false,
            result_collector.p(),
            Ptr::null(),
            parameter_stack_slots,
            Ptr::null(),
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
    pub unsafe fn add_param_at(&self, index: usize, location: LinkageLocation) {}

    #[inline]
    pub unsafe fn add_return_at(&self, index: usize, location: LinkageLocation) {}
}

pub unsafe fn deoptimized_maglevved_code_early(
    isolate: Ptr<Isolate>,
    function: Tagged<JSFunction>,
    code: Tagged<Code>,
) -> bool {
    if !code.is_maglevved() {
        return false;
    }
    if function.tiering_in_progress()
        || eq_value_code_kind(
            Ptr::to(&mut function.get_requested_optimization_if_any(isolate, ConcurrencyMode::Concurrent)),
            Ptr::to(&mut CodeKind::TURBOFAN_JS),
        )
    {
        // We request or start turbofan after consuming the
        // invocation_count_for_turbofan budget which is greater than
        // invocation_count_for_maglev_with_delay.
        return false;
    }
    let current_invocation_budget: i32 = rt::div(
        function.raw_feedback_cell().interrupt_budget(),
        function.shared().get_bytecode_array_isolate(isolate).length(),
    );
    current_invocation_budget
        >= V8_FLAGS
            .invocation_count_for_turbofan
            .to_value()
            .wrapping_sub(V8_FLAGS.invocation_count_for_maglev_with_delay.to_value())
}

impl Deoptimizer {
    /// We rely on this function not causing a GC.  It is called from generated code
    /// without having a real stack frame in place.
    pub unsafe fn do_compute_output_frames(&self) {
        // When we call this function, the return address of the previous frame has
        // been removed from the stack by the DeoptimizationEntry builtin, so the
        // stack is not iterable by the StackFrameIteratorForProfiler.

        rt::dcheck!(0 == self.isolate().isolate_data_mut().stack_is_iterable() as i32);
        let timer = ElapsedTimer::new();
        if V8_FLAGS.wasm_deopt.to_value() && self.function.base.is_null() {
            self.do_compute_output_frames_wasm_impl();
            return;
        }
        // Determine basic deoptimization information.  The optimized frame is
        // described by the input data.
        let input_data = self.compiled_code.deoptimization_data();
        // Read caller's PC, caller's FP and caller's constant pool values
        // from input frame. Compute caller's frame top address.

        let fp_reg = JavaScriptFrame::fp_register();
        self.m().stack_fp = self.input.get_register(fp_reg.code() as u32);
        self.m().caller_frame_top = self.stack_fp.wrapping_add(self.compute_input_frame_above_fp_fixed_size() as isize);
        let fp_address = self.input.get_frame_pointer_address();
        self.m().caller_fp = *memory::<isize>(fp_address);
        self.m().caller_pc = *memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize));
        self.m().actual_argument_count =
            *memory::<isize>(fp_address.wrapping_add(StandardFrameConstants::ARG_C_OFFSET as usize)) as i32;
        let stack_guard = self.isolate().stack_guard();
        check_gt!(
            self.caller_frame_top as usize,
            stack_guard.real_jslimit(),
            c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()"
        );
        let bytecode_offset = input_data.get_bytecode_offset_or_builtin_continuation_id(self.deopt_exit_index as i32);
        let translations = input_data.frame_translation();
        let translation_index = input_data.translation_index(self.deopt_exit_index as i32).value() as u32;
        if self.tracing_enabled() {
            timer.start();
            self.trace_deopt_begin(input_data.optimization_id().value(), bytecode_offset);
        }
        let trace_file: Ptr<IOFILE> =
            if self.verbose_tracing_enabled() { self.trace_scope().file() } else { Ptr::null() };
        rt::local!(
            state_iterator = DeoptimizationFrameTranslationIterator::construct(translations, translation_index as i32)
        );
        rt::object!(literals = DeoptimizationLiteralProvider::construct(input_data.literal_array()));
        self.translated_state.init(
            self.isolate,
            self.input.get_frame_pointer_address(),
            self.stack_fp as usize,
            state_iterator.cast(),
            input_data.protected_literal_array(),
            literals,
            self.input.get_register_values(),
            trace_file,
            self.compiled_code.parameter_count_without_receiver() as u32,
            self.actual_argument_count.wrapping_sub(kJSArgcReceiverSlots) as u32,
        );
        self.m().bytecode_offset_in_outermost_frame = self.translated_state.frames().index_mut(0).bytecode_offset();
        // Do the input frame to output frame(s) translation.
        let mut count = self.translated_state.frames().size();
        if self.is_restart_frame() {
            // If the debugger requested to restart a particular frame, only materialize
            // up to that frame.
            count = self.restart_frame_index.wrapping_add(1) as usize;
        } else if self.deoptimizing_throw {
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
                self.m().catch_handler_pc_offset = lookup_catch_handler(
                    self.isolate(),
                    self.translated_state.frames().index_mut(i),
                    self.catch_handler_data.p(),
                );
                if self.catch_handler_pc_offset >= 0 {
                    catch_handler_frame_index = i;
                    break;
                }
            }
            check_lt!(catch_handler_frame_index, count, c"catch_handler_frame_index < count");
            count = catch_handler_frame_index.wrapping_add(1);
        }
        rt::dcheck!(self.output.is_null());
        let p =
            rt::operator_new_array(rt::array_size::<Ptr<FrameDescription>>(count, 0)).cast::<Ptr<FrameDescription>>();
        rt::construct_array(p, count, |e_3| *e_3.m() = Ptr::null());
        self.m().output = p;
        self.m().output_count = count as i32;
        // Translate each output frame.
        let mut frame_index: i32 = 0;
        let mut total_output_frame_size: usize = 0;
        let mut i: usize = 0;
        while i < count {
            let translated_frame = self.translated_state.frames().index_mut(i);
            let handle_exception = self.deoptimizing_throw && i == count - 1;
            match translated_frame.kind() {
                TranslatedFrameKind::UnoptimizedFunction => {
                    self.do_compute_unoptimized_frame(translated_frame, frame_index, handle_exception);
                }
                TranslatedFrameKind::InlinedExtraArguments => {
                    self.do_compute_inlined_extra_arguments(translated_frame, frame_index);
                }
                TranslatedFrameKind::ConstructCreateStub => {
                    self.do_compute_construct_create_stub_frame(translated_frame, frame_index);
                }
                TranslatedFrameKind::ConstructInvokeStub => {
                    self.do_compute_construct_invoke_stub_frame(translated_frame, frame_index);
                }
                TranslatedFrameKind::BuiltinContinuation | TranslatedFrameKind::JSToWasmBuiltinContinuation => {
                    self.do_compute_builtin_continuation(translated_frame, frame_index, BuiltinContinuationMode::STUB);
                }
                TranslatedFrameKind::JavaScriptBuiltinContinuation => {
                    self.do_compute_builtin_continuation(
                        translated_frame,
                        frame_index,
                        BuiltinContinuationMode::JAVASCRIPT,
                    );
                }
                TranslatedFrameKind::JavaScriptBuiltinContinuationWithCatch => {
                    self.do_compute_builtin_continuation(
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
                .wrapping_add((*self.output.offset(frame_index as isize)).get_frame_size() as usize);
            i += 1;
            frame_index = frame_index.wrapping_add(1);
        }
        let topmost = *self.output.add(count.wrapping_sub(1));
        topmost.get_register_values().set_register(ROOT_REGISTER.code() as u32, self.isolate().isolate_root() as isize);
        topmost
            .get_register_values()
            .set_register(PTR_COMPR_CAGE_BASE_REGISTER.code() as u32, self.isolate().cage_base() as isize);
        // Determine if the code object must be replaced or not.
        if is_js_function_heap_object(self.function.base) {
            self.m().code_validity = CodeValidity::Unaffected;
            // Lazy deopts don't invalidate the underlying optimized code since the
            // code object itself is still valid (as far as we know); the called
            // function caused the deopt, not the function we're currently looking at.
            if matches!(self.deopt_kind, DeoptimizeKind::Eager)
                && !is_deoptimization_without_code_invalidation(self.get_deopt_info().deopt_reason)
                && !self.compiled_code.marked_for_deoptimization()
            {
                if self.compiled_code.osr_offset().is_none() {
                    // TODO(saelo): We have to use full pointer comparisons here while not
                    // all Code objects have been migrated into trusted space.
                    if self
                        .function
                        .code(IsolateForSandbox::from_isolate(self.isolate()))
                        .base
                        .base
                        .safe_equals(self.compiled_code.base.base)
                    {
                        // Deopting code is the currently active tier.
                        self.m().code_validity = CodeValidity::Invalidated;
                    }
                } else if Self::deopt_exit_is_inside_osr_loop(
                    self.isolate(),
                    self.function,
                    self.bytecode_offset_in_outermost_frame,
                    self.compiled_code.osr_offset(),
                    self.compiled_code.kind(),
                ) {
                    // Deopting inside OSR loop.
                    // TODO(olivf): We should also check if this osr code is actually
                    // the active one.
                    self.m().code_validity = CodeValidity::InvalidatedOsr;
                }
            }
            // Only invalidated code affects tiering decisions.
            if !matches!(self.code_validity, CodeValidity::Unaffected) {
                if V8_FLAGS.profile_guided_optimization.to_value()
                    && !matches!(self.function.shared().cached_tiering_decision(), CachedTieringDecision::DelayMaglev)
                {
                    if deoptimized_maglevved_code_early(self.isolate(), self.function, self.compiled_code) {
                        self.function.shared().set_cached_tiering_decision(CachedTieringDecision::DelayMaglev);
                    } else {
                        self.function.shared().set_cached_tiering_decision(CachedTieringDecision::Normal);
                    }
                }
                self.function.reset_tiering_requests(self.isolate);
                // This allows us to quickly re-spawn a new compilation request even if
                // there is already one running. In particular it helps to squeeze in a
                // maglev compilation when there is a long running turbofan one that
                // was started right before the deopt.
                self.function.set_tiering_in_progress(self.isolate, false, BytecodeOffset::none());
                self.function.set_interrupt_budget(
                    self.isolate,
                    BudgetModification::Reset,
                    optional_2::from_value(CodeKind::INTERPRETED_FUNCTION),
                );
                self.isolate().counters().deopts().increment(1);
            } else {
                self.isolate().counters().utility_deopts().increment(1);
            }
        } else {
            self.isolate().counters().deopts().increment(1);
        }
        // Print some helpful diagnostic information.
        if self.verbose_tracing_enabled() {
            self.trace_deopt_end(timer.elapsed().in_milliseconds_f());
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
        check_ge!((self.caller_frame_top as usize).wrapping_sub(total_output_frame_size), stack_guard.real_jslimit().wrapping_sub(STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as usize), c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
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
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        deopt_exit_offset: BytecodeOffset,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::dcheck!(!deopt_exit_offset.is_none());
        rt::dcheck!(!osr_offset.is_none());
        let bytecode_array = Handle_2::with_object(function.shared().get_bytecode_array_isolate(isolate), isolate);
        rt::dcheck!(BytecodeArrayIterator::is_valid_offset(bytecode_array, deopt_exit_offset.to_int()));
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, osr_offset.to_int()));
        check!(it.current_bytecode_is_valid_osr_entry(), c"it.CurrentBytecodeIsValidOSREntry()");
        let osr_loop_nesting_level = it.get_immediate_operand(1);
        while !it.done() {
            'next: {
                let current_offset = it.current_offset();
                // If we've reached the deopt exit, it's contained in the current loop
                // (this is covered by IsInRange below, but this check lets us avoid
                // useless iteration).
                if current_offset == deopt_exit_offset.to_int() {
                    return true;
                }
                // We're only interested in loop ranges.
                if !matches!(it.current_bytecode(), Bytecode::JumpLoop) {
                    break 'next;
                }
                // Is the deopt exit contained in the current loop?
                if is_in_range(deopt_exit_offset.to_int(), it.get_jump_target_offset(), current_offset) {
                    return true;
                }
                // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                // top-level loop.
                let loop_nesting_level = it.get_immediate_operand(1);
                if loop_nesting_level == 0 {
                    return false;
                }
                // Maglev never jumps above the OSR loop.
                if matches!(code_kind, CodeKind::MAGLEV) && loop_nesting_level < osr_loop_nesting_level {
                    return false;
                }
            }
            it.advance();
        }
        unreachable!()
    }

    pub unsafe fn get_outermost_outer_loop_with_code_kind(
        isolate: Ptr<Isolate>,
        function: Tagged<JSFunction>,
        osr_offset: BytecodeOffset,
        outer_loop_code_kind: CodeKind,
        outer_loop_osr_offset: Ptr<BytecodeOffset>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::dcheck!(!osr_offset.is_none());
        let bytecode_array = Handle_2::with_object(function.shared().get_bytecode_array_isolate(isolate), isolate);
        rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, osr_offset.to_int()));
        check!(it.current_bytecode_is_valid_osr_entry(), c"it.CurrentBytecodeIsValidOSREntry()");
        let mut loop_found = false;
        'outer: while !it.done() {
            'next: {
                // We're only interested in loop ranges.
                if !matches!(it.current_bytecode(), Bytecode::JumpLoop) {
                    break 'next;
                }
                let maybe_code =
                    function.feedback_vector().get_optimized_osr_code(isolate, Handle_2::new(), it.get_slot_operand(2));
                if maybe_code.base.base.base.base.base.has_value()
                    && maybe_code.deref_mut_2().kind() == outer_loop_code_kind
                {
                    *outer_loop_osr_offset.m() = BytecodeOffset::new(it.current_offset());
                    loop_found = true;
                    // Keep iterating, maybe there's an outer loop of this loop with the
                    // suitable code kind.
                }
                let loop_nesting_level = it.get_immediate_operand(1);
                if loop_nesting_level == 0 {
                    // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                    // top-level loop.
                    break 'outer;
                }
            }
            it.advance();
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
        &self,
        translated_frame: Ptr<TranslatedFrame>,
        frame_index: i32,
        goto_catch_handler: bool,
    ) {
        let mut bytecode_array = translated_frame.raw_bytecode_array();
        let mut value_iterator = translated_frame.begin();
        let is_bottommost = 0 == frame_index;
        let is_topmost = self.output_count.wrapping_sub(1) == frame_index;
        let real_bytecode_offset = translated_frame.bytecode_offset().to_int();
        let bytecode_offset: i32 = if goto_catch_handler { self.catch_handler_pc_offset } else { real_bytecode_offset };
        let parameters_count = bytecode_array.parameter_count() as i32;
        // If this is the bottom most frame or the previous frame was the inlined
        // extra arguments frame, then we already have extra arguments in the stack
        // (including any extra padding). Therefore we should not try to add any
        // padding.
        let should_pad_arguments = !is_bottommost
            && !matches!(
                self.translated_state.frames().index_mut(frame_index.wrapping_sub(1) as usize).kind(),
                TranslatedFrameKind::InlinedExtraArguments
            );
        let locals_count = translated_frame.height() as i32;
        let frame_info =
            UnoptimizedFrameInfo::precise(parameters_count, locals_count, is_topmost, should_pad_arguments);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = value_iterator.post_inc(0);
        bytecode_array = translated_frame.get_active_bytecode_array(self.isolate());
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, parameters_count, self.isolate());
        let frame_writer = FrameWriter::new(self.p(), output_frame, self.verbose_trace_scope());
        check!(frame_index >= 0 && frame_index < self.output_count, c"frame_index >= 0 && frame_index < output_count_");
        check_null!(*self.output.offset(frame_index as isize), c"(output_[frame_index]) == nullptr");
        *self.output.offset(frame_index as isize).m() = output_frame;
        // Compute this frame's PC and state.
        // For interpreted frames, the PC will be a special builtin that
        // continues the bytecode dispatch. Note that non-topmost and lazy-style
        // bailout handlers also advance the bytecode offset before dispatch, hence
        // simulating what normal handlers do upon completion of the operation.
        // For baseline frames, the PC will be a builtin to convert the interpreter
        // frame to a baseline frame before continuing execution of baseline code.
        // We can't directly continue into baseline code, because of CFI.
        let builtins = self.isolate.builtins();
        let advance_bc = (!is_topmost || matches!(self.deopt_kind, DeoptimizeKind::Lazy)) && !goto_catch_handler;
        let restart_frame = goto_catch_handler && self.is_restart_frame();
        let dispatch_builtin = builtins.code(dispatch_builtin_for(advance_bc, restart_frame));
        if self.verbose_tracing_enabled() {
            printf_io_file(self.trace_scope().file(), c"  translating interpreted frame ".p(), rt::va!());
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                name = translated_frame.raw_shared_info().debug_name_c_str()
            );
            printf_io_file(self.trace_scope().file(), c"%s".p(), rt::va!(name.get()));
            printf_io_file(self.trace_scope().file(), c" => bytecode_offset=%d, ".p(), rt::va!(real_bytecode_offset));
            printf_io_file(
                self.trace_scope().file(),
                c"variable_frame_size=%d, frame_size=%d%s\n".p(),
                rt::va!(
                    frame_info.frame_size_in_bytes_without_fixed(),
                    output_frame_size,
                    if goto_catch_handler { c" (throw)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                ),
            );
        }
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address: isize = if is_bottommost {
            self.caller_frame_top.wrapping_sub(output_frame_size as isize)
        } else {
            (*self.output.offset((frame_index - 1) as isize)).get_top().wrapping_sub(output_frame_size as isize)
        };
        output_frame.set_top(top_address);
        // Compute the incoming parameter translation.
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        if should_pad_arguments {
            for _ in 0..argument_padding_slots(parameters_count) {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".p(),
                );
            }
        }
        if self.verbose_tracing_enabled() && is_bottommost && self.actual_argument_count > parameters_count {
            printf_io_file(
                self.trace_scope.file(),
                c"    -- %d extra argument(s) already in the stack --\n".p(),
                rt::va!(self.actual_argument_count.wrapping_sub(parameters_count)),
            );
        }
        frame_writer.push_stack_js_arguments(value_iterator.p(), parameters_count);
        rt::dcheck!(output_frame.get_last_argument_slot_offset(should_pad_arguments) == frame_writer.top_offset());
        if self.verbose_tracing_enabled() {
            printf_io_file(self.trace_scope().file(), c"    -------------------------\n".p(), rt::va!());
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
            frame_writer.push_bottommost_caller_pc(self.caller_pc);
        } else {
            frame_writer.push_approved_caller_pc((*self.output.offset((frame_index - 1) as isize)).get_pc());
        }
        // The caller's frame pointer for the bottommost output frame is the same
        // as in the input frame.  For all subsequent output frames, it can be
        // read from the previous one.  Also compute and set this frame's frame
        // pointer.
        let caller_fp: isize =
            if is_bottommost { self.caller_fp } else { (*self.output.offset((frame_index - 1) as isize)).get_fp() };
        frame_writer.push_caller_fp(caller_fp);
        let fp_value = top_address.wrapping_add(frame_writer.top_offset() as isize);
        output_frame.set_fp(fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            output_frame.set_register(fp_reg.code() as u32, fp_value);
        }
        // For the bottommost output frame the context can be gotten from the input
        // frame. For all subsequent output frames it can be gotten from the function
        // so long as we don't inline functions that need local contexts.

        // When deoptimizing into a catch block, we need to take the context
        // from a register that was specified in the handler table.
        let context_pos = value_iterator.post_inc(0);
        if goto_catch_handler {
            // Skip to the translated value of the register specified
            // in the handler table.
            let mut i: i32 = 0;
            while i < self.catch_handler_data.wrapping_add(1) {
                context_pos.post_inc(0);
                i += 1;
            }
        }
        // Read the context from the translations.
        frame_writer.push_translated_context(context_pos.p());
        // The function was mentioned explicitly in the BEGIN_FRAME.
        frame_writer.push_translated_value(function_iterator.p(), c"function".p());
        // Actual argument count.
        let argc: i32 = if is_bottommost {
            self.actual_argument_count
        } else {
            let previous_frame_kind = self.translated_state.frames().index_mut((frame_index - 1) as usize).kind();
            if matches!(previous_frame_kind, TranslatedFrameKind::InlinedExtraArguments) {
                (*self.output.offset((frame_index - 1) as isize)).parameter_count()
            } else {
                parameters_count
            }
        };
        frame_writer.push_raw_value(argc as isize, c"actual argument count\n".p());
        // Set the bytecode array pointer.
        frame_writer.push_raw_object(TaggedObject::from_tagged_impl(bytecode_array.base.base), c"bytecode array\n".p());
        // The bytecode offset was mentioned explicitly in the BEGIN_FRAME.
        let raw_bytecode_offset = (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG).wrapping_add(bytecode_offset);
        let smi_bytecode_offset = Smi::from_int(raw_bytecode_offset);
        frame_writer
            .push_raw_object(TaggedObject::from_tagged_impl(smi_bytecode_offset.base), c"bytecode offset\n".p());
        // We need to materialize the closure before getting the feedback vector.
        frame_writer.push_feedback_vector_for_materialization(function_iterator.p());
        if self.verbose_tracing_enabled() {
            printf_io_file(self.trace_scope().file(), c"    -------------------------\n".p(), rt::va!());
        }
        // Translate the rest of the interpreter registers in the frame.
        // The return_value_offset is counted from the top. Here, we compute the
        // register index (counted from the start).
        let return_value_first_reg = locals_count.wrapping_sub(translated_frame.return_value_offset());
        let return_value_count = translated_frame.return_value_count();
        let mut i: i32 = 0;
        while i < locals_count {
            // Ensure we write the return value if we have one and we are returning
            // normally to a lazy deopt point.
            if is_topmost
                && !goto_catch_handler
                && matches!(self.deopt_kind, DeoptimizeKind::Lazy)
                && i >= return_value_first_reg
                && i < return_value_first_reg.wrapping_add(return_value_count)
            {
                let return_index = i.wrapping_sub(return_value_first_reg);
                if return_index == 0 {
                    frame_writer.push_raw_value(
                        self.input.get_register(RETURN_REGISTER0.code() as u32),
                        c"return value 0\n".p(),
                    );
                    // We do not handle the situation when one return value should go into
                    // the accumulator and another one into an ordinary register. Since
                    // the interpreter should never create such situation, just assert
                    // this does not happen.
                    check_le!(
                        return_value_first_reg.wrapping_add(return_value_count),
                        locals_count,
                        c"return_value_first_reg + return_value_count <= locals_count"
                    );
                } else {
                    check_eq!(return_index, 1, c"return_index == 1");
                    frame_writer.push_raw_value(
                        self.input.get_register(RETURN_REGISTER1.code() as u32),
                        c"return value 1\n".p(),
                    );
                }
            } else {
                // This is not return value, just write the value from the translations.
                frame_writer.push_translated_value(value_iterator.p(), c"stack parameter".p());
            }
            i += 1;
            value_iterator.inc();
        }
        let mut register_slots_written = locals_count as u32;
        rt::dcheck!(register_slots_written <= frame_info.register_stack_slot_count());
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned. Do this now.
        while register_slots_written < frame_info.register_stack_slot_count() {
            register_slots_written += 1;
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        // Translate the accumulator register (depending on frame position).
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".p(),
                );
            }
            // For topmost frame, put the accumulator on the stack. The
            // {NotifyDeoptimized} builtin pops it off the topmost frame (possibly
            // after materialization).
            if goto_catch_handler {
                // If we are lazy deopting to a catch handler, we set the accumulator to
                // the exception (which lives in the result register).
                let accumulator_value = self.input.get_register(INTERPRETER_ACCUMULATOR_REGISTER.code() as u32);
                frame_writer
                    .push_raw_object(TaggedObject::with_usize(accumulator_value as usize), c"accumulator\n".p());
            } else {
                // If we are lazily deoptimizing make sure we store the deopt
                // return value into the appropriate slot.
                if matches!(self.deopt_kind, DeoptimizeKind::Lazy)
                    && translated_frame.return_value_offset() == 0
                    && translated_frame.return_value_count() > 0
                {
                    check_eq!(translated_frame.return_value_count(), 1, c"translated_frame->return_value_count() == 1");
                    frame_writer.push_raw_value(
                        self.input.get_register(RETURN_REGISTER0.code() as u32),
                        c"return value 0\n".p(),
                    );
                } else {
                    frame_writer.push_translated_value(value_iterator.p(), c"accumulator".p());
                }
            }
            value_iterator.inc(); // Move over the accumulator.
        } else {
            // For non-topmost frames, skip the accumulator translation. For those
            // frames, the return value from the callee will become the accumulator.
            value_iterator.inc();
        }
        let _cmp = cmp_eq_impl_lhs_translated_frame_iterator(translated_frame.end(), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq!(0, frame_writer.top_offset(), c"0u == frame_writer.top_offset()");
        let pc = (dispatch_builtin.instruction_start() as isize)
            .wrapping_add(self.isolate().heap_mut().deopt_pc_offset_after_adapt_shadow_stack().value() as isize);
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::sign_and_check_pc(
                self.isolate(),
                pc as usize,
                frame_writer.frame().get_top() as usize,
            ) as isize;
            output_frame.set_pc(top_most_pc);
        } else {
            output_frame.set_pc(pc);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            output_frame.set_register(context_reg.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = builtins.code(builtin::NotifyDeoptimized);
            output_frame.set_continuation(continuation.instruction_start() as isize);
        }
    }

    pub unsafe fn do_compute_inlined_extra_arguments(&self, translated_frame: Ptr<TranslatedFrame>, frame_index: i32) {
        // Inlined arguments frame can not be the topmost, nor the bottom most frame.
        check!(frame_index < self.output_count.wrapping_sub(1), c"frame_index < output_count_ - 1");
        check_gt!(frame_index, 0, c"frame_index > 0");
        check_null!(*self.output.offset(frame_index as isize), c"(output_[frame_index]) == nullptr");
        // During deoptimization we need push the extra arguments of inlined functions
        // (arguments with index greater than the formal parameter count).
        // For more info, see the design document:
        // https://docs.google.com/document/d/150wGaUREaZI6YWqOQFD5l2mWQXaPbbZjcAIJLOFrzMs

        let mut value_iterator = translated_frame.begin();
        let argument_count_without_receiver = translated_frame.height().wrapping_sub(1) as i32;
        let formal_parameter_count_without_receiver = translated_frame.formal_parameter_count().wrapping_sub(1);
        sbxcheck_ge!(formal_parameter_count_without_receiver, 0, c"formal_parameter_count_without_receiver >= 0");
        let extra_argument_count =
            argument_count_without_receiver.wrapping_sub(formal_parameter_count_without_receiver);
        // The number of pushed arguments is the maximum of the actual argument count
        // and the formal parameter count + the receiver.
        let padding = argument_padding_slots(
            argument_count_without_receiver.max(formal_parameter_count_without_receiver).wrapping_add(1),
        );
        let output_frame_size = extra_argument_count.max(0).wrapping_add(padding).wrapping_mul(SYSTEM_POINTER_SIZE);
        if self.verbose_tracing_enabled() {
            printf_io_file(
                self.trace_scope.file(),
                c"  translating inlined arguments frame => variable_size=%d\n".p(),
                rt::va!(output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(
            output_frame_size as u32,
            js_parameter_count(argument_count_without_receiver),
            self.isolate(),
        );
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = (*self.output.offset(frame_index.wrapping_sub(1) as isize))
            .get_top()
            .wrapping_sub(output_frame_size as isize);
        output_frame.set_top(top_address);
        // This is not a real frame, we take PC and FP values from the parent frame.
        output_frame.set_pc((*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_pc());
        output_frame.set_fp((*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_fp());
        *self.output.offset(frame_index as isize).m() = output_frame;
        let frame_writer = FrameWriter::new(self.p(), output_frame, self.verbose_trace_scope());
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        for _ in 0..padding {
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        if extra_argument_count > 0 {
            // The receiver and arguments with index below the formal parameter
            // count are in the fake adaptor frame, because they are used to create the
            // arguments object. We should however not push them, since the interpreter
            // frame will do that.
            value_iterator.post_inc(0); // Skip function.
            value_iterator.post_inc(0); // Skip receiver.
            for _ in 0..formal_parameter_count_without_receiver {
                value_iterator.post_inc(0);
            }
            frame_writer.push_stack_js_arguments(value_iterator.p(), extra_argument_count);
        }
    }

    pub unsafe fn do_compute_construct_create_stub_frame(
        &self,
        translated_frame: Ptr<TranslatedFrame>,
        frame_index: i32,
    ) {
        let mut value_iterator = translated_frame.begin();
        let is_topmost = self.output_count.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::Lazy case.
        check!(
            !is_topmost || matches!(self.deopt_kind, DeoptimizeKind::Lazy),
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        rt::dcheck!(matches!(translated_frame.kind(), TranslatedFrameKind::ConstructCreateStub));
        let parameters_count = translated_frame.height() as i32;
        let frame_info = ConstructStubFrameInfo::precise(parameters_count, is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = value_iterator.post_inc(0);
        if self.verbose_tracing_enabled() {
            printf_io_file(
                self.trace_scope().file(),
                c"  translating construct create stub => variable_frame_size=%d, frame_size=%d\n".p(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, parameters_count, self.isolate());
        let frame_writer = FrameWriter::new(self.p(), output_frame, self.verbose_trace_scope());
        rt::dcheck!(frame_index > 0 && frame_index < self.output_count);
        rt::dcheck!((*self.output.offset(frame_index as isize)).is_null());
        *self.output.offset(frame_index as isize).m() = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = (*self.output.offset(frame_index.wrapping_sub(1) as isize))
            .get_top()
            .wrapping_sub(output_frame_size as isize);
        output_frame.set_top(top_address);
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        for _ in 0..argument_padding_slots(parameters_count) {
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        // Compute the incoming parameter translation.
        frame_writer.push_stack_js_arguments(value_iterator.p(), parameters_count);
        rt::dcheck!(output_frame.get_last_argument_slot_offset(true) == frame_writer.top_offset());
        // Read caller's PC from the previous frame.
        let caller_pc = (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_pc();
        frame_writer.push_approved_caller_pc(caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_fp();
        frame_writer.push_caller_fp(caller_fp);
        let fp_value = top_address.wrapping_add(frame_writer.top_offset() as isize);
        output_frame.set_fp(fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            output_frame.set_register(fp_reg.code() as u32, fp_value);
        }
        // A marker value is used to mark the frame.
        let marker = StackFrame::type_to_marker(StackFrame::CONSTRUCT) as isize;
        frame_writer.push_raw_value(marker, c"context (construct stub sentinel)\n".p());
        frame_writer.push_translated_value(Ptr::to(&mut value_iterator.post_inc(0)), c"context".p());
        // Number of incoming arguments.
        let argc = parameters_count as u32;
        frame_writer.push_raw_value(argc as isize, c"argc\n".p());
        // The constructor function was mentioned explicitly in the
        // CONSTRUCT_STUB_FRAME.
        frame_writer.push_translated_value(function_iterator.p(), c"constructor function\n".p());
        // The deopt info contains the implicit receiver or the new target at the
        // position of the receiver. Copy it to the top of stack, with the hole value
        // as padding to maintain alignment.
        frame_writer
            .push_raw_object(TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base), c"padding\n".p());
        frame_writer.push_translated_value(receiver_iterator.p(), c"new target\n".p());
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".p(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = RETURN_REGISTER0;
            let result = self.input.get_register(result_reg.code() as u32);
            frame_writer.push_raw_value(result, c"subcall result\n".p());
        }
        let _cmp = cmp_eq_impl_lhs_translated_frame_iterator(translated_frame.end(), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq!(0, frame_writer.top_offset(), c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub = self.isolate.builtins().code(builtin::JSConstructStubGeneric);
        let start = construct_stub.instruction_start();
        let pc_offset = self.isolate.heap_mut().construct_stub_create_deopt_pc_offset().value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            output_frame.set_pc(PointerAuthentication::sign_and_check_pc(
                self.isolate(),
                pc_value as usize,
                frame_writer.frame().get_top() as usize,
            ) as isize);
        } else {
            output_frame.set_pc(pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            output_frame.set_register(context_reg.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            rt::dcheck!(matches!(self.deopt_kind, DeoptimizeKind::Lazy));
            let continuation = self.isolate.builtins().code(builtin::NotifyDeoptimized);
            output_frame.set_continuation(continuation.instruction_start() as isize);
        }
    }

    pub unsafe fn do_compute_construct_invoke_stub_frame(
        &self,
        translated_frame: Ptr<TranslatedFrame>,
        frame_index: i32,
    ) {
        let value_iterator = translated_frame.begin();
        let is_topmost = self.output_count.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::Lazy case.
        check!(
            !is_topmost || matches!(self.deopt_kind, DeoptimizeKind::Lazy),
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        rt::dcheck!(matches!(translated_frame.kind(), TranslatedFrameKind::ConstructInvokeStub));
        rt::dcheck!(translated_frame.height() == 0);
        let frame_info = FastConstructStubFrameInfo::precise(is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        if self.verbose_tracing_enabled() {
            printf_io_file(
                self.trace_scope().file(),
                c"  translating construct invoke stub => variable_frame_size=%d, frame_size=%d\n".p(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::create(output_frame_size, 0, self.isolate());
        let frame_writer = FrameWriter::new(self.p(), output_frame, self.verbose_trace_scope());
        rt::dcheck!(frame_index > 0 && frame_index < self.output_count);
        rt::dcheck!((*self.output.offset(frame_index as isize)).is_null());
        *self.output.offset(frame_index as isize).m() = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = (*self.output.offset(frame_index.wrapping_sub(1) as isize))
            .get_top()
            .wrapping_sub(output_frame_size as isize);
        output_frame.set_top(top_address);
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        value_iterator.post_inc(0);
        // Read caller's PC from the previous frame.
        let caller_pc = (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_pc();
        frame_writer.push_approved_caller_pc(caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_fp();
        frame_writer.push_caller_fp(caller_fp);
        let fp_value = top_address.wrapping_add(frame_writer.top_offset() as isize);
        output_frame.set_fp(fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            output_frame.set_register(fp_reg.code() as u32, fp_value);
        }
        let marker = StackFrame::type_to_marker(StackFrame::FAST_CONSTRUCT) as isize;
        frame_writer.push_raw_value(marker, c"fast construct stub sentinel\n".p());
        frame_writer.push_translated_value(Ptr::to(&mut value_iterator.post_inc(0)), c"context".p());
        frame_writer.push_translated_value(receiver_iterator.p(), c"implicit receiver".p());
        // The FastConstructFrame needs to be aligned in some architectures.
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        for _ in 0..argument_padding_slots(1) {
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".p(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = RETURN_REGISTER0;
            let result = self.input.get_register(result_reg.code() as u32);
            frame_writer.push_raw_value(result, c"subcall result\n".p());
        }
        let _cmp = cmp_eq_impl_lhs_translated_frame_iterator(translated_frame.end(), value_iterator);
        rt::check!(_cmp, v8_fatal, c"translated_frame->end() == value_iterator");
        check_eq!(0, frame_writer.top_offset(), c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub = self.isolate.builtins().code(builtin::InterpreterPushArgsThenFastConstructFunction);
        let start = construct_stub.instruction_start();
        let pc_offset = self.isolate.heap_mut().construct_stub_invoke_deopt_pc_offset().value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            output_frame.set_pc(PointerAuthentication::sign_and_check_pc(
                self.isolate(),
                pc_value as usize,
                frame_writer.frame().get_top() as usize,
            ) as isize);
        } else {
            output_frame.set_pc(pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            output_frame.set_register(context_reg.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            rt::dcheck!(matches!(self.deopt_kind, DeoptimizeKind::Lazy));
            let continuation = self.isolate.builtins().code(builtin::NotifyDeoptimized);
            output_frame.set_continuation(continuation.instruction_start() as isize);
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
        &self,
        wasm_call_return_kind: optional_2<ValueKind>,
    ) -> TranslatedValue {
        if wasm_call_return_kind.to_bool() {
            match *wasm_call_return_kind.value_mut() {
                ValueKind::I32 => {
                    return TranslatedValue::new_int32(
                        self.translated_state.p(),
                        self.input.get_register(RETURN_REGISTER0.code() as u32) as i32,
                    );
                }
                ValueKind::I64 => {
                    return TranslatedValue::new_int64_to_bigint(
                        self.translated_state.p(),
                        self.input.get_register(RETURN_REGISTER0.code() as u32),
                    );
                }
                ValueKind::F32 => {
                    return TranslatedValue::new_float(
                        self.translated_state.p(),
                        self.input.get_float_register(FP_RETURN_REGISTERS.p()[0].code() as u32),
                    );
                }
                ValueKind::F64 => {
                    return TranslatedValue::new_double(
                        self.translated_state.p(),
                        self.input.get_double_register(FP_RETURN_REGISTERS.p()[0].code() as u32),
                    );
                }
                ValueKind::RefNull | ValueKind::Ref => {
                    return TranslatedValue::new_tagged(
                        self.translated_state.p(),
                        TaggedObject::with_usize(self.input.get_register(RETURN_REGISTER0.code() as u32) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        TranslatedValue::new_tagged(
            self.translated_state.p(),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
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
        &self,
        translated_frame: Ptr<TranslatedFrame>,
        frame_index: i32,
        mode: BuiltinContinuationMode,
    ) {
        let result_iterator = translated_frame.end();
        let is_js_to_wasm_builtin_continuation =
            matches!(translated_frame.kind(), TranslatedFrameKind::JSToWasmBuiltinContinuation);
        if is_js_to_wasm_builtin_continuation {
            // For JSToWasmBuiltinContinuations, add a TranslatedValue with the result
            // of the Wasm call, extracted from the input FrameDescription.
            // This TranslatedValue will be written in the output frame in place of the
            // hole and we'll use ContinueToCodeStubBuiltin in place of
            // ContinueToCodeStubBuiltinWithResult.
            let result = self.translated_value_for_wasm_return_kind(translated_frame.wasm_call_return_kind());
            (*translated_frame).add(result.p());
        }
        let mut value_iterator = translated_frame.begin();
        let bytecode_offset = translated_frame.bytecode_offset();
        let builtin = Builtins::GetBuiltinFromBytecodeOffset(bytecode_offset);
        let continuation_descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
        let config = RegisterConfiguration::default();
        let is_bottommost = 0 == frame_index;
        let is_topmost = self.output_count.wrapping_sub(1) == frame_index;
        let parameters_count = translated_frame.height() as i32;
        let frame_info = BuiltinContinuationFrameInfo::precise(
            parameters_count,
            continuation_descriptor.p(),
            config,
            is_topmost,
            self.deopt_kind,
            mode,
        );
        let output_frame_size = frame_info.frame_size_in_bytes();
        let output_frame_size_above_fp = frame_info.frame_size_in_bytes_above_fp();
        // Validate types of parameters. They must all be tagged except for argc and
        // the dispatch handle for JS builtins.
        let mut has_argc = false;
        let register_parameter_count = continuation_descriptor.get_register_parameter_count();
        for i in 0..register_parameter_count {
            let type_ = continuation_descriptor.get_parameter_type(i);
            let code = continuation_descriptor.get_register_parameter(i).code() as i32;
            // Only tagged and int32 arguments are supported, and int32 only for the
            // arguments count and dispatch handle on JavaScript builtins.
            if type_.eq(MachineType::Int32()) {
                check!(code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.code() as i32 || code == JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER.code() as i32, c"code == kJavaScriptCallArgCountRegister.code() || code == kJavaScriptCallDispatchHandleRegister.code()");
                has_argc = true;
            } else {
                // Any other argument must be a tagged value.
                check!(is_any_tagged(type_.representation()), c"IsAnyTagged(type.representation())");
            }
        }
        check_eq!(
            builtin_continuation_mode_is_java_script(mode),
            has_argc,
            c"BuiltinContinuationModeIsJavaScript(mode) == has_argc"
        );
        if self.verbose_tracing_enabled() {
            printf_io_file(self.trace_scope().file(), c"  translating BuiltinContinuation to %s, => register_param_count=%d, stack_param_count=%d, frame_size=%d\n".p(), rt::va!(Builtins::name(builtin), register_parameter_count, frame_info.stack_parameter_count(), output_frame_size));
        }
        let output_frame =
            FrameDescription::create(output_frame_size, frame_info.stack_parameter_count() as i32, self.isolate());
        *self.output.offset(frame_index as isize).m() = output_frame;
        let frame_writer = FrameWriter::new(self.p(), output_frame, self.verbose_trace_scope());
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address: isize = if is_bottommost {
            self.caller_frame_top.wrapping_sub(output_frame_size as isize)
        } else {
            (*self.output.offset(frame_index.wrapping_sub(1) as isize))
                .get_top()
                .wrapping_sub(output_frame_size as isize)
        };
        output_frame.set_top(top_address);
        // Get the possible JSFunction for the case that this is a
        // JavaScriptBuiltinContinuationFrame, which needs the JSFunction pointer
        // like a normal JavaScriptFrame.
        let maybe_function = value_iterator.arrow_mut().get_raw_value().ptr() as isize;
        value_iterator.inc();
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let padding = argument_padding_slots(frame_info.stack_parameter_count() as i32);
        for _ in 0..padding {
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        rt::scoped!(vector<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>, register_values = vector::<TranslatedFrameIterator, allocator<TranslatedFrameIterator>>::new());
        let total_registers = config.num_general_registers();
        register_values.resize_with_value(total_registers as usize, value_iterator.p());
        if matches!(mode, BuiltinContinuationMode::STUB) {
            // Parameters into the stubs are stored with the register parameters first,
            // and stack parameters second, to match how builtin call descriptors are
            // defined.
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.get_register_parameter(i).code() as i32;
                register_values.index_mut(code as usize).assign(value_iterator.p());
                i += 1;
                value_iterator.inc();
            }
            rt::dcheck!(matches!(continuation_descriptor.get_stack_argument_order(), StackArgumentOrder::DEFAULT));
            let mut i: u32 = 0;
            while i < frame_info.translated_stack_parameter_count() {
                frame_writer.push_translated_value(value_iterator.p(), c"stack parameter".p());
                i += 1;
                value_iterator.inc();
            }
            if frame_info.frame_has_result_stack_slot() {
                if is_js_to_wasm_builtin_continuation {
                    frame_writer.push_translated_value(result_iterator.p(), c"return result on lazy deopt\n".p());
                } else {
                    rt::dcheck!(result_iterator.eq(translated_frame.end()));
                    frame_writer.push_raw_object(
                        TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                        c"placeholder for return result on lazy deopt\n".p(),
                    );
                }
            }
        } else {
            // JavaScript builtin.
            if frame_info.frame_has_result_stack_slot() {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"placeholder for return result on lazy deopt\n".p(),
                );
            }
            match mode {
                BuiltinContinuationMode::STUB => {
                    unreachable!();
                }
                BuiltinContinuationMode::JAVASCRIPT => {}
                BuiltinContinuationMode::JAVASCRIPT_WITH_CATCH => {
                    frame_writer.push_raw_object(
                        TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                        c"placeholder for exception on lazy deopt\n".p(),
                    );
                }
                BuiltinContinuationMode::JAVASCRIPT_HANDLE_EXCEPTION => {
                    let accumulator_value = self.input.get_register(INTERPRETER_ACCUMULATOR_REGISTER.code() as u32);
                    frame_writer.push_raw_object(
                        TaggedObject::with_usize(accumulator_value as usize),
                        c"exception (from accumulator)\n".p(),
                    );
                }
            }
            frame_writer
                .push_stack_js_arguments(value_iterator.p(), frame_info.translated_stack_parameter_count() as i32);
            // Parameters into JS builtins are stored with the stack parameters first,
            // and the JS trampoline register parameters second, so that the first
            // parameter is always the receiver (for frame iteration).
            // DCHECK_EQ(register_parameter_count, JSTrampolineDescriptor::get_register_parameter_count());
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.get_register_parameter(i).code() as i32;
                register_values.index_mut(code as usize).assign(value_iterator.p());
                i += 1;
                value_iterator.inc();
            }
        }
        rt::dcheck!(output_frame.get_last_argument_slot_offset(true) == frame_writer.top_offset());
        // The context register is always implicit in the CallInterfaceDescriptor but
        // its register must be explicitly set when continuing to the builtin. Make
        // sure that it's harvested from the translation and copied into the register
        // set (it was automatically added at the end of the FrameState by the
        // instruction selector).
        let context = value_iterator.arrow_mut().get_raw_value();
        let value = context.ptr() as isize;
        let context_register_value = value_iterator.post_inc(0);
        register_values.index_mut(CONTEXT_REGISTER.code() as usize).assign(context_register_value.p());
        output_frame.set_register(CONTEXT_REGISTER.code() as u32, value);
        // Set caller's PC (JSFunction continuation).
        if is_bottommost {
            frame_writer.push_bottommost_caller_pc(self.caller_pc);
        } else {
            frame_writer.push_approved_caller_pc((*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_pc());
        }
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp: isize = if is_bottommost {
            self.caller_fp
        } else {
            (*self.output.offset(frame_index.wrapping_sub(1) as isize)).get_fp()
        };
        frame_writer.push_caller_fp(caller_fp);
        let fp_value = top_address.wrapping_add(frame_writer.top_offset() as isize);
        output_frame.set_fp(fp_value);
        rt::dcheck!(output_frame_size_above_fp == frame_writer.top_offset());
        // A marker value is used in place of the context.
        let marker = StackFrame::type_to_marker(builtin_continuation_mode_to_frame_type(mode)) as isize;
        frame_writer.push_raw_value(marker, c"context (builtin continuation sentinel)\n".p());
        if builtin_continuation_mode_is_java_script(mode) {
            frame_writer.push_raw_value(maybe_function, c"JSFunction\n".p());
        } else {
            frame_writer.push_raw_value(0, c"unused\n".p());
        }
        // The delta from the SP to the FP; used to reconstruct SP in
        // Isolate::unwind_and_find_handler.
        frame_writer.push_raw_object(
            TaggedObject::from_tagged_impl(Smi::from_int(output_frame_size_above_fp as i32).base),
            c"frame height at deoptimization\n".p(),
        );
        // The context even if this is a stub continuation frame. We can't use the
        // usual context slot, because we must store the frame marker there.
        frame_writer.push_translated_value(context_register_value.p(), c"builtin JavaScript context\n".p());
        // The builtin to continue to.
        frame_writer
            .push_raw_object(TaggedObject::from_tagged_impl(Smi::from_int(builtin).base), c"builtin index\n".p());
        let allocatable_register_count = config.num_allocatable_general_registers();
        for i in 0..allocatable_register_count {
            let code = config.get_allocatable_general_code(i);
            rt::local!(str_, array<i8, 128>);
            if self.verbose_tracing_enabled() {
                if builtin_continuation_mode_is_java_script(mode)
                    && code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.code() as i32
                {
                    snprintf(
                        span::from_array_mut(str_),
                        c"tagged argument count %s (will be untagged by continuation)\n".p(),
                        rt::va!(register_name(RegisterBase::from_code(code as i8))),
                    );
                } else {
                    snprintf(
                        span::from_array_mut(str_),
                        c"builtin register argument %s\n".p(),
                        rt::va!(register_name(RegisterBase::from_code(code as i8))),
                    );
                }
            }
            frame_writer.push_translated_value(
                register_values.index_mut(code as usize),
                if self.verbose_tracing_enabled() { str_.data_mut() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            );
        }
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned.
        let padding_slot_count = BuiltinContinuationFrameConstants::padding_slot_count(allocatable_register_count);
        for _ in 0..padding_slot_count {
            frame_writer.push_raw_object(
                TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                c"padding\n".p(),
            );
        }
        if is_topmost {
            for _ in 0..argument_padding_slots(1) {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
                    c"padding\n".p(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            // For JS-to-Wasm builtin continuations the returns are handled differently
            // and we can't push untagged return values onto the stack as they would be
            // visited during a GC and treated as tagged stack slots.
            if frame_info.frame_has_result_stack_slot() && !is_js_to_wasm_builtin_continuation {
                let result_reg = RETURN_REGISTER0;
                frame_writer
                    .push_raw_value(self.input.get_register(result_reg.code() as u32), c"callback result\n".p());
            } else {
                frame_writer.push_raw_object(
                    TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                    c"callback result\n".p(),
                );
            }
        }
        let _cmp = cmp_eq_impl_lhs_translated_frame_iterator(result_iterator, value_iterator);
        rt::check!(_cmp, v8_fatal, c"result_iterator == value_iterator");
        check_eq!(0, frame_writer.top_offset(), c"0u == frame_writer.top_offset()");
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {runtime_notify_deoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            output_frame.set_register(context_reg.code() as u32, context_value);
        }
        // Ensure the frame pointer register points to the callee's frame. The builtin
        // will build its own frame once we continue to it.
        let fp_reg = JavaScriptFrame::fp_register();
        output_frame.set_register(fp_reg.code() as u32, fp_value);
        // For JSToWasmBuiltinContinuations use ContinueToCodeStubBuiltin, and not
        // ContinueToCodeStubBuiltinWithResult because we don't want to overwrite the
        // return value that we have already set.
        let continue_to_builtin = self.isolate().builtins().code(Self::trampoline_for_builtin_continuation(
            mode,
            frame_info.frame_has_result_stack_slot() && !is_js_to_wasm_builtin_continuation,
        ));
        let pc = (continue_to_builtin.instruction_start() as isize)
            .wrapping_add(self.isolate().heap_mut().deopt_pc_offset_after_adapt_shadow_stack().value() as isize);
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::sign_and_check_pc(
                self.isolate(),
                pc as usize,
                frame_writer.frame().get_top() as usize,
            ) as isize;
            output_frame.set_pc(top_most_pc);
        } else {
            output_frame.set_pc(pc);
        }
        let continuation = self.isolate().builtins().code(builtin::NotifyDeoptimized);
        output_frame.set_continuation(continuation.instruction_start() as isize);
    }

    pub unsafe fn materialize_heap_objects(&self) {
        self.translated_state.prepare(self.stack_fp as usize);
        if V8_FLAGS.deopt_every_n_times.to_value() > 0 {
            // Doing a GC here will find problems with the deoptimized frames.
            self.isolate.heap_mut().collect_all_garbage(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
            );
        }
        for materialization in
            rt::each(self.values_to_materialize.begin_mut().__i, self.values_to_materialize.end_mut().__i)
        {
            let value =
                DirectHandle::<Object, Handle<Object>>::from_handle(materialization.value.arrow_mut().get_value());
            sbxcheck!(is_heap_object(value.deref_object()), c"IsHeapObject(*value)");
            if self.verbose_tracing_enabled() {
                printf_io_file(
                    self.trace_scope().file(),
                    c"Materialization [0x%012lx] <- 0x%012lx ;  ".p(),
                    rt::va!(materialization.output_slot_address as isize, value.deref_object().ptr()),
                );
                short_print(value.deref_object(), self.trace_scope().file());
                printf_io_file(self.trace_scope().file(), c"\n".p(), rt::va!());
            }
            *Ptr::new(materialization.output_slot_address as *mut usize).m() = value.deref_object().ptr();
        }
        for fbv_materialization in rt::each(
            self.feedback_vector_to_materialize.begin_mut().__i,
            self.feedback_vector_to_materialize.end_mut().__i,
        ) {
            let closure =
                DirectHandle::<Object, Handle<Object>>::from_handle(fbv_materialization.value.arrow_mut().get_value());
            rt::dcheck!(is_js_function(closure.deref_object()));
            let feedback_vector = TaggedObject::from_tagged_impl(
                cast::<JSFunction, Object, _, Tagged<JSFunction>>(closure.deref_object())
                    .raw_feedback_cell()
                    .value()
                    .base
                    .base,
            );
            check!(is_feedback_vector(feedback_vector), c"IsFeedbackVector(feedback_vector)");
            *Ptr::new(fbv_materialization.output_slot_address as *mut usize).m() = feedback_vector.ptr();
        }
        self.translated_state.verify_materialized_objects();
        self.isolate.materialized_object_store().remove(self.stack_fp as usize);
    }

    pub unsafe fn process_deopt_reason(&self, reason: DeoptimizeReason, optimized_code: DirectHandle<Code>) {
        let feedback_updated = self.translated_state.do_update_feedback(reason);
        if self.verbose_tracing_enabled() && feedback_updated {
            let file = self.trace_scope().file();
            printf_io_file(file, c"Feedback updated from deoptimization at ".p(), rt::va!());
            rt::object!(outstr = OFStream::construct(file));
            self.get_deopt_info().position.print_code(outstr.cast(), optimized_code.deref());
            printf_io_file(
                file,
                c", %s\n".p(),
                rt::va!(deoptimize_reason_to_string(self.get_deopt_info().deopt_reason)),
            );
        }
    }

    pub unsafe fn queue_value_for_materialization(
        &self,
        output_address: usize,
        obj: TaggedObject,
        iterator: Ptr<TranslatedFrameIterator>,
    ) {
        if obj.eq(ReadOnlyRoots::from_isolate(self.isolate).arguments_marker().base.base.base) {
            self.values_to_materialize
                .push_back(Ptr::to(&mut ValueToMaterialize { output_slot_address: output_address, value: *iterator }));
        }
    }

    pub unsafe fn queue_feedback_vector_for_materialization(
        &self,
        output_address: usize,
        iterator: Ptr<TranslatedFrameIterator>,
    ) {
        self.feedback_vector_to_materialize
            .push_back(Ptr::to(&mut ValueToMaterialize { output_slot_address: output_address, value: *iterator }));
    }

    pub unsafe fn compute_input_frame_above_fp_fixed_size(&self) -> u32 {
        let mut fixed_size = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32;
        // DCHECK_IMPLIES(function.is_null(), compiled_code->parameter_count() == 0);
        fixed_size = fixed_size.wrapping_add(Self::compute_incoming_argument_size(self.compiled_code));
        fixed_size
    }
}

/// Get the actual deopt call PC from the return address of the deopt, which
/// points to immediately after the deopt call).
///
/// See also the Deoptimizer constructor.
pub unsafe fn get_deopt_call_pc_from_return_pc(return_pc: usize, code: Tagged<Code>) -> usize {
    rt::dcheck!(*EAGER_DEOPT_EXIT_SIZE.p() > 0);
    rt::dcheck!(*LAZY_DEOPT_EXIT_SIZE.p() > 0);
    let deopt_data = code.deoptimization_data();
    let deopt_start = code.instruction_start().wrapping_add(deopt_data.deopt_exit_start().value() as usize);
    let eager_deopt_count = deopt_data.eager_deopt_count().value();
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
    pub unsafe fn compute_input_frame_size(&self) -> u32 {
        // The fp-to-sp delta already takes the context, constant pool pointer and the
        // function into account so we have to avoid double counting them.
        let fixed_size_above_fp = self.compute_input_frame_above_fp_fixed_size();
        let result = fixed_size_above_fp.wrapping_add(self.fp_to_sp_delta as u32);
        // DCHECK(code_kind_can_deoptimize(compiled_code->kind()));
        let stack_slots = self.compiled_code.stack_slots();
        if self.compiled_code.is_maglevved() && !self.deoptimizing_throw {
            // Maglev code can deopt in deferred code which has spilled registers across
            // the call. These will be included in the fp_to_sp_delta, but the expected
            // frame size won't include them, so we need to check for less-equal rather
            // than equal. For deoptimizing throws, these will have already been trimmed
            // off.
            check_le!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
            // With slow asserts we can check this exactly, by looking up the safepoint.
            if FlagValues::ENABLE_SLOW_ASSERTS.to_value() {
                let deopt_call_pc = get_deopt_call_pc_from_return_pc(self.from, self.compiled_code);
                rt::local!(
                    table =
                        MaglevSafepointTable::construct_with_isolate(self.isolate, deopt_call_pc, self.compiled_code)
                );
                let safepoint = table.find_entry(deopt_call_pc);
                let extra_spills = safepoint.num_extra_spill_slots() as u32;
                check_eq!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32).wrapping_add(extra_spills * SYSTEM_POINTER_SIZE as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp + extra_spills * kSystemPointerSize == result");
            }
        } else {
            // TurboFan code can be deopted right after fast API calls, when parameters
            // may still be on the stack.
            // TODO(422364570): Find a way to get the exact stack size here, and then
            // use the `CHECK_EQ` here instead of `CHECK_LE`, similar to what Maglev
            // does.
            check_le!(fixed_size_above_fp.wrapping_add(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE as u32)).wrapping_sub(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as u32), result, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
        }
        result
    }

    pub unsafe fn compute_incoming_argument_size(code: Tagged<Code>) -> u32 {
        let parameter_slots = code.parameter_count() as i32;
        (parameter_slots * SYSTEM_POINTER_SIZE) as u32
    }

    pub unsafe fn compute_deopt_info(code: Tagged<Code>, pc: usize) -> DeoptimizerDeoptInfo {
        check!(
            code.instruction_start() <= pc && pc <= code.instruction_end(),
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
        while !it.done() && it.rinfo().pc() < pc {
            it.next();
        }
        while !it.done() && it.rinfo().pc() == pc {
            let info = it.rinfo();
            if matches!(info.rmode(), RelocInfoMode::DEOPT_SCRIPT_OFFSET) {
                let script_offset = info.data() as i32;
                it.next();
                // DCHECK(it.rinfo()->rmode() == RelocInfo::DEOPT_INLINING_ID);
                let inlining_id = it.rinfo().data() as i32;
                position = SourcePosition::new(script_offset, inlining_id);
            } else if matches!(info.rmode(), RelocInfoMode::DEOPT_ID) {
                deopt_id = info.data() as i32;
            } else if matches!(info.rmode(), RelocInfoMode::DEOPT_REASON) {
                reason = DeoptimizeReason::from_raw(info.data() as u8);
            }
            it.next();
        }
        let mut v = rt::room!(DeoptimizerDeoptInfo);
        v.position = position;
        v.deopt_id = deopt_id;
        v.deopt_reason = reason;
        v
    }
}
