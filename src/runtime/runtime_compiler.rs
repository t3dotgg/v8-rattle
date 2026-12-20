// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-compiler.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, KB, NULL_ADDRESS};
use crate::lib::functional::function_106;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseFnFunction_20, optional, optional_2};
use crate::lib::string::basic_string;
use crate::lib::utility::PairStringMaybeDirectHandle;
use crate::opaque::AllowAllocationTag;
use crate::src::base::bit_field::{BitFieldBool1U32, BitFieldLanguageMode0U32};
use crate::src::base::bounds::is_in_range;
use crate::src::base::logging::{check_3, check_gt, cmp_eq_impl_tagged, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{
    Builtin, Builtins, is_typed_add_builtin, is_typed_bitwise_and_builtin, is_typed_bitwise_not_builtin,
    is_typed_bitwise_or_builtin, is_typed_bitwise_xor_builtin, is_typed_decrement_builtin, is_typed_divide_builtin,
    is_typed_equal_builtin, is_typed_exponentiate_builtin, is_typed_greater_than_builtin,
    is_typed_greater_than_or_equal_builtin, is_typed_increment_builtin, is_typed_less_than_builtin,
    is_typed_less_than_or_equal_builtin, is_typed_modulus_builtin, is_typed_multiply_builtin, is_typed_negate_builtin,
    is_typed_shift_left_builtin, is_typed_shift_right_builtin, is_typed_shift_right_logical_builtin,
    is_typed_strict_equal_builtin, is_typed_subtract_builtin,
};
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler, is_maglev_osr_enabled};
use crate::src::codegen::reloc_info::ICacheFlushMode;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{
    ACQUIRE_LOAD, ArgumentsType, BinaryOperationFeedback, BinaryOperationFeedbackTypeIndex, CompareOperationFeedback,
    CompareOperationFeedbackTypeIndex, ConcurrencyMode, DeoptimizeKind, LanguageMode, NO_SOURCE_POSITION,
    ParseRestriction, ParsingWhileDebugging, STACK_SPACE_REQUIRED_FOR_COMPILATION, is_concurrent,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::optional::ge_code_kind;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, LazyDeoptimizeReason};
use crate::src::deoptimizer::deoptimizer::{CodeValidity, Deoptimizer};
use crate::src::diagnostics::code_tracer::CodeTracerScope;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::frames::{
    JavaScriptFrame, JavaScriptStackFrameIterator, MaglevFrame, StackFrame, UnoptimizedJSFrame,
    UnoptimizedJSFrameVtable,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::logging::log::{TimerEventDeoptimizeCode, TimerEventScope, V8FileLogger};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, is_2, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_to_string};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakFixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{CastTraitsNativeContext, Object, WriteBarrierMode};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{IsBaselineCompiledScope, IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::snapshot::embedded::embedded_data::OffHeapInstructionStream;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::utils::{BytecodeOffset, print_f_io_file};

pub unsafe fn log_execution(isolate: *mut Isolate, function: DirectHandle<JSFunction>) {
    if !JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
        return;
    }
    JSDispatchTable::reset_tiering_request(
        Isolate::js_dispatch_table(isolate),
        JSFunction::dispatch_handle(function.arrow().arrow().arrow()),
    );
    let sfi =
        DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    let name = DirectHandle::<String>::from_handle(SharedFunctionInfo::debug_name(
        isolate,
        sfi,
        StrongAlias::<AllowAllocationTag, bool>::from_move(true),
    ));
    let raw_sfi = sfi.deref();
    rt::object!(
        basic_string<i8>,
        event_name = <basic_string<i8>>::construct_with_s(c"first-execution".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let kind = AbstractCode::kind(JSFunction::abstract_code(function.arrow().arrow().arrow(), isolate).arrow());
    // Not adding "-interpreter" for tooling backwards compatibility.
    if !matches!(kind, CodeKind::INTERPRETED_FUNCTION) {
        <basic_string<i8>>::add_assign_i8(event_name, b'-' as i8);
        <basic_string<i8>>::add_assign_2(event_name, code_kind_to_string(kind));
    }
    if (*V8_FLAGS.p()).log.to_bool() {
        V8FileLogger::function_event(
            Isolate::v8_file_logger(isolate),
            <basic_string<i8>>::c_str(event_name),
            Script::id(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    raw_sfi.arrow(),
                ))
                .arrow(),
            ),
            0.0,
            SharedFunctionInfo::start_position(raw_sfi.arrow()),
            SharedFunctionInfo::end_position(raw_sfi.arrow()),
            name.deref(),
        );
    }
}

pub unsafe fn get_typed_builtin_for_compare(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if is_typed_strict_equal_builtin(current_builtin) {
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
    } else if is_typed_equal_builtin(current_builtin) {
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
    } else if is_typed_less_than_builtin(current_builtin) {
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
    } else if is_typed_greater_than_builtin(current_builtin) {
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
    } else if is_typed_less_than_or_equal_builtin(current_builtin) {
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
    } else if is_typed_greater_than_or_equal_builtin(current_builtin) {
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

pub unsafe fn get_typed_builtin_for_binop(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if is_typed_add_builtin(current_builtin) {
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
    } else if is_typed_subtract_builtin(current_builtin) {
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
    } else if is_typed_multiply_builtin(current_builtin) {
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
    } else if is_typed_divide_builtin(current_builtin) {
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
    } else if is_typed_modulus_builtin(current_builtin) {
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
    } else if is_typed_exponentiate_builtin(current_builtin) {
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
    } else if is_typed_bitwise_or_builtin(current_builtin) {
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
    } else if is_typed_bitwise_xor_builtin(current_builtin) {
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
    } else if is_typed_bitwise_and_builtin(current_builtin) {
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
    } else if is_typed_shift_left_builtin(current_builtin) {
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
    } else if is_typed_shift_right_builtin(current_builtin) {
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
    } else if is_typed_shift_right_logical_builtin(current_builtin) {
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

pub unsafe fn get_typed_builtin_for_unary(hint: i32, current_builtin: Builtin) -> Builtin {
    let mut target_builtin = builtin::NoBuiltinId;
    // else
    if is_typed_increment_builtin(current_builtin) {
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
    } else if is_typed_decrement_builtin(current_builtin) {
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
    } else if is_typed_negate_builtin(current_builtin) {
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
    } else if is_typed_bitwise_not_builtin(current_builtin) {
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

pub trait UpdateEmbeddedFeedback<Feedback>: Sized {
    unsafe fn update_embedded_feedback(
        bytecode_array: Tagged<BytecodeArray>,
        feedback_offset: i32,
        new_feedback: i32,
    ) -> i32;
}

/// Merges {new_feedback} into the embedded feedback byte and returns the
/// result. Typed stubs report Combine(stub type, observed type), which can be
/// narrower than the byte if the interpreter widened it since the stub was
/// patched in, so the byte must never simply be overwritten.
#[inline(always)]
pub unsafe fn update_embedded_feedback_binary_operation_feedback(
    bytecode_array: Tagged<BytecodeArray>,
    mut feedback_offset: i32,
    new_feedback: i32,
) -> i32 {
    feedback_offset = feedback_offset.wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG);
    let merged = BinaryOperationFeedback::combine_type_index(
        BinaryOperationFeedbackTypeIndex::type_index(BytecodeArray::get(bytecode_array.arrow(), feedback_offset)),
        BinaryOperationFeedbackTypeIndex::type_index(new_feedback as u8),
    );
    BytecodeArray::set(bytecode_array.arrow(), feedback_offset, merged as u8);
    merged as i32
}

#[inline(always)]
pub unsafe fn update_embedded_feedback_compare_operation_feedback(
    bytecode_array: Tagged<BytecodeArray>,
    mut feedback_offset: i32,
    new_feedback: i32,
) -> i32 {
    feedback_offset = feedback_offset.wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG);
    let merged = CompareOperationFeedback::combine_type_index(
        CompareOperationFeedbackTypeIndex::type_index(BytecodeArray::get(bytecode_array.arrow(), feedback_offset)),
        CompareOperationFeedbackTypeIndex::type_index(new_feedback as u8),
    );
    BytecodeArray::set(bytecode_array.arrow(), feedback_offset, merged as u8);
    merged as i32
}

impl UpdateEmbeddedFeedback<BinaryOperationFeedback> for Tagged<BytecodeArray> {
    #[inline(always)]
    unsafe fn update_embedded_feedback(bytecode_array: Self, feedback_offset: i32, new_feedback: i32) -> i32 {
        update_embedded_feedback_binary_operation_feedback(bytecode_array, feedback_offset, new_feedback)
    }
}

impl UpdateEmbeddedFeedback<CompareOperationFeedback> for Tagged<BytecodeArray> {
    #[inline(always)]
    unsafe fn update_embedded_feedback(bytecode_array: Self, feedback_offset: i32, new_feedback: i32) -> i32 {
        update_embedded_feedback_compare_operation_feedback(bytecode_array, feedback_offset, new_feedback)
    }
}

#[inline(always)]
pub unsafe fn try_patch_baseline_code_impl(
    isolate: *mut Isolate,
    current_feedback: i32,
    get_typed_builtin: Option<unsafe fn(i32, Builtin) -> Builtin>,
) {
    let entry = Isolate::c_entry_fp(Isolate::thread_local_top(isolate));
    let pc_address = entry.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize) as *mut usize;
    let pc = StackFrame::read_pc(pc_address).wrapping_sub(Assembler::CALL_TARGET_ADDRESS_OFFSET as usize);
    let current = Assembler::target_address_at(pc, NULL_ADDRESS);
    // TODO(chromium:429351411): Consider using a cache.
    let current_builtin = OffHeapInstructionStream::try_lookup_code(isolate, current);
    let target_builtin: Builtin = rt::known(get_typed_builtin)(current_feedback, current_builtin);
    if target_builtin != builtin::NoBuiltinId {
        let target = Builtins::EntryOf(target_builtin, isolate);
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::for_patchable_baseline_jit(
            &raw mut jit_allocation,
            pc,
            Assembler::CALL_TARGET_ADDRESS_OFFSET as usize,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        Assembler::set_target_address_at(
            pc,
            NULL_ADDRESS,
            target,
            &raw mut jit_allocation,
            ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
        );
    }
}

#[inline(always)]
pub unsafe fn try_patch_compare_op_baseline_code(isolate: *mut Isolate, current_feedback: i32) {
    try_patch_baseline_code_impl(isolate, current_feedback, Some(get_typed_builtin_for_compare));
}

#[inline(always)]
pub unsafe fn try_patch_binary_op_baseline_code(isolate: *mut Isolate, current_feedback: i32) {
    try_patch_baseline_code_impl(isolate, current_feedback, Some(get_typed_builtin_for_binop));
}

#[inline(always)]
pub unsafe fn try_patch_unary_op_baseline_code(isolate: *mut Isolate, current_feedback: i32) {
    try_patch_baseline_code_impl(isolate, current_feedback, Some(get_typed_builtin_for_unary));
}

#[inline(always)]
pub unsafe fn update_embedded_feedback_and_get_current<Feedback: Copy>(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> i32
where
    Tagged<BytecodeArray>: UpdateEmbeddedFeedback<Feedback>,
{
    let new_feedback = args.smi_value_at(0);
    <Tagged<BytecodeArray> as UpdateEmbeddedFeedback<Feedback>>::update_embedded_feedback(
        trusted_cast::<TaggedObject, Tagged<BytecodeArray>, BytecodeArray, Object>(args.index(2)),
        rt::f64_to_i32(args.number_value_at(3)),
        new_feedback,
    )
}

pub unsafe fn runtime_compile_lazy(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_compile_lazy_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_lazy_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, (STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
        return Isolate::stack_overflow(isolate);
    }
    DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    let mut is_compiled_scope = IsCompiledScope::new();
    if !Compiler::compile(isolate, function, ClearExceptionFlag::KEEP_EXCEPTION, &raw mut is_compiled_scope) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base.base,
    )
}

pub unsafe fn runtime_install_baseline_code(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_install_baseline_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_install_baseline_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let sfi =
        DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if !JSFunction::has_feedback_vector(function.arrow().arrow().arrow()) {
        let mut is_compiled_scope = IsCompiledScope::with_shared(sfi.deref(), isolate);
        IsBaselineCompiledScope::new(sfi.deref(), isolate);
        JSFunction::create_and_attach_feedback_vector(isolate, function, &raw mut is_compiled_scope);
    }
    let baseline_code = SharedFunctionInfo::baseline_code(sfi.arrow().arrow().arrow(), ACQUIRE_LOAD);
    JSFunction::update_code_keep_tiering_requests(
        function.arrow().arrow().arrow(),
        isolate,
        baseline_code,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(baseline_code.base.base)
}

pub unsafe fn runtime_install_sfi_code(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_install_sfi_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_install_sfi_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let sfi = JSFunction::shared(function.arrow().arrow().arrow());
    let sfi_code = SharedFunctionInfo::get_code(sfi.arrow(), isolate);
    if !matches!(Code::kind(sfi_code.arrow()), CodeKind::BASELINE)
        || JSFunction::has_feedback_vector(function.arrow().arrow().arrow())
    {
        JSFunction::update_code(
            function.arrow().arrow().arrow(),
            isolate,
            sfi_code,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        return TaggedObject::from_tagged_impl(sfi_code.base.base);
    }
    // This could be the first time we are installing baseline code so we need to
    // ensure that a feedback vectors is allocated.
    let mut is_compiled_scope =
        IsCompiledScope::with_shared(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    JSFunction::create_and_attach_feedback_vector(isolate, function, &raw mut is_compiled_scope);
    let sfi_code = SharedFunctionInfo::get_code(JSFunction::shared(function.arrow().arrow().arrow()).arrow(), isolate);
    JSFunction::update_code(
        function.arrow().arrow().arrow(),
        isolate,
        sfi_code,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(sfi_code.base.base)
}

pub unsafe fn compile_optimized(
    function: DirectHandle<JSFunction>,
    mode: ConcurrencyMode,
    target_kind: CodeKind,
    isolate: *mut Isolate,
) {
    // Ensure that the tiering request is reset even if compilation fails.
    JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
    // As a pre- and post-condition of compile_optimized, the function *must* be
    // compiled, i.e. the installed InstructionStream object must not be
    // compile_lazy.
    let is_compiled_scope = IsCompiledScope::with_shared(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if !is_compiled_scope.is_compiled() {
        // This happens if the code is flushed while we still have an optimization
        // request pending (or if manually an optimization is requested on an
        // uncompiled function).
        // Instead of calling into Compiler::Compile and having to do exception
        // handling here, we reset and return and thus tail-call into compile_lazy.
        JSFunction::reset_if_code_flushed(
            function.arrow().arrow().arrow(),
            isolate,
            &mut rt::scoped(optional_2::<function_106, OptionalMoveBaseFnFunction_20>::from_nullopt_t(NULLOPT)).0,
        );
        return;
    }
    if matches!(mode, ConcurrencyMode::Concurrent) {
        // No need to start another compile job.
        if JSFunction::tiering_in_progress(function.arrow().arrow().arrow())
            || ge_code_kind(
                &JSFunction::get_active_tier(
                    function.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                ),
                &raw const target_kind,
            )
        {
            JSFunction::set_interrupt_budget(
                function.arrow().arrow().arrow(),
                isolate,
                BudgetModification::Raise,
                optional::<CodeKind>::new_code_kind(),
            );
            return;
        }
    }
    // Concurrent optimization runs on another thread, thus no additional gap.
    let gap: i32 = if is_concurrent(mode) { 0 } else { STACK_SPACE_REQUIRED_FOR_COMPILATION * KB };
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, gap as usize) {
        return;
    }
    Compiler::compile_optimized(isolate, function, mode, target_kind);
}

pub unsafe fn runtime_start_maglev_optimize_job(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_start_maglev_optimize_job_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_start_maglev_optimize_job_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    compile_optimized(function, ConcurrencyMode::Concurrent, CodeKind::MAGLEV, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_start_turbofan_optimize_job(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_start_turbofan_optimize_job_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_start_turbofan_optimize_job_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    compile_optimized(function, ConcurrencyMode::Concurrent, CodeKind::TURBOFAN_JS, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_optimize_maglev_eager(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_optimize_maglev_eager_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_maglev_eager_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    compile_optimized(function, ConcurrencyMode::Synchronous, CodeKind::MAGLEV, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_optimize_turbofan_eager(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_optimize_turbofan_eager_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_turbofan_eager_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    compile_optimized(function, ConcurrencyMode::Synchronous, CodeKind::TURBOFAN_JS, isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_mark_lazy_deoptimized_or_flushed(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_mark_lazy_deoptimized_or_flushed_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_mark_lazy_deoptimized_or_flushed_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let mut reoptimize = args.at::<Smi>(1).deref_smi().value() != 0;
    let mut is_compiled_scope =
        IsCompiledScope::with_shared(JSFunction::shared(function.arrow().arrow().arrow()), isolate);
    if !is_compiled_scope.is_compiled() {
        let check = StackLimitCheck::new(isolate);
        if StackLimitCheck::js_has_overflowed(&raw const check, (STACK_SPACE_REQUIRED_FOR_COMPILATION * KB) as usize) {
            return Isolate::stack_overflow(isolate);
        }
        if !Compiler::compile(isolate, function, ClearExceptionFlag::KEEP_EXCEPTION, &raw mut is_compiled_scope) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // In case this code was flushed we should not re-optimize it too quickly.
        reoptimize = false;
    }
    if !Code::marked_for_deoptimization(
        JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).arrow(),
    ) {
        JSFunction::reset_tiering_requests(function.arrow().arrow().arrow(), isolate);
        if reoptimize {
            // Set the budget such that we have one invocation which allows us to
            // detect if any ICs need updating before re-optimization.
            FeedbackCell::set_interrupt_budget(
                JSFunction::raw_feedback_cell(function.arrow().arrow().arrow()).arrow(),
                1,
            );
        } else {
            JSFunction::set_interrupt_budget(
                function.arrow().arrow().arrow(),
                isolate,
                BudgetModification::Reset,
                optional::<CodeKind>::from_v(CodeKind::INTERPRETED_FUNCTION),
            );
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_function_log_next_execution(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_function_log_next_execution_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_function_log_next_execution_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    log_execution(isolate, js_function);
    TaggedObject::from_tagged_impl(
        JSFunction::code(js_function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)).base.base,
    )
}

pub unsafe fn try_get_optimized_osr_code(
    isolate: *mut Isolate,
    vector: Tagged<FeedbackVector>,
    it: *const BytecodeArrayIterator,
    code_out: *mut Tagged<Code>,
) -> bool {
    let mut maybe_code = FeedbackVector::get_optimized_osr_code(
        vector.arrow(),
        isolate,
        Handle::<BytecodeArray>::new(),
        BytecodeArrayIterator::get_slot_operand(it, 2),
    );
    if maybe_code.base.base.base.base.base.has_value() {
        *code_out = *optional::<Tagged<Code>>::value_mut(&raw mut maybe_code);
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
pub unsafe fn deopt_all_osr_loops_containing_deopt_exit(
    isolate: *mut Isolate,
    function: Tagged<JSFunction>,
    deopt_exit_offset: BytecodeOffset,
) -> bool {
    if !(*V8_FLAGS.p()).use_ic.to_bool()
        || !FeedbackVector::maybe_has_optimized_osr_code(JSFunction::feedback_vector(function.arrow()).arrow())
    {
        return false;
    }
    let bytecode_array = Handle::<BytecodeArray>::with_object(
        SharedFunctionInfo::get_bytecode_array_isolate(JSFunction::shared(function.arrow()).arrow(), isolate),
        isolate,
    );
    let vector = JSFunction::feedback_vector(function.arrow());
    let mut code = <Tagged<Code>>::new();
    let mut any_marked = false;
    let mut has_maglev_code = false;
    let mut has_turbofan_code = false;
    rt::object!(it = BytecodeArrayIterator::construct(bytecode_array, 0));
    while !BytecodeArrayIterator::done(it) {
        'next: {
            // We're only interested in loop ranges.
            if !matches!(BytecodeArrayIterator::current_bytecode(it), Bytecode::JumpLoop) {
                break 'next;
            }
            let has_osr_code = try_get_optimized_osr_code(isolate, vector, it, &raw mut code);
            if has_osr_code {
                if is_in_range(
                    deopt_exit_offset.to_int(),
                    BytecodeArrayIterator::get_jump_target_offset(it),
                    BytecodeArrayIterator::current_offset(it),
                ) {
                    Code::set_marked_for_deoptimization_isolate(
                        code.arrow(),
                        isolate,
                        LazyDeoptimizeReason::EagerDeopt,
                    );
                    any_marked = true;
                } else {
                    has_turbofan_code |= Code::is_turbofanned(code.arrow());
                    has_maglev_code |= Code::is_maglevved(code.arrow());
                }
            }
        }
        BytecodeArrayIterator::advance(it);
    }
    let fbv = JSFunction::feedback_vector(function.arrow());
    if !has_maglev_code && FeedbackVector::maybe_has_maglev_osr_code(fbv.arrow()) {
        FeedbackVector::set_maybe_has_optimized_osr_code(fbv.arrow(), false, CodeKind::MAGLEV);
    }
    if !has_turbofan_code && FeedbackVector::maybe_has_turbofan_osr_code(fbv.arrow()) {
        FeedbackVector::set_maybe_has_optimized_osr_code(fbv.arrow(), false, CodeKind::TURBOFAN_JS);
    }
    any_marked
}

pub unsafe fn get_osr_offset_and_function_for_osr(
    isolate: *mut Isolate,
    osr_offset: *mut BytecodeOffset,
    function: *mut Handle<JSFunction>,
) {
    // Determine the frame that triggered the OSR request.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let frame = UnoptimizedJSFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
    *osr_offset =
        BytecodeOffset::new(((**(frame as *const *const UnoptimizedJSFrameVtable)).get_bytecode_offset)(frame));
    *function =
        handle::<Tagged<JSFunction>, JSFunction>(JavaScriptFrame::function(frame as *const JavaScriptFrame), isolate);
}

pub unsafe fn compile_optimized_osr(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    min_opt_level: CodeKind,
    osr_offset: BytecodeOffset,
) -> TaggedObject {
    let mut mode: ConcurrencyMode =
        if Isolate::concurrent_recompilation_enabled(isolate) && (*V8_FLAGS.p()).concurrent_osr.to_bool() {
            ConcurrencyMode::Concurrent
        } else {
            ConcurrencyMode::Synchronous
        };
    if Isolate::efficiency_mode_enabled(isolate) && matches!(min_opt_level, CodeKind::MAGLEV) {
        mode = ConcurrencyMode::Synchronous;
    }
    let mut result = DirectHandle::<Code>::new();
    if !Compiler::compile_optimized_osr(
        isolate,
        function,
        osr_offset,
        mode,
        if is_maglev_osr_enabled() && matches!(min_opt_level, CodeKind::MAGLEV) {
            CodeKind::MAGLEV
        } else {
            CodeKind::TURBOFAN_JS
        },
    )
    .to_handle_direct_handle(&raw mut result)
        || Code::marked_for_deoptimization(result.arrow().arrow().arrow())
    {
        // An empty result can mean one of two things:
        // 1) we've started a concurrent compilation job - everything is fine.
        // 2) synchronous compilation failed for some reason.
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // First execution logging happens in LogOrTraceOptimizedOSREntry
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_notify_deoptimized(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_notify_deoptimized_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_notify_deoptimized_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let deoptimizer = Deoptimizer::grab(isolate);
    rt::object!(timer = TimerEventScope::<TimerEventDeoptimizeCode>::construct(isolate));
    let function = Deoptimizer::function(deoptimizer);
    // For OSR the optimized code isn't installed on the function, so get the
    // code object from deoptimizer.
    let optimized_code = Deoptimizer::compiled_code(deoptimizer);
    let deopt_kind = Deoptimizer::deopt_kind(deoptimizer);
    let deopt_reason = Deoptimizer::get_deopt_info(deoptimizer).deopt_reason;
    let code_validity = Deoptimizer::code_validity(deoptimizer);
    // TODO(turbofan): We currently need the native context to materialize
    // the arguments object, but only to get to its map.
    Isolate::set_context(
        isolate,
        <Tagged<Context>>::from_tagged::<NativeContext>(JSFunction::native_context(
            Deoptimizer::function(deoptimizer).arrow().arrow().arrow(),
        )),
    );
    // Make sure to materialize objects before causing any allocation.
    Deoptimizer::materialize_heap_objects(deoptimizer);
    Deoptimizer::process_deopt_reason(deoptimizer, deopt_reason, optimized_code);
    let deopt_exit_offset = Deoptimizer::bytecode_offset_in_outermost_frame(deoptimizer);
    if !deoptimizer.is_null() {
        Deoptimizer::destroy(deoptimizer);
        Malloced::operator_delete(deoptimizer as *mut rt::c_void);
    }
    // Ensure the context register is updated for materialized objects.
    rt::local!(top_it = JavaScriptStackFrameIterator::construct(isolate));
    let top_frame = JavaScriptStackFrameIterator::frame(top_it);
    Isolate::set_context(
        isolate,
        cast::<TaggedObject, Tagged<Context>, Context, Object>(JavaScriptFrame::context(top_frame)),
    );
    if matches!(deopt_kind, DeoptimizeKind::Lazy) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    let osr_offset = Code::osr_offset(optimized_code.arrow().arrow().arrow());
    // Some deopts don't invalidate InstructionStream (e.g. lazy deopts, or when
    // preparing for OSR from Maglev to Turbofan).
    if matches!(code_validity, CodeValidity::Unaffected) {
        // If there's a turbolevved inner OSR loop and a maglevved outer OSR loop,
        // force the outer loop to be turbolevved.
        //
        // Otherwise we're stuck in a state where the outer loop is maglevved and
        // the inner loop is turbolevved, and we deopt the inner loop at every outer
        // loop backedge.
        let mut outer_loop_osr_offset = BytecodeOffset::none();
        if (*V8_FLAGS.p()).turbolev.to_bool() && matches!(deopt_reason, DeoptimizeReason::OSREarlyExit) {
            check_gt!(
                deopt_exit_offset.to_int(),
                osr_offset.to_int(),
                c"deopt_exit_offset.ToInt() > osr_offset.ToInt()"
            );
            if matches!(Code::kind(optimized_code.arrow().arrow().arrow()), CodeKind::TURBOFAN_JS)
                && Deoptimizer::get_outermost_outer_loop_with_code_kind(
                    isolate,
                    function.deref(),
                    osr_offset,
                    CodeKind::MAGLEV,
                    &raw mut outer_loop_osr_offset,
                )
            {
                compile_optimized_osr(
                    isolate,
                    DirectHandle::<JSFunction>::from_handle(handle::<Tagged<JSFunction>, JSFunction>(
                        function.deref(),
                        isolate,
                    )),
                    CodeKind::TURBOFAN_JS,
                    outer_loop_osr_offset,
                );
            }
        }
        // Expedite tiering of the main function if we tier in OSR.
        if matches!(deopt_reason, DeoptimizeReason::PrepareForOnStackReplacement)
            && JSFunction::active_tier_is_maglev(
                function.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            )
        {
            TieringManager::mark_for_turbo_fan_optimization(Isolate::tiering_manager(isolate), function.deref());
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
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
    if !Code::marked_for_deoptimization(optimized_code.arrow().arrow().arrow()) {
        Code::set_marked_for_deoptimization_isolate(
            optimized_code.arrow().arrow().arrow(),
            isolate,
            LazyDeoptimizeReason::EagerDeopt,
        );
        any_marked = true;
    }
    if osr_offset.is_none() {
        if deopt_all_osr_loops_containing_deopt_exit(isolate, function.deref(), deopt_exit_offset) {
            any_marked = true;
        }
    }
    if any_marked {
        Deoptimizer::deoptimize_marked_code(isolate);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_observe_node(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_observe_node_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_observe_node_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // The %ObserveNode intrinsic only tracks the changes to an observed node in
    // code compiled by TurboFan.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    obj.deref_object()
}

pub unsafe fn runtime_verify_type(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_verify_type_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_verify_type_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // %verify_type has no effect in the interpreter.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    obj.deref_object()
}

pub unsafe fn runtime_check_turboshaft_type_of(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_check_turboshaft_type_of_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_turboshaft_type_of_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    // %check_turboshaft_type_of has no effect in the interpreter.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    obj.deref_object()
}

pub unsafe fn runtime_compile_optimized_osr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_compile_optimized_osr_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_optimized_osr_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut osr_offset = BytecodeOffset::none();
    let mut function = Handle::<JSFunction>::new();
    get_osr_offset_and_function_for_osr(isolate, &raw mut osr_offset, &raw mut function);
    compile_optimized_osr(isolate, DirectHandle::<JSFunction>::from_handle(function), CodeKind::MAGLEV, osr_offset)
}

pub unsafe fn compile_optimized_osr_from_maglev(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    osr_offset: BytecodeOffset,
) -> TaggedObject {
    // This path is only relevant for tests (all production configurations enable
    // concurrent OSR). It's quite subtle, if interested read on:
    if !Isolate::concurrent_recompilation_enabled(isolate) || !(*V8_FLAGS.p()).concurrent_osr.to_bool() {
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
        if (*V8_FLAGS.p()).trace_osr.to_bool() {
            rt::scoped!(CodeTracerScope, scope = CodeTracerScope::new(Isolate::get_code_tracer(isolate)));
            print_f_io_file(CodeTracerScope::file(&raw const scope), c"[OSR - Tiering from Maglev to Turbofan failed because concurrent_osr is disabled. function: %s, osr offset: %d]\n".as_ptr(), rt::va!(rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow().arrow())).0.get(), osr_offset.to_int()));
        }
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    if Isolate::efficiency_mode_enabled(isolate) || Isolate::battery_saver_mode_enabled(isolate) {
        FeedbackVector::reset_osr_urgency(JSFunction::feedback_vector(function.arrow().arrow().arrow()).arrow());
        JSFunction::set_interrupt_budget(
            function.arrow().arrow().arrow(),
            isolate,
            BudgetModification::Raise,
            optional::<CodeKind>::new_code_kind(),
        );
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    compile_optimized_osr(isolate, function, CodeKind::TURBOFAN_JS, osr_offset)
}

pub unsafe fn runtime_compile_optimized_osr_from_maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_compile_optimized_osr_from_maglev_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_optimized_osr_from_maglev_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let osr_offset = BytecodeOffset::new(args.positive_smi_value_at(0) as i32);
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
    let function = direct_handle_tagged::<Tagged<JSFunction>, JSFunction>(
        JavaScriptFrame::function(frame as *const JavaScriptFrame),
        isolate,
    );
    compile_optimized_osr_from_maglev(isolate, function, osr_offset)
}

pub unsafe fn runtime_compile_optimized_osr_from_maglev_inlined(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_compile_optimized_osr_from_maglev_inlined_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_compile_optimized_osr_from_maglev_inlined_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let osr_offset = BytecodeOffset::new(args.positive_smi_value_at(0) as i32);
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(1));
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let frame = MaglevFrame::cast(JavaScriptStackFrameIterator::frame(it) as *mut StackFrame);
    if function.deref().base.base.ne(JavaScriptFrame::function(frame as *const JavaScriptFrame).base.base) {
        // We are OSRing an inlined function. Mark the top frame one for
        // optimization.
        if !JSFunction::active_tier_is_turbofan(
            JavaScriptFrame::function(frame as *const JavaScriptFrame).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) {
            TieringManager::mark_for_turbo_fan_optimization(
                Isolate::tiering_manager(isolate),
                JavaScriptFrame::function(frame as *const JavaScriptFrame),
            );
        }
    }
    compile_optimized_osr_from_maglev(isolate, function, osr_offset)
}

pub unsafe fn runtime_log_or_trace_optimized_osr_entry(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_log_or_trace_optimized_osr_entry_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_log_or_trace_optimized_osr_entry_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).log_or_trace_osr, c"v8_flags.log_or_trace_osr");
    let mut osr_offset = BytecodeOffset::none();
    let mut function = Handle::<JSFunction>::new();
    get_osr_offset_and_function_for_osr(isolate, &raw mut osr_offset, &raw mut function);
    if (*V8_FLAGS.p()).trace_osr.to_bool() {
        print_f_io_file(
            CodeTracerScope::file(&rt::scoped(CodeTracerScope::new(Isolate::get_code_tracer(isolate))).0),
            c"[OSR - entry. function: %s, osr offset: %d]\n".as_ptr(),
            rt::va!(rt::scoped(JSFunction::debug_name_c_str(function.arrow().arrow())).0.get(), osr_offset.to_int()),
        );
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn compile_global_eval(
    isolate: *mut Isolate,
    source_object: Handle<Object>,
    outer_info: DirectHandle<SharedFunctionInfo>,
    language_mode: LanguageMode,
    eval_scope_info_index: i32,
    eval_position: i32,
    private_name_lookup_skips_outer_class: bool,
) -> TaggedObject {
    let native_context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    // Check if native context allows code generation from
    // strings. Throw an exception if it doesn't.
    let PairStringMaybeDirectHandle { first: source, second: unknown_object } =
        Compiler::validate_dynamic_compilation_source(isolate, native_context, source_object, false);
    // If the argument is an unhandled string time, bounce to GlobalEval.
    if unknown_object {
        return TaggedObject::from_tagged_impl(
            Context::global_eval_fun(native_context.arrow().arrow().arrow() as *const Context).base.base,
        );
    }
    if source.is_null() {
        let error_message = Context::error_message_for_code_generation_from_strings(
            native_context.arrow().arrow().arrow() as *mut Context,
        );
        let mut error = DirectHandle::<Object>::new();
        let maybe_error =
            MaybeDirectHandle::<Object>::from_handle::<JSObject>(Factory::new_eval_error_with_args_object(
                Isolate::factory(isolate),
                MessageTemplate::CodeGenFromStrings,
                error_message,
            ));
        if maybe_error.to_handle(&raw mut error) {
            Isolate::throw(isolate, error.deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Deal with a normal eval call with a string argument. Compile it
    // and return the compiled function bound in the local context.
    let mut compiled = DirectHandle::<JSFunction>::new();
    let context = DirectHandle::<Context>::with_object(Isolate::context(isolate), isolate);
    if !is_2::<Context, TaggedHeapObject, NativeContext, CastTraitsNativeContext, ()>(context.deref()) {
        let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            outer_info.arrow().arrow().arrow(),
        ));
        let array = Script::infos(script.arrow());
        let mut stored_info = <Tagged<ScopeInfo>>::new();
        if <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
            array.arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
            eval_scope_info_index as u32,
        )
        .base
        .get_heap_object_if_weak_isolate(isolate, &raw mut stored_info as *mut TaggedHeapObject)
        {
            let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(
                stored_info,
                Context::scope_info(context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"stored_info == context->scope_info()");
        } else {
            let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(
                SharedFunctionInfo::get_outer_scope_info(outer_info.arrow().arrow().arrow()),
                Context::scope_info(context.arrow().arrow().arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"outer_info->GetOuterScopeInfo() == context->scope_info()");
        }
    }
    if !Compiler::get_function_from_eval(
        isolate,
        source.to_handle_checked(),
        outer_info,
        context,
        language_mode,
        COMPILE_GLOBAL_EVAL_RESTRICTION,
        NO_SOURCE_POSITION,
        eval_position,
        ParsingWhileDebugging::No,
        private_name_lookup_skips_outer_class,
    )
    .to(&raw mut compiled)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(compiled.deref().base.base)
}

/// Deal with a normal eval call with a string argument. Compile it
/// and return the compiled function bound in the local context.
pub const COMPILE_GLOBAL_EVAL_RESTRICTION: ParseRestriction = ParseRestriction::NO_PARSE_RESTRICTION;

pub unsafe fn runtime_resolve_possibly_direct_eval(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_resolve_possibly_direct_eval_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_resolve_possibly_direct_eval_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    // If "eval" didn't refer to the original GlobalEval, it's not a
    // direct call to eval.
    if callee.deref_object().base.ne(Context::global_eval_fun(
        Isolate::native_context(isolate).arrow().arrow() as *const Context
    )
    .base
    .base)
    {
        return callee.deref_object();
    }
    let eval_flags = args.smi_value_at(3);
    let language_mode =
        BitFieldLanguageMode0U32::decode_u32_13::<{ BitFieldLanguageMode0U32::MASK_LANGUAGE_MODE }>(eval_flags as u32);
    let private_name_lookup_skips_outer_class =
        BitFieldBool1U32::decode::<{ BitFieldBool1U32::MASK_BOOL }>(eval_flags as u32);
    let outer_info = DirectHandle::<SharedFunctionInfo>::with_object(
        JSFunction::shared(args.at::<JSFunction>(2).arrow().arrow()),
        isolate,
    );
    compile_global_eval(
        isolate,
        args.at::<Object>(1),
        outer_info,
        language_mode,
        args.smi_value_at(4),
        args.smi_value_at(5),
        private_name_lookup_skips_outer_class,
    )
}

pub unsafe fn runtime_patch_compare_op_baseline_code(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_compare_op_baseline_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_compare_op_baseline_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let compare_result = DirectHandle::<Boolean>::from_handle(args.at::<Boolean>(1));
    try_patch_compare_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<CompareOperationFeedback>(args),
    );
    TaggedObject::from_tagged_impl(compare_result.deref().base.base)
}

pub unsafe fn runtime_patch_compare_op_baseline_code_and_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_compare_op_baseline_code_and_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_compare_op_baseline_code_and_throw_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    try_patch_compare_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<CompareOperationFeedback>(args),
    );
    Isolate::re_throw(isolate, exception.deref_object())
}

pub unsafe fn runtime_patch_binop_baseline_code(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_binop_baseline_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_binop_baseline_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let result = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    try_patch_binary_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<BinaryOperationFeedback>(args),
    );
    result.deref_object()
}

pub unsafe fn runtime_patch_binop_baseline_code_and_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_binop_baseline_code_and_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_binop_baseline_code_and_throw_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    try_patch_binary_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<BinaryOperationFeedback>(args),
    );
    Isolate::re_throw(isolate, exception.deref_object())
}

pub unsafe fn runtime_patch_unary_op_baseline_code(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_unary_op_baseline_code_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_unary_op_baseline_code_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let result = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    try_patch_unary_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<BinaryOperationFeedback>(args),
    );
    result.deref_object()
}

pub unsafe fn runtime_patch_unary_op_baseline_code_and_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_patch_unary_op_baseline_code_and_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_patch_unary_op_baseline_code_and_throw_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    check_3!((*V8_FLAGS.p()).sparkplug_plus, c"v8_flags.sparkplug_plus");
    let exception = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    try_patch_unary_op_baseline_code(
        isolate,
        update_embedded_feedback_and_get_current::<BinaryOperationFeedback>(args),
    );
    Isolate::re_throw(isolate, exception.deref_object())
}
