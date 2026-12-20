// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/deoptimizer.cc, src/deoptimizer/deoptimizer.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::{Is64, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_DebugSideTable, unique_ptr_LiftoffFrameDescriptionForDeopt, unique_ptr_ObjectIterator,
    unique_ptr_SafepointScope,
};
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_ee55d;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_48189, __Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_15d95,
    __Cr_optional_695cf,
};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::{
    vector_DeoptimizationLiteral, vector_LiftoffVarState, vector_ValueToMaterialize, vector_WasmCode_ptr,
    vector_WasmFunction, vector_iterator,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::ostringstream;
use crate::lib::stack::stack_isize;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_u32};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::PerformHeapLimitCheckTag;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpGEImpl_usize_i32, CmpGEImpl_usize_usize, CmpGTImpl_i32_i32, CmpGTImpl_usize_usize,
    CmpLEImpl_i32_i32, CmpLTImpl_usize_usize, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_3247d,
    base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_cba87,
    kUnimplementedCodeMessage,
};
use crate::src::base::memory::{Memory, base_ReadUnalignedValue_usize_28_77a81};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::SmallVector_TranslatedFrame_3;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{IsAnyTagged, MachineType};
use crate::src::codegen::maglev_safepoint_table::{MaglevSafepointEntry, MaglevSafepointTable};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::codegen::safepoint_table::SafepointTable;
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    ArgumentPaddingSlots, Register, RegisterName, kContextRegister, kInterpreterAccumulatorRegister,
    kJavaScriptCallArgCountRegister, kJavaScriptCallDispatchHandleRegister, kPtrComprCageBaseRegister,
    kReturnRegister0, kReturnRegister1, kRootRegister, no_reg,
};
use crate::src::common::globals::{
    DeoptimizeKind, JSParameterCount, blocking_behavior, cached_tiering_decision, concurrency_mode, deoptimize_kind,
    garbage_collection_reason, kAcquireLoad, kFPOnStackSize, kJSArgcReceiverSlots, kLastDeoptimizeKind, kMaxUInt32,
    kNoDeoptimizationId, kNoSourcePosition, kPCOnStackSize, kStackLimitSlackForDeoptimizationInBytes,
    kSystemPointerSize,
};
use crate::src::common::simd128::Simd128;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{
    CmpEQImpl_iterator_ref_iterator_ref, CmpEQImpl_usize_i32, CmpGEImpl_i32_i32, CmpGEImpl_u32_i32,
    CmpGTImpl_usize_i32, CmpLEImpl_u32_u32,
};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_SafepointScope_0;
use crate::src::debug::debug::Debug;
use crate::src::deoptimizer::deoptimize_reason::{
    DeoptimizeReason, DeoptimizeReasonToString, DeoptimizeReasonToString_LazyDeoptimizeReason,
    IsDeoptimizationWithoutCodeInvalidation, LazyDeoptimizeReason, deoptimize_reason, lazy_deoptimize_reason,
};
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::frame_description::{FrameDescription, RegisterValues};
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::deoptimizer::translated_state::{
    DeoptimizationLiteralProvider, TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::deoptimizer::x64::deoptimizer_x64::{
    Deoptimizer_kAdaptShadowStackOffsetToSubtract, Deoptimizer_kEagerDeoptExitSize, Deoptimizer_kLazyDeoptExitSize,
};
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::frame_constants::{
    BuiltinContinuationFrameConstants, CommonFrameConstants, StandardFrameConstants, TypedFrameConstants,
};
use crate::src::execution::frames::{
    BuiltinContinuationFrameInfo, BuiltinContinuationMode, ConstructStubFrameInfo, FastConstructStubFrameInfo,
    JavaScriptFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrame_Type, UnoptimizedFrameInfo,
    builtin_continuation_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::execution::x64::frame_constants_x64::WasmLiftoffFrameConstants;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::safepoint::{SafepointScope, safepoint_kind};
use crate::src::heap::spaces::ObjectIterator_vtable;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter};
use crate::src::logging::log::{TimerEventDeoptimizeCode, TimerEventScope};
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, SbxCast_71c5, TrustedCast_Tagged_HeapObject,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, CodeKindCanDeoptimize, code_kind};
use crate::src::objects::deoptimization_data::{
    DeoptTranslationIterator, DeoptimizationData, DeoptimizationFrameTranslation_Iterator_,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::ProtectedFixedArray;
use crate::src::objects::heap_object::{IsFeedbackVector, IsJSFunction_Tagged_HeapObject};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Object, ShortPrint__IO_FILE_ptr};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::hardware_support::DisallowSandboxAccess;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::OFStream;
use crate::src::utils::utils::{BytecodeOffset, PrintF, PrintF__IO_FILE_ptr};
use crate::src::wasm::baseline::liftoff_assembler::op_shl;
use crate::src::wasm::baseline::liftoff_compiler::{ExecuteLiftoffCompilation, LiftoffOptions, location_kind_for_deopt};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::signature_hashing::wasm_IterateSignatureImpl_DummyResultCollector_FunctionSig_FunctionSig_ptr_bool_DummyResultCollector_ref_i_81db9;
use crate::src::wasm::value_type::{ValueType, kF32, kF64, kI32, kI64, kRef, kRefNull, kS128};
use crate::src::wasm::wasm_code_manager::{NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_deopt_data::WasmDeoptView;
use crate::src::wasm::wasm_engine::{GetWasmCodeManager, GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::WasmDetectedFeatures;
use crate::src::wasm::wasm_linkage::kFpReturnRegisters;
use crate::src::wasm::wasm_module::{FunctionTypeFeedback, WasmModule, declared_function_index};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_tier::{ForDebugging, kForDebugging, kNotForDebugging};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizableCodeIterator {
    pub isolate_: *mut Isolate,
    pub safepoint_scope_: unique_ptr_SafepointScope,
    pub object_iterator_: unique_ptr_ObjectIterator,
    pub state_: DeoptimizableCodeIterator_Enum,
}

impl rt::Destroy for DeoptimizableCodeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizableCodeIterator) { DeoptimizableCodeIterator::dtor(this) }
}

impl DeoptimizableCodeIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ObjectIterator::__Cr_dtor_ef13e(&raw mut (*this).object_iterator_);
        unique_ptr_SafepointScope::__Cr_dtor_22b93(&raw mut (*this).safepoint_scope_);
    }
}

pub type DeoptimizableCodeIterator_Enum = u32;
impl DeoptimizableCodeIterator {
    pub const kIteratingCodeSpace: DeoptimizableCodeIterator_Enum = 0;
    pub const kIteratingCodeLOSpace: DeoptimizableCodeIterator_Enum = 1;
    pub const kDone: DeoptimizableCodeIterator_Enum = 2;

    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self {
            isolate_: isolate,
            safepoint_scope_: make_unique_SafepointScope_0(
                isolate,
                if Isolate::is_shared_space_isolate(isolate) {
                    safepoint_kind::kGlobal
                } else {
                    safepoint_kind::kIsolate
                },
            ),
            object_iterator_: PagedSpaceBase::GetObjectIterator(
                Heap::code_space(Isolate::heap(isolate)) as *mut PagedSpaceBase,
                Isolate::heap(isolate),
            ),
            state_: Self::kIteratingCodeSpace,
        }
    }

    pub unsafe fn Next(this: *mut Self) -> internal_Tagged_c3d49<Code> {
        loop {
            let this_1 = (*this).object_iterator_.op_arrow();
            let object: Tagged_HeapObject = ((**(this_1 as *const *const ObjectIterator_vtable)).Next)(this_1);
            if object.is_null() {
                // No objects left in the current iterator, try to move to the next space
                // based on the state.
                let on_3 = (*this).state_;
                match on_3 {
                    Self::kIteratingCodeSpace => {
                        let this_2 = Heap::code_lo_space(Isolate::heap((*this).isolate_)) as *mut LargeObjectSpace;
                        unique_ptr_ObjectIterator::op_assign_unique_ptr_ObjectIterator_ref(
                            &raw mut (*this).object_iterator_,
                            &mut rt::scoped(LargeObjectSpace::GetObjectIterator(
                                this_2,
                                Isolate::heap((*this).isolate_),
                            ))
                            .0,
                        );
                        (*this).state_ = Self::kIteratingCodeLOSpace;
                        continue;
                    }
                    Self::kIteratingCodeLOSpace | Self::kDone => {
                        if on_3 == Self::kIteratingCodeLOSpace {
                            // No other spaces to iterate, so clean up and we're done. Keep the
                            // object iterator so that it keeps returning null on Next(), to avoid
                            // needing to branch on state_ before the while loop, but drop the
                            // safepoint scope since we no longer need to stop the heap from
                            // moving.
                            unique_ptr_SafepointScope::reset_SafepointScope_ptr(
                                &raw mut (*this).safepoint_scope_,
                                std::ptr::null_mut::<SafepointScope>(),
                            );
                            (*this).state_ = Self::kDone;
                        }
                        return <internal_Tagged_c3d49<Code>>::new();
                    }
                    _ => {}
                }
            }
            let istream = SbxCast_71c5(
                TrustedCast_Tagged_HeapObject::<TrustedObject>(object, SourceLocation::CurrentIfDebug()),
                SourceLocation::CurrentIfDebug(),
            );
            let mut code = <internal_Tagged_c3d49<Code>>::new();
            if !InstructionStream::TryGetCode(istream.op_arrow(), &raw mut code, kAcquireLoad) {
                continue;
            }
            if !CodeKindCanDeoptimize(Code::kind(code.op_arrow())) {
                continue;
            }
            return code;
        }
    }
}

/// {FrameWriter} offers a stack writer abstraction for writing
/// FrameDescriptions. The main service the class provides is managing
/// {top_offset_}, i.e. the offset of the next slot to write to.
///
/// Note: Not in an anonymous namespace due to the friend class declaration
/// in Deoptimizer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameWriter {
    pub deoptimizer_: *mut Deoptimizer,
    pub frame_: *mut FrameDescription,
    pub trace_scope_: *mut CodeTracer_Scope,
    pub top_offset_: u32,
}

impl FrameWriter {
    #[inline]
    pub unsafe fn new(
        deoptimizer: *mut Deoptimizer,
        frame: *mut FrameDescription,
        trace_scope: *mut CodeTracer_Scope,
    ) -> Self {
        Self {
            deoptimizer_: deoptimizer,
            frame_: frame,
            trace_scope_: trace_scope,
            top_offset_: FrameDescription::GetFrameSize(frame),
        }
    }

    #[inline]
    pub unsafe fn PushRawValue(this: *mut Self, value: isize, debug_hint: *const i8) {
        Self::PushValue(this, value);
        if !(*this).trace_scope_.is_null() {
            Self::DebugPrintOutputValue(this, value, debug_hint);
        }
    }

    #[inline]
    pub unsafe fn PushRawObject(this: *mut Self, obj: Tagged_Object, debug_hint: *const i8) {
        let value = obj.base.ptr() as isize;
        Self::PushValue(this, value);
        if !(*this).trace_scope_.is_null() {
            Self::DebugPrintOutputObject(this, obj, (*this).top_offset_, debug_hint);
        }
    }

    /// There is no check against the allowed addresses for bottommost frames, as
    /// the caller's pc could be anything. The caller's pc pushed here should never
    /// be re-signed.
    #[inline]
    pub unsafe fn PushBottommostCallerPc(this: *mut Self, pc: isize) {
        (*this).top_offset_ = (*this).top_offset_.wrapping_sub(kPCOnStackSize as u32);
        FrameDescription::SetFrameSlot((*this).frame_, (*this).top_offset_, pc);
        Self::DebugPrintOutputPc(this, pc, c"bottommost caller's pc\n".as_ptr());
    }

    #[inline]
    pub unsafe fn PushApprovedCallerPc(this: *mut Self, pc: isize) {
        (*this).top_offset_ = (*this).top_offset_.wrapping_sub(kPCOnStackSize as u32);
        FrameDescription::SetCallerPc((*this).frame_, (*this).top_offset_, pc);
        Self::DebugPrintOutputPc(this, pc, c"caller's pc\n".as_ptr());
    }

    #[inline]
    pub unsafe fn PushCallerFp(this: *mut Self, fp: isize) {
        (*this).top_offset_ = (*this).top_offset_.wrapping_sub(kFPOnStackSize as u32);
        FrameDescription::SetCallerFp((*this).frame_, (*this).top_offset_, fp);
        Self::DebugPrintOutputValue(this, fp, c"caller's fp\n".as_ptr());
    }

    #[inline]
    pub unsafe fn PushTranslatedValue(
        this: *mut Self,
        iterator: *const TranslatedFrame_iterator,
        debug_hint: *const i8,
    ) -> Tagged_Object {
        let _cmp = CmpGEImpl_u32_i32((*this).top_offset_, kSystemPointerSize);
        rt::check!(_cmp, V8_Fatal, c"top_offset_ >= kSystemPointerSize");
        (*this).top_offset_ = (*this).top_offset_.wrapping_sub(kSystemPointerSize as u32);
        Self::WriteTranslatedValueAt(this, (*this).top_offset_, iterator, debug_hint)
    }

    #[inline]
    pub unsafe fn PushTranslatedContext(this: *mut Self, iterator: *const TranslatedFrame_iterator) {
        let obj = Self::PushTranslatedValue(this, iterator, c"context".as_ptr());
        // The context slot of a StandardFrame shares its offset with the frame
        // type marker of a TypedFrame, so it must never contain a Smi marker.
        rt::check!(IsHeapObject(obj), V8_Fatal, c"IsHeapObject(obj)");
    }

    #[inline]
    pub unsafe fn PushFeedbackVectorForMaterialization(this: *mut Self, iterator: *const TranslatedFrame_iterator) {
        // Push a marker temporarily.
        Self::PushRawObject(
            this,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Deoptimizer::isolate((*this).deoptimizer_))
                    .arguments_marker()
                    .base
                    .base
                    .base,
            ),
            c"feedback vector".as_ptr(),
        );
        Deoptimizer::QueueFeedbackVectorForMaterialization(
            (*this).deoptimizer_,
            Self::output_address(this, (*this).top_offset_),
            iterator,
        );
    }

    #[inline]
    pub unsafe fn PushStackJSArguments(
        this: *mut Self,
        iterator: *mut TranslatedFrame_iterator,
        parameters_count: i32,
    ) {
        // Walk values forward (receiver first, argN last) and write each into its
        // destination slot. The layout matches a reverse-push: receiver lands at
        // the lowest offset and argN at the highest. This avoids buffering
        // iterators in a temporary vector.
        let _cmp = CmpGEImpl_u32_i32((*this).top_offset_, parameters_count.wrapping_mul(kSystemPointerSize));
        rt::check!(_cmp, V8_Fatal, c"top_offset_ >= parameters_count * kSystemPointerSize");
        let final_top_offset =
            (*this).top_offset_.wrapping_sub(parameters_count.wrapping_mul(kSystemPointerSize) as u32);
        let mut i: i32 = 0;
        while i < parameters_count {
            let slot_offset = final_top_offset.wrapping_add(i.wrapping_mul(kSystemPointerSize) as u32);
            Self::WriteTranslatedValueAt(this, slot_offset, iterator, c"stack parameter".as_ptr());
            i = i.wrapping_add(1);
            TranslatedFrame_iterator::op_inc(iterator);
        }
        (*this).top_offset_ = final_top_offset;
    }

    #[inline]
    pub unsafe fn top_offset(this: *const Self) -> u32 { (*this).top_offset_ }

    #[inline]
    pub unsafe fn frame(this: *mut Self) -> *mut FrameDescription { (*this).frame_ }

    #[inline]
    pub unsafe fn PushValue(this: *mut Self, value: isize) {
        let _cmp = CmpGEImpl_u32_i32((*this).top_offset_, 0);
        rt::check!(_cmp, V8_Fatal, c"top_offset_ >= 0");
        (*this).top_offset_ = (*this).top_offset_.wrapping_sub(kSystemPointerSize as u32);
        FrameDescription::SetFrameSlot((*this).frame_, (*this).top_offset_, value);
    }

    #[inline]
    pub unsafe fn output_address(this: *mut Self, output_offset: u32) -> usize {
        let output_address = (FrameDescription::GetTop((*this).frame_) as usize).wrapping_add(output_offset as usize);
        output_address
    }

    #[inline]
    pub unsafe fn WriteTranslatedValueAt(
        this: *mut Self,
        offset: u32,
        iterator: *const TranslatedFrame_iterator,
        debug_hint: *const i8,
    ) -> Tagged_Object {
        let obj = TranslatedValue::GetRawValue((*iterator).op_arrow_const());
        FrameDescription::SetFrameSlot((*this).frame_, offset, obj.base.ptr() as isize);
        if !(*this).trace_scope_.is_null() {
            Self::DebugPrintOutputObject(this, obj, offset, debug_hint);
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file((*this).trace_scope_),
                c" (input #%d)\n".as_ptr(),
                rt::va!((*iterator).input_index()),
            );
        }
        Deoptimizer::QueueValueForMaterialization(
            (*this).deoptimizer_,
            Self::output_address(this, offset),
            obj,
            iterator,
        );
        obj
    }

    #[inline]
    pub unsafe fn DebugPrintOutputValue(this: *mut Self, value: isize, debug_hint: *const i8) {
        if !(*this).trace_scope_.is_null() {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file((*this).trace_scope_),
                c"    0x%012lx: [top + %3d] <- 0x%012lx ;  %s".as_ptr(),
                rt::va!(Self::output_address(this, (*this).top_offset_), (*this).top_offset_, value, debug_hint),
            );
        }
    }

    #[inline]
    pub unsafe fn DebugPrintOutputPc(this: *mut Self, value: isize, debug_hint: *const i8) {
        Self::DebugPrintOutputValue(this, value, debug_hint);
    }

    #[inline]
    pub unsafe fn DebugPrintOutputObject(
        this: *mut Self,
        obj: Tagged_Object,
        output_offset: u32,
        debug_hint: *const i8,
    ) {
        if !(*this).trace_scope_.is_null() {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file((*this).trace_scope_),
                c"    0x%012lx: [top + %3d] <- ".as_ptr(),
                rt::va!(Self::output_address(this, output_offset), output_offset),
            );
            if IsSmi_Tagged_Object(obj) {
                PrintF__IO_FILE_ptr(
                    CodeTracer_Scope::file((*this).trace_scope_),
                    c"0x%012lx <Smi %d>".as_ptr(),
                    rt::va!(obj.base.ptr(), Cast_Smi_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).value()),
                );
            } else {
                ShortPrint__IO_FILE_ptr(obj, CodeTracer_Scope::file((*this).trace_scope_));
            }
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file((*this).trace_scope_), c" ;  %s".as_ptr(), rt::va!(debug_hint));
        }
    }
}

impl Deoptimizer {
    /// We rely on this function not causing a GC. It is called from generated code
    /// without having a real stack frame in place.
    pub unsafe fn New(
        raw_function: usize,
        kind: DeoptimizeKind,
        from: usize,
        fp_to_sp_delta: i32,
        isolate: *mut Isolate,
    ) -> *mut Self {
        // This is zero for wasm.
        let function: internal_Tagged_c3d49<JSFunction> = if raw_function != 0 {
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                Tagged_Object::new_usize(raw_function),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            <internal_Tagged_c3d49<JSFunction>>::new()
        };
        let deoptimizer = Malloced::op_new(size_of::<Self>()) as *mut Self;
        Self::ctor(deoptimizer, isolate, function, kind, from, fp_to_sp_delta);
        Isolate::set_current_deoptimizer(isolate, deoptimizer);
        deoptimizer
    }

    pub unsafe fn Grab(isolate: *mut Isolate) -> *mut Self {
        let result = Isolate::GetAndClearCurrentDeoptimizer(isolate);
        Self::DeleteFrameDescriptions(result);
        result
    }

    /// Delete and deregister the deoptimizer from the current isolate. Returns the
    /// count of output (liftoff) frames that were constructed by the deoptimizer.
    pub unsafe fn DeleteForWasm(isolate: *mut Isolate) -> usize {
        // The deoptimizer disallows garbage collections.
        let deoptimizer = Self::Grab(isolate);
        let output_count = Self::output_count(deoptimizer);
        if !deoptimizer.is_null() {
            Self::dtor(deoptimizer);
            Malloced::op_delete(deoptimizer as *mut rt::c_void);
        }
        // Now garbage collections are allowed again.
        output_count as usize
    }

    /// The returned object with information on the optimized frame needs to be
    /// freed before another one can be generated.
    pub unsafe fn DebuggerInspectableFrame(
        frame: *mut JavaScriptFrame,
        jsframe_index: i32,
        isolate: *mut Isolate,
    ) -> *mut DeoptimizedFrameInfo {
        rt::check!(StackFrame::is_optimized_js(frame as *const StackFrame), V8_Fatal, c"frame->is_optimized_js()");
        rt::local!(translated_values, TranslatedState);
        TranslatedState::ctor_JavaScriptFrame_ptr(translated_values, frame);
        let _translated_values = rt::guard(translated_values);
        TranslatedState::Prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let mut frame_it = TranslatedState::end(translated_values);
        let mut counter = jsframe_index;
        let mut it = TranslatedState::begin(translated_values);
        while it != TranslatedState::end(translated_values) {
            if TranslatedFrame::IsJavaScriptFrame(TranslatedFrame::kind(it)) {
                if counter == 0 {
                    frame_it = it;
                    break;
                }
                counter = counter.wrapping_sub(1);
            }
            it = it.add(1);
        }
        rt::check!(
            frame_it != TranslatedState::end(translated_values),
            V8_Fatal,
            c"frame_it != translated_values.end()"
        );
        // We only include kJavaScriptBuiltinContinuation frames above to get the
        // counting right.
        let _cmp = base_CmpEQImpl_T_T_424_cba87(TranslatedFrame::kind(frame_it), TranslatedFrame::kUnoptimizedFunction);
        rt::check!(_cmp, V8_Fatal, c"frame_it->kind() == TranslatedFrame::kUnoptimizedFunction");
        let info = Malloced::op_new(size_of::<DeoptimizedFrameInfo>()) as *mut DeoptimizedFrameInfo;
        DeoptimizedFrameInfo::ctor(info, translated_values, frame_it, isolate);
        info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivationsFinder_vtable {
    pub VisitThread: unsafe fn(*mut ActivationsFinder, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut ActivationsFinder),
    pub delete: unsafe fn(*mut ActivationsFinder),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivationsFinder {
    pub base: ThreadVisitor,
}

pub static ActivationsFinder_VTABLE: rt::Const<(rt::VTable<ActivationsFinder_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActivationsFinder_vtable {
            VisitThread: ActivationsFinder::VisitThread,
            destroy: ActivationsFinder::dtor,
            delete: |p0| unsafe {
                ActivationsFinder::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ActivationsFinder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadVisitor::dtor(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn new(
        topmost_optimized_code: internal_Tagged_c3d49<GcSafeCode>,
        safe_to_deopt_topmost_optimized_code: bool,
    ) -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.base.vptr = &raw const ActivationsFinder_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Find the frames with activations of codes marked for deoptimization, search
    /// for the trampoline to the deoptimizer call respective to each code, and use
    /// it to replace the current pc on the stack.
    #[inline]
    pub unsafe fn VisitThread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(it, isolate, top);
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                if StackFrame::is_optimized_js(StackFrameIterator::frame(it)) {
                    let code = StackFrame::GcSafeLookupCode(StackFrameIterator::frame(it));
                    if CodeKindCanDeoptimize(GcSafeCode::kind(code.op_arrow()))
                        && GcSafeCode::marked_for_deoptimization(code.op_arrow())
                    {
                        // Obtain the trampoline to the deoptimizer call.
                        let trampoline_pc: i32 = if GcSafeCode::is_maglevved(code.op_arrow()) {
                            let safepoint = MaglevSafepointTable::FindEntry_Isolate_ptr(
                                isolate,
                                code,
                                StackFrame::pc(StackFrameIterator::frame(it)),
                            );
                            safepoint.base.trampoline_pc()
                        } else {
                            let pc = StackFrame::maybe_unauthenticated_pc(StackFrameIterator::frame(it));
                            rt::local!(table, SafepointTable);
                            SafepointTable::ctor_Isolate_ptr_usize_Tagged_GcSafeCode(table, isolate, pc, code);
                            let _table = rt::guard(table);
                            let safepoint = SafepointTable::FindEntry_NoStackSlots(table, pc);
                            (*safepoint).base.trampoline_pc()
                        };
                        // TODO(saelo): currently we have to use full pointer comparison as
                        // builtin Code is still inside the sandbox while runtime-generated
                        // Code is in trusted space.
                        const { assert!(SafepointEntryBase::kNoTrampolinePC == -1) };
                        let _cmp = CmpGEImpl_i32_i32(trampoline_pc, 0);
                        rt::check!(_cmp, V8_Fatal, c"trampoline_pc >= 0");
                        let new_pc =
                            GcSafeCode::instruction_start(code.op_arrow()).wrapping_add(trampoline_pc as usize);
                        if StackFrame::InFastCCall(StackFrameIterator::frame(it)) {
                            // Fast C calls call directly to C++, so there may not be a return
                            // address on the stack. Instead we patch the code after the call.
                            // For C calls the caller has to pop parameters off the stack. This
                            // has to happen before deoptimization. Therefore we add the offset
                            // here that is needed for popping the arguments.
                            let pc = *StackFrame::pc_address(StackFrameIterator::frame(it));
                            Deoptimizer::PatchToJump(pc, new_pc);
                        } else if FlagValues::cet_compatible.to_bool() {
                            let pc = *StackFrame::pc_address(StackFrameIterator::frame(it));
                            Deoptimizer::PatchToJump(pc, new_pc);
                        } else {
                            // Replace the current pc on the stack with the trampoline.
                            // TODO(v8:10026): avoid replacing a signed pointer.
                            let pc_addr = StackFrame::pc_address(StackFrameIterator::frame(it));
                            PointerAuthentication::ReplacePC(
                                pc_addr,
                                new_pc,
                                kSystemPointerSize,
                                StackFrame::iteration_depth(StackFrameIterator::frame(it)) as i32,
                            );
                        }
                    }
                }
                StackFrameIterator::Advance(it);
            }
        }
    }
}

impl Deoptimizer {
    /// Deoptimizes all optimized code that has been previously marked
    /// (via code->set_marked_for_deoptimization) and unlinks all functions that
    /// refer to that code.
    /// Replace pc on the stack for codes marked for deoptimization.
    /// static
    pub unsafe fn DeoptimizeMarkedCode(isolate: *mut Isolate) {
        let topmost_optimized_code = <internal_Tagged_c3d49<GcSafeCode>>::new();
        let safe_to_deopt_topmost_optimized_code = false;
        let mut visitor = ActivationsFinder::new(topmost_optimized_code, safe_to_deopt_topmost_optimized_code);
        // Iterate over the stack of this thread.
        ActivationsFinder::VisitThread(&raw mut visitor, isolate, Isolate::thread_local_top(isolate));
        // In addition to iterate over the stack of this thread, we also
        // need to consider all the other threads as they may also use
        // the code currently beings deoptimized.
        ThreadManager::IterateArchivedThreads(Isolate::thread_manager(isolate), &raw mut visitor as *mut ThreadVisitor);
    }

    pub unsafe fn DeoptimizeAll(isolate: *mut Isolate) {
        rt::local!(timer, TimerEventScope<TimerEventDeoptimizeCode>);
        TimerEventScope::<TimerEventDeoptimizeCode>::internal_ctor_Isolate_ptr_cc125(timer, isolate);
        let _timer = rt::guard(timer);
        Self::TraceDeoptAll(isolate);
        Isolate::AbortConcurrentOptimization(isolate, blocking_behavior::kBlock);
        // Mark all code, then deoptimize.
        {
            let mut it = DeoptimizableCodeIterator::new(isolate);
            let _it = rt::guard(&raw mut it);
            let mut code = DeoptimizableCodeIterator::Next(&raw mut it);
            while !code.base.is_null() {
                Code::SetMarkedForDeoptimization(code.op_arrow(), isolate, lazy_deoptimize_reason::kDebugger);
                code = DeoptimizableCodeIterator::Next(&raw mut it);
            }
        }
        Self::DeoptimizeMarkedCode(isolate);
    }

    /// Deoptimize the function now. Its current optimized code will never be run
    /// again and any activations of the optimized code will get deoptimized when
    /// execution returns. If {code} is specified then the given code is targeted
    /// instead of the function code (e.g. OSR code not installed on function).
    pub unsafe fn DeoptimizeFunction(
        function: internal_Tagged_c3d49<JSFunction>,
        reason: LazyDeoptimizeReason,
        code: internal_Tagged_c3d49<Code>,
    ) {
        let isolate = Isolate::Current();
        rt::local!(timer, TimerEventScope<TimerEventDeoptimizeCode>);
        TimerEventScope::<TimerEventDeoptimizeCode>::internal_ctor_Isolate_ptr_cc125(timer, isolate);
        let _timer = rt::guard(timer);
        JSFunction::ResetIfCodeFlushed(function.op_arrow(), isolate, &mut rt::scoped(__Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_new_nullopt_t_77985(nullopt)).0);
        if CodeKindCanDeoptimize(Code::kind(code.op_arrow())) {
            // Mark the code for deoptimization and unlink any functions that also
            // refer to that code. The code cannot be shared across native contexts,
            // so we only need to search one.
            Code::SetMarkedForDeoptimization(code.op_arrow(), isolate, reason);
            Self::DeoptimizeMarkedCode(isolate);
        }
    }

    /// Deoptimizes all optimized code that implements the given function (whether
    /// directly or inlined).
    pub unsafe fn DeoptimizeAllOptimizedCodeWithFunction(
        isolate: *mut Isolate,
        function: DirectHandle<SharedFunctionInfo>,
    ) {
        rt::local!(timer, TimerEventScope<TimerEventDeoptimizeCode>);
        TimerEventScope::<TimerEventDeoptimizeCode>::internal_ctor_Isolate_ptr_cc125(timer, isolate);
        let _timer = rt::guard(timer);
        // Wait for ongoing compilation jobs to complete and finalize them. If we
        // aborted ongoing jobs, we would risk aborting unrelated jobs, and if we're
        // e.g. stepping a lot, this could lead to abort loops.
        if Isolate::concurrent_recompilation_enabled(isolate) {
            OptimizingCompileDispatcher::WaitUntilCompilationJobsDone(Isolate::optimizing_compile_dispatcher(isolate));
            OptimizingCompileDispatcher::InstallOptimizedFunctions(Isolate::optimizing_compile_dispatcher(isolate));
            if MaglevConcurrentDispatcher::is_enabled(Isolate::maglev_concurrent_dispatcher(isolate)) {
                MaglevConcurrentDispatcher::AwaitCompileJobs(Isolate::maglev_concurrent_dispatcher(isolate));
                MaglevConcurrentDispatcher::FinalizeFinishedJobs(Isolate::maglev_concurrent_dispatcher(isolate));
            }
        }
        // Mark all code that inlines this function, then deoptimize.
        let mut any_marked = false;
        {
            let mut it = DeoptimizableCodeIterator::new(isolate);
            let _it = rt::guard(&raw mut it);
            let mut code = DeoptimizableCodeIterator::Next(&raw mut it);
            while !code.base.is_null() {
                if Code::Inlines(code.op_arrow(), function.internal_op_deref_const_6bcd5()) {
                    Code::SetMarkedForDeoptimization(code.op_arrow(), isolate, lazy_deoptimize_reason::kDebugger);
                    any_marked = true;
                }
                code = DeoptimizableCodeIterator::Next(&raw mut it);
            }
        }
        if any_marked {
            Self::DeoptimizeMarkedCode(isolate);
        }
    }

    /// Check the given address against a list of allowed addresses, to prevent a
    /// potential attacker from using the frame creation process in the
    /// deoptimizer, in particular the signing process, to gain control over the
    /// program.
    /// This function makes a crash if the address is not valid. If it's valid,
    /// it returns the given address.
    pub unsafe fn EnsureValidReturnAddress(isolate: *mut Isolate, address: usize) -> usize {
        // TODO(42201233): We should make sure everything here we use for validation
        // (builtins array, code object, and offset values) are not writable.
        let builtins = Isolate::builtins(isolate);
        let heap = Isolate::heap(isolate);
        if Code::instruction_start(Builtins::code(builtins, builtin::InterpreterEnterAtBytecode).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::InterpreterEnterAtNextBytecode).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToCodeStubBuiltinWithResult).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToCodeStubBuiltin).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToJavaScriptBuiltinWithResult).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::ContinueToJavaScriptBuiltin).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::RestartFrameTrampoline).op_arrow())
            .wrapping_add(Heap::deopt_pc_offset_after_adapt_shadow_stack(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(Builtins::code(builtins, builtin::JSConstructStubGeneric).op_arrow())
            .wrapping_add(Heap::construct_stub_create_deopt_pc_offset(heap).value() as usize)
            .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        if Code::instruction_start(
            Builtins::code(builtins, builtin::InterpreterPushArgsThenFastConstructFunction).op_arrow(),
        )
        .wrapping_add(Heap::construct_stub_invoke_deopt_pc_offset(heap).value() as usize)
        .wrapping_sub(*Deoptimizer_kAdaptShadowStackOffsetToSubtract.p() as usize)
            == address
        {
            return address;
        }
        // NotifyDeoptimized is used for continuation.
        if Code::instruction_start(Builtins::code(builtins, builtin::NotifyDeoptimized).op_arrow()) == address {
            return address;
        }
        if (*v8_flags.p()).wasm_growable_stacks.to_bool()
            && Builtins::EntryOf(builtin::WasmReturnFromSegment, isolate) == address
        {
            return address;
        }
        if (*v8_flags.p()).wasm_deopt.to_bool()
            && !WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, address).is_null()
        {
            // TODO(42204618): This does not check for the PC being a valid "deopt
            // point" but could be any arbitrary address inside a wasm code object
            // (including pointing into the middle of an instruction).
            return address;
        }
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Not allowed return address".as_ptr()))
    }

    pub unsafe fn ComputeOutputFrames(deoptimizer: *mut Self) { Self::DoComputeOutputFrames(deoptimizer); }

    pub unsafe fn MessageFor(kind: DeoptimizeKind) -> *const i8 {
        match kind {
            deoptimize_kind::kEager => return c"deopt-eager".as_ptr(),
            deoptimize_kind::kLazyAfterFastCall => return c"deopt-lazy-after-fastcall".as_ptr(),
            deoptimize_kind::kLazy => return c"deopt-lazy".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction>,
        kind: DeoptimizeKind,
        from: usize,
        fp_to_sp_delta: i32,
    ) {
        (*this).isolate_ = isolate;
        (*this).function_ = function;
        (*this).compiled_code_ = <internal_Tagged_c3d49<Code>>::new();
        (*this).compiled_optimized_wasm_code_ = std::ptr::null_mut::<WasmCode>();
        (*this).deopt_exit_index_ = Self::kFixedExitSizeMarker;
        (*this).bytecode_offset_in_outermost_frame_ = BytecodeOffset::None_();
        (*this).deopt_kind_ = kind;
        (*this).from_ = from;
        (*this).fp_to_sp_delta_ = fp_to_sp_delta;
        (*this).deoptimizing_throw_ = false;
        (*this).catch_handler_data_ = -1;
        (*this).catch_handler_pc_offset_ = -1;
        (*this).restart_frame_index_ = -1;
        (*this).input_ = std::ptr::null_mut::<FrameDescription>();
        (*this).output_count_ = 0;
        (*this).output_ = std::ptr::null_mut::<*mut FrameDescription>();
        (*this).caller_frame_top_ = 0;
        (*this).caller_fp_ = 0;
        (*this).caller_pc_ = 0;
        (*this).caller_constant_pool_ = 0;
        (*this).actual_argument_count_ = 0;
        (*this).stack_fp_ = 0;
        (*this).deopt_info_ = Deoptimizer_DeoptInfo::new();
        (*this).code_validity_ = deoptimizer_code_validity::kUnknown;
        TranslatedState::ctor(&raw mut (*this).translated_state_);
        (*this).values_to_materialize_ = vector_ValueToMaterialize::new();
        (*this).feedback_vector_to_materialize_ = vector_ValueToMaterialize::new();
        (*this).disallow_sandbox_access_ = __Cr_optional_15d95::<DisallowSandboxAccess>::__Cr_new_0c043();
        (*this).trace_scope_ = if (*v8_flags.p()).trace_deopt.to_bool() {
            rt::new_at(
                rt::operator_new(size_of::<CodeTracer_Scope>()) as *mut CodeTracer_Scope,
                CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate)),
            )
        } else {
            std::ptr::null_mut::<CodeTracer_Scope>()
        };
        if Isolate::deoptimizer_lazy_throw(isolate) {
            let _cmp = base_CmpEQImpl_T_T_424_3247d(kind, deoptimize_kind::kLazy);
            rt::check!(_cmp, V8_Fatal, c"kind == DeoptimizeKind::kLazy");
            Isolate::set_deoptimizer_lazy_throw(isolate, false);
            (*this).deoptimizing_throw_ = true;
        }
        if Debug::IsRestartFrameScheduled(Isolate::debug(isolate)) {
            rt::check!((*this).deoptimizing_throw_, V8_Fatal, c"deoptimizing_throw_");
            (*this).restart_frame_index_ = Debug::restart_inline_frame_index(Isolate::debug(isolate));
            let _cmp = CmpGEImpl_i32_i32((*this).restart_frame_index_, 0);
            rt::check!(_cmp, V8_Fatal, c"restart_frame_index_ >= 0");
            Debug::clear_restart_frame(Isolate::debug(isolate));
        }
        // From now on we should not be accessing any in-sandbox data as all deopt
        // data is trusted and so stored outside the heap.
        if !Self::tracing_enabled(this) {
            // When tracing is enabled, we will print a lot of in-sandbox objects. To
            // avoid needing many AllowSandboxAccess scopes for those, we disable
            // no-sandbox-access enforcement when tracing is enabled.
            __Cr_optional_15d95::<DisallowSandboxAccess>::emplace_i8_array_ref_0(
                &raw mut (*this).disallow_sandbox_access_,
                c"No sandbox access during deopt".as_ptr() as *const [i8; 31],
            );
        }
        if (*v8_flags.p()).wasm_deopt.to_bool() && function.base.is_null() {
            let code = WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, from);
            (*this).compiled_optimized_wasm_code_ = code;
            let _cmp = base_CmpEQImpl_T_T_424_cba87(WasmCode::kind(code), WasmCode::kWasmFunction);
            rt::check!(_cmp, V8_Fatal, c"code->kind() == wasm::WasmCode::kWasmFunction");
            let deopt_view = WasmDeoptView::new(WasmCode::deopt_data(code));
            let deopt_data = WasmDeoptView::GetDeoptData(&raw const deopt_view);
            let _cmp = CmpGEImpl_usize_i32(from, (*deopt_data).deopt_exit_start_offset);
            rt::check!(_cmp, V8_Fatal, c"from >= deopt_data.deopt_exit_start_offset");
            let deopt_exit_offset = from.wrapping_sub(WasmCode::instruction_start(code));
            // All eager deopt exits are calls "at the end" of the code to the builtin
            // generated by Generate_DeoptimizationEntry_Eager. These calls have a fixed
            // size kEagerDeoptExitsSize and the deopt data contains the offset of the
            // first such call to the beginning of the code, so we can map any PC of
            // such call to a unique index for this deopt point.
            (*this).deopt_exit_index_ = rt::div(
                deopt_exit_offset
                    .wrapping_sub((*deopt_data).deopt_exit_start_offset as usize)
                    .wrapping_sub(*Deoptimizer_kEagerDeoptExitSize.p() as usize) as u32,
                *Deoptimizer_kEagerDeoptExitSize.p() as u32,
            );
            // Note: The parameter stack slots are not really part of the frame.
            // However, the deoptimizer needs access to the incoming parameter values
            // and therefore they need to be included in the FrameDescription. Between
            // the parameters and the actual frame there are 2 pointers (the caller's pc
            // and saved stack pointer) that therefore also need to be included. Both
            // pointers as well as the incoming parameter stack slots are going to be
            // copied into the outgoing FrameDescription which will "push" them back
            // onto the stack. (This is consistent with how JS handles this.)
            let sig = (*vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module(WasmCode::native_module(code))).functions,
                WasmCode::index(code) as usize,
            ))
            .sig;
            let mut parameter_stack_slots: i32 = 0;
            let mut return_stack_slots: i32 = 0;
            Self::GetWasmStackSlotsCounts(this, sig, &raw mut parameter_stack_slots, &raw mut return_stack_slots);
            let input_frame_size = fp_to_sp_delta
                .wrapping_add(parameter_stack_slots.wrapping_mul(kSystemPointerSize))
                .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp) as u32;
            (*this).input_ = FrameDescription::Create(input_frame_size, parameter_stack_slots, (*this).isolate_);
            return;
        }
        (*this).compiled_code_ = Heap::FindCodeForInnerPointer(Isolate::heap((*this).isolate_), from);
        rt::check!(
            CodeKindCanDeoptimize(Code::kind((*this).compiled_code_.op_arrow())),
            V8_Fatal,
            c"CodeKindCanDeoptimize(compiled_code_->kind())"
        );
        {
            // Logging the deopt event prints the name and source position of the
            // deoptimizing function, which are read from the in-sandbox
            // SharedFunctionInfo and Script. This only affects the log output and
            // cannot influence the deoptimization itself.
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            Logger::CodeDeoptEvent(
                Isolate::logger((*this).isolate_),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>((*this).compiled_code_, (*this).isolate_),
                kind,
                (*this).from_,
                (*this).fp_to_sp_delta_,
            );
        }
        let size = Self::ComputeInputFrameSize(this);
        let parameter_count = Code::parameter_count((*this).compiled_code_.op_arrow()) as i32;
        (*this).input_ = FrameDescription::Create(size, parameter_count, (*this).isolate_);
        // Calculate the deopt exit index from return address.
        let deopt_data = Code::deoptimization_data((*this).compiled_code_.op_arrow());
        let deopt_start = Code::instruction_start((*this).compiled_code_.op_arrow())
            .wrapping_add(DeoptimizationData::DeoptExitStart(deopt_data.op_arrow()).value() as usize);
        let eager_deopt_count = DeoptimizationData::EagerDeoptCount(deopt_data.op_arrow()).value();
        let lazy_deopt_start =
            deopt_start.wrapping_add(eager_deopt_count.wrapping_mul(*Deoptimizer_kEagerDeoptExitSize.p()) as usize);
        // The deoptimization exits are sorted so that lazy deopt exits appear after
        // eager deopts.
        const {
            assert!(
                deoptimize_kind::kLazy as i32 == kLastDeoptimizeKind as i32,
                "lazy deopts are expected to be emitted last"
            )
        };
        // from_ is the value of the link register after the call to the
        // deoptimizer, so for the last eager deopt, from_ points to the first
        // lazy deopt, so we use <=
        if (*this).from_ <= lazy_deopt_start {
            let offset =
                (*this).from_.wrapping_sub(*Deoptimizer_kEagerDeoptExitSize.p() as usize).wrapping_sub(deopt_start)
                    as i32;
            (*this).deopt_exit_index_ = rt::div(offset, *Deoptimizer_kEagerDeoptExitSize.p()) as u32;
        } else {
            let offset =
                (*this).from_.wrapping_sub(*Deoptimizer_kLazyDeoptExitSize.p() as usize).wrapping_sub(lazy_deopt_start)
                    as i32;
            (*this).deopt_exit_index_ =
                eager_deopt_count.wrapping_add(rt::div(offset, *Deoptimizer_kLazyDeoptExitSize.p())) as u32;
        }
    }

    pub unsafe fn function(this: *const Self) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9((*this).function_, Self::isolate(this))
    }

    pub unsafe fn compiled_code(this: *const Self) -> DirectHandle<Code> {
        DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9((*this).compiled_code_, Self::isolate(this))
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).trace_scope_.is_null() {
            CodeTracer_Scope::dtor((*this).trace_scope_);
            rt::operator_delete((*this).trace_scope_ as *mut rt::c_void);
        }
        vector_ValueToMaterialize::__Cr_dtor_6810b(&raw mut (*this).feedback_vector_to_materialize_);
        vector_ValueToMaterialize::__Cr_dtor_6810b(&raw mut (*this).values_to_materialize_);
        TranslatedState::dtor(&raw mut (*this).translated_state_);
    }

    pub unsafe fn DeleteFrameDescriptions(this: *mut Self) {
        if !(*this).input_.is_null() {
            FrameDescription::op_delete((*this).input_ as *mut rt::c_void);
        }
        let mut i: i32 = 0;
        while i < (*this).output_count_ {
            if *(*this).output_.offset(i as isize) != (*this).input_ {
                let p_1 = *(*this).output_.offset(i as isize);
                if !p_1.is_null() {
                    FrameDescription::op_delete(p_1 as *mut rt::c_void);
                }
            }
            i = i.wrapping_add(1);
        }
        if !(*this).output_.is_null() {
            rt::operator_delete((*this).output_ as *mut rt::c_void);
        }
        (*this).input_ = std::ptr::null_mut::<FrameDescription>();
        (*this).output_ = std::ptr::null_mut::<*mut FrameDescription>();
        __Cr___optional_destruct_base_48189::<DisallowSandboxAccess>::reset(
            &raw mut (*this).disallow_sandbox_access_.base.base.base.base.base.base,
        );
    }

    pub unsafe fn GetDeoptimizationEntry(kind: DeoptimizeKind) -> Builtin {
        match kind {
            deoptimize_kind::kEager => return builtin::DeoptimizationEntry_Eager,
            deoptimize_kind::kLazyAfterFastCall => return builtin::DeoptimizationEntry_LazyAfterFastCall,
            deoptimize_kind::kLazy => return builtin::DeoptimizationEntry_Lazy,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn LookupCatchHandler(
    isolate: *mut Isolate,
    translated_frame: *mut TranslatedFrame,
    data_out: *mut i32,
) -> i32 {
    match TranslatedFrame::kind(translated_frame) {
        TranslatedFrame::kUnoptimizedFunction => {
            let bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame).ToInt();
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_BytecodeArray(table, TranslatedFrame::raw_bytecode_array(translated_frame));
            let handler_index = HandlerTable::LookupHandlerIndexForRange(table, bytecode_offset);
            if handler_index == HandlerTable::kNoHandlerFound {
                return handler_index;
            }
            let index = handler_index as u32;
            *data_out = HandlerTable::GetRangeData(table, index);
            HandlerTable::MarkHandlerUsed(table, index);
            return HandlerTable::GetRangeHandler(table, index);
        }
        TranslatedFrame::kJavaScriptBuiltinContinuationWithCatch => return 0,
        _ => {}
    }
    -1
}

pub unsafe fn CodeValidityToString(code_validity: Deoptimizer_CodeValidity) -> *const i8 {
    match code_validity {
        deoptimizer_code_validity::kUnaffected => return c"unaffected".as_ptr(),
        deoptimizer_code_validity::kInvalidated => return c"invalidated".as_ptr(),
        deoptimizer_code_validity::kInvalidatedOsr => return c"invalidated-osr".as_ptr(),
        deoptimizer_code_validity::kUnknown => return c"unknown".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Deoptimizer {
    pub unsafe fn TraceDeoptBegin(this: *mut Self, optimization_id: i32, bytecode_offset: BytecodeOffset) {
        let file = CodeTracer_Scope::file(Self::trace_scope(this));
        PrintF__IO_FILE_ptr(
            file,
            c"[bailout (kind: %s, reason: %s): begin. deoptimizing ".as_ptr(),
            rt::va!(
                Self::MessageFor((*this).deopt_kind_),
                DeoptimizeReasonToString(Self::GetDeoptInfo(this).deopt_reason)
            ),
        );
        if IsJSFunction_Tagged_HeapObject((*this).function_.base) {
            crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr::<1>((*this).function_.base.base, file);
            PrintF__IO_FILE_ptr(file, c", ".as_ptr(), rt::va!());
        }
        crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr::<1>((*this).compiled_code_.base.base, file);
        // DEBUG
        // DEBUG
        PrintF__IO_FILE_ptr(
            file,
            c", opt id %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, caller SP 0x%012lx, pc 0x%012lx]\n"
                .as_ptr(),
            rt::va!(
                optimization_id,
                bytecode_offset.ToInt(),
                (*this).deopt_exit_index_,
                (*this).fp_to_sp_delta_,
                (*this).caller_frame_top_,
                (*this).from_
            ),
        );
        if Self::verbose_tracing_enabled(this) && (*this).deopt_kind_ != deoptimize_kind::kLazy {
            PrintF__IO_FILE_ptr(file, c"            ;;; deoptimize at ".as_ptr(), rt::va!());
            rt::local!(outstr, OFStream);
            OFStream::ctor(outstr, file);
            let _outstr = rt::guard(outstr);
            SourcePosition::Print(&Self::GetDeoptInfo(this).position, outstr as *mut ostream, (*this).compiled_code_);
            PrintF__IO_FILE_ptr(file, c"\n".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn TraceDeoptEnd(this: *mut Self, deopt_duration: f64) {
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(Self::trace_scope(this)), c"[bailout end. ".as_ptr(), rt::va!());
        if (*this).code_validity_ != deoptimizer_code_validity::kUnknown {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
                c"code_invalidation: %s, ".as_ptr(),
                rt::va!(CodeValidityToString(Self::code_validity(this))),
            );
        }
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(Self::trace_scope(this)),
            c"took %0.3f ms]\n".as_ptr(),
            rt::va!(deopt_duration),
        );
    }

    /// Tracing.
    pub unsafe fn TraceMarkForDeoptimization(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code>,
        reason: LazyDeoptimizeReason,
    ) {
        // `DiscardBaselineCodeVisitor` can discard baseline code for debug purpose,
        // and it may use `MarkForDeoptimization` for interpreting the new stack
        // frame as an interpreter frame, but it does not have deoptimization data.
        if Code::kind(code.op_arrow()) == code_kind::BASELINE {
            return;
        }
        if !(*v8_flags.p()).trace_deopt.to_bool() && !(*v8_flags.p()).log_deopt.to_bool() {
            return;
        }
        let deopt_data = Code::deoptimization_data(code.op_arrow());
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        if (*v8_flags.p()).trace_deopt.to_bool() {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c"[marking dependent code ".as_ptr(),
                rt::va!(),
            );
            crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr::<1>(
                code.base.base,
                CodeTracer_Scope::file(&raw const scope),
            );
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" (".as_ptr(), rt::va!());
            crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr::<1>(
                DeoptimizationData::GetSharedFunctionInfo(deopt_data.op_arrow()).base.base,
                CodeTracer_Scope::file(&raw const scope),
            );
            PrintF(
                c") (opt id %d) for deoptimization, reason: %s]\n".as_ptr(),
                rt::va!(
                    DeoptimizationData::OptimizationId(deopt_data.op_arrow()).value(),
                    DeoptimizeReasonToString_LazyDeoptimizeReason(reason)
                ),
            );
        }
        if !(*v8_flags.p()).log_deopt.to_bool() {
            return;
        }
        Logger::CodeDependencyChangeEvent(
            Isolate::logger(isolate),
            code,
            DeoptimizationData::GetSharedFunctionInfo(deopt_data.op_arrow()),
            DeoptimizeReasonToString_LazyDeoptimizeReason(reason),
        );
    }

    pub unsafe fn TraceEvictFromOptimizedCodeCache(
        isolate: *mut Isolate,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo>,
        reason: *const i8,
    ) {
        if !(*v8_flags.p()).trace_deopt_verbose.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[evicting optimized code marked for deoptimization (%s) for ".as_ptr(),
            rt::va!(reason),
        );
        crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr::<1>(
            sfi.base.base,
            CodeTracer_Scope::file(&raw const scope),
        );
        PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c"]\n".as_ptr(), rt::va!());
    }

    pub unsafe fn TraceDeoptAll(isolate: *mut Isolate) {
        if !(*v8_flags.p()).trace_deopt_verbose.to_bool() {
            return;
        }
        let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
        let _scope = rt::guard(&raw mut scope);
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&raw const scope),
            c"[deoptimize all code in all contexts]\n".as_ptr(),
            rt::va!(),
        );
    }
}

pub unsafe fn CompileWithLiftoffAndGetDeoptInfo(
    native_module: *mut NativeModule,
    function_index: i32,
    deopt_point: BytecodeOffset,
    is_topmost: bool,
) -> pair<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt> {
    let mut env = CompilationEnv::ForModule(native_module);
    let _env = rt::guard(&raw mut env);
    // We only deopt after the NativeModule is finished, hence wire bytes do not
    // change any more. We can thus hold a non-owning vector here.
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let function = vector_WasmFunction::op_index_const(&raw const (*env.module).functions, function_index as usize);
    let body = FunctionBody::new(
        (*function).sig,
        (*function).code.offset(),
        wire_bytes.begin().offset((*function).code.offset() as isize),
        wire_bytes.begin().offset((*function).code.end_offset() as isize),
    );
    let for_debugging: ForDebugging =
        if (*v8_flags.p()).wasm_code_coverage.to_bool() { kForDebugging } else { kNotForDebugging };
    rt::local!(result, WasmCompilationResult);
    ExecuteLiftoffCompilation(
        result,
        &raw mut env,
        &raw const body,
        &LiftoffOptions {
            func_index: function_index,
            for_debugging,
            counter_updates: NativeModule::counter_updates(native_module),
            detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
            breakpoints: base_Vector_d161b::<i32>::new(),
            dead_breakpoints: base_Vector_d161b::<i32>::new(),
            debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
            max_steps: std::ptr::null_mut::<i32>(),
            deopt_info_bytecode_offset: deopt_point.ToInt() as u32,
            deopt_location_kind: if is_topmost {
                location_kind_for_deopt::kEagerDeopt
            } else {
                location_kind_for_deopt::kInlinedCall
            },
        },
    );
    let _result = rt::guard(result);
    // Replace the optimized code with the unoptimized code in the
    // WasmCodeManager as a deopt was reached.
    let mut compiled_code = NativeModule::AddCompiledCode(native_module, result);
    let _compiled_code = rt::guard(&raw mut compiled_code);
    compiled_code.for_deopt = true;
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    // TODO(mliedtke): This might unoptimize functions because they were inlined
    // into a function that now needs to deopt them while the optimized function
    // might have taken different inlining decisions.
    // TODO(mliedtke): The code cache should also be invalidated.
    let wasm_code: *mut WasmCode = {
        rt::temp!(t_1, vector_WasmCode_ptr);
        CompilationState::PublishCode(
            t_1.p(),
            NativeModule::compilation_state(native_module),
            base_VectorOf_T_usize_249_a1b3f::<UnpublishedWasmCode>(&raw mut compiled_code, 1),
        );
        *vector_WasmCode_ptr::op_index(t_1.live(), 0)
    };
    pair::<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>::__Cr_new_T_T_155_97a3d(
        wasm_code,
        &raw mut (*result).liftoff_frame_descriptions,
    )
}

impl Deoptimizer {
    pub unsafe fn DoComputeWasmLiftoffFrame(
        this: *mut Self,
        frame: *mut TranslatedFrame,
        native_module: *mut NativeModule,
        wasm_trusted_instance: internal_Tagged_c3d49<WasmTrustedInstanceData>,
        frame_index: i32,
        shadow_stack: *mut stack_isize,
    ) -> *mut FrameDescription {
        // Given inlined frames where function a calls b, b is considered the topmost
        // because b is on top of the call stack! This is aligned with the names used
        // by the JS deopt.
        let is_bottommost = frame_index == 0;
        let is_topmost = (*this).output_count_.wrapping_sub(1) == frame_index;
        // Recompile the liftoff (unoptimized) wasm code for the input frame.
        // TODO(mliedtke): This recompiles every single function even if it never got
        // optimized and exists as a liftoff variant in the WasmCodeManager as we also
        // need to compute the deopt information. Can we avoid some of the extra work
        // here?
        let mut parts = CompileWithLiftoffAndGetDeoptInfo(
            native_module,
            TranslatedFrame::wasm_function_index(frame),
            TranslatedFrame::bytecode_offset(frame),
            is_topmost,
        );
        let _parts = rt::guard(&raw mut parts);
        let wasm_code =
            __Cr_get_T_610_8d36b::<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>(&raw mut parts);
        let liftoff_description =
            __Cr_get_T_610_04e97::<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>(&raw mut parts);
        let mut parameter_stack_slots: i32 = 0;
        let mut return_stack_slots: i32 = 0;
        let sig = (*vector_WasmFunction::op_index_const(
            &raw const (*NativeModule::module(native_module)).functions,
            TranslatedFrame::wasm_function_index(frame) as usize,
        ))
        .sig;
        Self::GetWasmStackSlotsCounts(this, sig, &raw mut parameter_stack_slots, &raw mut return_stack_slots);
        // Allocate and populate the FrameDescription describing the output frame.
        let output_frame_size = (*(*liftoff_description).op_arrow()).total_frame_size as u32;
        let total_output_frame_size = output_frame_size
            .wrapping_add(parameter_stack_slots.wrapping_mul(kSystemPointerSize) as u32)
            .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as u32);
        if Self::verbose_tracing_enabled(this) {
            rt::local!(outstream, ostringstream);
            ostringstream::ctor(outstream);
            let _outstream = rt::guard(outstream);
            op_shl_char_traits_i8(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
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
            let range_1 = &raw mut (*(*liftoff_description).op_arrow()).var_state;
            for state in
                rt::each(vector_LiftoffVarState::begin(range_1).__i_, vector_LiftoffVarState::end(range_1).__i_)
            {
                op_shl_char_traits_i8(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(outstream as *mut ostream, c"     ".as_ptr()),
                                index,
                            ),
                            c": ".as_ptr(),
                        ),
                        *state,
                    ),
                    b'\n' as i8,
                );
                index = index.wrapping_add(1);
            }
            let file = CodeTracer_Scope::file(Self::trace_scope(this));
            {
                rt::temp!(t_1, basic_string<i8>);
                PrintF__IO_FILE_ptr(
                    file,
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_1.p(), outstream);
                        t_1.live()
                    })),
                );
            }
        }
        let output_frame =
            FrameDescription::Create(total_output_frame_size, parameter_stack_slots, Self::isolate(this));
        // Copy the parameter stack slots.
        const { assert!(CommonFrameConstants::kFixedFrameSizeAboveFp == 2 * kSystemPointerSize) };
        let mut output_offset = total_output_frame_size;
        // Zero out the incoming parameter slots. This will make sure that tagged
        // values are safely ignored by the gc.
        // Note that zero is clearly not the correct value. Still, liftoff copies
        // all parameters into "its own" stack slots at the beginning and always
        // uses these slots to restore parameters from the stack.
        let mut i: i32 = 0;
        while i < parameter_stack_slots {
            output_offset = output_offset.wrapping_sub(kSystemPointerSize as u32);
            FrameDescription::SetFrameSlot(output_frame, output_offset, 0);
            i = i.wrapping_add(1);
        }
        // Calculate top and update previous caller's pc.
        let top = if is_bottommost {
            (*this).caller_frame_top_.wrapping_sub(total_output_frame_size as isize)
        } else {
            FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
                .wrapping_sub(total_output_frame_size as isize)
        } as usize;
        FrameDescription::SetTop(output_frame, top as isize);
        let pc = WasmCode::instruction_start(*wasm_code)
            .wrapping_add((*(*liftoff_description).op_arrow()).pc_offset as usize);
        // Sign the PC. Note that for the non-topmost frames the stack pointer at
        // which the PC is stored as the "caller pc" / return address depends on the
        // amount of parameter stack slots of the callee. To simplify the code, we
        // just sign it as if there weren't any parameter stack slots.
        // When building up the next frame we can check and "move" the caller PC by
        // signing it again with the correct stack pointer.
        FrameDescription::SetPc(
            output_frame,
            PointerAuthentication::SignAndCheckPC(
                Self::isolate(this),
                pc,
                FrameDescription::GetTop(output_frame) as usize,
            ) as isize,
        );
        // Sign the previous frame's PC.
        if is_bottommost {
            let old_context = (*this).caller_frame_top_.wrapping_sub(
                FrameDescription::parameter_count((*this).input_).wrapping_mul(kSystemPointerSize) as isize,
            ) as usize;
            let new_context =
                (*this).caller_frame_top_.wrapping_sub(parameter_stack_slots.wrapping_mul(kSystemPointerSize) as isize)
                    as usize;
            (*this).caller_pc_ = PointerAuthentication::MoveSignedPC(
                Self::isolate(this),
                (*this).caller_pc_ as usize,
                new_context,
                old_context,
            ) as isize;
        } else if parameter_stack_slots != 0 {
            // The previous frame's PC is stored at a different stack slot, so we need
            // to re-sign the PC for the new context (stack pointer).
            let previous_frame = *(*this).output_.offset(frame_index.wrapping_sub(1) as isize);
            let old_context = FrameDescription::GetTop(previous_frame) as usize;
            let new_context = old_context.wrapping_sub(parameter_stack_slots.wrapping_mul(kSystemPointerSize) as usize);
            let signed_pc = PointerAuthentication::MoveSignedPC(
                Self::isolate(this),
                FrameDescription::GetPc(previous_frame) as usize,
                new_context,
                old_context,
            );
            FrameDescription::SetPc(previous_frame, signed_pc as isize);
        }
        // Store the caller PC.
        output_offset = output_offset.wrapping_sub(kSystemPointerSize as u32);
        FrameDescription::SetFrameSlot(
            output_frame,
            output_offset,
            if is_bottommost {
                (*this).caller_pc_
            } else {
                FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            },
        );
        // Store the caller frame pointer.
        output_offset = output_offset.wrapping_sub(kSystemPointerSize as u32);
        FrameDescription::SetFrameSlot(
            output_frame,
            output_offset,
            if is_bottommost {
                (*this).caller_fp_
            } else {
                FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            },
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(output_frame_size, output_offset);
        rt::check!(_cmp, V8_Fatal, c"output_frame_size == output_offset");
        let base_offset = output_frame_size as i32;
        // Set trusted instance data on output frame.
        FrameDescription::SetFrameSlot(
            output_frame,
            base_offset.wrapping_sub(WasmLiftoffFrameConstants::kInstanceDataOffset) as u32,
            wasm_trusted_instance.base.base.ptr() as isize,
        );
        if (*(*liftoff_description).op_arrow()).trusted_instance.base.op_ne(no_reg.base) {
            FrameDescription::SetRegister(
                output_frame,
                (*(*liftoff_description).op_arrow()).trusted_instance.base.code() as u32,
                wasm_trusted_instance.base.base.ptr() as isize,
            );
        }
        let mut liftoff_iter = vector_LiftoffVarState::begin(&raw mut (*(*liftoff_description).op_arrow()).var_state);
        // On 32 bit platforms int64s are represented as 2 values on Turbofan.
        // Liftoff on the other hand treats them as 1 value (a register pair).
        let _cmp = CmpEQImpl_usize_i32(
            vector_LiftoffVarState::size(&raw const (*(*liftoff_description).op_arrow()).var_state),
            TranslatedFrame::GetValueCount(frame),
        );
        rt::check!(_cmp, V8_Fatal, c"liftoff_description->var_state.size() == frame.GetValueCount()");
        let mut int64_lowering_is_low = true;
        let mut begin_2 = TranslatedFrame::begin(frame);
        let end_2 = TranslatedFrame::end(frame);
        while begin_2.op_ne(end_2) {
            let value = TranslatedFrame_iterator::op_deref(&raw mut begin_2) as *const TranslatedValue;
            let mut skip_increase_liftoff_iter = false;
            match (*liftoff_iter.op_arrow()).loc() {
                LiftoffVarState::kIntConst => {
                    if !Is64() && (*liftoff_iter.op_arrow()).kind() == kI64 {
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    }
                }
                LiftoffVarState::kRegister => {
                    if (*liftoff_iter.op_arrow()).is_gp_reg() {
                        let reg_value: isize = match TranslatedValue::kind(value) {
                            TranslatedValue::kInt32 => {
                                let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kI32);
                                rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI32");
                                // Ensure that the upper half is zeroed out.
                                TranslatedValue::int32_value(value) as u32 as isize
                            }
                            TranslatedValue::kTagged => {
                                rt::check!((*liftoff_iter.op_arrow()).kind() == kRef || (*liftoff_iter.op_arrow()).kind() == kRefNull, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kRef || liftoff_iter->kind() == wasm::ValueKind::kRefNull");
                                TranslatedValue::raw_literal(value).base.ptr() as isize
                            }
                            TranslatedValue::kInt64 => {
                                let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kI64);
                                rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                                TranslatedValue::int64_value(value)
                            }
                            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
                        };
                        FrameDescription::SetRegister(
                            output_frame,
                            (*liftoff_iter.op_arrow()).reg().gp().base.code() as u32,
                            reg_value,
                        );
                    } else if (*liftoff_iter.op_arrow()).is_fp_reg() {
                        match TranslatedValue::kind(value) {
                            TranslatedValue::kDouble => {
                                let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kF64);
                                rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF64");
                                FrameDescription::SetDoubleRegister(
                                    output_frame,
                                    (*liftoff_iter.op_arrow()).reg().fp().base.code() as u32,
                                    TranslatedValue::double_value(value),
                                );
                            }
                            TranslatedValue::kFloat => {
                                let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kF32);
                                rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kF32");
                                // Liftoff doesn't have a concept of floating point registers.
                                // This is an important distinction as e.g. on arm s1 and d1 are
                                // two completely distinct registers.
                                FrameDescription::SetDoubleRegister(
                                    output_frame,
                                    (*liftoff_iter.op_arrow()).reg().fp().base.code() as u32,
                                    Float64::FromBits(TranslatedValue::float_value(value).get_bits() as usize),
                                );
                            }
                            TranslatedValue::kSimd128 => {
                                let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kS128);
                                rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                                FrameDescription::SetSimd128Register(
                                    output_frame,
                                    (*liftoff_iter.op_arrow()).reg().fp().base.code() as u32,
                                    TranslatedValue::simd_value(value),
                                );
                            }
                            _ => {
                                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                            }
                        }
                    } else if (*liftoff_iter.op_arrow()).is_simd128_reg() {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kS128);
                        rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp =
                            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kSimd128, TranslatedValue::kind(value));
                        rt::check!(_cmp, V8_Fatal, c"TranslatedValue::Kind::kSimd128 == value.kind()");
                        FrameDescription::SetSimd128Register(
                            output_frame,
                            (*liftoff_iter.op_arrow()).reg().simd128().base.code() as u32,
                            TranslatedValue::simd_value(value),
                        );
                    } else if !Is64() && (*liftoff_iter.op_arrow()).is_gp_reg_pair() {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kI64);
                        rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kI64");
                        let _cmp = base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kInt32);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kInt32");
                        // Ensure that the upper half is zeroed out.
                        let reg_value = TranslatedValue::int32_value(value) as u32 as isize;
                        let reg: i8 = if int64_lowering_is_low {
                            (*liftoff_iter.op_arrow()).reg().low_gp().base.code()
                        } else {
                            (*liftoff_iter.op_arrow()).reg().high_gp().base.code()
                        };
                        FrameDescription::SetRegister(output_frame, reg as u32, reg_value);
                        if int64_lowering_is_low {
                            skip_increase_liftoff_iter = true;
                        }
                        int64_lowering_is_low = !int64_lowering_is_low;
                    } else if !Is64() && (*liftoff_iter.op_arrow()).is_fp_reg_pair() {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d((*liftoff_iter.op_arrow()).kind(), kS128);
                        rt::check!(_cmp, V8_Fatal, c"liftoff_iter->kind() == wasm::ValueKind::kS128");
                        let _cmp =
                            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kSimd128);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let mut simd_value = TranslatedValue::simd_value(value);
                        let val_ptr = &raw mut simd_value as usize;
                        FrameDescription::SetDoubleRegister(
                            output_frame,
                            (*liftoff_iter.op_arrow()).reg().low_fp().base.code() as u32,
                            Float64::FromBits(base_ReadUnalignedValue_usize_28_77a81::<usize>(val_ptr)),
                        );
                        FrameDescription::SetDoubleRegister(
                            output_frame,
                            (*liftoff_iter.op_arrow()).reg().high_fp().base.code() as u32,
                            Float64::FromBits(base_ReadUnalignedValue_usize_28_77a81::<usize>(
                                val_ptr.wrapping_add(size_of::<f64>()),
                            )),
                        );
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                LiftoffVarState::kStack => match (*liftoff_iter.op_arrow()).kind() {
                    kI32 => {
                        rt::check!(TranslatedValue::kind(value) == TranslatedValue::kInt32 || TranslatedValue::kind(value) == TranslatedValue::kUint32, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kInt32 || value.kind() == TranslatedValue::Kind::kUint32");
                        FrameDescription::SetLiftoffFrameSlot32(
                            output_frame,
                            base_offset
                                .wrapping_sub((*liftoff_iter.op_arrow()).offset())
                                .wrapping_add(Deoptimizer_DoComputeWasmLiftoffFrame_kLiftoffStackBias)
                                as u32,
                            *(*value).int32_value_(),
                        );
                    }
                    kF32 => {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kFloat);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kFloat");
                        FrameDescription::SetLiftoffFrameSlot32(
                            output_frame,
                            base_offset
                                .wrapping_sub((*liftoff_iter.op_arrow()).offset())
                                .wrapping_add(Deoptimizer_DoComputeWasmLiftoffFrame_kLiftoffStackBias)
                                as u32,
                            TranslatedValue::float_value(value).get_bits() as i32,
                        );
                    }
                    kI64 => {
                        rt::check!(TranslatedValue::kind(value) == TranslatedValue::kInt64 || TranslatedValue::kind(value) == TranslatedValue::kUint64, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kInt64 || value.kind() == TranslatedValue::Kind::kUint64");
                        FrameDescription::SetLiftoffFrameSlot64(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.op_arrow()).offset()) as u32,
                            *(*value).int64_value_(),
                        );
                    }
                    kS128 => {
                        let _cmp =
                            base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kSimd128);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kSimd128");
                        let mut values = Simd128::to_i64x2(&TranslatedValue::simd_value(value));
                        let offset = base_offset.wrapping_sub((*liftoff_iter.op_arrow()).offset());
                        FrameDescription::SetLiftoffFrameSlot64(
                            output_frame,
                            offset as u32,
                            *__Cr_array_b7f31::<isize, 2>::op_index(&raw mut values, 0),
                        );
                        FrameDescription::SetLiftoffFrameSlot64(
                            output_frame,
                            (offset as usize).wrapping_add(size_of::<isize>()) as u32,
                            *__Cr_array_b7f31::<isize, 2>::op_index(&raw mut values, 1),
                        );
                    }
                    kF64 => {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kDouble);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kDouble");
                        FrameDescription::SetLiftoffFrameSlot64(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.op_arrow()).offset()) as u32,
                            TranslatedValue::double_value(value).get_bits() as isize,
                        );
                    }
                    kRef | kRefNull => {
                        let _cmp = base_CmpEQImpl_T_T_424_3247d(TranslatedValue::kind(value), TranslatedValue::kTagged);
                        rt::check!(_cmp, V8_Fatal, c"value.kind() == TranslatedValue::Kind::kTagged");
                        FrameDescription::SetLiftoffFrameSlotPointer(
                            output_frame,
                            base_offset.wrapping_sub((*liftoff_iter.op_arrow()).offset()) as u32,
                            (*(*value).raw_literal_()).base.ptr() as isize,
                        );
                    }
                    _ => {
                        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                    }
                },
                _ => {}
            }
            if !skip_increase_liftoff_iter {
                __wrap_iter::<*mut LiftoffVarState>::__Cr_op_inc_0be8d(&raw mut liftoff_iter);
            }
            TranslatedFrame_iterator::op_inc(&raw mut begin_2);
        }
        // Store frame kind.
        let frame_type_offset = base_offset.wrapping_add(TypedFrameConstants::kFrameTypeOffset) as u32;
        FrameDescription::SetFrameSlot(
            output_frame,
            frame_type_offset,
            StackFrame::TypeToMarker(StackFrame::WASM) as isize,
        );
        // Fill feedback vector stack slot.
        // Instead of storing the actual feedback vector, we simply store the declared
        // function index of the wasm function. This is done because the feedback
        // vector may not exist yet (in case of multiple instantiations of the same
        // wasm module) and heap allocations during a deoptimization aren't allowed.
        // The Smi in the feedback vector slot will be overwritten with the actual
        // feedback vector object in the runtime function WasmLiftoffDeoptFinish.
        let feedback_offset = base_offset.wrapping_sub(WasmLiftoffFrameConstants::kFeedbackVectorOffset) as u32;
        let fct_feedback_index =
            declared_function_index(NativeModule::module(native_module), TranslatedFrame::wasm_function_index(frame))
                as u32;
        FrameDescription::SetFrameSlot(
            output_frame,
            feedback_offset,
            Smi::FromInt(fct_feedback_index as i32).base.ptr() as isize,
        );
        // Instead of a builtin continuation for wasm the deopt builtin will
        // call a c function to destroy the Deoptimizer object and then directly
        // return to the liftoff code.
        FrameDescription::SetContinuation(output_frame, 0);
        let fp_value = top.wrapping_add(output_frame_size as usize) as isize;
        FrameDescription::SetFp(output_frame, fp_value);
        let fp_reg = JavaScriptFrame::fp_register();
        FrameDescription::SetRegister(output_frame, fp_reg.base.code() as u32, fp_value);
        FrameDescription::SetRegister(
            output_frame,
            kRootRegister.base.code() as u32,
            Isolate::isolate_root(Self::isolate(this)) as isize,
        );
        FrameDescription::SetRegister(
            output_frame,
            kPtrComprCageBaseRegister.base.code() as u32,
            Isolate::cage_base(Self::isolate(this)) as isize,
        );
        output_frame
    }
}

pub const Deoptimizer_DoComputeWasmLiftoffFrame_kLiftoffStackBias: i32 = 0;

impl Deoptimizer {
    /// Build up the output frames for a wasm deopt. This creates the
    /// FrameDescription objects representing the output frames to be "materialized"
    /// on the stack.
    pub unsafe fn DoComputeOutputFramesWasmImpl(this: *mut Self) {
        rt::check!((*v8_flags.p()).wasm_deopt.to_bool(), V8_Fatal, c"v8_flags.wasm_deopt");
        let mut timer = ElapsedTimer::new();
        // Lookup the deopt info for the input frame.
        let code = (*this).compiled_optimized_wasm_code_;
        let mut deopt_view = WasmDeoptView::new(WasmCode::deopt_data(code));
        let deopt_entry = WasmDeoptView::GetDeoptEntry(&raw const deopt_view, (*this).deopt_exit_index_);
        if Self::tracing_enabled(this) {
            ElapsedTimer::Start(&raw mut timer);
            let file = CodeTracer_Scope::file(Self::trace_scope(this));
            {
                rt::temp!(t_1, basic_string<i8>);
                PrintF__IO_FILE_ptr(file, c"[bailout (kind: %s, reason: %s, type: Wasm): begin. deoptimizing %s, function index %d, bytecode offset %d, deopt exit %d, FP to SP delta %d, pc 0x%012lx]\n".as_ptr(), rt::va!(Self::MessageFor((*this).deopt_kind_), DeoptimizeReasonToString(deoptimize_reason::kWrongCallTarget), <basic_string<i8>>::__Cr_c_str_const_e0295({
                    WasmCode::DebugName(t_1.p(), code);
                    t_1.live()
                }), WasmCode::index(code), deopt_entry.bytecode_offset.ToInt(), deopt_entry.translation_index, (*this).fp_to_sp_delta_, (*this).from_));
            }
        }
        let off_heap_translations = WasmDeoptView::GetTranslationsArray(&raw const deopt_view);
        rt::local!(state_iterator, DeoptTranslationIterator);
        DeoptTranslationIterator::ctor(state_iterator, off_heap_translations, deopt_entry.translation_index);
        let native_module = WasmCode::native_module(code);
        let parameter_count = checked_cast_u32_CheckOnFailure_usize(Signature::<ValueType>::parameter_count(
            (*vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module(native_module)).functions,
                WasmCode::index(code) as usize,
            ))
            .sig,
        ));
        rt::local!(literals, DeoptimizationLiteralProvider);
        {
            rt::temp!(t_2, vector_DeoptimizationLiteral);
            WasmDeoptView::BuildDeoptimizationLiteralArray(t_2.p(), &raw mut deopt_view);
            DeoptimizationLiteralProvider::ctor(literals, t_2.live());
        }
        let _literals = rt::guard(literals);
        let fp_reg = JavaScriptFrame::fp_register();
        (*this).stack_fp_ = FrameDescription::GetRegister((*this).input_, fp_reg.base.code() as u32);
        let fp_address = FrameDescription::GetFramePointerAddress((*this).input_);
        (*this).caller_fp_ = *Memory::<isize>(fp_address);
        (*this).caller_pc_ = *Memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize));
        (*this).caller_frame_top_ = (*this)
            .stack_fp_
            .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp as isize)
            .wrapping_add(FrameDescription::parameter_count((*this).input_).wrapping_mul(kSystemPointerSize) as isize);
        let stack_guard = Isolate::stack_guard(Self::isolate(this));
        let _cmp = CmpGTImpl_usize_usize((*this).caller_frame_top_ as usize, StackGuard::real_jslimit(stack_guard));
        rt::check!(_cmp, V8_Fatal, c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()");
        let trace_file: *mut _IO_FILE = if Self::verbose_tracing_enabled(this) {
            CodeTracer_Scope::file(Self::trace_scope(this))
        } else {
            std::ptr::null_mut::<_IO_FILE>()
        };
        TranslatedState::Init(
            &raw mut (*this).translated_state_,
            (*this).isolate_,
            FrameDescription::GetFramePointerAddress((*this).input_),
            (*this).stack_fp_ as usize,
            state_iterator,
            <internal_Tagged_c3d49<ProtectedFixedArray>>::new(),
            literals,
            FrameDescription::GetRegisterValues((*this).input_),
            trace_file,
            parameter_count,
            parameter_count,
        );
        let output_frames =
            SmallVector_TranslatedFrame_3::size(TranslatedState::frames(&raw mut (*this).translated_state_));
        let _cmp = CmpGTImpl_usize_i32(output_frames, 0);
        rt::check!(_cmp, V8_Fatal, c"output_frames > 0");
        (*this).output_count_ = output_frames as i32;
        let p_3 =
            rt::operator_new(rt::array_size::<*mut FrameDescription>(output_frames, 0)) as *mut *mut FrameDescription;
        rt::construct_array(p_3, output_frames, |e_4| *e_4 = std::ptr::null_mut::<FrameDescription>());
        (*this).output_ = p_3;
        // The top output function *should* be the same as the optimized function
        // with the deopt. However, this is not the case in case of inlined return
        // calls. The optimized function still needs to be invalidated.
        if TranslatedFrame::wasm_function_index(SmallVector_TranslatedFrame_3::op_index(
            TranslatedState::frames(&raw mut (*this).translated_state_),
            0,
        )) != WasmCode::index((*this).compiled_optimized_wasm_code_)
        {
            &mut rt::scoped(CompileWithLiftoffAndGetDeoptInfo(
                native_module,
                WasmCode::index((*this).compiled_optimized_wasm_code_),
                deopt_entry.bytecode_offset,
                false,
            ))
            .0 as *mut pair<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>;
        }
        // Read the trusted instance data from the input frame.
        let wasm_trusted_instance =
            internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
                Tagged_Object::new_usize(FrameDescription::GetFrameSlot(
                    (*this).input_,
                    FrameDescription::GetFrameSize((*this).input_)
                        .wrapping_sub(
                            2i32.wrapping_add(FrameDescription::parameter_count((*this).input_))
                                .wrapping_mul(kSystemPointerSize) as u32,
                        )
                        .wrapping_sub(WasmLiftoffFrameConstants::kInstanceDataOffset as u32),
                ) as usize),
                SourceLocation::CurrentIfDebug(),
            );
        let mut shadow_stack = stack_isize::new();
        let _shadow_stack = rt::guard(&raw mut shadow_stack);
        let mut total_output_frame_size: usize = 0;
        let mut i: i32 = 0;
        while i < (*this).output_count_ {
            let frame = SmallVector_TranslatedFrame_3::op_index(
                TranslatedState::frames(&raw mut (*this).translated_state_),
                i as usize,
            );
            *(*this).output_.offset(i as isize) = Self::DoComputeWasmLiftoffFrame(
                this,
                frame,
                native_module,
                wasm_trusted_instance,
                i,
                &raw mut shadow_stack,
            );
            total_output_frame_size = total_output_frame_size
                .wrapping_add(FrameDescription::GetFrameSize(*(*this).output_.offset(i as isize)) as usize);
            i = i.wrapping_add(1);
        }
        {
            // Mark the cached feedback result produced by the
            // TransitiveTypeFeedbackProcessor as outdated.
            // This is required to prevent deopt loops as new feedback is ignored
            // otherwise.
            let feedback = &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).type_feedback;
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*feedback).mutex));
            for frame in rt::each(
                TranslatedState::begin(&raw mut (*this).translated_state_),
                TranslatedState::end(&raw mut (*this).translated_state_),
            ) {
                let index = TranslatedFrame::wasm_function_index(frame);
                let iter = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(
                    &raw mut (*feedback).feedback_for_function,
                    &(index as u32),
                );
                if !__Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                    iter,
                    unordered_map_u32_FunctionTypeFeedback::end(&raw mut (*feedback).feedback_for_function),
                ) {
                    (*iter.op_arrow()).second.set_needs_reprocessing_after_deopt(true);
                }
            }
            // Reset tierup priority. This is important as the tierup trigger will only
            // be taken into account if the tierup_priority is a power of two (to
            // prevent a hot function being enqueued too many times into the compilation
            // queue.)
            (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
                &raw mut (*feedback).feedback_for_function,
                &mut (WasmCode::index(code) as u32),
            ))
            .tierup_priority = 0;
            // Add sample for how many times this function was deopted.
            {
                let mut t_7 = rt::room!(u32);
                Histogram::AddSample(Counters::wasm_deopts_per_function(Isolate::counters(Self::isolate(this))), {
                    t_7 = WasmCode::index(code) as u32;
                    let p_6 = unordered_map_u32_u32::__Cr_op_index_u32_ref_5e6c6(
                        &raw mut (*feedback).deopt_count_for_function,
                        &raw mut t_7,
                    );
                    *p_6 = (*p_6).wrapping_add(1);
                    *p_6
                }
                    as i32);
            }
        }
        // Reset tiering budget of the function that triggered the deopt.
        let declared_func_index = declared_function_index(NativeModule::module(native_module), WasmCode::index(code));
        // We're running under a DisallowSandboxAccess scope, which also removes
        // write access into the sandbox.
        <__Cr___atomic_base_65f19<u32>>::store(
            &raw mut (*WasmTrustedInstanceData::tiering_budget_array(wasm_trusted_instance.op_arrow())
                .offset(declared_func_index as isize))
            .base
            .base,
            (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32,
            memory_order_relaxed,
        );
        Histogram::AddSample(
            Counters::wasm_deopts_executed(Isolate::counters(Self::isolate(this))),
            WasmEngine::IncrementDeoptsExecutedCount(GetWasmEngine()),
        );
        DelayedCounterUpdates::Publish(NativeModule::counter_updates(native_module), Self::isolate(this));
        if Self::verbose_tracing_enabled(this) {
            Self::TraceDeoptEnd(this, TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer)));
        }
        // The following invariant is fairly tricky to guarantee, since the size of
        // an optimized frame and its deoptimized counterparts usually differs. We
        // thus need to consider the case in which deoptimized frames are larger than
        // the optimized frame in stack checks in optimized code. We do this by
        // applying an offset to stack checks (see kArchStackPointerGreaterThan in the
        // code generator).
        // Note that we explicitly allow deopts to exceed the limit by a certain
        // number of slack bytes.
        // GE and not GT because the runtime stack check allows SP == stack limit.
        let _cmp = CmpGEImpl_usize_usize(
            ((*this).caller_frame_top_ as usize).wrapping_sub(total_output_frame_size),
            StackGuard::real_jslimit(stack_guard).wrapping_sub(kStackLimitSlackForDeoptimizationInBytes as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
    }

    pub unsafe fn GetWasmStackSlotsCounts(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        parameter_stack_slots: *mut i32,
        return_stack_slots: *mut i32,
    ) {
        let mut result_collector = rt::room!(Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector);
        // untagged_slots
        // untagged_return_slots
        wasm_IterateSignatureImpl_DummyResultCollector_FunctionSig_FunctionSig_ptr_bool_DummyResultCollector_ref_i_81db9(sig, false, &raw mut result_collector, std::ptr::null_mut::<i32>(), parameter_stack_slots, std::ptr::null_mut::<i32>(), return_stack_slots);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector {
    pub _empty: u8,
}

impl Deoptimizer_GetWasmStackSlotsCounts_DummyResultCollector {
    #[inline]
    pub unsafe fn AddParamAt(this: *mut Self, index: usize, location: LinkageLocation) {}

    #[inline]
    pub unsafe fn AddReturnAt(this: *mut Self, index: usize, location: LinkageLocation) {}
}

pub unsafe fn DeoptimizedMaglevvedCodeEarly(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction>,
    code: internal_Tagged_c3d49<Code>,
) -> bool {
    if !Code::is_maglevved(code.op_arrow()) {
        return false;
    }
    if JSFunction::tiering_in_progress(function.op_arrow())
        || __Cr_op_eq_T_T_206_ee55d(
            &JSFunction::GetRequestedOptimizationIfAny(function.op_arrow(), isolate, concurrency_mode::kConcurrent),
            &code_kind::TURBOFAN_JS,
        )
    {
        // We request or start turbofan after consuming the
        // invocation_count_for_turbofan budget which is greater than
        // invocation_count_for_maglev_with_delay.
        return false;
    }
    let current_invocation_budget: i32 = rt::div(
        FeedbackCell::interrupt_budget(JSFunction::raw_feedback_cell(function.op_arrow()).op_arrow()),
        BytecodeArray::length(
            SharedFunctionInfo::GetBytecodeArray_Isolate(JSFunction::shared(function.op_arrow()).op_arrow(), isolate)
                .op_arrow(),
        ),
    );
    current_invocation_budget
        >= (*v8_flags.p())
            .invocation_count_for_turbofan
            .to_i32()
            .wrapping_sub((*v8_flags.p()).invocation_count_for_maglev_with_delay.to_i32())
}

impl Deoptimizer {
    /// We rely on this function not causing a GC.  It is called from generated code
    /// without having a real stack frame in place.
    pub unsafe fn DoComputeOutputFrames(this: *mut Self) {
        // When we call this function, the return address of the previous frame has
        // been removed from the stack by the DeoptimizationEntry builtin, so the
        // stack is not iterable by the StackFrameIteratorForProfiler.

        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).wasm_deopt.to_bool() && (*this).function_.base.is_null() {
            Self::DoComputeOutputFramesWasmImpl(this);
            return;
        }
        // Determine basic deoptimization information.  The optimized frame is
        // described by the input data.
        let input_data = Code::deoptimization_data((*this).compiled_code_.op_arrow());
        // Read caller's PC, caller's FP and caller's constant pool values
        // from input frame. Compute caller's frame top address.

        let fp_reg = JavaScriptFrame::fp_register();
        (*this).stack_fp_ = FrameDescription::GetRegister((*this).input_, fp_reg.base.code() as u32);
        (*this).caller_frame_top_ =
            (*this).stack_fp_.wrapping_add(Self::ComputeInputFrameAboveFpFixedSize(this) as isize);
        let fp_address = FrameDescription::GetFramePointerAddress((*this).input_);
        (*this).caller_fp_ = *Memory::<isize>(fp_address);
        (*this).caller_pc_ = *Memory::<isize>(fp_address.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize));
        (*this).actual_argument_count_ =
            *Memory::<isize>(fp_address.wrapping_add(StandardFrameConstants::kArgCOffset as usize)) as i32;
        let stack_guard = Isolate::stack_guard(Self::isolate(this));
        let _cmp = CmpGTImpl_usize_usize((*this).caller_frame_top_ as usize, StackGuard::real_jslimit(stack_guard));
        rt::check!(_cmp, V8_Fatal, c"static_cast<uintptr_t>(caller_frame_top_) > stack_guard->real_jslimit()");
        let bytecode_offset = DeoptimizationData::GetBytecodeOffsetOrBuiltinContinuationId(
            input_data.op_arrow(),
            (*this).deopt_exit_index_ as i32,
        );
        let translations = DeoptimizationData::FrameTranslation(input_data.op_arrow());
        let translation_index =
            DeoptimizationData::TranslationIndex(input_data.op_arrow(), (*this).deopt_exit_index_ as i32).value()
                as u32;
        if Self::tracing_enabled(this) {
            ElapsedTimer::Start(&raw mut timer);
            Self::TraceDeoptBegin(
                this,
                DeoptimizationData::OptimizationId(input_data.op_arrow()).value(),
                bytecode_offset,
            );
        }
        let trace_file: *mut _IO_FILE = if Self::verbose_tracing_enabled(this) {
            CodeTracer_Scope::file(Self::trace_scope(this))
        } else {
            std::ptr::null_mut::<_IO_FILE>()
        };
        rt::local!(state_iterator, DeoptimizationFrameTranslation_Iterator_);
        DeoptimizationFrameTranslation_Iterator_::ctor(state_iterator, translations, translation_index as i32);
        rt::local!(literals, DeoptimizationLiteralProvider);
        DeoptimizationLiteralProvider::ctor_Tagged_DeoptimizationLiteralArray(
            literals,
            DeoptimizationData::LiteralArray(input_data.op_arrow()),
        );
        let _literals = rt::guard(literals);
        TranslatedState::Init(
            &raw mut (*this).translated_state_,
            (*this).isolate_,
            FrameDescription::GetFramePointerAddress((*this).input_),
            (*this).stack_fp_ as usize,
            state_iterator as *mut DeoptTranslationIterator,
            DeoptimizationData::ProtectedLiteralArray(input_data.op_arrow()),
            literals,
            FrameDescription::GetRegisterValues((*this).input_),
            trace_file,
            Code::parameter_count_without_receiver((*this).compiled_code_.op_arrow()) as u32,
            (*this).actual_argument_count_.wrapping_sub(kJSArgcReceiverSlots) as u32,
        );
        (*this).bytecode_offset_in_outermost_frame_ = TranslatedFrame::bytecode_offset(
            SmallVector_TranslatedFrame_3::op_index(TranslatedState::frames(&raw mut (*this).translated_state_), 0),
        );
        // Do the input frame to output frame(s) translation.
        let mut count =
            SmallVector_TranslatedFrame_3::size(TranslatedState::frames(&raw mut (*this).translated_state_));
        if Self::is_restart_frame(this) {
            // If the debugger requested to restart a particular frame, only materialize
            // up to that frame.
            count = (*this).restart_frame_index_.wrapping_add(1) as usize;
        } else if (*this).deoptimizing_throw_ {
            // If we are supposed to go to the catch handler, find the catching frame
            // for the catch and make sure we only deoptimize up to that frame.
            let mut catch_handler_frame_index = count;
            let mut i = count;
            while {
                let v_1 = i;
                i = v_1.wrapping_sub(1);
                v_1
            } > 0
            {
                (*this).catch_handler_pc_offset_ = LookupCatchHandler(
                    Self::isolate(this),
                    SmallVector_TranslatedFrame_3::op_index(
                        TranslatedState::frames(&raw mut (*this).translated_state_),
                        i,
                    ),
                    &raw mut (*this).catch_handler_data_,
                );
                if (*this).catch_handler_pc_offset_ >= 0 {
                    catch_handler_frame_index = i;
                    break;
                }
            }
            let _cmp = CmpLTImpl_usize_usize(catch_handler_frame_index, count);
            rt::check!(_cmp, V8_Fatal, c"catch_handler_frame_index < count");
            count = catch_handler_frame_index.wrapping_add(1);
        }
        let p_2 = rt::operator_new(rt::array_size::<*mut FrameDescription>(count, 0)) as *mut *mut FrameDescription;
        rt::construct_array(p_2, count, |e_3| *e_3 = std::ptr::null_mut::<FrameDescription>());
        (*this).output_ = p_2;
        (*this).output_count_ = count as i32;
        // Translate each output frame.
        let mut frame_index: i32 = 0;
        let mut total_output_frame_size: usize = 0;
        let mut i: usize = 0;
        while i < count {
            let translated_frame =
                SmallVector_TranslatedFrame_3::op_index(TranslatedState::frames(&raw mut (*this).translated_state_), i);
            let handle_exception = (*this).deoptimizing_throw_ && i == count.wrapping_sub(1);
            match TranslatedFrame::kind(translated_frame) {
                TranslatedFrame::kUnoptimizedFunction => {
                    Self::DoComputeUnoptimizedFrame(this, translated_frame, frame_index, handle_exception);
                }
                TranslatedFrame::kInlinedExtraArguments => {
                    Self::DoComputeInlinedExtraArguments(this, translated_frame, frame_index);
                }
                TranslatedFrame::kConstructCreateStub => {
                    Self::DoComputeConstructCreateStubFrame(this, translated_frame, frame_index);
                }
                TranslatedFrame::kConstructInvokeStub => {
                    Self::DoComputeConstructInvokeStubFrame(this, translated_frame, frame_index);
                }
                TranslatedFrame::kBuiltinContinuation | TranslatedFrame::kJSToWasmBuiltinContinuation => {
                    Self::DoComputeBuiltinContinuation(
                        this,
                        translated_frame,
                        frame_index,
                        builtin_continuation_mode::STUB,
                    );
                }
                TranslatedFrame::kJavaScriptBuiltinContinuation => {
                    Self::DoComputeBuiltinContinuation(
                        this,
                        translated_frame,
                        frame_index,
                        builtin_continuation_mode::JAVASCRIPT,
                    );
                }
                TranslatedFrame::kJavaScriptBuiltinContinuationWithCatch => {
                    Self::DoComputeBuiltinContinuation(
                        this,
                        translated_frame,
                        frame_index,
                        if handle_exception {
                            builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION
                        } else {
                            builtin_continuation_mode::JAVASCRIPT_WITH_CATCH
                        },
                    );
                }
                TranslatedFrame::kWasmInlinedIntoJS => {
                    rt::fatal!(V8_Fatal, c"inlined wasm frames may not appear in JS deopts");
                }
                TranslatedFrame::kLiftoffFunction => {
                    rt::fatal!(V8_Fatal, c"wasm liftoff frames may not appear in JS deopts");
                }
                TranslatedFrame::kInvalid => {
                    rt::fatal!(V8_Fatal, c"invalid frame");
                }
                _ => {}
            }
            total_output_frame_size = total_output_frame_size
                .wrapping_add(FrameDescription::GetFrameSize(*(*this).output_.offset(frame_index as isize)) as usize);
            i = i.wrapping_add(1);
            frame_index = frame_index.wrapping_add(1);
        }
        let topmost = *(*this).output_.add(count.wrapping_sub(1));
        RegisterValues::SetRegister(
            FrameDescription::GetRegisterValues(topmost),
            kRootRegister.base.code() as u32,
            Isolate::isolate_root(Self::isolate(this)) as isize,
        );
        RegisterValues::SetRegister(
            FrameDescription::GetRegisterValues(topmost),
            kPtrComprCageBaseRegister.base.code() as u32,
            Isolate::cage_base(Self::isolate(this)) as isize,
        );
        // Determine if the code object must be replaced or not.
        if IsJSFunction_Tagged_HeapObject((*this).function_.base) {
            (*this).code_validity_ = deoptimizer_code_validity::kUnaffected;
            // Lazy deopts don't invalidate the underlying optimized code since the
            // code object itself is still valid (as far as we know); the called
            // function caused the deopt, not the function we're currently looking at.
            if (*this).deopt_kind_ == deoptimize_kind::kEager
                && !IsDeoptimizationWithoutCodeInvalidation(Self::GetDeoptInfo(this).deopt_reason)
                && !Code::marked_for_deoptimization((*this).compiled_code_.op_arrow())
            {
                if Code::osr_offset((*this).compiled_code_.op_arrow()).IsNone() {
                    // TODO(saelo): We have to use full pointer comparisons here while not
                    // all Code objects have been migrated into trusted space.
                    if JSFunction::code(
                        (*this).function_.op_arrow(),
                        IsolateForSandbox::new_Isolate(Self::isolate(this)),
                    )
                    .base
                    .base
                    .SafeEquals_1((*this).compiled_code_.base.base)
                    {
                        // Deopting code is the currently active tier.
                        (*this).code_validity_ = deoptimizer_code_validity::kInvalidated;
                    }
                } else if Self::DeoptExitIsInsideOsrLoop(
                    Self::isolate(this),
                    (*this).function_,
                    (*this).bytecode_offset_in_outermost_frame_,
                    Code::osr_offset((*this).compiled_code_.op_arrow()),
                    Code::kind((*this).compiled_code_.op_arrow()),
                ) {
                    // Deopting inside OSR loop.
                    // TODO(olivf): We should also check if this osr code is actually
                    // the active one.
                    (*this).code_validity_ = deoptimizer_code_validity::kInvalidatedOsr;
                }
            }
            // Only invalidated code affects tiering decisions.
            if (*this).code_validity_ != deoptimizer_code_validity::kUnaffected {
                if (*v8_flags.p()).profile_guided_optimization.to_bool()
                    && SharedFunctionInfo::cached_tiering_decision(
                        JSFunction::shared((*this).function_.op_arrow()).op_arrow(),
                    ) != cached_tiering_decision::kDelayMaglev
                {
                    if DeoptimizedMaglevvedCodeEarly(Self::isolate(this), (*this).function_, (*this).compiled_code_) {
                        SharedFunctionInfo::set_cached_tiering_decision(
                            JSFunction::shared((*this).function_.op_arrow()).op_arrow(),
                            cached_tiering_decision::kDelayMaglev,
                        );
                    } else {
                        SharedFunctionInfo::set_cached_tiering_decision(
                            JSFunction::shared((*this).function_.op_arrow()).op_arrow(),
                            cached_tiering_decision::kNormal,
                        );
                    }
                }
                JSFunction::ResetTieringRequests((*this).function_.op_arrow(), (*this).isolate_);
                // This allows us to quickly re-spawn a new compilation request even if
                // there is already one running. In particular it helps to squeeze in a
                // maglev compilation when there is a long running turbofan one that
                // was started right before the deopt.
                JSFunction::SetTieringInProgress(
                    (*this).function_.op_arrow(),
                    (*this).isolate_,
                    false,
                    BytecodeOffset::None_(),
                );
                JSFunction::SetInterruptBudget(
                    (*this).function_.op_arrow(),
                    (*this).isolate_,
                    budget_modification::kReset,
                    __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::INTERPRETED_FUNCTION),
                );
                StatsCounter::Increment(Counters::deopts(Isolate::counters(Self::isolate(this))), 1);
            } else {
                StatsCounter::Increment(Counters::utility_deopts(Isolate::counters(Self::isolate(this))), 1);
            }
        } else {
            StatsCounter::Increment(Counters::deopts(Isolate::counters(Self::isolate(this))), 1);
        }
        // Print some helpful diagnostic information.
        if Self::verbose_tracing_enabled(this) {
            Self::TraceDeoptEnd(this, TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer)));
        }
        // The following invariant is fairly tricky to guarantee, since the size of
        // an optimized frame and its deoptimized counterparts usually differs. We
        // thus need to consider the case in which deoptimized frames are larger than
        // the optimized frame in stack checks in optimized code. We do this by
        // applying an offset to stack checks (see kArchStackPointerGreaterThan in the
        // code generator).
        // Note that we explicitly allow deopts to exceed the limit by a certain
        // number of slack bytes.
        // GE and not GT because the runtime stack check allows SP == stack limit.
        let _cmp = CmpGEImpl_usize_usize(
            ((*this).caller_frame_top_ as usize).wrapping_sub(total_output_frame_size),
            StackGuard::real_jslimit(stack_guard).wrapping_sub(kStackLimitSlackForDeoptimizationInBytes as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<uintptr_t>(caller_frame_top_) - total_output_frame_size >= stack_guard->real_jslimit() - kStackLimitSlackForDeoptimizationInBytes");
    }

    /// Whether the deopt exit is contained by the outermost loop containing the
    /// osr'd loop. For example:
    ///
    ///  for (;;) {
    ///    for (;;) {
    ///    }  // OSR is triggered on this backedge (osr_offset = JumpLoop's
    ///    offset).
    ///  }  // This is the outermost loop containing the osr'd loop.
    pub unsafe fn DeoptExitIsInsideOsrLoop(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction>,
        deopt_exit_offset: BytecodeOffset,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytecode_array = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
            SharedFunctionInfo::GetBytecodeArray_Isolate(JSFunction::shared(function.op_arrow()).op_arrow(), isolate),
            isolate,
        );
        rt::local!(it, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(it, bytecode_array, osr_offset.ToInt());
        let _it = rt::guard(it);
        rt::check!(
            BytecodeArrayIterator::CurrentBytecodeIsValidOSREntry(it),
            V8_Fatal,
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        let osr_loop_nesting_level = BytecodeArrayIterator::GetImmediateOperand(it, 1);
        while !BytecodeArrayIterator::done(it) {
            'next: {
                let current_offset = BytecodeArrayIterator::current_offset(it);
                // If we've reached the deopt exit, it's contained in the current loop
                // (this is covered by IsInRange below, but this check lets us avoid
                // useless iteration).
                if current_offset == deopt_exit_offset.ToInt() {
                    return true;
                }
                // We're only interested in loop ranges.
                if BytecodeArrayIterator::current_bytecode(it) != bytecode::kJumpLoop {
                    break 'next;
                }
                // Is the deopt exit contained in the current loop?
                if base_IsInRange_T_T_T_20_45e13(
                    deopt_exit_offset.ToInt(),
                    BytecodeArrayIterator::GetJumpTargetOffset(it),
                    current_offset,
                ) {
                    return true;
                }
                // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                // top-level loop.
                let loop_nesting_level = BytecodeArrayIterator::GetImmediateOperand(it, 1);
                if loop_nesting_level == 0 {
                    return false;
                }
                // Maglev never jumps above the OSR loop.
                if code_kind == code_kind::MAGLEV && loop_nesting_level < osr_loop_nesting_level {
                    return false;
                }
            }
            BytecodeArrayIterator::Advance(it);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetOutermostOuterLoopWithCodeKind(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction>,
        osr_offset: BytecodeOffset,
        outer_loop_code_kind: CodeKind,
        outer_loop_osr_offset: *mut BytecodeOffset,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let bytecode_array = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
            SharedFunctionInfo::GetBytecodeArray_Isolate(JSFunction::shared(function.op_arrow()).op_arrow(), isolate),
            isolate,
        );
        rt::local!(it, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(it, bytecode_array, osr_offset.ToInt());
        let _it = rt::guard(it);
        rt::check!(
            BytecodeArrayIterator::CurrentBytecodeIsValidOSREntry(it),
            V8_Fatal,
            c"it.CurrentBytecodeIsValidOSREntry()"
        );
        let mut loop_found = false;
        'outer: while !BytecodeArrayIterator::done(it) {
            'next: {
                // We're only interested in loop ranges.
                if BytecodeArrayIterator::current_bytecode(it) != bytecode::kJumpLoop {
                    break 'next;
                }
                let mut maybe_code = FeedbackVector::GetOptimizedOsrCode(
                    JSFunction::feedback_vector(function.op_arrow()).op_arrow(),
                    isolate,
                    Handle::<BytecodeArray>::new(),
                    BytecodeArrayIterator::GetSlotOperand(it, 2),
                );
                if maybe_code.base.base.base.base.base.__Cr_has_value_const_bef97()
                    && Code::kind(
                        (*__Cr_optional_15d95::<internal_Tagged_c3d49<Code>>::__Cr_op_deref_67575(&raw mut maybe_code))
                            .op_arrow(),
                    ) == outer_loop_code_kind
                {
                    *outer_loop_osr_offset = BytecodeOffset::new(BytecodeArrayIterator::current_offset(it));
                    loop_found = true;
                    // Keep iterating, maybe there's an outer loop of this loop with the
                    // suitable code kind.
                }
                let loop_nesting_level = BytecodeArrayIterator::GetImmediateOperand(it, 1);
                if loop_nesting_level == 0 {
                    // We've reached nesting level 0, i.e. the current JumpLoop concludes a
                    // top-level loop.
                    break 'outer;
                }
            }
            BytecodeArrayIterator::Advance(it);
        }
        loop_found
    }
}

/// Get the dispatch builtin for unoptimized frames.
pub unsafe fn DispatchBuiltinFor(advance_bc: bool, is_restart_frame: bool) -> Builtin {
    if is_restart_frame {
        return builtin::RestartFrameTrampoline;
    }
    if advance_bc { builtin::InterpreterEnterAtNextBytecode } else { builtin::InterpreterEnterAtBytecode }
}

impl Deoptimizer {
    pub unsafe fn DoComputeUnoptimizedFrame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
        goto_catch_handler: bool,
    ) {
        let mut bytecode_array = TranslatedFrame::raw_bytecode_array(translated_frame);
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_bottommost = 0 == frame_index;
        let is_topmost = (*this).output_count_.wrapping_sub(1) == frame_index;
        let real_bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame).ToInt();
        let bytecode_offset: i32 =
            if goto_catch_handler { (*this).catch_handler_pc_offset_ } else { real_bytecode_offset };
        let parameters_count = BytecodeArray::parameter_count(bytecode_array.op_arrow()) as i32;
        // If this is the bottom most frame or the previous frame was the inlined
        // extra arguments frame, then we already have extra arguments in the stack
        // (including any extra padding). Therefore we should not try to add any
        // padding.
        let should_pad_arguments = !is_bottommost
            && TranslatedFrame::kind(SmallVector_TranslatedFrame_3::op_index(
                TranslatedState::frames(&raw mut (*this).translated_state_),
                frame_index.wrapping_sub(1) as usize,
            )) != TranslatedFrame::kInlinedExtraArguments;
        let locals_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info =
            UnoptimizedFrameInfo::Precise(parameters_count, locals_count, is_topmost, should_pad_arguments);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
        bytecode_array = TranslatedFrame::GetActiveBytecodeArray(translated_frame, Self::isolate(this));
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::Create(output_frame_size, parameters_count, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        rt::check!(
            frame_index >= 0 && frame_index < (*this).output_count_,
            V8_Fatal,
            c"frame_index >= 0 && frame_index < output_count_"
        );
        rt::check!(
            (*(*this).output_.offset(frame_index as isize)).is_null(),
            V8_Fatal,
            c"(output_[frame_index]) == nullptr"
        );
        *(*this).output_.offset(frame_index as isize) = output_frame;
        // Compute this frame's PC and state.
        // For interpreted frames, the PC will be a special builtin that
        // continues the bytecode dispatch. Note that non-topmost and lazy-style
        // bailout handlers also advance the bytecode offset before dispatch, hence
        // simulating what normal handlers do upon completion of the operation.
        // For baseline frames, the PC will be a builtin to convert the interpreter
        // frame to a baseline frame before continuing execution of baseline code.
        // We can't directly continue into baseline code, because of CFI.
        let builtins = Isolate::builtins((*this).isolate_);
        let advance_bc = (!is_topmost || (*this).deopt_kind_ == deoptimize_kind::kLazy) && !goto_catch_handler;
        let restart_frame = goto_catch_handler && Self::is_restart_frame(this);
        let dispatch_builtin = Builtins::code(builtins, DispatchBuiltinFor(advance_bc, restart_frame));
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
                c"  translating interpreted frame ".as_ptr(),
                rt::va!(),
            );
            let mut name =
                SharedFunctionInfo::DebugNameCStr(TranslatedFrame::raw_shared_info(translated_frame).op_arrow());
            let _name = rt::guard(&raw mut name);
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(Self::trace_scope(this)), c"%s".as_ptr(), rt::va!(name.get()));
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
                c" => bytecode_offset=%d, ".as_ptr(),
                rt::va!(real_bytecode_offset),
            );
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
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
            (*this).caller_frame_top_.wrapping_sub(output_frame_size as isize)
        } else {
            FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
                .wrapping_sub(output_frame_size as isize)
        };
        FrameDescription::SetTop(output_frame, top_address);
        // Compute the incoming parameter translation.
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        if should_pad_arguments {
            for _ in 0..ArgumentPaddingSlots(parameters_count) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
        }
        if Self::verbose_tracing_enabled(this) && is_bottommost && (*this).actual_argument_count_ > parameters_count {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file((*this).trace_scope_),
                c"    -- %d extra argument(s) already in the stack --\n".as_ptr(),
                rt::va!((*this).actual_argument_count_.wrapping_sub(parameters_count)),
            );
        }
        FrameWriter::PushStackJSArguments(&raw mut frame_writer, &raw mut value_iterator, parameters_count);
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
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
            FrameWriter::PushBottommostCallerPc(&raw mut frame_writer, (*this).caller_pc_);
        } else {
            FrameWriter::PushApprovedCallerPc(
                &raw mut frame_writer,
                FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize)),
            );
        }
        // The caller's frame pointer for the bottommost output frame is the same
        // as in the input frame.  For all subsequent output frames, it can be
        // read from the previous one.  Also compute and set this frame's frame
        // pointer.
        let caller_fp: isize = if is_bottommost {
            (*this).caller_fp_
        } else {
            FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
        };
        FrameWriter::PushCallerFp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::SetFp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::SetRegister(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        // For the bottommost output frame the context can be gotten from the input
        // frame. For all subsequent output frames it can be gotten from the function
        // so long as we don't inline functions that need local contexts.

        // When deoptimizing into a catch block, we need to take the context
        // from a register that was specified in the handler table.
        let mut context_pos = TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
        if goto_catch_handler {
            // Skip to the translated value of the register specified
            // in the handler table.
            let mut i: i32 = 0;
            while i < (*this).catch_handler_data_.wrapping_add(1) {
                TranslatedFrame_iterator::op_post_inc(&raw mut context_pos, 0);
                i = i.wrapping_add(1);
            }
        }
        // Read the context from the translations.
        FrameWriter::PushTranslatedContext(&raw mut frame_writer, &raw const context_pos);
        // The function was mentioned explicitly in the BEGIN_FRAME.
        FrameWriter::PushTranslatedValue(&raw mut frame_writer, &raw const function_iterator, c"function".as_ptr());
        // Actual argument count.
        let argc: i32 = if is_bottommost {
            (*this).actual_argument_count_
        } else {
            let previous_frame_kind = TranslatedFrame::kind(SmallVector_TranslatedFrame_3::op_index(
                TranslatedState::frames(&raw mut (*this).translated_state_),
                frame_index.wrapping_sub(1) as usize,
            ));
            if previous_frame_kind == TranslatedFrame::kInlinedExtraArguments {
                FrameDescription::parameter_count(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            } else {
                parameters_count
            }
        };
        FrameWriter::PushRawValue(&raw mut frame_writer, argc as isize, c"actual argument count\n".as_ptr());
        // Set the bytecode array pointer.
        FrameWriter::PushRawObject(
            &raw mut frame_writer,
            Tagged_Object::new_TaggedImpl_1_usize(bytecode_array.base.base),
            c"bytecode array\n".as_ptr(),
        );
        // The bytecode offset was mentioned explicitly in the BEGIN_FRAME.
        let raw_bytecode_offset = (BytecodeArray::kHeaderSize - kHeapObjectTag).wrapping_add(bytecode_offset);
        let smi_bytecode_offset = Smi::FromInt(raw_bytecode_offset);
        FrameWriter::PushRawObject(
            &raw mut frame_writer,
            Tagged_Object::new_TaggedImpl_1_usize(smi_bytecode_offset.base),
            c"bytecode offset\n".as_ptr(),
        );
        // We need to materialize the closure before getting the feedback vector.
        FrameWriter::PushFeedbackVectorForMaterialization(&raw mut frame_writer, &raw const function_iterator);
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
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
                && (*this).deopt_kind_ == deoptimize_kind::kLazy
                && i >= return_value_first_reg
                && i < return_value_first_reg.wrapping_add(return_value_count)
            {
                let return_index = i.wrapping_sub(return_value_first_reg);
                if return_index == 0 {
                    FrameWriter::PushRawValue(
                        &raw mut frame_writer,
                        FrameDescription::GetRegister((*this).input_, kReturnRegister0.base.code() as u32),
                        c"return value 0\n".as_ptr(),
                    );
                    // We do not handle the situation when one return value should go into
                    // the accumulator and another one into an ordinary register. Since
                    // the interpreter should never create such situation, just assert
                    // this does not happen.
                    let _cmp = CmpLEImpl_i32_i32(return_value_first_reg.wrapping_add(return_value_count), locals_count);
                    rt::check!(_cmp, V8_Fatal, c"return_value_first_reg + return_value_count <= locals_count");
                } else {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(return_index, 1);
                    rt::check!(_cmp, V8_Fatal, c"return_index == 1");
                    FrameWriter::PushRawValue(
                        &raw mut frame_writer,
                        FrameDescription::GetRegister((*this).input_, kReturnRegister1.base.code() as u32),
                        c"return value 1\n".as_ptr(),
                    );
                }
            } else {
                // This is not return value, just write the value from the translations.
                FrameWriter::PushTranslatedValue(
                    &raw mut frame_writer,
                    &raw const value_iterator,
                    c"stack parameter".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
            TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
        }
        let mut register_slots_written = locals_count as u32;
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned. Do this now.
        while register_slots_written < frame_info.register_stack_slot_count() {
            register_slots_written = register_slots_written.wrapping_add(1);
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        // Translate the accumulator register (depending on frame position).
        if is_topmost {
            for _ in 0..ArgumentPaddingSlots(1) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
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
                    FrameDescription::GetRegister((*this).input_, kInterpreterAccumulatorRegister.base.code() as u32);
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_usize(accumulator_value as usize),
                    c"accumulator\n".as_ptr(),
                );
            } else {
                // If we are lazily deoptimizing make sure we store the deopt
                // return value into the appropriate slot.
                if (*this).deopt_kind_ == deoptimize_kind::kLazy
                    && TranslatedFrame::return_value_offset(translated_frame) == 0
                    && TranslatedFrame::return_value_count(translated_frame) > 0
                {
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(TranslatedFrame::return_value_count(translated_frame), 1);
                    rt::check!(_cmp, V8_Fatal, c"translated_frame->return_value_count() == 1");
                    FrameWriter::PushRawValue(
                        &raw mut frame_writer,
                        FrameDescription::GetRegister((*this).input_, kReturnRegister0.base.code() as u32),
                        c"return value 0\n".as_ptr(),
                    );
                } else {
                    FrameWriter::PushTranslatedValue(
                        &raw mut frame_writer,
                        &raw const value_iterator,
                        c"accumulator".as_ptr(),
                    );
                }
            }
            TranslatedFrame_iterator::op_inc(&raw mut value_iterator); // Move over the accumulator.
        } else {
            // For non-topmost frames, skip the accumulator translation. For those
            // frames, the return value from the callee will become the accumulator.
            TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
        }
        let _cmp = CmpEQImpl_iterator_ref_iterator_ref(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, V8_Fatal, c"translated_frame->end() == value_iterator");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, FrameWriter::top_offset(&raw const frame_writer));
        rt::check!(_cmp, V8_Fatal, c"0u == frame_writer.top_offset()");
        let pc = (Code::instruction_start(dispatch_builtin.op_arrow()) as isize).wrapping_add(
            Heap::deopt_pc_offset_after_adapt_shadow_stack(Isolate::heap(Self::isolate(this))).value() as isize,
        );
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::SignAndCheckPC(
                Self::isolate(this),
                pc as usize,
                FrameDescription::GetTop(FrameWriter::frame(&raw mut frame_writer)) as usize,
            ) as isize;
            FrameDescription::SetPc(output_frame, top_most_pc);
        } else {
            FrameDescription::SetPc(output_frame, pc);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {Runtime_NotifyDeoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::SetRegister(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(builtins, builtin::NotifyDeoptimized);
            FrameDescription::SetContinuation(output_frame, Code::instruction_start(continuation.op_arrow()) as isize);
        }
    }

    pub unsafe fn DoComputeInlinedExtraArguments(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        // Inlined arguments frame can not be the topmost, nor the bottom most frame.
        rt::check!(frame_index < (*this).output_count_.wrapping_sub(1), V8_Fatal, c"frame_index < output_count_ - 1");
        let _cmp = CmpGTImpl_i32_i32(frame_index, 0);
        rt::check!(_cmp, V8_Fatal, c"frame_index > 0");
        rt::check!(
            (*(*this).output_.offset(frame_index as isize)).is_null(),
            V8_Fatal,
            c"(output_[frame_index]) == nullptr"
        );
        // During deoptimization we need push the extra arguments of inlined functions
        // (arguments with index greater than the formal parameter count).
        // For more info, see the design document:
        // https://docs.google.com/document/d/150wGaUREaZI6YWqOQFD5l2mWQXaPbbZjcAIJLOFrzMs

        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let argument_count_without_receiver = TranslatedFrame::height(translated_frame).wrapping_sub(1) as i32;
        let formal_parameter_count_without_receiver =
            TranslatedFrame::formal_parameter_count(translated_frame).wrapping_sub(1);
        let _cmp = CmpGEImpl_i32_i32(formal_parameter_count_without_receiver, 0);
        rt::check!(_cmp, V8_Fatal, c"formal_parameter_count_without_receiver >= 0");
        let extra_argument_count =
            argument_count_without_receiver.wrapping_sub(formal_parameter_count_without_receiver);
        // The number of pushed arguments is the maximum of the actual argument count
        // and the formal parameter count + the receiver.
        let padding = ArgumentPaddingSlots(
            argument_count_without_receiver.max(formal_parameter_count_without_receiver).wrapping_add(1),
        );
        let output_frame_size = extra_argument_count.max(0).wrapping_add(padding).wrapping_mul(kSystemPointerSize);
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file((*this).trace_scope_),
                c"  translating inlined arguments frame => variable_size=%d\n".as_ptr(),
                rt::va!(output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::Create(
            output_frame_size as u32,
            JSParameterCount(argument_count_without_receiver),
            Self::isolate(this),
        );
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::SetTop(output_frame, top_address);
        // This is not a real frame, we take PC and FP values from the parent frame.
        FrameDescription::SetPc(
            output_frame,
            FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize)),
        );
        FrameDescription::SetFp(
            output_frame,
            FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize)),
        );
        *(*this).output_.offset(frame_index as isize) = output_frame;
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        for _ in 0..padding {
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if extra_argument_count > 0 {
            // The receiver and arguments with index below the formal parameter
            // count are in the fake adaptor frame, because they are used to create the
            // arguments object. We should however not push them, since the interpreter
            // frame will do that.
            TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0); // Skip function.
            TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0); // Skip receiver.
            for _ in 0..formal_parameter_count_without_receiver {
                TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
            }
            FrameWriter::PushStackJSArguments(&raw mut frame_writer, &raw mut value_iterator, extra_argument_count);
        }
    }

    pub unsafe fn DoComputeConstructCreateStubFrame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_topmost = (*this).output_count_.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::kLazy case.
        rt::check!(
            !is_topmost || (*this).deopt_kind_ == deoptimize_kind::kLazy,
            V8_Fatal,
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        let parameters_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info = ConstructStubFrameInfo::Precise(parameters_count, is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        let function_iterator = TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
                c"  translating construct create stub => variable_frame_size=%d, frame_size=%d\n".as_ptr(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::Create(output_frame_size, parameters_count, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        *(*this).output_.offset(frame_index as isize) = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::SetTop(output_frame, top_address);
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        for _ in 0..ArgumentPaddingSlots(parameters_count) {
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        // Compute the incoming parameter translation.
        FrameWriter::PushStackJSArguments(&raw mut frame_writer, &raw mut value_iterator, parameters_count);
        // Read caller's PC from the previous frame.
        let caller_pc = FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::PushApprovedCallerPc(&raw mut frame_writer, caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::PushCallerFp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::SetFp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::SetRegister(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        // A marker value is used to mark the frame.
        let marker = StackFrame::TypeToMarker(StackFrame::CONSTRUCT) as isize;
        FrameWriter::PushRawValue(&raw mut frame_writer, marker, c"context (construct stub sentinel)\n".as_ptr());
        FrameWriter::PushTranslatedValue(
            &raw mut frame_writer,
            &TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0),
            c"context".as_ptr(),
        );
        // Number of incoming arguments.
        let argc = parameters_count as u32;
        FrameWriter::PushRawValue(&raw mut frame_writer, argc as isize, c"argc\n".as_ptr());
        // The constructor function was mentioned explicitly in the
        // CONSTRUCT_STUB_FRAME.
        FrameWriter::PushTranslatedValue(
            &raw mut frame_writer,
            &raw const function_iterator,
            c"constructor function\n".as_ptr(),
        );
        // The deopt info contains the implicit receiver or the new target at the
        // position of the receiver. Copy it to the top of stack, with the hole value
        // as padding to maintain alignment.
        FrameWriter::PushRawObject(
            &raw mut frame_writer,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
            c"padding\n".as_ptr(),
        );
        FrameWriter::PushTranslatedValue(&raw mut frame_writer, &raw const receiver_iterator, c"new target\n".as_ptr());
        if is_topmost {
            for _ in 0..ArgumentPaddingSlots(1) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = kReturnRegister0;
            let result = FrameDescription::GetRegister((*this).input_, result_reg.base.code() as u32);
            FrameWriter::PushRawValue(&raw mut frame_writer, result, c"subcall result\n".as_ptr());
        }
        let _cmp = CmpEQImpl_iterator_ref_iterator_ref(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, V8_Fatal, c"translated_frame->end() == value_iterator");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, FrameWriter::top_offset(&raw const frame_writer));
        rt::check!(_cmp, V8_Fatal, c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub = Builtins::code(Isolate::builtins((*this).isolate_), builtin::JSConstructStubGeneric);
        let start = Code::instruction_start(construct_stub.op_arrow());
        let pc_offset = Heap::construct_stub_create_deopt_pc_offset(Isolate::heap((*this).isolate_)).value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            FrameDescription::SetPc(
                output_frame,
                PointerAuthentication::SignAndCheckPC(
                    Self::isolate(this),
                    pc_value as usize,
                    FrameDescription::GetTop(FrameWriter::frame(&raw mut frame_writer)) as usize,
                ) as isize,
            );
        } else {
            FrameDescription::SetPc(output_frame, pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {Runtime_NotifyDeoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::SetRegister(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(Isolate::builtins((*this).isolate_), builtin::NotifyDeoptimized);
            FrameDescription::SetContinuation(output_frame, Code::instruction_start(continuation.op_arrow()) as isize);
        }
    }

    pub unsafe fn DoComputeConstructInvokeStubFrame(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
    ) {
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let is_topmost = (*this).output_count_.wrapping_sub(1) == frame_index;
        // The construct frame could become topmost only if we inlined a constructor
        // call which does a tail call (otherwise the tail callee's frame would be
        // the topmost one). So it could only be the DeoptimizeKind::kLazy case.
        rt::check!(
            !is_topmost || (*this).deopt_kind_ == deoptimize_kind::kLazy,
            V8_Fatal,
            c"!is_topmost || deopt_kind_ == DeoptimizeKind::kLazy"
        );
        let frame_info = FastConstructStubFrameInfo::Precise(is_topmost);
        let output_frame_size = frame_info.frame_size_in_bytes();
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(Self::trace_scope(this)),
                c"  translating construct invoke stub => variable_frame_size=%d, frame_size=%d\n".as_ptr(),
                rt::va!(frame_info.frame_size_in_bytes_without_fixed(), output_frame_size),
            );
        }
        // Allocate and store the output frame description.
        let output_frame = FrameDescription::Create(output_frame_size, 0, Self::isolate(this));
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        *(*this).output_.offset(frame_index as isize) = output_frame;
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address = FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
            .wrapping_sub(output_frame_size as isize);
        FrameDescription::SetTop(output_frame, top_address);
        // The allocated receiver of a construct stub frame is passed as the
        // receiver parameter through the translation. It might be encoding
        // a captured object, so we need save it for later.
        let receiver_iterator = value_iterator;
        TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
        // Read caller's PC from the previous frame.
        let caller_pc = FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::PushApprovedCallerPc(&raw mut frame_writer, caller_pc);
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp = FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize));
        FrameWriter::PushCallerFp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::SetFp(output_frame, fp_value);
        if is_topmost {
            let fp_reg = JavaScriptFrame::fp_register();
            FrameDescription::SetRegister(output_frame, fp_reg.base.code() as u32, fp_value);
        }
        let marker = StackFrame::TypeToMarker(StackFrame::FAST_CONSTRUCT) as isize;
        FrameWriter::PushRawValue(&raw mut frame_writer, marker, c"fast construct stub sentinel\n".as_ptr());
        FrameWriter::PushTranslatedValue(
            &raw mut frame_writer,
            &TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0),
            c"context".as_ptr(),
        );
        FrameWriter::PushTranslatedValue(
            &raw mut frame_writer,
            &raw const receiver_iterator,
            c"implicit receiver".as_ptr(),
        );
        // The FastConstructFrame needs to be aligned in some architectures.
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        for _ in 0..ArgumentPaddingSlots(1) {
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if is_topmost {
            for _ in 0..ArgumentPaddingSlots(1) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                    c"padding\n".as_ptr(),
                );
            }
            // Ensure the result is restored back when we return to the stub.
            let result_reg = kReturnRegister0;
            let result = FrameDescription::GetRegister((*this).input_, result_reg.base.code() as u32);
            FrameWriter::PushRawValue(&raw mut frame_writer, result, c"subcall result\n".as_ptr());
        }
        let _cmp = CmpEQImpl_iterator_ref_iterator_ref(TranslatedFrame::end(translated_frame), value_iterator);
        rt::check!(_cmp, V8_Fatal, c"translated_frame->end() == value_iterator");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, FrameWriter::top_offset(&raw const frame_writer));
        rt::check!(_cmp, V8_Fatal, c"0u == frame_writer.top_offset()");
        // Compute this frame's PC.
        let construct_stub =
            Builtins::code(Isolate::builtins((*this).isolate_), builtin::InterpreterPushArgsThenFastConstructFunction);
        let start = Code::instruction_start(construct_stub.op_arrow());
        let pc_offset = Heap::construct_stub_invoke_deopt_pc_offset(Isolate::heap((*this).isolate_)).value();
        let pc_value = start.wrapping_add(pc_offset as usize) as isize;
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            FrameDescription::SetPc(
                output_frame,
                PointerAuthentication::SignAndCheckPC(
                    Self::isolate(this),
                    pc_value as usize,
                    FrameDescription::GetTop(FrameWriter::frame(&raw mut frame_writer)) as usize,
                ) as isize,
            );
        } else {
            FrameDescription::SetPc(output_frame, pc_value);
        }
        // Update constant pool.
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {Runtime_NotifyDeoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::SetRegister(output_frame, context_reg.base.code() as u32, context_value);
            // Set the continuation for the topmost frame.
            let continuation = Builtins::code(Isolate::builtins((*this).isolate_), builtin::NotifyDeoptimized);
            FrameDescription::SetContinuation(output_frame, Code::instruction_start(continuation.op_arrow()) as isize);
        }
    }
}

pub unsafe fn BuiltinContinuationModeIsJavaScript(mode: BuiltinContinuationMode) -> bool {
    match mode {
        builtin_continuation_mode::STUB => return false,
        builtin_continuation_mode::JAVASCRIPT
        | builtin_continuation_mode::JAVASCRIPT_WITH_CATCH
        | builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION => return true,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn BuiltinContinuationModeToFrameType(mode: BuiltinContinuationMode) -> StackFrame_Type {
    match mode {
        builtin_continuation_mode::STUB => return StackFrame::BUILTIN_CONTINUATION,
        builtin_continuation_mode::JAVASCRIPT => return StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION,
        builtin_continuation_mode::JAVASCRIPT_WITH_CATCH => {
            return StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH;
        }
        builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION => {
            return StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Deoptimizer {
    pub unsafe fn TrampolineForBuiltinContinuation(mode: BuiltinContinuationMode, must_handle_result: bool) -> Builtin {
        match mode {
            builtin_continuation_mode::STUB => {
                return if must_handle_result {
                    builtin::ContinueToCodeStubBuiltinWithResult
                } else {
                    builtin::ContinueToCodeStubBuiltin
                };
            }
            builtin_continuation_mode::JAVASCRIPT
            | builtin_continuation_mode::JAVASCRIPT_WITH_CATCH
            | builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION => {
                return if must_handle_result {
                    builtin::ContinueToJavaScriptBuiltinWithResult
                } else {
                    builtin::ContinueToJavaScriptBuiltin
                };
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TranslatedValueForWasmReturnKind(
        this: *mut Self,
        mut wasm_call_return_kind: __Cr_optional_15d95<u8>,
    ) -> TranslatedValue {
        if wasm_call_return_kind.__Cr_to_bool_const_b2e93() {
            match *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut wasm_call_return_kind) {
                kI32 => {
                    return TranslatedValue::NewInt32(
                        &raw mut (*this).translated_state_,
                        FrameDescription::GetRegister((*this).input_, kReturnRegister0.base.code() as u32) as i32,
                    );
                }
                kI64 => {
                    return TranslatedValue::NewInt64ToBigInt(
                        &raw mut (*this).translated_state_,
                        FrameDescription::GetRegister((*this).input_, kReturnRegister0.base.code() as u32),
                    );
                }
                kF32 => {
                    return TranslatedValue::NewFloat(
                        &raw mut (*this).translated_state_,
                        FrameDescription::GetFloatRegister(
                            (*this).input_,
                            (*kFpReturnRegisters.p())[0].base.code() as u32,
                        ),
                    );
                }
                kF64 => {
                    return TranslatedValue::NewDouble(
                        &raw mut (*this).translated_state_,
                        FrameDescription::GetDoubleRegister(
                            (*this).input_,
                            (*kFpReturnRegisters.p())[0].base.code() as u32,
                        ),
                    );
                }
                kRefNull | kRef => {
                    return TranslatedValue::NewTagged(
                        &raw mut (*this).translated_state_,
                        Tagged_Object::new_usize(FrameDescription::GetRegister(
                            (*this).input_,
                            kReturnRegister0.base.code() as u32,
                        ) as usize),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        TranslatedValue::NewTagged(
            &raw mut (*this).translated_state_,
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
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
    ///    | arg padding (arch dept) |<- at most 1*kSystemPointerSize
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
    ///
    pub unsafe fn DoComputeBuiltinContinuation(
        this: *mut Self,
        translated_frame: *mut TranslatedFrame,
        frame_index: i32,
        mode: BuiltinContinuationMode,
    ) {
        let result_iterator = TranslatedFrame::end(translated_frame);
        let is_js_to_wasm_builtin_continuation =
            TranslatedFrame::kind(translated_frame) == TranslatedFrame::kJSToWasmBuiltinContinuation;
        if is_js_to_wasm_builtin_continuation {
            // For JSToWasmBuiltinContinuations, add a TranslatedValue with the result
            // of the Wasm call, extracted from the input FrameDescription.
            // This TranslatedValue will be written in the output frame in place of the
            // hole and we'll use ContinueToCodeStubBuiltin in place of
            // ContinueToCodeStubBuiltinWithResult.
            let result =
                Self::TranslatedValueForWasmReturnKind(this, TranslatedFrame::wasm_call_return_kind(translated_frame));
            TranslatedFrame::Add(translated_frame, &raw const result);
        }
        let mut value_iterator = TranslatedFrame::begin(translated_frame);
        let bytecode_offset = TranslatedFrame::bytecode_offset(translated_frame);
        let builtin = Builtins::GetBuiltinFromBytecodeOffset(bytecode_offset);
        let continuation_descriptor = Builtins::CallInterfaceDescriptorFor(builtin);
        let config = RegisterConfiguration::Default_();
        let is_bottommost = 0 == frame_index;
        let is_topmost = (*this).output_count_.wrapping_sub(1) == frame_index;
        let parameters_count = TranslatedFrame::height(translated_frame) as i32;
        let frame_info = BuiltinContinuationFrameInfo::Precise(
            parameters_count,
            &raw const continuation_descriptor,
            config,
            is_topmost,
            (*this).deopt_kind_,
            mode,
        );
        let output_frame_size = BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const frame_info);
        let output_frame_size_above_fp =
            BuiltinContinuationFrameInfo::frame_size_in_bytes_above_fp(&raw const frame_info);
        // Validate types of parameters. They must all be tagged except for argc and
        // the dispatch handle for JS builtins.
        let mut has_argc = false;
        let register_parameter_count = continuation_descriptor.GetRegisterParameterCount();
        for i in 0..register_parameter_count {
            let type_ = continuation_descriptor.GetParameterType(i);
            let code = continuation_descriptor.GetRegisterParameter(i).base.code() as i32;
            // Only tagged and int32 arguments are supported, and int32 only for the
            // arguments count and dispatch handle on JavaScript builtins.
            if type_.op_eq(MachineType::Int32()) {
                rt::check!(code == kJavaScriptCallArgCountRegister.base.code() as i32 || code == kJavaScriptCallDispatchHandleRegister.base.code() as i32, V8_Fatal, c"code == kJavaScriptCallArgCountRegister.code() || code == kJavaScriptCallDispatchHandleRegister.code()");
                has_argc = true;
            } else {
                // Any other argument must be a tagged value.
                rt::check!(IsAnyTagged(type_.representation()), V8_Fatal, c"IsAnyTagged(type.representation())");
            }
        }
        let _cmp = CmpEQImpl_bool_bool(BuiltinContinuationModeIsJavaScript(mode), has_argc);
        rt::check!(_cmp, V8_Fatal, c"BuiltinContinuationModeIsJavaScript(mode) == has_argc");
        if Self::verbose_tracing_enabled(this) {
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(Self::trace_scope(this)), c"  translating BuiltinContinuation to %s, => register_param_count=%d, stack_param_count=%d, frame_size=%d\n".as_ptr(), rt::va!(Builtins::name(builtin), register_parameter_count, BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info), output_frame_size));
        }
        let output_frame = FrameDescription::Create(
            output_frame_size,
            BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info) as i32,
            Self::isolate(this),
        );
        *(*this).output_.offset(frame_index as isize) = output_frame;
        let mut frame_writer = FrameWriter::new(this, output_frame, Self::verbose_trace_scope(this));
        // The top address of the frame is computed from the previous frame's top and
        // this frame's size.
        let top_address: isize = if is_bottommost {
            (*this).caller_frame_top_.wrapping_sub(output_frame_size as isize)
        } else {
            FrameDescription::GetTop(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
                .wrapping_sub(output_frame_size as isize)
        };
        FrameDescription::SetTop(output_frame, top_address);
        // Get the possible JSFunction for the case that this is a
        // JavaScriptBuiltinContinuationFrame, which needs the JSFunction pointer
        // like a normal JavaScriptFrame.
        let maybe_function = TranslatedValue::GetRawValue(TranslatedFrame_iterator::op_arrow(&raw mut value_iterator))
            .base
            .ptr() as isize;
        TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let padding =
            ArgumentPaddingSlots(BuiltinContinuationFrameInfo::stack_parameter_count(&raw const frame_info) as i32);
        for _ in 0..padding {
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        let mut register_values = vector_iterator::new();
        let _register_values = rt::guard(&raw mut register_values);
        let total_registers = RegisterConfiguration::num_general_registers(config);
        vector_iterator::resize_T(&raw mut register_values, total_registers as usize, &raw const value_iterator);
        if mode == builtin_continuation_mode::STUB {
            // Parameters into the stubs are stored with the register parameters first,
            // and stack parameters second, to match how builtin call descriptors are
            // defined.
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.GetRegisterParameter(i).base.code() as i32;
                TranslatedFrame_iterator::op_assign(
                    vector_iterator::op_index(&raw mut register_values, code as usize),
                    &raw const value_iterator,
                );
                i = i.wrapping_add(1);
                TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
            }
            let mut i: u32 = 0;
            while i < BuiltinContinuationFrameInfo::translated_stack_parameter_count(&raw const frame_info) {
                FrameWriter::PushTranslatedValue(
                    &raw mut frame_writer,
                    &raw const value_iterator,
                    c"stack parameter".as_ptr(),
                );
                i = i.wrapping_add(1);
                TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
            }
            if BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info) {
                if is_js_to_wasm_builtin_continuation {
                    FrameWriter::PushTranslatedValue(
                        &raw mut frame_writer,
                        &raw const result_iterator,
                        c"return result on lazy deopt\n".as_ptr(),
                    );
                } else {
                    FrameWriter::PushRawObject(
                        &raw mut frame_writer,
                        Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                        c"placeholder for return result on lazy deopt\n".as_ptr(),
                    );
                }
            }
        } else {
            // JavaScript builtin.
            if BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                    c"placeholder for return result on lazy deopt\n".as_ptr(),
                );
            }
            match mode {
                builtin_continuation_mode::STUB => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                builtin_continuation_mode::JAVASCRIPT => {}
                builtin_continuation_mode::JAVASCRIPT_WITH_CATCH => {
                    FrameWriter::PushRawObject(
                        &raw mut frame_writer,
                        Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                        c"placeholder for exception on lazy deopt\n".as_ptr(),
                    );
                }
                builtin_continuation_mode::JAVASCRIPT_HANDLE_EXCEPTION => {
                    let accumulator_value = FrameDescription::GetRegister(
                        (*this).input_,
                        kInterpreterAccumulatorRegister.base.code() as u32,
                    );
                    FrameWriter::PushRawObject(
                        &raw mut frame_writer,
                        Tagged_Object::new_usize(accumulator_value as usize),
                        c"exception (from accumulator)\n".as_ptr(),
                    );
                }
                _ => {}
            }
            FrameWriter::PushStackJSArguments(
                &raw mut frame_writer,
                &raw mut value_iterator,
                BuiltinContinuationFrameInfo::translated_stack_parameter_count(&raw const frame_info) as i32,
            );
            // Parameters into JS builtins are stored with the stack parameters first,
            // and the JS trampoline register parameters second, so that the first
            // parameter is always the receiver (for frame iteration).
            let mut i: i32 = 0;
            while i < register_parameter_count {
                let code = continuation_descriptor.GetRegisterParameter(i).base.code() as i32;
                TranslatedFrame_iterator::op_assign(
                    vector_iterator::op_index(&raw mut register_values, code as usize),
                    &raw const value_iterator,
                );
                i = i.wrapping_add(1);
                TranslatedFrame_iterator::op_inc(&raw mut value_iterator);
            }
        }
        // The context register is always implicit in the CallInterfaceDescriptor but
        // its register must be explicitly set when continuing to the builtin. Make
        // sure that it's harvested from the translation and copied into the register
        // set (it was automatically added at the end of the FrameState by the
        // instruction selector).
        let context = TranslatedValue::GetRawValue(TranslatedFrame_iterator::op_arrow(&raw mut value_iterator));
        let value = context.base.ptr() as isize;
        let context_register_value = TranslatedFrame_iterator::op_post_inc(&raw mut value_iterator, 0);
        TranslatedFrame_iterator::op_assign(
            vector_iterator::op_index(&raw mut register_values, kContextRegister.base.code() as usize),
            &raw const context_register_value,
        );
        FrameDescription::SetRegister(output_frame, kContextRegister.base.code() as u32, value);
        // Set caller's PC (JSFunction continuation).
        if is_bottommost {
            FrameWriter::PushBottommostCallerPc(&raw mut frame_writer, (*this).caller_pc_);
        } else {
            FrameWriter::PushApprovedCallerPc(
                &raw mut frame_writer,
                FrameDescription::GetPc(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize)),
            );
        }
        // Read caller's FP from the previous frame, and set this frame's FP.
        let caller_fp: isize = if is_bottommost {
            (*this).caller_fp_
        } else {
            FrameDescription::GetFp(*(*this).output_.offset(frame_index.wrapping_sub(1) as isize))
        };
        FrameWriter::PushCallerFp(&raw mut frame_writer, caller_fp);
        let fp_value = top_address.wrapping_add(FrameWriter::top_offset(&raw const frame_writer) as isize);
        FrameDescription::SetFp(output_frame, fp_value);
        // A marker value is used in place of the context.
        let marker = StackFrame::TypeToMarker(BuiltinContinuationModeToFrameType(mode)) as isize;
        FrameWriter::PushRawValue(&raw mut frame_writer, marker, c"context (builtin continuation sentinel)\n".as_ptr());
        if BuiltinContinuationModeIsJavaScript(mode) {
            FrameWriter::PushRawValue(&raw mut frame_writer, maybe_function, c"JSFunction\n".as_ptr());
        } else {
            FrameWriter::PushRawValue(&raw mut frame_writer, 0, c"unused\n".as_ptr());
        }
        // The delta from the SP to the FP; used to reconstruct SP in
        // Isolate::UnwindAndFindHandler.
        FrameWriter::PushRawObject(
            &raw mut frame_writer,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(output_frame_size_above_fp as i32).base),
            c"frame height at deoptimization\n".as_ptr(),
        );
        // The context even if this is a stub continuation frame. We can't use the
        // usual context slot, because we must store the frame marker there.
        FrameWriter::PushTranslatedValue(
            &raw mut frame_writer,
            &raw const context_register_value,
            c"builtin JavaScript context\n".as_ptr(),
        );
        // The builtin to continue to.
        FrameWriter::PushRawObject(
            &raw mut frame_writer,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(builtin).base),
            c"builtin index\n".as_ptr(),
        );
        let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(config);
        for i in 0..allocatable_register_count {
            let code = RegisterConfiguration::GetAllocatableGeneralCode(config, i);
            rt::local!(str_, __Cr_array_b7f31<i8, 128>);
            if Self::verbose_tracing_enabled(this) {
                if BuiltinContinuationModeIsJavaScript(mode)
                    && code == kJavaScriptCallArgCountRegister.base.code() as i32
                {
                    SNPrintF(
                        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<128>(str_),
                        c"tagged argument count %s (will be untagged by continuation)\n".as_ptr(),
                        rt::va!(RegisterName(RegisterBase::<Register>::internal_from_code_i8_468cf(code as i8))),
                    );
                } else {
                    SNPrintF(
                        <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<128>(str_),
                        c"builtin register argument %s\n".as_ptr(),
                        rt::va!(RegisterName(RegisterBase::<Register>::internal_from_code_i8_468cf(code as i8))),
                    );
                }
            }
            FrameWriter::PushTranslatedValue(
                &raw mut frame_writer,
                vector_iterator::op_index(&raw mut register_values, code as usize),
                if Self::verbose_tracing_enabled(this) {
                    __Cr_array_b7f31::<i8, 128>::data(str_)
                } else {
                    rt::EMPTY.as_ptr()
                },
            );
        }
        // Some architectures must pad the stack frame with extra stack slots
        // to ensure the stack frame is aligned.
        let padding_slot_count = BuiltinContinuationFrameConstants::PaddingSlotCount(allocatable_register_count);
        for _ in 0..padding_slot_count {
            FrameWriter::PushRawObject(
                &raw mut frame_writer,
                Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
                c"padding\n".as_ptr(),
            );
        }
        if is_topmost {
            for _ in 0..ArgumentPaddingSlots(1) {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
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
                let result_reg = kReturnRegister0;
                FrameWriter::PushRawValue(
                    &raw mut frame_writer,
                    FrameDescription::GetRegister((*this).input_, result_reg.base.code() as u32),
                    c"callback result\n".as_ptr(),
                );
            } else {
                FrameWriter::PushRawObject(
                    &raw mut frame_writer,
                    Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
                    c"callback result\n".as_ptr(),
                );
            }
        }
        let _cmp = CmpEQImpl_iterator_ref_iterator_ref(result_iterator, value_iterator);
        rt::check!(_cmp, V8_Fatal, c"result_iterator == value_iterator");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, FrameWriter::top_offset(&raw const frame_writer));
        rt::check!(_cmp, V8_Fatal, c"0u == frame_writer.top_offset()");
        // Clear the context register. The context might be a de-materialized object
        // and will be materialized by {Runtime_NotifyDeoptimized}. For additional
        // safety we use Tagged<Smi>(0) instead of the potential {arguments_marker}
        // here.
        if is_topmost {
            let context_value = Smi::zero().base.ptr() as isize;
            let context_reg = JavaScriptFrame::context_register();
            FrameDescription::SetRegister(output_frame, context_reg.base.code() as u32, context_value);
        }
        // Ensure the frame pointer register points to the callee's frame. The builtin
        // will build its own frame once we continue to it.
        let fp_reg = JavaScriptFrame::fp_register();
        FrameDescription::SetRegister(output_frame, fp_reg.base.code() as u32, fp_value);
        // For JSToWasmBuiltinContinuations use ContinueToCodeStubBuiltin, and not
        // ContinueToCodeStubBuiltinWithResult because we don't want to overwrite the
        // return value that we have already set.
        let continue_to_builtin = Builtins::code(
            Isolate::builtins(Self::isolate(this)),
            Self::TrampolineForBuiltinContinuation(
                mode,
                BuiltinContinuationFrameInfo::frame_has_result_stack_slot(&raw const frame_info)
                    && !is_js_to_wasm_builtin_continuation,
            ),
        );
        let pc = (Code::instruction_start(continue_to_builtin.op_arrow()) as isize).wrapping_add(
            Heap::deopt_pc_offset_after_adapt_shadow_stack(Isolate::heap(Self::isolate(this))).value() as isize,
        );
        if is_topmost {
            // Only the pc of the topmost frame needs to be signed since it is
            // authenticated at the end of the DeoptimizationEntry builtin.
            let top_most_pc = PointerAuthentication::SignAndCheckPC(
                Self::isolate(this),
                pc as usize,
                FrameDescription::GetTop(FrameWriter::frame(&raw mut frame_writer)) as usize,
            ) as isize;
            FrameDescription::SetPc(output_frame, top_most_pc);
        } else {
            FrameDescription::SetPc(output_frame, pc);
        }
        let continuation = Builtins::code(Isolate::builtins(Self::isolate(this)), builtin::NotifyDeoptimized);
        FrameDescription::SetContinuation(output_frame, Code::instruction_start(continuation.op_arrow()) as isize);
    }

    pub unsafe fn MaterializeHeapObjects(this: *mut Self) {
        TranslatedState::Prepare(&raw mut (*this).translated_state_, (*this).stack_fp_ as usize);
        if (*v8_flags.p()).deopt_every_n_times.to_i32() > 0 {
            // Doing a GC here will find problems with the deoptimized frames.
            Heap::CollectAllGarbage(
                Isolate::heap((*this).isolate_),
                <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            );
        }
        for materialization in rt::each(
            vector_ValueToMaterialize::begin(&raw mut (*this).values_to_materialize_).__i_,
            vector_ValueToMaterialize::end(&raw mut (*this).values_to_materialize_).__i_,
        ) {
            let value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
                TranslatedFrame_iterator::op_arrow(&raw mut (*materialization).value_),
            ));
            rt::check!(IsHeapObject(value.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsHeapObject(*value)");
            if Self::verbose_tracing_enabled(this) {
                PrintF__IO_FILE_ptr(
                    CodeTracer_Scope::file(Self::trace_scope(this)),
                    c"Materialization [0x%012lx] <- 0x%012lx ;  ".as_ptr(),
                    rt::va!(
                        (*materialization).output_slot_address_ as isize,
                        value.internal_op_deref_const_1a7e3().base.ptr()
                    ),
                );
                ShortPrint__IO_FILE_ptr(
                    value.internal_op_deref_const_1a7e3(),
                    CodeTracer_Scope::file(Self::trace_scope(this)),
                );
                PrintF__IO_FILE_ptr(CodeTracer_Scope::file(Self::trace_scope(this)), c"\n".as_ptr(), rt::va!());
            }
            *((*materialization).output_slot_address_ as *mut usize) = value.internal_op_deref_const_1a7e3().base.ptr();
        }
        for fbv_materialization in rt::each(
            vector_ValueToMaterialize::begin(&raw mut (*this).feedback_vector_to_materialize_).__i_,
            vector_ValueToMaterialize::end(&raw mut (*this).feedback_vector_to_materialize_).__i_,
        ) {
            let closure = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
                TranslatedFrame_iterator::op_arrow(&raw mut (*fbv_materialization).value_),
            ));
            let feedback_vector = Tagged_Object::new_TaggedImpl_1_usize(
                FeedbackCell::value(
                    JSFunction::raw_feedback_cell(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                            closure.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .op_arrow(),
                )
                .base
                .base,
            );
            rt::check!(IsFeedbackVector(feedback_vector), V8_Fatal, c"IsFeedbackVector(feedback_vector)");
            *((*fbv_materialization).output_slot_address_ as *mut usize) = feedback_vector.base.ptr();
        }
        TranslatedState::VerifyMaterializedObjects(&raw mut (*this).translated_state_);
        MaterializedObjectStore::Remove(
            Isolate::materialized_object_store((*this).isolate_),
            (*this).stack_fp_ as usize,
        );
    }

    pub unsafe fn ProcessDeoptReason(this: *mut Self, reason: DeoptimizeReason, optimized_code: DirectHandle<Code>) {
        let feedback_updated = TranslatedState::DoUpdateFeedback(&raw mut (*this).translated_state_, reason);
        if Self::verbose_tracing_enabled(this) && feedback_updated {
            let file = CodeTracer_Scope::file(Self::trace_scope(this));
            PrintF__IO_FILE_ptr(file, c"Feedback updated from deoptimization at ".as_ptr(), rt::va!());
            rt::local!(outstr, OFStream);
            OFStream::ctor(outstr, file);
            let _outstr = rt::guard(outstr);
            SourcePosition::Print(
                &Self::GetDeoptInfo(this).position,
                outstr as *mut ostream,
                optimized_code.internal_op_deref_const_6bcd5(),
            );
            PrintF__IO_FILE_ptr(
                file,
                c", %s\n".as_ptr(),
                rt::va!(DeoptimizeReasonToString(Self::GetDeoptInfo(this).deopt_reason)),
            );
        }
    }

    pub unsafe fn QueueValueForMaterialization(
        this: *mut Self,
        output_address: usize,
        obj: Tagged_Object,
        iterator: *const TranslatedFrame_iterator,
    ) {
        if obj.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).arguments_marker().base.base.base) {
            vector_ValueToMaterialize::__Cr_push_back_T_6da8b(
                &raw mut (*this).values_to_materialize_,
                &mut Deoptimizer_ValueToMaterialize { output_slot_address_: output_address, value_: *iterator },
            );
        }
    }

    pub unsafe fn QueueFeedbackVectorForMaterialization(
        this: *mut Self,
        output_address: usize,
        iterator: *const TranslatedFrame_iterator,
    ) {
        vector_ValueToMaterialize::__Cr_push_back_T_6da8b(
            &raw mut (*this).feedback_vector_to_materialize_,
            &mut Deoptimizer_ValueToMaterialize { output_slot_address_: output_address, value_: *iterator },
        );
    }

    pub unsafe fn ComputeInputFrameAboveFpFixedSize(this: *const Self) -> u32 {
        let mut fixed_size = CommonFrameConstants::kFixedFrameSizeAboveFp as u32;
        fixed_size = fixed_size.wrapping_add(Self::ComputeIncomingArgumentSize((*this).compiled_code_));
        fixed_size
    }
}

/// Get the actual deopt call PC from the return address of the deopt, which
/// points to immediately after the deopt call).
///
/// See also the Deoptimizer constructor.
pub unsafe fn GetDeoptCallPCFromReturnPC(return_pc: usize, code: internal_Tagged_c3d49<Code>) -> usize {
    let deopt_data = Code::deoptimization_data(code.op_arrow());
    let deopt_start = Code::instruction_start(code.op_arrow())
        .wrapping_add(DeoptimizationData::DeoptExitStart(deopt_data.op_arrow()).value() as usize);
    let eager_deopt_count = DeoptimizationData::EagerDeoptCount(deopt_data.op_arrow()).value();
    let lazy_deopt_start =
        deopt_start.wrapping_add(eager_deopt_count.wrapping_mul(*Deoptimizer_kEagerDeoptExitSize.p()) as usize);
    // The deoptimization exits are sorted so that lazy deopt exits appear
    // after eager deopts.
    const {
        assert!(
            deoptimize_kind::kLazy as i32 == kLastDeoptimizeKind as i32,
            "lazy deopts are expected to be emitted last"
        )
    };
    if return_pc <= lazy_deopt_start {
        return_pc.wrapping_sub(*Deoptimizer_kEagerDeoptExitSize.p() as usize)
    } else {
        return_pc.wrapping_sub(*Deoptimizer_kLazyDeoptExitSize.p() as usize)
    }
}

impl Deoptimizer {
    pub unsafe fn ComputeInputFrameSize(this: *const Self) -> u32 {
        // The fp-to-sp delta already takes the context, constant pool pointer and the
        // function into account so we have to avoid double counting them.
        let fixed_size_above_fp = Self::ComputeInputFrameAboveFpFixedSize(this);
        let result = fixed_size_above_fp.wrapping_add((*this).fp_to_sp_delta_ as u32);
        let stack_slots = Code::stack_slots((*this).compiled_code_.op_arrow());
        if Code::is_maglevved((*this).compiled_code_.op_arrow()) && !(*this).deoptimizing_throw_ {
            // Maglev code can deopt in deferred code which has spilled registers across
            // the call. These will be included in the fp_to_sp_delta, but the expected
            // frame size won't include them, so we need to check for less-equal rather
            // than equal. For deoptimizing throws, these will have already been trimmed
            // off.
            let _cmp = CmpLEImpl_u32_u32(
                fixed_size_above_fp
                    .wrapping_add(stack_slots.wrapping_mul(kSystemPointerSize as u32))
                    .wrapping_sub(CommonFrameConstants::kFixedFrameSizeAboveFp as u32),
                result,
            );
            rt::check!(_cmp, V8_Fatal, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
            // With slow asserts we can check this exactly, by looking up the safepoint.
            if FlagValues::enable_slow_asserts.to_bool() {
                let deopt_call_pc = GetDeoptCallPCFromReturnPC((*this).from_, (*this).compiled_code_);
                rt::local!(table, MaglevSafepointTable);
                MaglevSafepointTable::ctor_Isolate_ptr_usize_Tagged_Code(
                    table,
                    (*this).isolate_,
                    deopt_call_pc,
                    (*this).compiled_code_,
                );
                let safepoint = MaglevSafepointTable::FindEntry(table, deopt_call_pc);
                let extra_spills = MaglevSafepointEntry::num_extra_spill_slots(&raw const safepoint) as u32;
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                    fixed_size_above_fp
                        .wrapping_add(stack_slots.wrapping_mul(kSystemPointerSize as u32))
                        .wrapping_sub(CommonFrameConstants::kFixedFrameSizeAboveFp as u32)
                        .wrapping_add(extra_spills.wrapping_mul(kSystemPointerSize as u32)),
                    result,
                );
                rt::check!(_cmp, V8_Fatal, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp + extra_spills * kSystemPointerSize == result");
            }
        } else {
            // TurboFan code can be deopted right after fast API calls, when parameters
            // may still be on the stack.
            // TODO(422364570): Find a way to get the exact stack size here, and then
            // use the `CHECK_EQ` here instead of `CHECK_LE`, similar to what Maglev
            // does.
            let _cmp = CmpLEImpl_u32_u32(
                fixed_size_above_fp
                    .wrapping_add(stack_slots.wrapping_mul(kSystemPointerSize as u32))
                    .wrapping_sub(CommonFrameConstants::kFixedFrameSizeAboveFp as u32),
                result,
            );
            rt::check!(_cmp, V8_Fatal, c"fixed_size_above_fp + (stack_slots * kSystemPointerSize) - CommonFrameConstants::kFixedFrameSizeAboveFp <= result");
        }
        result
    }

    pub unsafe fn ComputeIncomingArgumentSize(code: internal_Tagged_c3d49<Code>) -> u32 {
        let parameter_slots = Code::parameter_count(code.op_arrow()) as i32;
        parameter_slots.wrapping_mul(kSystemPointerSize) as u32
    }

    pub unsafe fn ComputeDeoptInfo(code: internal_Tagged_c3d49<Code>, pc: usize) -> Deoptimizer_DeoptInfo {
        rt::check!(
            Code::instruction_start(code.op_arrow()) <= pc && pc <= Code::instruction_end(code.op_arrow()),
            V8_Fatal,
            c"code->instruction_start() <= pc && pc <= code->instruction_end()"
        );
        let mut position = SourcePosition::Unknown();
        let mut reason = deoptimize_reason::kUnknown;
        let mut deopt_id = kNoDeoptimizationId;
        let mask = RelocInfo::ModeMask(RelocInfo::DEOPT_REASON)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_ID)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_SCRIPT_OFFSET)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_INLINING_ID)
            | RelocInfo::ModeMask(RelocInfo::DEOPT_NODE_ID);
        rt::local!(it, RelocIterator);
        RelocIterator::ctor_Tagged_Code(it, code, mask);
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>)
            && RelocInfo::pc(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>)) < pc
        {
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
        }
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>)
            && RelocInfo::pc(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>)) == pc
        {
            let info = RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>);
            if RelocInfo::rmode(info) == RelocInfo::DEOPT_SCRIPT_OFFSET {
                let script_offset = RelocInfo::data(info) as i32;
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
                let inlining_id =
                    RelocInfo::data(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>))
                        as i32;
                position = SourcePosition::new(script_offset, inlining_id);
            } else if RelocInfo::rmode(info) == RelocInfo::DEOPT_ID {
                deopt_id = RelocInfo::data(info) as i32;
            } else if RelocInfo::rmode(info) == RelocInfo::DEOPT_REASON {
                reason = RelocInfo::data(info) as DeoptimizeReason;
            }
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
        }
        {
            let mut v_1 = rt::room!(Deoptimizer_DeoptInfo);
            v_1.position = position;
            v_1.deopt_id = deopt_id;
            v_1.deopt_reason = reason;
            v_1
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer {
    pub isolate_: *mut Isolate,
    pub function_: internal_Tagged_c3d49<JSFunction>,
    pub compiled_code_: internal_Tagged_c3d49<Code>,
    pub compiled_optimized_wasm_code_: *mut WasmCode,
    pub deopt_exit_index_: u32,
    pub bytecode_offset_in_outermost_frame_: BytecodeOffset,
    pub deopt_kind_: DeoptimizeKind,
    pub from_: usize,
    pub fp_to_sp_delta_: i32,
    pub deoptimizing_throw_: bool,
    pub catch_handler_data_: i32,
    pub catch_handler_pc_offset_: i32,
    pub restart_frame_index_: i32,
    /// Input frame description.
    pub input_: *mut FrameDescription,
    /// Number of output frames.
    pub output_count_: i32,
    /// Array of output frame descriptions.
    pub output_: *mut *mut FrameDescription,
    /// Caller frame details computed from input frame.
    pub caller_frame_top_: isize,
    pub caller_fp_: isize,
    pub caller_pc_: isize,
    pub caller_constant_pool_: isize,
    /// The argument count of the bottom most frame.
    pub actual_argument_count_: i32,
    /// Key for lookup of previously materialized objects.
    pub stack_fp_: isize,
    pub deopt_info_: Deoptimizer_DeoptInfo,
    pub code_validity_: Deoptimizer_CodeValidity,
    pub translated_state_: TranslatedState,
    pub values_to_materialize_: vector_ValueToMaterialize,
    pub feedback_vector_to_materialize_: vector_ValueToMaterialize,
    /// Use a DisallowSandboxAccess scope for most of the deoptimizer to prevent
    /// the deoptimizer from accessing untrusted data in the sandbox. This way, we
    /// get some level of assurance that actions taken by the deoptimizer cannot
    /// be influenced by untrusted in-sandbox data but purely rely on trusted data.
    pub disallow_sandbox_access_: __Cr_optional_15d95<DisallowSandboxAccess>,
    /// Note: This is intentionally not a unique_ptr s.t. the Deoptimizer
    /// satisfies is_standard_layout, needed for offsetof().
    pub trace_scope_: *mut CodeTracer_Scope,
}

pub type Deoptimizer_CodeValidity = u8;
pub mod deoptimizer_code_validity {
    pub const kUnknown: u8 = 0;
    pub const kInvalidated: u8 = 1;
    pub const kInvalidatedOsr: u8 = 2;
    pub const kUnaffected: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer_DeoptInfo {
    pub position: SourcePosition,
    pub deopt_id: i32,
    pub deopt_reason: DeoptimizeReason,
}

impl Deoptimizer_DeoptInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            position: SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined),
            deopt_id: Self::kUninitilizedDeoptId,
            deopt_reason: 0,
        }
    }

    pub const kUninitilizedDeoptId: i32 = i32::MIN;
}

impl Deoptimizer {
    #[inline]
    pub unsafe fn GetDeoptInfo(this: *mut Self) -> Deoptimizer_DeoptInfo {
        if (*this).deopt_info_.deopt_id == Deoptimizer_DeoptInfo::kUninitilizedDeoptId {
            (*this).deopt_info_ = Self::ComputeDeoptInfo((*this).compiled_code_, (*this).from_);
        }
        (*this).deopt_info_
    }

    #[inline]
    pub unsafe fn deopt_kind(this: *const Self) -> DeoptimizeKind { (*this).deopt_kind_ }

    #[inline]
    pub unsafe fn code_validity(this: *const Self) -> Deoptimizer_CodeValidity { (*this).code_validity_ }

    #[inline]
    pub unsafe fn output_count(this: *const Self) -> i32 { (*this).output_count_ }

    /// Where the deopt exit occurred *in the outermost frame*, i.e in the
    /// function we generated OSR'd code for. If the deopt occurred in an inlined
    /// function, this would point at the corresponding outermost Call bytecode.
    #[inline]
    pub unsafe fn bytecode_offset_in_outermost_frame(this: *const Self) -> BytecodeOffset {
        (*this).bytecode_offset_in_outermost_frame_
    }

    /// InstructionStream generation support.
    #[inline]
    pub unsafe fn input_offset() -> i32 { offset_of!(Self, input_) as i32 }

    #[inline]
    pub unsafe fn output_count_offset() -> i32 { offset_of!(Self, output_count_) as i32 }

    #[inline]
    pub unsafe fn output_offset() -> i32 { offset_of!(Self, output_) as i32 }

    #[inline]
    pub unsafe fn caller_frame_top_offset() -> i32 { offset_of!(Self, caller_frame_top_) as i32 }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    pub const kMaxNumberOfEntries: i32 = 16384;

    /// This marker is passed to Deoptimizer::New as {deopt_exit_index} on
    /// platforms that have fixed deopt sizes. The actual deoptimization id is then
    /// calculated from the return address.
    pub const kFixedExitSizeMarker: u32 = kMaxUInt32;

    /// Tracing.
    #[inline]
    pub unsafe fn tracing_enabled(this: *const Self) -> bool { !(*this).trace_scope_.is_null() }

    #[inline]
    pub unsafe fn verbose_tracing_enabled(this: *const Self) -> bool {
        (*v8_flags.p()).trace_deopt_verbose.to_bool() && Self::tracing_enabled(this)
    }

    #[inline]
    pub unsafe fn trace_scope(this: *const Self) -> *mut CodeTracer_Scope { (*this).trace_scope_ }

    #[inline]
    pub unsafe fn verbose_trace_scope(this: *const Self) -> *mut CodeTracer_Scope {
        if (*v8_flags.p()).trace_deopt_verbose.to_bool() {
            Self::trace_scope(this)
        } else {
            std::ptr::null_mut::<CodeTracer_Scope>()
        }
    }

    #[inline]
    pub unsafe fn is_restart_frame(this: *const Self) -> bool { (*this).restart_frame_index_ >= 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deoptimizer_ValueToMaterialize {
    pub output_slot_address_: usize,
    pub value_: TranslatedFrame_iterator,
}
