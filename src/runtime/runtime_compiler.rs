// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-compiler.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, kHeapObjectTag, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_15d95, __Cr_optional_695cf, optional_Tagged_Code,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_1999;
use crate::opaque::AllowAllocationTag;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_bool_1_1};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_f7a63};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{
    Builtin, Builtins, IsTypedAddBuiltin, IsTypedBitwiseAndBuiltin, IsTypedBitwiseNotBuiltin, IsTypedBitwiseOrBuiltin,
    IsTypedBitwiseXorBuiltin, IsTypedDecrementBuiltin, IsTypedDivideBuiltin, IsTypedEqualBuiltin,
    IsTypedExponentiateBuiltin, IsTypedGreaterThanBuiltin, IsTypedGreaterThanOrEqualBuiltin, IsTypedIncrementBuiltin,
    IsTypedLessThanBuiltin, IsTypedLessThanOrEqualBuiltin, IsTypedModulusBuiltin, IsTypedMultiplyBuiltin,
    IsTypedNegateBuiltin, IsTypedShiftLeftBuiltin, IsTypedShiftRightBuiltin, IsTypedShiftRightLogicalBuiltin,
    IsTypedStrictEqualBuiltin, IsTypedSubtractBuiltin,
};
use crate::src::codegen::compiler::{Compiler, IsMaglevOsrEnabled};
use crate::src::codegen::reloc_info::FLUSH_ICACHE_IF_NEEDED;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedback_TypeIndex, CompareOperationFeedback,
    CompareOperationFeedback_TypeIndex, ConcurrencyMode, IsConcurrent, LanguageMode, NO_PARSE_RESTRICTION,
    ParseRestriction, concurrency_mode, deoptimize_kind, kAcquireLoad, kNoSourcePosition,
    kStackSpaceRequiredForCompilation, parsing_while_debugging,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::comparison::op_ge_CodeKind_CodeKind_0;
use crate::src::copies::lib::tuple::tie_MaybeDirectHandle_String__bool;
use crate::src::deoptimizer::deoptimize_reason::{deoptimize_reason, lazy_deoptimize_reason};
use crate::src::deoptimizer::deoptimizer::{Deoptimizer, deoptimizer_code_validity};
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{
    JavaScriptFrame, JavaScriptStackFrameIterator, MaglevFrame, StackFrame, UnoptimizedJSFrame,
    UnoptimizedJSFrame_vtable,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::logging::log::{TimerEventDeoptimizeCode, TimerEventScope, V8FileLogger};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Is_NativeContext_Context, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindToString, code_kind};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::TaggedArrayBase_WeakFixedArray_MaybeObject;
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsBaselineCompiledScope, IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{BytecodeOffset, PrintF__IO_FILE_ptr};

pub unsafe fn LogExecution(isolate: *mut Isolate, function: DirectHandle<JSFunction>) {
    if !JSFunction::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return;
    }
    JSDispatchTable::ResetTieringRequest(
        Isolate::js_dispatch_table(isolate),
        JSFunction::dispatch_handle(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
    );
    let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let name = DirectHandle::<String_>::internal_new_T_674_f08ef(SharedFunctionInfo::DebugName(
        isolate,
        sfi,
        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
    ));
    let raw_sfi = sfi.internal_op_deref_const_6bcd5();
    rt::local!(event_name, string);
    string::ctor_0(event_name, c"first-execution".as_ptr(), rt::zeroed!(allocator<i8>));
    let _event_name = rt::guard(event_name);
    let kind = AbstractCode::kind(
        JSFunction::abstract_code_Isolate(function.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
            .op_arrow(),
    );
    // Not adding "-interpreter" for tooling backwards compatibility.
    if kind != code_kind::INTERPRETED_FUNCTION {
        string::op_add_assign(event_name, b'-' as i8);
        string::op_add_assign_i8_ptr(event_name, CodeKindToString(kind));
    }
    if (*v8_flags.p()).log.to_bool() {
        V8FileLogger::FunctionEvent(
            Isolate::v8_file_logger(isolate),
            string::__Cr_c_str_const_e0295(event_name),
            Script::id(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(raw_sfi.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            0.0,
            SharedFunctionInfo::StartPosition(raw_sfi.op_arrow()),
            SharedFunctionInfo::EndPosition(raw_sfi.op_arrow()),
            name.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn GetTypedBuiltinForCompare(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if IsTypedStrictEqualBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::StrictEqual_None_Baseline;
            }
            4 => {
                target_builtin = builtin::StrictEqual_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::StrictEqual_Number_Baseline;
            }
            8 => {
                target_builtin = builtin::StrictEqual_InternalizedString_Baseline;
            }
            9 => {
                target_builtin = builtin::StrictEqual_String_Baseline;
            }
            11 => {
                target_builtin = builtin::StrictEqual_Receiver_Baseline;
            }
            16 => {
                target_builtin = builtin::StrictEqual_Any_Baseline;
            }
            15 => {
                target_builtin = builtin::StrictEqual_Symbol_Baseline;
            }
            _ => {
                target_builtin = builtin::StrictEqual_Generic_Baseline;
            }
        }
    } else if IsTypedEqualBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Equal_None_Baseline;
            }
            4 => {
                target_builtin = builtin::Equal_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::Equal_Number_Baseline;
            }
            8 => {
                target_builtin = builtin::Equal_InternalizedString_Baseline;
            }
            9 => {
                target_builtin = builtin::Equal_String_Baseline;
            }
            11 => {
                target_builtin = builtin::Equal_Receiver_Baseline;
            }
            16 => {
                target_builtin = builtin::Equal_Any_Baseline;
            }
            _ => {
                target_builtin = builtin::Equal_Generic_Baseline;
            }
        }
    } else if IsTypedLessThanBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::LessThan_None_Baseline;
            }
            4 => {
                target_builtin = builtin::LessThan_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::LessThan_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::LessThan_Generic_Baseline;
            }
        }
    } else if IsTypedGreaterThanBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::GreaterThan_None_Baseline;
            }
            4 => {
                target_builtin = builtin::GreaterThan_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::GreaterThan_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::GreaterThan_Generic_Baseline;
            }
        }
    } else if IsTypedLessThanOrEqualBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::LessThanOrEqual_None_Baseline;
            }
            4 => {
                target_builtin = builtin::LessThanOrEqual_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::LessThanOrEqual_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::LessThanOrEqual_Generic_Baseline;
            }
        }
    } else if IsTypedGreaterThanOrEqualBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::GreaterThanOrEqual_None_Baseline;
            }
            4 => {
                target_builtin = builtin::GreaterThanOrEqual_SignedSmall_Baseline;
            }
            5 => {
                target_builtin = builtin::GreaterThanOrEqual_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::GreaterThanOrEqual_Generic_Baseline;
            }
        }
    }
    target_builtin
}

pub unsafe fn GetTypedBuiltinForBinop(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if IsTypedAddBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Add_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Add_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Add_Number_Baseline;
            }
            8 => {
                target_builtin = builtin::Add_String_Baseline;
            }
            _ => {
                target_builtin = builtin::Add_Generic_Baseline;
            }
        }
    } else if IsTypedSubtractBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Subtract_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Subtract_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Subtract_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Subtract_Generic_Baseline;
            }
        }
    } else if IsTypedMultiplyBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Multiply_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Multiply_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Multiply_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Multiply_Generic_Baseline;
            }
        }
    } else if IsTypedDivideBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Divide_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Divide_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Divide_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Divide_Generic_Baseline;
            }
        }
    } else if IsTypedModulusBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Modulus_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Modulus_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Modulus_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Modulus_Generic_Baseline;
            }
        }
    } else if IsTypedExponentiateBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Exponentiate_None_Baseline;
            }
            4 => {
                target_builtin = builtin::Exponentiate_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Exponentiate_Generic_Baseline;
            }
        }
    } else if IsTypedBitwiseOrBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::BitwiseOr_None_Baseline;
            }
            1 => {
                target_builtin = builtin::BitwiseOr_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::BitwiseOr_Generic_Baseline;
            }
        }
    } else if IsTypedBitwiseXorBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::BitwiseXor_None_Baseline;
            }
            1 => {
                target_builtin = builtin::BitwiseXor_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::BitwiseXor_Generic_Baseline;
            }
        }
    } else if IsTypedBitwiseAndBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::BitwiseAnd_None_Baseline;
            }
            1 => {
                target_builtin = builtin::BitwiseAnd_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::BitwiseAnd_Generic_Baseline;
            }
        }
    } else if IsTypedShiftLeftBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::ShiftLeft_None_Baseline;
            }
            1 => {
                target_builtin = builtin::ShiftLeft_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::ShiftLeft_Generic_Baseline;
            }
        }
    } else if IsTypedShiftRightBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::ShiftRight_None_Baseline;
            }
            1 => {
                target_builtin = builtin::ShiftRight_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::ShiftRight_Generic_Baseline;
            }
        }
    } else if IsTypedShiftRightLogicalBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::ShiftRightLogical_None_Baseline;
            }
            1 => {
                target_builtin = builtin::ShiftRightLogical_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::ShiftRightLogical_Generic_Baseline;
            }
        }
    }
    target_builtin
}

pub unsafe fn GetTypedBuiltinForUnary(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if IsTypedIncrementBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Increment_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Increment_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::Increment_Generic_Baseline;
            }
        }
    } else if IsTypedDecrementBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Decrement_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Decrement_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::Decrement_Generic_Baseline;
            }
        }
    } else if IsTypedNegateBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::Negate_None_Baseline;
            }
            1 => {
                target_builtin = builtin::Negate_SignedSmall_Baseline;
            }
            4 => {
                target_builtin = builtin::Negate_Number_Baseline;
            }
            _ => {
                target_builtin = builtin::Negate_Generic_Baseline;
            }
        }
    } else if IsTypedBitwiseNotBuiltin(current_builtin) {
        match hint {
            0 => {
                target_builtin = builtin::BitwiseNot_None_Baseline;
            }
            1 => {
                target_builtin = builtin::BitwiseNot_SignedSmall_Baseline;
            }
            _ => {
                target_builtin = builtin::BitwiseNot_Generic_Baseline;
            }
        }
    }
    target_builtin
}

/// Merges {new_feedback} into the embedded feedback byte and returns the
/// result. Typed stubs report Combine(stub type, observed type), which can be
/// narrower than the byte if the interpreter widened it since the stub was
/// patched in, so the byte must never simply be overwritten.
#[inline(always)]
pub unsafe fn UpdateEmbeddedFeedback_BinaryOperationFeedback(
    bytecode_array: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    mut feedback_offset: i32,
    new_feedback: i32,
) -> i32 {
    feedback_offset = feedback_offset.wrapping_sub(BytecodeArray::kHeaderSize - kHeapObjectTag);
    let merged = BinaryOperationFeedback::CombineTypeIndex(
        BytecodeArray::get(bytecode_array.op_arrow(), feedback_offset),
        new_feedback as BinaryOperationFeedback_TypeIndex,
    );
    BytecodeArray::set(bytecode_array.op_arrow(), feedback_offset, merged);
    merged as i32
}

#[inline(always)]
pub unsafe fn UpdateEmbeddedFeedback_CompareOperationFeedback(
    bytecode_array: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    mut feedback_offset: i32,
    new_feedback: i32,
) -> i32 {
    feedback_offset = feedback_offset.wrapping_sub(BytecodeArray::kHeaderSize - kHeapObjectTag);
    let merged = CompareOperationFeedback::CombineTypeIndex(
        BytecodeArray::get(bytecode_array.op_arrow(), feedback_offset),
        new_feedback as CompareOperationFeedback_TypeIndex,
    );
    BytecodeArray::set(bytecode_array.op_arrow(), feedback_offset, merged);
    merged as i32
}

#[inline(always)]
pub unsafe fn TryPatchBaselineCodeImpl(
    isolate: *mut Isolate,
    current_feedback: i32,
    get_typed_builtin: Option<unsafe fn(i32, Builtin) -> Builtin>,
) {
    let entry = Isolate::c_entry_fp(Isolate::thread_local_top(isolate));
    let pc_address = entry.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize) as *mut usize;
    let pc = StackFrame::ReadPC(pc_address).wrapping_sub(Assembler::kCallTargetAddressOffset as usize);
    let current = Assembler::target_address_at(pc, kNullAddress);
    // TODO(chromium:429351411): Consider using a cache.
    let current_builtin = OffHeapInstructionStream::TryLookupCode(isolate, current);
    let target_builtin: Builtin = rt::known(get_typed_builtin)(current_feedback, current_builtin);
    if target_builtin != builtin::NoBuiltinId {
        let target = Builtins::EntryOf(target_builtin, isolate);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::ForPatchableBaselineJIT(
            &raw mut jit_allocation,
            pc,
            Assembler::kCallTargetAddressOffset as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(pc, kNullAddress, target, &raw mut jit_allocation, FLUSH_ICACHE_IF_NEEDED);
    }
}

#[inline(always)]
pub unsafe fn TryPatchCompareOpBaselineCode(isolate: *mut Isolate, current_feedback: i32) {
    TryPatchBaselineCodeImpl(isolate, current_feedback, Some(GetTypedBuiltinForCompare));
}

#[inline(always)]
pub unsafe fn TryPatchBinaryOpBaselineCode(isolate: *mut Isolate, current_feedback: i32) {
    TryPatchBaselineCodeImpl(isolate, current_feedback, Some(GetTypedBuiltinForBinop));
}

#[inline(always)]
pub unsafe fn TryPatchUnaryOpBaselineCode(isolate: *mut Isolate, current_feedback: i32) {
    TryPatchBaselineCodeImpl(isolate, current_feedback, Some(GetTypedBuiltinForUnary));
}

#[inline(always)]
pub unsafe fn UpdateEmbeddedFeedbackAndGetCurrent_BinaryOperationFeedback(args: Arguments<0>) -> i32 {
    let new_feedback = args.smi_value_at(0);
    UpdateEmbeddedFeedback_BinaryOperationFeedback(
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<BytecodeArray>(
            args.op_index(2),
            SourceLocation::CurrentIfDebug(),
        ),
        rt::f64_to_i32(args.number_value_at(3)),
        new_feedback,
    )
}

#[inline(always)]
pub unsafe fn UpdateEmbeddedFeedbackAndGetCurrent_CompareOperationFeedback(args: Arguments<0>) -> i32 {
    let new_feedback = args.smi_value_at(0);
    UpdateEmbeddedFeedback_CompareOperationFeedback(
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<BytecodeArray>(
            args.op_index(2),
            SourceLocation::CurrentIfDebug(),
        ),
        rt::f64_to_i32(args.number_value_at(3)),
        new_feedback,
    )
}

pub unsafe fn Runtime_CompileLazy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CompileLazy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompileLazy(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, (kStackSpaceRequiredForCompilation * KB) as usize) {
        return Isolate::StackOverflow(isolate);
    }
    DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut is_compiled_scope = IsCompiledScope::new();
    if !Compiler::Compile(isolate, function, Compiler::KEEP_EXCEPTION, &raw mut is_compiled_scope) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        JSFunction::code(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .base
        .base,
    )
}

pub unsafe fn Runtime_InstallBaselineCode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InstallBaselineCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InstallBaselineCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if !JSFunction::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        let mut is_compiled_scope =
            IsCompiledScope::new_Tagged_SharedFunctionInfo(sfi.internal_op_deref_const_6bcd5(), isolate);
        IsBaselineCompiledScope::new(sfi.internal_op_deref_const_6bcd5(), isolate);
        JSFunction::CreateAndAttachFeedbackVector(isolate, function, &raw mut is_compiled_scope);
    }
    let baseline_code =
        SharedFunctionInfo::baseline_code(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad);
    JSFunction::UpdateCodeKeepTieringRequests(
        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        baseline_code,
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(baseline_code.base.base)
}

pub unsafe fn Runtime_InstallSFICode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InstallSFICode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InstallSFICode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let sfi = JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let sfi_code = SharedFunctionInfo::GetCode(sfi.op_arrow(), isolate);
    if Code::kind(sfi_code.op_arrow()) != code_kind::BASELINE
        || JSFunction::has_feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        JSFunction::UpdateCode(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            sfi_code,
            UPDATE_WRITE_BARRIER,
        );
        return Tagged_Object::new_TaggedImpl_1_usize(sfi_code.base.base);
    }
    // This could be the first time we are installing baseline code so we need to
    // ensure that a feedback vectors is allocated.
    let mut is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    JSFunction::CreateAndAttachFeedbackVector(isolate, function, &raw mut is_compiled_scope);
    let sfi_code = SharedFunctionInfo::GetCode(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        isolate,
    );
    JSFunction::UpdateCode(
        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        sfi_code,
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(sfi_code.base.base)
}

pub unsafe fn CompileOptimized(
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    target_kind: CodeKind,
    isolate: *mut Isolate,
) {
    // Ensure that the tiering request is reset even if compilation fails.
    JSFunction::ResetTieringRequests(function.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
    // As a pre- and post-condition of CompileOptimized, the function *must* be
    // compiled, i.e. the installed InstructionStream object must not be
    // CompileLazy.
    let is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if !is_compiled_scope.is_compiled() {
        // This happens if the code is flushed while we still have an optimization
        // request pending (or if manually an optimization is requested on an
        // uncompiled function).
        // Instead of calling into Compiler::Compile and having to do exception
        // handling here, we reset and return and thus tail-call into CompileLazy.
        JSFunction::ResetIfCodeFlushed(function.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, &mut rt::scoped(__Cr_optional_695cf::<__Cr_function_fn_667c0, __Cr___optional_move_base_function_fn_0_1039c>::__Cr_new_nullopt_t_77985(nullopt)).0);
        return;
    }
    if mode == concurrency_mode::kConcurrent {
        // No need to start another compile job.
        if JSFunction::tiering_in_progress(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            || op_ge_CodeKind_CodeKind_0(
                &JSFunction::GetActiveTier(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                &raw const target_kind,
            )
        {
            JSFunction::SetInterruptBudget(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                budget_modification::kRaise,
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            return;
        }
    }
    // Concurrent optimization runs on another thread, thus no additional gap.
    let gap: i32 = if IsConcurrent(mode) { 0 } else { kStackSpaceRequiredForCompilation * KB };
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, gap as usize) {
        return;
    }
    Compiler::CompileOptimized(isolate, function, mode, target_kind);
}

pub unsafe fn Runtime_StartMaglevOptimizeJob(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StartMaglevOptimizeJob(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StartMaglevOptimizeJob(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    CompileOptimized(function, concurrency_mode::kConcurrent, code_kind::MAGLEV, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_StartTurbofanOptimizeJob(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StartTurbofanOptimizeJob(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StartTurbofanOptimizeJob(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    CompileOptimized(function, concurrency_mode::kConcurrent, code_kind::TURBOFAN_JS, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OptimizeMaglevEager(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeMaglevEager(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeMaglevEager(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    CompileOptimized(function, concurrency_mode::kSynchronous, code_kind::MAGLEV, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_OptimizeTurbofanEager(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeTurbofanEager(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeTurbofanEager(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    CompileOptimized(function, concurrency_mode::kSynchronous, code_kind::TURBOFAN_JS, isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_MarkLazyDeoptimizedOrFlushed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_MarkLazyDeoptimizedOrFlushed(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MarkLazyDeoptimizedOrFlushed(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let mut reoptimize = args.at::<Smi>(1).internal_op_deref_const_dc0a4().value() != 0;
    let mut is_compiled_scope = IsCompiledScope::new_Tagged_SharedFunctionInfo(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    if !is_compiled_scope.is_compiled() {
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::JsHasOverflowed(&raw const check, (kStackSpaceRequiredForCompilation * KB) as usize) {
            return Isolate::StackOverflow(isolate);
        }
        if !Compiler::Compile(isolate, function, Compiler::KEEP_EXCEPTION, &raw mut is_compiled_scope) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        // In case this code was flushed we should not re-optimize it too quickly.
        reoptimize = false;
    }
    if !Code::marked_for_deoptimization(
        JSFunction::code(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .op_arrow(),
    ) {
        JSFunction::ResetTieringRequests(function.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        if reoptimize {
            // Set the budget such that we have one invocation which allows us to
            // detect if any ICs need updating before re-optimization.
            FeedbackCell::set_interrupt_budget(
                JSFunction::raw_feedback_cell(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
                1,
            );
        } else {
            JSFunction::SetInterruptBudget(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                budget_modification::kReset,
                __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(code_kind::INTERPRETED_FUNCTION),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FunctionLogNextExecution(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FunctionLogNextExecution(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FunctionLogNextExecution(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    LogExecution(isolate, js_function);
    Tagged_Object::new_TaggedImpl_1_usize(
        JSFunction::code(
            js_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        )
        .base
        .base,
    )
}

pub unsafe fn TryGetOptimizedOsrCode(
    isolate: *mut Isolate,
    vector: internal_Tagged_c3d49<FeedbackVector, Tagged_HeapObject>,
    it: *const BytecodeArrayIterator,
    code_out: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
) -> bool {
    let mut maybe_code = FeedbackVector::GetOptimizedOsrCode(
        vector.op_arrow(),
        isolate,
        Handle::<BytecodeArray>::new(),
        BytecodeArrayIterator::GetSlotOperand(it, 2),
    );
    if maybe_code.base.base.base.base.base.__Cr_has_value_const_bef97() {
        *code_out = *optional_Tagged_Code::__Cr_value_f7c19(&raw mut maybe_code);
        return true;
    }
    false
}

/// Deoptimize all osr'd loops which contain a particular deopt exit.
/// We only deoptimize OSR code if the exit is inside the actual loop. The OSR
/// code might still be affected (if the exit is after the loop, or in the case
/// of turbofan if the exit is before the loop, but reachable through an outer
/// loop). Regardless in both of these two cases, the OSR code is still usable to
/// quickly get out of the loop itself.
pub unsafe fn DeoptAllOsrLoopsContainingDeoptExit(
    isolate: *mut Isolate,
    function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    deopt_exit_offset: BytecodeOffset,
) -> bool {
    if !(*v8_flags.p()).use_ic.to_bool()
        || !FeedbackVector::maybe_has_optimized_osr_code(JSFunction::feedback_vector(function.op_arrow()).op_arrow())
    {
        return false;
    }
    let bytecode_array = Handle::<BytecodeArray>::internal_new_T_Isolate_ptr_8d6f3(
        SharedFunctionInfo::GetBytecodeArray_Isolate(JSFunction::shared(function.op_arrow()).op_arrow(), isolate),
        isolate,
    );
    let vector = JSFunction::feedback_vector(function.op_arrow());
    let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
    let mut any_marked = false;
    let mut has_maglev_code = false;
    let mut has_turbofan_code = false;
    rt::local!(it, BytecodeArrayIterator);
    BytecodeArrayIterator::ctor(it, bytecode_array, 0);
    let _it = rt::guard(it);
    while !BytecodeArrayIterator::done(it) {
        'next: {
            // We're only interested in loop ranges.
            if BytecodeArrayIterator::current_bytecode(it) != bytecode::kJumpLoop {
                break 'next;
            }
            let has_osr_code = TryGetOptimizedOsrCode(isolate, vector, it, &raw mut code);
            if has_osr_code {
                if base_IsInRange_T_T_T_20_45e13(
                    deopt_exit_offset.ToInt(),
                    BytecodeArrayIterator::GetJumpTargetOffset(it),
                    BytecodeArrayIterator::current_offset(it),
                ) {
                    Code::SetMarkedForDeoptimization(code.op_arrow(), isolate, lazy_deoptimize_reason::kEagerDeopt);
                    any_marked = true;
                } else {
                    has_turbofan_code |= Code::is_turbofanned(code.op_arrow());
                    has_maglev_code |= Code::is_maglevved(code.op_arrow());
                }
            }
        }
        BytecodeArrayIterator::Advance(it);
    }
    let fbv = JSFunction::feedback_vector(function.op_arrow());
    if !has_maglev_code && FeedbackVector::maybe_has_maglev_osr_code(fbv.op_arrow()) {
        FeedbackVector::set_maybe_has_optimized_osr_code(fbv.op_arrow(), false, code_kind::MAGLEV);
    }
    if !has_turbofan_code && FeedbackVector::maybe_has_turbofan_osr_code(fbv.op_arrow()) {
        FeedbackVector::set_maybe_has_optimized_osr_code(fbv.op_arrow(), false, code_kind::TURBOFAN_JS);
    }
    any_marked
}

pub unsafe fn GetOsrOffsetAndFunctionForOSR(
    isolate: *mut Isolate,
    osr_offset: *mut BytecodeOffset,
    function: *mut Handle<JSFunction>,
) {
    // Determine the frame that triggered the OSR request.
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    let frame = UnoptimizedJSFrame::internal_cast_StackFrame_ptr_dbdd3(
        JavaScriptStackFrameIterator::frame(it) as *mut StackFrame
    );
    *osr_offset =
        BytecodeOffset::new(((**(frame as *const *const UnoptimizedJSFrame_vtable)).GetBytecodeOffset)(frame));
    *function = internal_handle_T_Isolate_ptr_72_3c72b::<JSFunction>(
        JavaScriptFrame::function(frame as *const JavaScriptFrame),
        isolate,
    );
}

pub unsafe fn CompileOptimizedOSR(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    min_opt_level: CodeKind,
    osr_offset: BytecodeOffset,
) -> Tagged_Object {
    let mut mode: ConcurrencyMode =
        if Isolate::concurrent_recompilation_enabled(isolate) && (*v8_flags.p()).concurrent_osr.to_bool() {
            concurrency_mode::kConcurrent
        } else {
            concurrency_mode::kSynchronous
        };
    if Isolate::EfficiencyModeEnabled(isolate) && min_opt_level == code_kind::MAGLEV {
        mode = concurrency_mode::kSynchronous;
    }
    let mut result = DirectHandle::<Code>::new();
    if !Compiler::CompileOptimizedOSR(
        isolate,
        function,
        osr_offset,
        mode,
        if IsMaglevOsrEnabled() && min_opt_level == code_kind::MAGLEV {
            code_kind::MAGLEV
        } else {
            code_kind::TURBOFAN_JS
        },
    )
    .internal_ToHandle_T_const_35_257d1(&raw mut result)
        || Code::marked_for_deoptimization(result.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        // An empty result can mean one of two things:
        // 1) we've started a concurrent compilation job - everything is fine.
        // 2) synchronous compilation failed for some reason.
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // First execution logging happens in LogOrTraceOptimizedOSREntry
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NotifyDeoptimized(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NotifyDeoptimized(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotifyDeoptimized(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let deoptimizer = Deoptimizer::Grab(isolate);
    rt::local!(timer, TimerEventScope<TimerEventDeoptimizeCode>);
    TimerEventScope::<TimerEventDeoptimizeCode>::internal_ctor_Isolate_ptr_cc125(timer, isolate);
    let _timer = rt::guard(timer);
    let function = Deoptimizer::function(deoptimizer);
    // For OSR the optimized code isn't installed on the function, so get the
    // code object from deoptimizer.
    let optimized_code = Deoptimizer::compiled_code(deoptimizer);
    let deopt_kind = Deoptimizer::deopt_kind(deoptimizer);
    let deopt_reason = Deoptimizer::GetDeoptInfo(deoptimizer).deopt_reason;
    let code_validity = Deoptimizer::code_validity(deoptimizer);
    // TODO(turbofan): We currently need the native context to materialize
    // the arguments object, but only to get to its map.
    Isolate::set_context(
        isolate,
        internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
            JSFunction::native_context(
                Deoptimizer::function(deoptimizer).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
        ),
    );
    // Make sure to materialize objects before causing any allocation.
    Deoptimizer::MaterializeHeapObjects(deoptimizer);
    Deoptimizer::ProcessDeoptReason(deoptimizer, deopt_reason, optimized_code);
    let deopt_exit_offset = Deoptimizer::bytecode_offset_in_outermost_frame(deoptimizer);
    if !deoptimizer.is_null() {
        Deoptimizer::dtor(deoptimizer);
        Malloced::op_delete(deoptimizer as *mut rt::c_void);
    }
    // Ensure the context register is updated for materialized objects.
    rt::local!(top_it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(top_it, isolate);
    let top_frame = JavaScriptStackFrameIterator::frame(top_it);
    Isolate::set_context(
        isolate,
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
            JavaScriptFrame::context(top_frame),
            SourceLocation::CurrentIfDebug(),
        ),
    );
    if deopt_kind == deoptimize_kind::kLazy {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    let osr_offset = Code::osr_offset(optimized_code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // Some deopts don't invalidate InstructionStream (e.g. lazy deopts, or when
    // preparing for OSR from Maglev to Turbofan).
    if code_validity == deoptimizer_code_validity::kUnaffected {
        // If there's a turbolevved inner OSR loop and a maglevved outer OSR loop,
        // force the outer loop to be turbolevved.
        //
        // Otherwise we're stuck in a state where the outer loop is maglevved and
        // the inner loop is turbolevved, and we deopt the inner loop at every outer
        // loop backedge.
        let mut outer_loop_osr_offset = BytecodeOffset::None_();
        if (*v8_flags.p()).turbolev.to_bool() && deopt_reason == deoptimize_reason::kOSREarlyExit {
            let _cmp = CmpGTImpl_i32_i32(deopt_exit_offset.ToInt(), osr_offset.ToInt());
            rt::check!(_cmp, V8_Fatal, c"deopt_exit_offset.ToInt() > osr_offset.ToInt()");
            if Code::kind(optimized_code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                == code_kind::TURBOFAN_JS
                && Deoptimizer::GetOutermostOuterLoopWithCodeKind(
                    isolate,
                    function.internal_op_deref_const_6bcd5(),
                    osr_offset,
                    code_kind::MAGLEV,
                    &raw mut outer_loop_osr_offset,
                )
            {
                CompileOptimizedOSR(
                    isolate,
                    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<
                        JSFunction,
                    >(
                        function.internal_op_deref_const_6bcd5(),
                        isolate,
                    )),
                    code_kind::TURBOFAN_JS,
                    outer_loop_osr_offset,
                );
            }
        }
        // Expedite tiering of the main function if we tier in OSR.
        if deopt_reason == deoptimize_reason::kPrepareForOnStackReplacement
            && JSFunction::ActiveTierIsMaglev(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
        {
            TieringManager::MarkForTurboFanOptimization(
                Isolate::tiering_manager(isolate),
                function.internal_op_deref_const_6bcd5(),
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    // Non-OSR'd code is deoptimized unconditionally. If the deoptimization occurs
    // inside the outermost loop containing a loop that can trigger OSR
    // compilation, we remove the OSR code, it will avoid hit the out of date OSR
    // code and soon later deoptimization.
    //
    // For OSR'd code, we keep the optimized code around if deoptimization occurs
    // outside the outermost loop containing the loop that triggered OSR
    // compilation. The reasoning is that OSR is intended to speed up the
    // long-running loop; so if the deoptimization occurs outside this loop it is
    // still worth jumping to the OSR'd code on the next run. The reduced cost of
    // the loop should pay for the deoptimization costs.

    let mut any_marked = false;
    if !Code::marked_for_deoptimization(optimized_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        Code::SetMarkedForDeoptimization(
            optimized_code.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            lazy_deoptimize_reason::kEagerDeopt,
        );
        any_marked = true;
    }
    if osr_offset.IsNone() {
        if DeoptAllOsrLoopsContainingDeoptExit(isolate, function.internal_op_deref_const_6bcd5(), deopt_exit_offset) {
            any_marked = true;
        }
    }
    if any_marked {
        Deoptimizer::DeoptimizeMarkedCode(isolate);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ObserveNode(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObserveNode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObserveNode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // The %ObserveNode intrinsic only tracks the changes to an observed node in
    // code compiled by TurboFan.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    obj.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_VerifyType(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_VerifyType(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_VerifyType(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // %VerifyType has no effect in the interpreter.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    obj.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_CheckTurboshaftTypeOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckTurboshaftTypeOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckTurboshaftTypeOf(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // %CheckTurboshaftTypeOf has no effect in the interpreter.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    obj.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_CompileOptimizedOSR(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CompileOptimizedOSR(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompileOptimizedOSR(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut osr_offset = BytecodeOffset::None_();
    let mut function = Handle::<JSFunction>::new();
    GetOsrOffsetAndFunctionForOSR(isolate, &raw mut osr_offset, &raw mut function);
    CompileOptimizedOSR(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
        code_kind::MAGLEV,
        osr_offset,
    )
}

pub unsafe fn CompileOptimizedOSRFromMaglev(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    osr_offset: BytecodeOffset,
) -> Tagged_Object {
    // This path is only relevant for tests (all production configurations enable
    // concurrent OSR). It's quite subtle, if interested read on:
    if !Isolate::concurrent_recompilation_enabled(isolate) || !(*v8_flags.p()).concurrent_osr.to_bool() {
        // - Synchronous Turbofan compilation may trigger lazy deoptimization (e.g.
        //   through compilation dependency finalization actions).
        // - Maglev (currently) disallows marking an opcode as both can_lazy_deopt
        //   and can_eager_deopt.
        // - Maglev's JumpLoop opcode (the logical caller of this runtime function)
        //   is marked as can_eager_deopt since OSR'ing to Turbofan involves
        //   deoptimizing to Ignition under the hood.
        // - Thus this runtime function *must not* trigger a lazy deopt, and
        //   therefore cannot trigger synchronous Turbofan compilation (see above).
        //
        // We solve this synchronous OSR case by bailing out early to Ignition, and
        // letting it handle OSR. How do we trigger the early bailout? Returning
        // any non-null InstructionStream from this function triggers the deopt in
        // JumpLoop.
        if (*v8_flags.p()).trace_osr.to_bool() {
            let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate));
            let _scope = rt::guard(&raw mut scope);
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c"[OSR - Tiering from Maglev to Turbofan failed because concurrent_osr is disabled. function: %s, osr offset: %d]\n".as_ptr(), rt::va!(rt::scoped(JSFunction::DebugNameCStr(function.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0.get(), osr_offset.ToInt()));
        }
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    if Isolate::EfficiencyModeEnabled(isolate) || Isolate::BatterySaverModeEnabled(isolate) {
        FeedbackVector::reset_osr_urgency(
            JSFunction::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        JSFunction::SetInterruptBudget(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            budget_modification::kRaise,
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    CompileOptimizedOSR(isolate, function, code_kind::TURBOFAN_JS, osr_offset)
}

pub unsafe fn Runtime_CompileOptimizedOSRFromMaglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CompileOptimizedOSRFromMaglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompileOptimizedOSRFromMaglev(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let osr_offset = BytecodeOffset::new(args.positive_smi_value_at(0) as i32);
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
    let function = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(
        JavaScriptFrame::function(frame as *const JavaScriptFrame),
        isolate,
    );
    CompileOptimizedOSRFromMaglev(isolate, function, osr_offset)
}

pub unsafe fn Runtime_CompileOptimizedOSRFromMaglevInlined(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CompileOptimizedOSRFromMaglevInlined(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompileOptimizedOSRFromMaglevInlined(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let osr_offset = BytecodeOffset::new(args.positive_smi_value_at(0) as i32);
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(1));
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
    if function
        .internal_op_deref_const_6bcd5()
        .base
        .base
        .op_ne::<1>(JavaScriptFrame::function(frame as *const JavaScriptFrame).base.base)
    {
        // We are OSRing an inlined function. Mark the top frame one for
        // optimization.
        if !JSFunction::ActiveTierIsTurbofan(
            JavaScriptFrame::function(frame as *const JavaScriptFrame).op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ) {
            TieringManager::MarkForTurboFanOptimization(
                Isolate::tiering_manager(isolate),
                JavaScriptFrame::function(frame as *const JavaScriptFrame),
            );
        }
    }
    CompileOptimizedOSRFromMaglev(isolate, function, osr_offset)
}

pub unsafe fn Runtime_LogOrTraceOptimizedOSREntry(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LogOrTraceOptimizedOSREntry(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LogOrTraceOptimizedOSREntry(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).log_or_trace_osr.to_bool(), V8_Fatal, c"v8_flags.log_or_trace_osr");
    let mut osr_offset = BytecodeOffset::None_();
    let mut function = Handle::<JSFunction>::new();
    GetOsrOffsetAndFunctionForOSR(isolate, &raw mut osr_offset, &raw mut function);
    if (*v8_flags.p()).trace_osr.to_bool() {
        PrintF__IO_FILE_ptr(
            CodeTracer_Scope::file(&rt::scoped(CodeTracer_Scope::new(Isolate::GetCodeTracer(isolate))).0),
            c"[OSR - entry. function: %s, osr offset: %d]\n".as_ptr(),
            rt::va!(
                rt::scoped(JSFunction::DebugNameCStr(function.internal_op_arrow_const_e867b().op_arrow())).0.get(),
                osr_offset.ToInt()
            ),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn CompileGlobalEval(
    isolate: *mut Isolate,
    source_object: Handle<Object>,
    outer_info: DirectHandle<SharedFunctionInfo>,
    language_mode: LanguageMode,
    eval_scope_info_index: i32,
    eval_position: i32,
    private_name_lookup_skips_outer_class: bool,
) -> Tagged_Object {
    let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    // Check if native context allows code generation from
    // strings. Throw an exception if it doesn't.
    let mut source = MaybeDirectHandle::<String_>::new();
    let mut unknown_object = false;
    let mut t_2 = Compiler::ValidateDynamicCompilationSource(isolate, native_context, source_object, false);
    tuple_1999::op_assign_MaybeDirectHandle_String__bool_0(
        &mut tie_MaybeDirectHandle_String__bool(&raw mut source, &raw mut unknown_object),
        &raw mut t_2,
    );
    // If the argument is an unhandled string time, bounce to GlobalEval.
    if unknown_object {
        return Tagged_Object::new_TaggedImpl_1_usize(
            Context::global_eval_fun(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
            )
            .base
            .base,
        );
    }
    if source.is_null() {
        let error_message = Context::ErrorMessageForCodeGenerationFromStrings(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
        );
        let mut error = DirectHandle::<Object>::new();
        let maybe_error = MaybeDirectHandle::<Object>::new_T_263::<JSObject>(Factory::NewEvalError_Handle_Object(
            Isolate::factory(isolate),
            message_template::kCodeGenFromStrings,
            error_message,
        ));
        if maybe_error.internal_ToHandle_T_const_282_87837(&raw mut error) {
            Isolate::Throw(
                isolate,
                error.internal_op_deref_const_1a7e3(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Deal with a normal eval call with a string argument. Compile it
    // and return the compiled function bound in the local context.
    let mut compiled = DirectHandle::<JSFunction>::new();
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    if !Is_NativeContext_Context(context.internal_op_deref_const_6bcd5()) {
        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(outer_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let array = Script::infos(script.op_arrow());
        let mut stored_info = internal_Tagged_c3d49::<ScopeInfo, Tagged_HeapObject>::new();
        if TaggedArrayBase_WeakFixedArray_MaybeObject::internal_get_u32_const_15473(
            array.op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            eval_scope_info_index as u32,
        )
        .base
        .GetHeapObjectIfWeak_Isolate_ptr::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            isolate,
            &raw mut stored_info as *mut Tagged_HeapObject,
        ) {
            let _cmp = base_CmpEQImpl_T_T_424_f7a63::<ScopeInfo, ScopeInfo>(
                stored_info,
                Context::scope_info(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"stored_info == context->scope_info()");
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_f7a63::<ScopeInfo, ScopeInfo>(
                SharedFunctionInfo::GetOuterScopeInfo(outer_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                Context::scope_info(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"outer_info->GetOuterScopeInfo() == context->scope_info()");
        }
    }
    if !Compiler::GetFunctionFromEval(
        isolate,
        source.ToHandleChecked(),
        outer_info,
        context,
        language_mode,
        CompileGlobalEval_restriction,
        kNoSourcePosition,
        eval_position,
        parsing_while_debugging::kNo,
        private_name_lookup_skips_outer_class,
    )
    .internal_To_T_const_289_0bbc7(&raw mut compiled)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(compiled.internal_op_deref_const_6bcd5().base.base)
}

/// Deal with a normal eval call with a string argument. Compile it
/// and return the compiled function bound in the local context.
pub const CompileGlobalEval_restriction: ParseRestriction = NO_PARSE_RESTRICTION;

pub unsafe fn Runtime_ResolvePossiblyDirectEval(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ResolvePossiblyDirectEval(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ResolvePossiblyDirectEval(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    // If "eval" didn't refer to the original GlobalEval, it's not a
    // direct call to eval.
    if callee.internal_op_deref_const_1a7e3().base.op_ne::<1>(
        Context::global_eval_fun(
            Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
        )
        .base
        .base,
    ) {
        return callee.internal_op_deref_const_1a7e3();
    }
    let eval_flags = args.smi_value_at(3);
    let language_mode =
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_e444d }>(eval_flags as u32);
    let private_name_lookup_skips_outer_class =
        BitField_bool_1_1::base_decode_u32_37bc9::<{ BitField_bool_1_1::base_kMask_abb4b }>(eval_flags as u32);
    let outer_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::shared(args.at::<JSFunction>(2).internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    CompileGlobalEval(
        isolate,
        args.at::<Object>(1),
        outer_info,
        language_mode,
        args.smi_value_at(4),
        args.smi_value_at(5),
        private_name_lookup_skips_outer_class,
    )
}

pub unsafe fn Runtime_PatchCompareOpBaselineCode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchCompareOpBaselineCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchCompareOpBaselineCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let compare_result = DirectHandle::<Boolean>::internal_new_T_674_f08ef(args.at::<Boolean>(1));
    TryPatchCompareOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_CompareOperationFeedback(args));
    Tagged_Object::new_TaggedImpl_1_usize(compare_result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_PatchCompareOpBaselineCodeAndThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchCompareOpBaselineCodeAndThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchCompareOpBaselineCodeAndThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    TryPatchCompareOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_CompareOperationFeedback(args));
    Isolate::ReThrow(isolate, exception.internal_op_deref_const_1a7e3())
}

pub unsafe fn Runtime_PatchBinopBaselineCode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchBinopBaselineCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchBinopBaselineCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    TryPatchBinaryOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_BinaryOperationFeedback(args));
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_PatchBinopBaselineCodeAndThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchBinopBaselineCodeAndThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchBinopBaselineCodeAndThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    TryPatchBinaryOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_BinaryOperationFeedback(args));
    Isolate::ReThrow(isolate, exception.internal_op_deref_const_1a7e3())
}

pub unsafe fn Runtime_PatchUnaryOpBaselineCode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchUnaryOpBaselineCode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchUnaryOpBaselineCode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    TryPatchUnaryOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_BinaryOperationFeedback(args));
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_PatchUnaryOpBaselineCodeAndThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PatchUnaryOpBaselineCodeAndThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PatchUnaryOpBaselineCodeAndThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::check!((*v8_flags.p()).sparkplug_plus.to_bool(), V8_Fatal, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    TryPatchUnaryOpBaselineCode(isolate, UpdateEmbeddedFeedbackAndGetCurrent_BinaryOperationFeedback(args));
    Isolate::ReThrow(isolate, exception.internal_op_deref_const_1a7e3())
}
