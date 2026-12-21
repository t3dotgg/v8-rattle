// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/x64/builtins-x64.cc

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_SETTER_CALLBACK_TAG,
    CppHeapPointerTagRange, FUNCTION_TEMPLATE_INFO_CALLBACK_TAG, HEAP_OBJECT_TAG, NULL_ADDRESS,
    pointer_compression_is_enabled,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::ne;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::base::bit_field::BitField;
use crate::src::base::iterator::{reversed, reversed_array};
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::numbers::double::Double;
use crate::src::builtins::builtins::{
    Builtin, Builtins, CallOrConstructMode, ForwardWhichFrame, Generate, InterpreterEntryTrampolineMode,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1611_VALUE, SOURCE_LOCATION_IMPL_1857_VALUE, SOURCE_LOCATION_IMPL_556_VALUE,
};
use crate::src::builtins::copies::src::base::logging::cmp_eq_impl_register;
use crate::src::builtins::copies::src::codegen::x64::macro_assembler_x64::{
    DECODE_FIELD_MASK_CODE_KIND, DECODE_FIELD_MASK_FUNCTION_KIND, DECODE_FIELD_SHIFT_CODE_KIND,
    DECODE_FIELD_SHIFT_FUNCTION_KIND,
};
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::codegen::assembler::SlotDescriptor;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType, eq};
use crate::src::codegen::interface_descriptors::{
    BaselineOutOfLinePrologueDescriptorParameterIndices, CallApiCallbackGenericDescriptor,
    CallApiCallbackOptimizedDescriptor, CallApiGetterDescriptor, CallApiSetterDescriptor, FirstInvalidRegisterHelper,
    FirstInvalidRegisterHelper_2, OnStackReplacementDescriptor, OnStackReplacementDescriptorParameterIndices,
    RunMicrotasksDescriptor, StaticCallInterfaceDescriptor, WasmFXResumeDescriptor, WasmFXResumeThrowDescriptor,
    WasmFXResumeThrowRefDescriptor, WasmFXReturnDescriptor, WasmFXSuspendDescriptor, WasmFXSwitchDescriptor,
    WasmHandleStackOverflowDescriptor, WasmJSToWasmWrapperDescriptor, WriteBarrierDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{
    AllowExternalCallThatCantCauseGC, ArgumentAdaptionMode, ComparisonMode, FrameScope, InvokeType, JumpMode,
    NoRootArrayScope, ReadOnlyCheck, SetIsolateDataSlots, SmiCheck,
};
use crate::src::codegen::macro_assembler_base::HardAbortScope;
use crate::src::codegen::register::{add_argument_padding_slots, are_aliased};
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::STACK_SAVED_SAVED_FP_SIZE;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, ScaleFactor};
use crate::src::codegen::x64::macro_assembler_x64::{
    IsolateRootLocation, MacroAssembler, PushArrayOrder, StackArgumentsAccessor, StackLimitKind,
    call_api_function_and_return, exit_frame_stack_slot_operand, field_mem_operand, field_operand,
    field_operand_register, field_operand_tagged_register,
};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, C_ARG_REGS, INTERPRETER_ACCUMULATOR_REGISTER, INTERPRETER_BYTECODE_ARRAY_REGISTER,
    INTERPRETER_BYTECODE_OFFSET_REGISTER, INTERPRETER_DISPATCH_TABLE_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
    JAVA_SCRIPT_CALL_CODE_START_REGISTER, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER,
    JAVA_SCRIPT_CALL_EXTRA_ARG1_REGISTER, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER, JAVA_SCRIPT_CALL_TARGET_REGISTER,
    JS_FUNCTION_REGISTER, NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, R10, R11, R12, R13, R14, R15, R8, R9, RAX, RBP, RBX,
    RCX, RDI, RDX, RETURN_REGISTER0, RETURN_REGISTER1, ROOT_REGISTER, RSI, RSP, Register, SCRATCH_DOUBLE_REG,
    SCRATCH_REGISTER, TaggedRegister, WASM_IMPLICIT_ARG_REGISTER, WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER,
    XMMRegister, reassign_register,
};
use crate::src::common::globals::{
    ArgvMode, BYTE_SIZE, CallApiCallbackMode, ConvertReceiverMode, DOUBLE_SIZE, DeoptimizeKind,
    FUNCTION_ENTRY_BYTECODE_OFFSET, InterpreterPushArgsMode, PC_ON_STACK_SIZE, SIMD128_SIZE, SYSTEM_POINTER_SIZE,
    SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, TAGGED_SIZE, ZAP_VALUE, js_parameter_count, kDontAdaptArgumentsSentinel,
    kJSArgcReceiverSlots,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::FrameDescription;
use crate::src::execution::frame_constants::{
    ApiAccessorExitFrameConstants, ApiCallbackExitFrameConstants, BaselineFrameConstants,
    BuiltinContinuationFrameConstants, CommonFrameConstants, ConstructFrameConstants, ExitFrameConstants,
    FastConstructFrameConstants, InterpreterFrameConstants, JSToWasmWrapperFrameConstants, StandardFrameConstants,
    TypedFrameConstants, UnoptimizedFrameConstants, WasmFrameConstants, WasmJspiFrameConstants,
};
use crate::src::execution::frames::{JsFrameMarker, StackFrame, StackFrameType};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::execution::x64::frame_constants_x64::{
    EntryFrameConstants, PUSHED_FP_REGS_STATIC, PUSHED_GP_REGS_STATIC, WasmDebugBreakFrameConstants,
    WasmLiftoffSetupFrameConstants,
};
use crate::src::flags::flags::FlagValues;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    FulfillPromiseDescriptor, RejectPromiseDescriptor, WasmThrowRefDescriptor,
};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::code_entrypoint_tag::JS_ENTRYPOINT_TAG;
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::sandbox::trusted_pointer_tag::{CODE_TRUSTED_POINTER_TAG, WASM_SUSPENDER_TRUSTED_POINTER_TAG};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_assembler_defs::LIFTOFF_FRAME_SETUP_FUNCTION_REG;
use crate::src::wasm::module_instantiate::Promise;
use crate::src::wasm::stacks::{STACK_FP_OFFSET, STACK_PARENT_OFFSET, STACK_PC_OFFSET, STACK_SP_OFFSET, StackMemory};
use crate::src::wasm::wasm_constants::OSR_TARGET_OFFSET;
use crate::src::wasm::wasm_linkage::{FP_PARAM_REGISTERS, FP_RETURN_REGISTERS, GP_PARAM_REGISTERS, GP_RETURN_REGISTERS};
use crate::src::wasm::wasm_objects::{
    OnResume, WasmImportData, WasmResumeData, WasmSuspenderObject, WasmTrustedInstanceData,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl Generate {
    // For interpreter_entry_return_pc_offset. TODO(jkummerow): Drop.

    pub unsafe fn Adaptor(masm: *mut MacroAssembler, formal_parameter_count: i32, address: usize) {
        let masm = Ptr::new(masm);
        masm.code_entry();
        masm.load_address(
            JAVA_SCRIPT_CALL_EXTRA_ARG1_REGISTER,
            ExternalReference::create_usize(address, ExternalReferenceType::BUILTIN_CALL),
        );
        masm.tail_call_builtin(Builtins::AdaptorWithBuiltinExitFrame(formal_parameter_count));
    }
}

pub const RECEIVER_ON_STACK_SIZE: i32 = SYSTEM_POINTER_SIZE;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArgumentsElementType {
    /// Push arguments as they are.
    Raw,
    /// Dereference arguments before pushing.
    Handle,
}

pub unsafe fn generate_push_arguments(
    masm: Ptr<MacroAssembler>,
    array: Register,
    argc: Register,
    scratch: Register,
    element_type: ArgumentsElementType,
) {
    // DCHECK(!are_aliased(array, argc, scratch, SCRATCH_REGISTER));
    let counter = scratch;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    masm.leaq(counter, {
        rt::local!(v = Operand::construct(argc, -kJSArgcReceiverSlots));
        *v
    });
    masm.jmp(entry.p(), LabelDistance::Far);
    masm.bind(loop_.p());
    rt::local!(value = Operand::construct_with_index(array, counter, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
    if matches!(element_type, ArgumentsElementType::Handle) {
        Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, *value);
        rt::local!(t = Operand::construct(SCRATCH_REGISTER, 0));
        *value.m() = *t;
    }
    masm.push_operand(*value);
    masm.bind(entry.p());
    masm.decq(counter);
    masm.j(Condition::GreaterEqual, loop_.p(), LabelDistance::Near);
}

pub unsafe fn generate_js_builtins_construct_stub_helper(masm: Ptr<MacroAssembler>) {
    // ----------- S t a t e -------------
    //  -- rax: number of arguments
    //  -- rdi: constructor function
    //  -- rdx: new target
    //  -- rsi: context
    // -----------------------------------

    let mut stack_overflow = Label::new();
    masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Far);
    // Enter a construct frame.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::CONSTRUCT));
        // Preserve the incoming parameters on the stack.
        masm.push_register(RSI);
        masm.push_register(RAX);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // invoke_function.

        // Set up pointer to first argument (skip receiver).
        masm.leaq(RBX, {
            rt::local!(
                v = Operand::construct(RBP, CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + SYSTEM_POINTER_SIZE)
            );
            *v
        });
        // Copy arguments to the expression stack.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        generate_push_arguments(masm, RBX, RAX, RCX, ArgumentsElementType::Raw);
        // The receiver for the builtin/api call.
        masm.push_root(RootIndex::TdzHoleValue);
        // Call the function.
        // rax: number of arguments (untagged)
        // rdi: constructor function
        // rdx: new target
        masm.invoke_function(RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        // Restore arguments count from the frame.
        Assembler::movq::<Register, Operand>(&*masm, RBX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        // Leave construct frame.
    }
    // Remove caller arguments from the stack and return.
    masm.drop_arguments_with_scratch(RBX, RCX);
    Assembler::ret(&*masm, 0);
    masm.bind(stack_overflow.p());
    let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
    masm.call_runtime(FunctionId::ThrowStackOverflow);
    masm.int3(); // This should be unreachable.
}

/// This code needs to be present in all continuations pushed onto the
/// stack during the deoptimization process. It is part of a scheme to ensure
/// that the return address immediately after the call to
/// Builtin::kAdaptShadowStackForDeopt is present on the hardware shadow stack.
/// Below, you'll see that this call is unconditionally jumped over. However,
/// during deoptimization, the address of the call is jumped to directly
/// and executed. The end result being that later, returning to that address
/// after the call will be successful because the user stack and the
/// shadow stack will be found to match perfectly.
pub unsafe fn generate_call_to_adapt_shadow_stack_for_deopt(masm: Ptr<MacroAssembler>, add_jump: bool) {}

impl Generate {
    /// The construct stub for ES5 constructor functions and ES6 class constructors.
    pub unsafe fn JSConstructStubGeneric(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax: number of arguments (untagged)
        //  -- rdi: constructor function
        //  -- rdx: new target
        //  -- rsi: context
        //  -- sp[...]: constructor arguments
        // -----------------------------------

        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        // Enter a construct frame.
        masm.enter_frame(StackFrame::CONSTRUCT);
        let mut post_instantiation_deopt_entry = Label::new();
        let mut not_create_implicit_receiver = Label::new();
        // Preserve the incoming parameters on the stack.
        masm.push_register(RSI);
        masm.push_register(RAX);
        masm.push_register(RDI);
        masm.push_root(RootIndex::TheHoleValue);
        masm.push_register(RDX);
        // ----------- S t a t e -------------
        //  --         sp[0*SYSTEM_POINTER_SIZE]: new target
        //  --         sp[1*SYSTEM_POINTER_SIZE]: padding
        //  -- rdi and sp[2*SYSTEM_POINTER_SIZE]: constructor function
        //  --         sp[3*SYSTEM_POINTER_SIZE]: argument count
        //  --         sp[4*SYSTEM_POINTER_SIZE]: context
        // -----------------------------------

        let shared_function_info = TaggedRegister::new(RBX);
        masm.load_tagged_field_tagged_register(
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        masm.movl::<Register, Operand>(
            RBX,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
        );
        masm.decode_field::<{ DECODE_FIELD_SHIFT_FUNCTION_KIND }, { DECODE_FIELD_MASK_FUNCTION_KIND }>(RBX);
        masm.jump_if_is_in_range(
            RBX,
            FunctionKind::DefaultDerivedConstructor as u32,
            FunctionKind::DerivedConstructor as u32,
            not_create_implicit_receiver.p(),
            LabelDistance::Near,
        );
        // If not derived class constructor: Allocate the new receiver object.
        masm.call_builtin(builtin::FastNewObject);
        masm.jmp(post_instantiation_deopt_entry.p(), LabelDistance::Near);
        // Else: use TdzHoleValue as receiver for constructor call
        masm.bind(not_create_implicit_receiver.p());
        masm.load_root(RAX, RootIndex::TdzHoleValue);
        // ----------- S t a t e -------------
        //  -- rax                          implicit receiver
        //  -- Slot 4 / sp[0*SYSTEM_POINTER_SIZE]  new target
        //  -- Slot 3 / sp[1*SYSTEM_POINTER_SIZE]  padding
        //  -- Slot 2 / sp[2*SYSTEM_POINTER_SIZE]  constructor function
        //  -- Slot 1 / sp[3*SYSTEM_POINTER_SIZE]  number of arguments
        //  -- Slot 0 / sp[4*SYSTEM_POINTER_SIZE]  context
        // -----------------------------------
        masm.bind(post_instantiation_deopt_entry.p());
        // Restore new target.
        masm.pop(RDX);
        // Push the allocated receiver to the stack.
        masm.push_register(RAX);
        // We need two copies because we may have to return the original one
        // and the calling conventions dictate that the called function pops the
        // receiver. The second copy is pushed after the arguments, we saved in r8
        // since rax needs to store the number of arguments before
        // InvokingFunction.
        Assembler::movq::<Register, Register>(&*masm, R8, RAX);
        // Set up pointer to first argument (skip receiver).
        masm.leaq(RBX, {
            rt::local!(
                v = Operand::construct(RBP, CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + SYSTEM_POINTER_SIZE)
            );
            *v
        });
        // Restore constructor function and argument count.
        Assembler::movq::<Register, Operand>(&*masm, RDI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONSTRUCTOR_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        // Check if we have enough stack space to push all arguments.
        // Argument count in rax.
        let mut stack_overflow = Label::new();
        masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Far);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // invoke_function.

        // Copy arguments to the expression stack.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        generate_push_arguments(masm, RBX, RAX, RCX, ArgumentsElementType::Raw);
        // Push implicit receiver.
        masm.push_register(R8);
        // Call the function.
        masm.invoke_function(RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 section 13.2.2-7
        // on page 74.
        let mut use_receiver = Label::new();
        let mut do_throw = Label::new();
        let mut leave_and_return = Label::new();
        let mut check_result = Label::new();
        // If the result is undefined, we'll use the implicit receiver. Otherwise we
        // do a smi check and fall through to check if the return value is a valid
        // receiver.
        // With 16-byte stack alignment the code in between grows (padding around
        // calls and alignment checks), so these jumps may no longer be near.
        let result_check_distance = LabelDistance::Near;
        masm.jump_if_not_root(RAX, RootIndex::UndefinedValue, check_result.p(), result_check_distance);
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        masm.bind(use_receiver.p());
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RSP, 0 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.jump_if_root(RAX, RootIndex::TdzHoleValue, do_throw.p(), result_check_distance);
        masm.bind(leave_and_return.p());
        // Restore the arguments count.
        Assembler::movq::<Register, Operand>(&*masm, RBX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        masm.leave_frame(StackFrame::CONSTRUCT);
        // Remove caller arguments from the stack and return.
        masm.drop_arguments_with_scratch(RBX, RCX);
        Assembler::ret(&*masm, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        masm.bind(check_result.p());
        masm.jump_if_smi(RAX, use_receiver.p(), LabelDistance::Near);
        // Check if the type of the result is not an object in the ECMA sense.
        masm.jump_if_js_any_is_not_primitive(
            RAX,
            RCX,
            leave_and_return.p(),
            LabelDistance::Near,
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
        );
        masm.jmp(use_receiver.p(), LabelDistance::Far);
        masm.bind(do_throw.p());
        // Restore context from the frame.
        Assembler::movq::<Register, Operand>(&*masm, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        masm.call_runtime(FunctionId::ThrowConstructorReturnedNonObject);
        // We don't return here.
        masm.int3();
        masm.bind(stack_overflow.p());
        // Restore the context from the frame.
        Assembler::movq::<Register, Operand>(&*masm, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        masm.call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
        // Since the address below is returned into instead of being called directly,
        // special code to get that address on the shadow stack is necessary to avoid
        // a security exception.
        generate_call_to_adapt_shadow_stack_for_deopt(masm, false);
        // Deoptimizer enters here.
        masm.isolate().heap_mut().set_construct_stub_create_deopt_pc_offset_i32(masm.pc_offset());
        masm.jmp(post_instantiation_deopt_entry.p(), LabelDistance::Near);
    }

    pub unsafe fn JSBuiltinsConstructStub(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_builtins_construct_stub_helper(masm);
    }

    pub unsafe fn ConstructedNonConstructable(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        masm.push_register(RDI);
        masm.call_runtime(FunctionId::ThrowConstructedNonConstructable);
    }
}

/// Called with the native C calling convention. The corresponding function
/// signature is either:
///   using JSEntryFunction = GeneratedCode<address(
///       Address root_register_value, Address new_target, Address target,
///       Address receiver, intptr_t argc, Address** argv)>;
/// or
///   using JSEntryFunction = GeneratedCode<address(
///       Address root_register_value, MicrotaskQueue* microtask_queue)>;
pub unsafe fn generate_js_entry_variant(masm: Ptr<MacroAssembler>, type_: StackFrameType, entry_trampoline: Builtin) {
    let mut invoke = Label::new();
    let mut handler_entry = Label::new();
    let mut exit = Label::new();
    let mut not_outermost_js = Label::new();
    let mut not_outermost_js_2 = Label::new();
    {
        let _uninitialized_root_register = rt::scoped(NoRootArrayScope::new(masm));
        // Set up the frame.
        //
        // Note: at this point we are entering V8-generated code from C++ and thus
        // rbp can be an arbitrary value (-fomit-frame-pointer). Since V8 still
        // needs to know where the next interesting frame is for the purpose of
        // stack walks, we instead push the stored EXIT frame fp
        // (IsolateAddressId::kCEntryFPAddress) below to a dedicated slot.
        masm.record_cfi(string_view::of(c".cfi_startproc"));
        masm.pushq(RBP);
        Assembler::movq::<Register, Register>(&*masm, RBP, RSP);
        // The layout of the stack at this point is:
        // [rbp + 8]  : Return address of js_entry back to C++ (Invoke).
        // [rbp]      : Saved rbp of the caller (Invoke).
        //
        // We lock the CFA to rbp + 16.
        // We tell GDB that the saved rbp is at cfa - 16 (which is [rbp]).
        masm.record_cfi(string_view::of(c".cfi_def_cfa rbp, 16"));
        masm.record_cfi(string_view::of(c".cfi_offset rbp, -16"));
        // Push the stack frame type.
        masm.push_immediate(Immediate::new(StackFrame::type_to_marker(type_)));
        // Reserve a slot for the context. It is filled after the root register has
        // been set up.
        masm.allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
        // Save callee-saved registers (X64/X32/Win64 calling conventions).
        masm.pushq(R12);
        masm.pushq(R13);
        masm.pushq(R14);
        masm.pushq(R15);
        masm.pushq(RBX);
        // Initialize the root register.
        // C calling convention. The first argument is passed in C_ARG_REGS[0].
        Assembler::movq::<Register, Register>(&*masm, ROOT_REGISTER, C_ARG_REGS.p()[0]);
        // Initialize the pointer cage base register.
        masm.load_root_relative(PTR_COMPR_CAGE_BASE_REGISTER, IsolateData::cage_base_offset());
    }
    // Save copies of the top frame descriptor on the stack.
    let c_entry_fp_operand = masm.as_mem_operand(IsolateFieldId::CEntryFP);
    const { assert!(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET == -3 * SYSTEM_POINTER_SIZE + -5 * SYSTEM_POINTER_SIZE) };
    masm.push_operand(c_entry_fp_operand);
    // Clear c_entry_fp, now we've pushed its previous value to the stack.
    // If the c_entry_fp is not already zero and we don't clear it, the
    // StackFrameIteratorForProfiler will assume we are executing C++ and miss
    // the JS frames on top.
    // Do the same for the fast C call fp and pc.
    masm.move_operand_isize(c_entry_fp_operand, 0);
    let fast_c_call_fp_operand = masm.as_mem_operand(IsolateFieldId::FastCCallCallerFP);
    masm.push_operand(fast_c_call_fp_operand);
    masm.move_operand_isize(fast_c_call_fp_operand, 0);
    let fast_c_call_pc_operand = masm.as_mem_operand(IsolateFieldId::FastCCallCallerPC);
    masm.push_operand(fast_c_call_pc_operand);
    masm.move_operand_isize(fast_c_call_pc_operand, 0);
    // Store the context address in the previously-reserved slot.
    let context_operand = masm.as_mem_operand(IsolateFieldId::Context);
    Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, context_operand);
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, OFFSET_TO_CONTEXT_SLOT));
            *v
        },
        SCRATCH_REGISTER,
    );
    // If this is the outermost JS call, set js_entry_sp value.
    let js_entry_sp_operand = masm.as_mem_operand(IsolateFieldId::JSEntrySP);
    Assembler::movq::<Register, Operand>(&*masm, RAX, js_entry_sp_operand);
    masm.testq_register::<Register>(RAX, RAX);
    masm.j(Condition::NOT_ZERO, not_outermost_js.p(), LabelDistance::Far);
    masm.push_immediate(Immediate::new(JsFrameMarker::OUTERMOST_JSENTRY_FRAME as i32));
    Assembler::movq::<Register, Register>(&*masm, RAX, RBP);
    Assembler::movq::<Operand, Register>(&*masm, js_entry_sp_operand, RAX);
    let mut cont = Label::new();
    masm.jmp(cont.p(), LabelDistance::Far);
    masm.bind(not_outermost_js.p());
    masm.push_immediate(Immediate::new(JsFrameMarker::INNER_JSENTRY_FRAME as i32));
    masm.bind(cont.p());
    // Jump to a faked try block that does the invoke, with a faked catch
    // block that sets the exception.
    masm.jmp(invoke.p(), LabelDistance::Far);
    masm.bind_exception_handler(handler_entry.p());
    // Exception handlers are always invoked in sandboxed execution mode, but
    // this code runs unsandboxed, so here we need to manually exit_sandbox().
    masm.exit_sandbox();
    // Store the current pc as the handler offset. It's used later to create the
    // handler table.
    masm.isolate().builtins().SetJSEntryHandlerOffset(handler_entry.pos());
    // Caught exception: Store result (exception) in the exception
    // field in the JSEnv and return a failure sentinel.
    Assembler::movq::<Operand, Register>(&*masm, masm.as_mem_operand(IsolateFieldId::Exception), RAX);
    masm.load_root(RAX, RootIndex::Exception);
    masm.jmp(exit.p(), LabelDistance::Far);
    // Invoke: Link this frame into the handler chain.
    masm.bind(invoke.p());
    masm.push_stack_handler();
    // Invoke the function by calling through JS entry trampoline builtin and
    // pop the faked function when we return.
    masm.call_builtin(entry_trampoline);
    // Unlink this frame from the handler chain.
    masm.pop_stack_handler();
    masm.bind(exit.p());
    // Check if the current stack frame is marked as the outermost JS frame.
    masm.pop(RBX);
    Assembler::cmpq::<Register, Immediate>(&*masm, RBX, Immediate::new(JsFrameMarker::OUTERMOST_JSENTRY_FRAME as i32));
    masm.j(Condition::NotEqual, not_outermost_js_2.p(), LabelDistance::Far);
    masm.move_operand_isize(js_entry_sp_operand, 0);
    masm.bind(not_outermost_js_2.p());
    // Restore the top frame descriptor from the stack.
    masm.pop_operand(masm.as_mem_operand(IsolateFieldId::FastCCallCallerPC));
    masm.pop_operand(masm.as_mem_operand(IsolateFieldId::FastCCallCallerFP));
    masm.pop_operand(c_entry_fp_operand);
    masm.popq(RBX);
    masm.popq(R15);
    masm.popq(R14);
    masm.popq(R13);
    masm.popq(R12);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(2 * SYSTEM_POINTER_SIZE)); // remove markers
    // Restore frame pointer and return.
    masm.popq(RBP);
    Assembler::ret(&*masm, 0);
    masm.record_cfi(string_view::of(c".cfi_endproc"));
}

pub const OFFSET_TO_CONTEXT_SLOT: i32 = -2 * SYSTEM_POINTER_SIZE;

impl Generate {
    pub unsafe fn JSEntry(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_entry_variant(masm, StackFrame::ENTRY, builtin::JSEntryTrampoline);
    }

    pub unsafe fn JSConstructEntry(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_entry_variant(masm, StackFrame::CONSTRUCT_ENTRY, builtin::JSConstructEntryTrampoline);
    }

    pub unsafe fn JSRunMicrotasksEntry(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_entry_variant(masm, StackFrame::ENTRY, builtin::RunMicrotasksTrampoline);
    }
}

pub unsafe fn generate_js_entry_trampoline_helper(masm: Ptr<MacroAssembler>, is_construct: bool) {
    // Expects six C++ function parameters.
    // - Address root_register_value
    // - Address new_target (tagged Object pointer)
    // - Address function (tagged JSFunction pointer)
    // - Address receiver (tagged Object pointer)
    // - intptr_t argc
    // - Address** argv (pointer to array of tagged Object pointers)
    // (see Handle::Invoke in execution.cc).

    // This builtins transitions into sandboxed execution mode.
    // TODO(350324877): here enter_sandbox doesn't need to preserve all registers.
    masm.enter_sandbox();
    masm.set_sandboxing_mode_for_current_builtin(CodeSandboxingMode::Sandboxed);
    // Open a C++ scope for the FrameScope.
    {
        // Platform specific argument handling. After this, the stack contains
        // an internal frame and the pushed function and receiver, and
        // register rax and rbx holds the argument count and argument array,
        // while rdi holds the function pointer, rsi the context, and rdx the
        // new.target.

        // MSVC parameters in:
        // rcx        : root_register_value
        // rdx        : new_target
        // r8         : function
        // r9         : receiver
        // [rsp+0x20] : argc
        // [rsp+0x28] : argv
        //
        // GCC parameters in:
        // rdi : root_register_value
        // rsi : new_target
        // rdx : function
        // rcx : receiver
        // r8  : argc
        // r9  : argv

        Assembler::movq::<Register, Register>(&*masm, RDI, C_ARG_REGS.p()[2]);
        masm.move_register(RDX, C_ARG_REGS.p()[1]);
        // rdi : function
        // rdx : new_target

        // Clear the context before we push it when entering the internal frame.
        masm.move_(RSI, 0);
        // Enter an internal frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Setup the context (we need to use the caller context from the isolate).
        let context_operand = masm.as_mem_operand(IsolateFieldId::Context);
        Assembler::movq::<Register, Operand>(&*masm, RSI, context_operand);
        // Push the function onto the stack.
        masm.push_register(RDI);
        // Load the number of arguments and setup pointer to the arguments.
        Assembler::movq::<Register, Register>(&*masm, RAX, R8);
        Assembler::movq::<Register, Register>(&*masm, RBX, R9);
        Assembler::movq::<Register, Register>(&*masm, R9, C_ARG_REGS.p()[3]); // Temporarily saving the receiver.
        // Current stack contents:
        // [rsp + SYSTEM_POINTER_SIZE]     : Internal frame
        // [rsp]                          : function
        // Current register contents:
        // rax : argc
        // rbx : argv
        // rsi : context
        // rdi : function
        // rdx : new.target
        // r9  : receiver

        // Check if we have enough stack space to push all arguments.
        // Argument count in rax.
        let mut enough_stack_space = Label::new();
        let mut stack_overflow = Label::new();
        masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Near);
        masm.jmp(enough_stack_space.p(), LabelDistance::Near);
        masm.bind(stack_overflow.p());
        masm.call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
        masm.bind(enough_stack_space.p());
        // Copy arguments to the stack.
        // Register rbx points to array of pointers to handle locations.
        // Push the values of these handles.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        generate_push_arguments(masm, RBX, RAX, RCX, ArgumentsElementType::Handle);
        // Push the receiver.
        masm.push_register(R9);
        // Invoke the builtin code.
        let builtin: Builtin = if is_construct { builtin::Construct } else { Builtins::Call(ConvertReceiverMode::Any) };
        masm.call_builtin(builtin);
        // Exit the internal frame. Notice that this also removes the empty
        // context and the function left on the stack by the code
        // invocation.
    }
    // TODO(350324877): here exit_sandbox doesn't need to preserve all registers.
    masm.exit_sandbox();
    Assembler::ret(&*masm, 0);
}

impl Generate {
    pub unsafe fn JSEntryTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_entry_trampoline_helper(masm, false);
    }

    pub unsafe fn JSConstructEntryTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_js_entry_trampoline_helper(masm, true);
    }

    pub unsafe fn RunMicrotasksTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // C_ARG_REGS[1]: microtask_queue
        Assembler::movq::<Register, Register>(
            &*masm,
            RunMicrotasksDescriptor::microtask_queue_register(),
            C_ARG_REGS.p()[1],
        );
        masm.tail_call_builtin(builtin::RunMicrotasks);
    }
}

pub unsafe fn assert_code_is_baseline_allow_clobber(masm: Ptr<MacroAssembler>, code: Register, scratch: Register) {
    // Verify that the code kind is baseline code via the CodeKind.
    masm.movl::<Register, Operand>(scratch, field_operand(code, Code::FLAGS_OFFSET as i32));
    masm.decode_field::<{ DECODE_FIELD_SHIFT_CODE_KIND }, { DECODE_FIELD_MASK_CODE_KIND }>(scratch);
    masm.cmpl::<Register, Immediate>(scratch, Immediate::new(CodeKind::BASELINE as i32));
    masm.sbx_check(Condition::Equal, AbortReason::ExpectedBaselineData);
}

pub unsafe fn assert_code_is_baseline(masm: Ptr<MacroAssembler>, code: Register, scratch: Register) {
    // DCHECK(!are_aliased(code, scratch));
    assert_code_is_baseline_allow_clobber(masm, code, scratch);
}

pub unsafe fn get_shared_function_info_bytecode_or_baseline(
    masm: Ptr<MacroAssembler>,
    sfi: Register,
    bytecode: Register,
    scratch1: Register,
    is_baseline: Ptr<Label>,
    is_unavailable: Ptr<Label>,
) {
    let mut is_interpreter_data = Label::new();
    let mut is_bytecode_array = Label::new();
    let mut is_code = Label::new();
    let data = bytecode;
    masm.load_trusted_unknown_pointer_field(
        data,
        field_operand(sfi, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
        scratch1,
        Ptr::to(&mut initializer_list::of(&[
            tuple::with_3_values_0(instance_types::INTERPRETER_DATA_TYPE, is_interpreter_data.p(), LabelDistance::Near),
            tuple::with_3_values_0(instance_types::BYTECODE_ARRAY_TYPE, is_bytecode_array.p(), LabelDistance::Near),
            tuple::with_3_values_0(instance_types::CODE_TYPE, is_code.p(), LabelDistance::Near),
        ])),
        Ptr::null(),
    );
    // Fallthrough means none of the types matched or the field was invalid.
    // The destination register is zeroed.
    masm.jmp(is_unavailable, LabelDistance::Far);
    masm.bind(is_code.p());
    assert_code_is_baseline(masm, data, scratch1);
    masm.jmp(is_baseline, LabelDistance::Far);
    masm.bind(is_interpreter_data.p());
    masm.load_interpreter_data_bytecode_array(bytecode, data);
    masm.bind(is_bytecode_array.p());
    // In this case, the bytecode register already contains the bytecode array.
}

/// The callers have seen that the pages of the object and of the value are
/// interesting. Without marking and without a shared heap that means: the object
/// is old and the value is young. Then the slot goes into the remembered set of
/// the object's page. {generic} does all other cases, and so it does this one if
/// the set has no memory for the slot yet.
pub unsafe fn generate_record_write(masm: Ptr<MacroAssembler>, generic: Builtin) {
    // ----------- S t a t e -------------
    //  -- rdi    : the object
    //  -- rbx    : the address of the slot
    //  -- rsp[0] : return address
    // -----------------------------------
    // The callers don't need the address of the slot any more, and all other
    // registers but SCRATCH_REGISTER have to stay as they are.
    let object = WriteBarrierDescriptor::object_register();
    let slot_address = WriteBarrierDescriptor::slot_address_register();
    let mut restore_and_call_generic = Label::new();
    let mut call_generic = Label::new();
    // All flags at once: is_marking, is_shared_space_isolate, uses_shared_heap.
    const {
        assert!(
            IsolateData::IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32)
                == IsolateData::IS_MARKING_FLAG_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32) + 2
        )
    };
    const {
        assert!(
            IsolateData::USES_SHARED_HEAP_FLAG_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32)
                == IsolateData::IS_MARKING_FLAG_OFFSET.wrapping_sub(IsolateData::ISOLATE_ROOT_BIAS as i32) + 3
        )
    };
    masm.cmpl::<Operand, Immediate>(
        {
            rt::local!(v = Operand::construct(ROOT_REGISTER, IsolateData::is_marking_flag_offset()));
            *v
        },
        Immediate::new(0),
    );
    masm.j(Condition::NotEqual, call_generic.p(), LabelDistance::Far);
    // The register that the callers use least: what waits for it waits for the
    // stack.
    masm.pushq(R15);
    let chunk = SCRATCH_REGISTER;
    masm.memory_chunk_header_from_object(object, chunk);
    let slot_offset = slot_address;
    masm.subq_ps::<Register, Register>(slot_offset, chunk);
    masm.insert_into_old_to_new_set(object, chunk, slot_offset, R15, restore_and_call_generic.p());
    masm.popq(R15);
    masm.increment_counter(masm.isolate().counters().write_barriers(), 1);
    Assembler::ret(&*masm, 0);
    masm.bind(restore_and_call_generic.p());
    masm.popq(R15);
    masm.memory_chunk_header_from_object(object, chunk);
    masm.addq::<Register, Register>(slot_address, chunk);
    masm.bind(call_generic.p());
    masm.tail_call_builtin(generic);
}

impl Generate {
    pub unsafe fn RecordWriteSaveFP(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_record_write(masm, builtin::RecordWriteGenericSaveFP);
    }

    pub unsafe fn RecordWriteIgnoreFP(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_record_write(masm, builtin::RecordWriteGenericIgnoreFP);
    }

    pub unsafe fn ResumeGeneratorTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax    : the value to pass to the generator
        //  -- rdx    : the JSGeneratorObject to resume
        //  -- rsp[0] : return address
        // -----------------------------------

        // Store input value into generator object.
        masm.store_tagged_field_register(
            field_operand(RDX, offset_of!(JSGeneratorObject, input_or_debug_pos) as i32),
            RAX,
        );
        let object = WriteBarrierDescriptor::object_register();
        masm.move_register(object, RDX);
        masm.record_write_field(
            object,
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            RAX,
            WriteBarrierDescriptor::slot_address_register(),
            SaveFPRegsMode::Ignore,
            SmiCheck::Inline,
            ReadOnlyCheck::Inline,
            SlotDescriptor::for_direct_pointer_slot(),
        );
        // Check that rdx is still valid, record_write might have clobbered it.
        // Load suspended function and context.
        masm.load_tagged_field(RDI, field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32));
        masm.load_tagged_field(RSI, field_operand(RDI, offset_of!(JSFunction, context) as i32));
        // Flood function if we are stepping.
        let mut prepare_step_in_if_stepping = Label::new();
        let mut prepare_step_in_suspended_generator = Label::new();
        let mut stepping_prepared = Label::new();
        let debug_hook = ExternalReference::debug_hook_on_function_call_address(masm.isolate());
        let debug_hook_operand = masm.external_reference_as_operand_external_reference(debug_hook, SCRATCH_REGISTER);
        Assembler::cmpb_operand_operand_immediate(&*masm, debug_hook_operand, Immediate::new(0));
        masm.j(Condition::NotEqual, prepare_step_in_if_stepping.p(), LabelDistance::Far);
        // Flood function if we need to continue stepping in the suspended generator.
        let debug_suspended_generator = ExternalReference::debug_suspended_generator_address(masm.isolate());
        let debug_suspended_generator_operand =
            masm.external_reference_as_operand_external_reference(debug_suspended_generator, SCRATCH_REGISTER);
        Assembler::cmpq::<Register, Operand>(&*masm, RDX, debug_suspended_generator_operand);
        masm.j(Condition::Equal, prepare_step_in_suspended_generator.p(), LabelDistance::Far);
        masm.bind(stepping_prepared.p());
        // ----------- S t a t e -------------
        //  -- rdx    : the JSGeneratorObject to resume
        //  -- rdi    : generator function
        //  -- rsi    : generator context
        // -----------------------------------

        let decompr_scratch1 = R8;
        let argc = JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER;
        let index = R9;
        let return_address = R11;
        let mut params_array = RBX;
        // Compute actual arguments count value as a formal parameter count without
        // receiver, loaded from the dispatch table entry or shared function info.
        masm.movl::<Register, Operand>(R15, field_operand(RDI, offset_of!(JSFunction, dispatch_handle) as i32));
        masm.load_entrypoint_and_parameter_count_from_js_dispatch_table(RCX, argc, R15);
        let mut stack_overflow = Label::new();
        masm.stack_overflow_check(argc, stack_overflow.p(), LabelDistance::Far);
        masm.pop_return_address_to(return_address);
        // Сopy the function arguments from the generator object's register file.
        let mut push_arguments = Label::new();
        let mut done_loop = Label::new();
        let mut loop_ = Label::new();
        // In case the formal parameter count is kDontAdaptArgumentsSentinel the
        // actual arguments count should be set accordingly.
        const { assert!((kDontAdaptArgumentsSentinel as i32) < 0 + kJSArgcReceiverSlots) };
        masm.cmpl::<Register, Immediate>(argc, Immediate::new(js_parameter_count(0)));
        masm.j(Condition::GREATER_THAN, push_arguments.p(), LabelDistance::Near);
        masm.movl::<Register, Immediate>(argc, Immediate::new(js_parameter_count(0)));
        masm.jmp(done_loop.p(), LabelDistance::Near);
        masm.bind(push_arguments.p());
        masm.load_tagged_field(
            params_array,
            field_operand(RDX, offset_of!(JSGeneratorObject, parameters_and_registers) as i32),
        );
        // Exclude receiver.
        masm.leal(index, {
            rt::local!(v = Operand::construct(argc, -1));
            *v
        });
        masm.bind(loop_.p());
        masm.decl::<Register>(index);
        masm.j(Condition::LESS_THAN, done_loop.p(), LabelDistance::Near);
        masm.push_tagged_field(
            field_operand_register(
                params_array,
                index,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
            decompr_scratch1,
        );
        masm.jmp(loop_.p(), LabelDistance::Far);
        masm.bind(done_loop.p());
        // Push the receiver.
        masm.push_tagged_field(field_operand(RDX, offset_of!(JSGeneratorObject, receiver) as i32), decompr_scratch1);
        // Underlying function needs to have bytecode available.
        if FlagValues::DEBUG_CODE.to_value() {
            let mut is_baseline = Label::new();
            let mut is_unavailable = Label::new();
            let mut ok = Label::new();
            let scratch = reassign_register(params_array.p());
            masm.load_tagged_field(scratch, field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32));
            get_shared_function_info_bytecode_or_baseline(
                masm,
                scratch,
                scratch,
                SCRATCH_REGISTER,
                is_baseline.p(),
                is_unavailable.p(),
            );
            masm.jmp(ok.p(), LabelDistance::Far);
            masm.bind(is_unavailable.p());
            masm.abort(AbortReason::MissingBytecodeArray);
            masm.bind(is_baseline.p());
            masm.is_object_type(scratch, instance_types::CODE_TYPE, scratch);
            masm.bind(ok.p());
        }
        // Resume (Ignition/TurboFan) generator object.
        masm.push_return_address_from(return_address);
        // We abuse new.target both to indicate that this is a resume call and to
        // pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructable.
        // Actual arguments count and code start are already initialized above.
        masm.jmp_register(RCX, false);
        masm.bind(prepare_step_in_if_stepping.p());
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.push_register(RDX);
            masm.push_register(RDI);
            // Push hole as receiver since we do not use it for stepping.
            masm.push_root(RootIndex::TheHoleValue);
            masm.call_runtime(FunctionId::DebugOnFunctionCall);
            masm.pop(RDX);
            masm.load_tagged_field(RDI, field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32));
        }
        masm.jmp(stepping_prepared.p(), LabelDistance::Far);
        masm.bind(prepare_step_in_suspended_generator.p());
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.push_register(RDX);
            masm.call_runtime(FunctionId::DebugPrepareStepInSuspendedGenerator);
            masm.pop(RDX);
            masm.load_tagged_field(RDI, field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32));
        }
        masm.jmp(stepping_prepared.p(), LabelDistance::Far);
        masm.bind(stack_overflow.p());
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        masm.call_runtime(FunctionId::ThrowStackOverflow);
        masm.int3(); // This should be unreachable.
    }
}

pub unsafe fn leave_interpreter_frame(masm: Ptr<MacroAssembler>, scratch1: Register, scratch2: Register) {
    let params_size = scratch1;
    // Get the size of the formal parameters (in bytes).
    Assembler::movq::<Register, Operand>(&*masm, params_size, {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
        *v
    });
    masm.movzxwl(params_size, field_operand(params_size, offset_of!(BytecodeArray, parameter_size) as i32));
    let actual_params_size = scratch2;
    // Compute the size of the actual parameters (in bytes).
    Assembler::movq::<Register, Operand>(&*masm, actual_params_size, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
        *v
    });
    // If actual is bigger than formal, then we should use it to free up the stack
    // arguments.
    Assembler::cmpq::<Register, Register>(&*masm, params_size, actual_params_size);
    masm.cmovq(Condition::LESS_THAN, params_size, actual_params_size);
    // Leave the frame (also dropping the register file).
    masm.leave();
    // Drop receiver + arguments.
    masm.drop_arguments_with_scratch(params_size, scratch2);
}

/// Tail-call |function_id| if |actual_state| == |expected_state|
/// Advance the current bytecode offset. This simulates what all bytecode
/// handlers do upon completion of the underlying operation. Will bail out to a
/// label if the bytecode (without prefix) is a return bytecode. Will not advance
/// the bytecode offset if the current bytecode is a JumpLoop, instead just
/// re-executing the JumpLoop to jump to the correct bytecode.
pub unsafe fn advance_bytecode_offset_or_return(
    masm: Ptr<MacroAssembler>,
    bytecode_array: Register,
    bytecode_offset: Register,
    bytecode: Register,
    scratch1: Register,
    scratch2: Register,
    if_return: Ptr<Label>,
) {
    let bytecode_size_table = scratch1;
    // The bytecode offset value will be increased by one in wide and extra wide
    // cases. In the case of having a wide or extra wide JumpLoop bytecode, we
    // will restore the original bytecode. In order to simplify the code, we have
    // a backup of it.
    let original_bytecode_offset = scratch2;
    // DCHECK(!are_aliased(bytecode_array, bytecode_offset, bytecode, bytecode_size_table,
    //     original_bytecode_offset));
    Assembler::movq::<Register, Register>(&*masm, original_bytecode_offset, bytecode_offset);
    masm.move_external_reference(bytecode_size_table, ExternalReference::bytecode_size_table_address());
    // Check if the bytecode is a Wide or ExtraWide prefix bytecode.
    let mut process_bytecode = Label::new();
    let mut extra_wide = Label::new();
    const { assert!(0 == Bytecode::Wide as i32) };
    const { assert!(1 == Bytecode::ExtraWide as i32) };
    const { assert!(2 == Bytecode::DebugBreakWide as i32) };
    const { assert!(3 == Bytecode::DebugBreakExtraWide as i32) };
    Assembler::cmpb(&*masm, bytecode, Immediate::new(3));
    masm.j(Condition::Above, process_bytecode.p(), LabelDistance::Near);
    // The code to load the next bytecode is common to both wide and extra wide.
    // We can hoist them up here. incl has to happen before testb since it
    // modifies the ZF flag.
    masm.incl::<Register>(bytecode_offset);
    masm.testb_immediate(bytecode, Immediate::new(1));
    masm.movzxbq(bytecode, {
        rt::local!(v = Operand::construct_with_index(bytecode_array, bytecode_offset, ScaleFactor::Times1, 0));
        *v
    });
    masm.j(Condition::NotEqual, extra_wide.p(), LabelDistance::Near);
    // Update table to the wide scaled table.
    masm.addq::<Register, Immediate>(bytecode_size_table, Immediate::new(BYTE_SIZE * Bytecodes::BYTECODE_COUNT));
    masm.jmp(process_bytecode.p(), LabelDistance::Near);
    masm.bind(extra_wide.p());
    // Update table to the extra wide scaled table.
    masm.addq::<Register, Immediate>(bytecode_size_table, Immediate::new(2 * BYTE_SIZE * Bytecodes::BYTECODE_COUNT));
    masm.bind(process_bytecode.p());
    Assembler::cmpb(&*masm, bytecode, Immediate::new(Bytecode::Return as i32));
    masm.j(Condition::Equal, if_return, LabelDistance::Far);
    Assembler::cmpb(&*masm, bytecode, Immediate::new(Bytecode::SuspendGenerator as i32));
    masm.j(Condition::Equal, if_return, LabelDistance::Far);
    // If this is a JumpLoop, re-execute it to perform the jump to the beginning
    // of the loop.
    let mut end = Label::new();
    let mut not_jump_loop = Label::new();
    Assembler::cmpb(&*masm, bytecode, Immediate::new(Bytecode::JumpLoop as i32));
    masm.j(Condition::NotEqual, not_jump_loop.p(), LabelDistance::Near);
    // We need to restore the original bytecode_offset since we might have
    // increased it to skip the wide / extra-wide prefix bytecode.
    Assembler::movq::<Register, Register>(&*masm, bytecode_offset, original_bytecode_offset);
    masm.jmp(end.p(), LabelDistance::Near);
    masm.bind(not_jump_loop.p());
    // Otherwise, load the size of the current bytecode and advance the offset.
    masm.movzxbl::<Operand>(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct_with_index(bytecode_size_table, bytecode, ScaleFactor::Times1, 0));
        *v
    });
    masm.addl::<Register, Register>(bytecode_offset, SCRATCH_REGISTER);
    masm.bind(end.p());
}

pub unsafe fn reset_shared_function_info_age(masm: Ptr<MacroAssembler>, sfi: Register) {
    masm.movw_operand_immediate(field_operand(sfi, offset_of!(SharedFunctionInfo, age) as i32), Immediate::new(0));
}

pub unsafe fn reset_js_function_age(masm: Ptr<MacroAssembler>, js_function: Register) {
    let shared_function_info = SCRATCH_REGISTER;
    masm.load_tagged_field(
        shared_function_info,
        field_operand(js_function, offset_of!(JSFunction, shared_function_info) as i32),
    );
    reset_shared_function_info_age(masm, shared_function_info);
}

pub unsafe fn reset_feedback_vector_osr_urgency(
    masm: Ptr<MacroAssembler>,
    feedback_vector: Register,
    scratch: Register,
) {
    masm.movb(scratch, field_operand(feedback_vector, offset_of!(FeedbackVector, osr_state) as i32));
    masm.andb(scratch, Immediate::new(!(BitField::<u32, 0, 3, u8>::MASK_U32 as i32)));
    masm.movb_operand(field_operand(feedback_vector, offset_of!(FeedbackVector, osr_state) as i32), scratch);
}

impl Generate {
    /// Generate code for entering a JS function with the interpreter.
    /// On entry to the function the receiver and arguments have been pushed on the
    /// stack left to right.
    ///
    /// The live registers are:
    ///   o rax: actual argument count
    ///   o rdi: the JS function object being called
    ///   o rdx: the incoming new target or generator object
    ///   o rsi: our context
    ///   o rbp: the caller's frame pointer
    ///   o rsp: stack pointer (pointing to return address)
    ///
    /// The function builds an interpreter frame. See InterpreterFrameConstants in
    /// frame-constants.h for its layout.
    pub unsafe fn InterpreterEntryTrampoline_2(masm: *mut MacroAssembler, mode: InterpreterEntryTrampolineMode) {
        let masm = Ptr::new(masm);
        let closure = RDI;
        masm.assert_in_sandboxed_execution_mode();
        // Get the bytecode array from the function object and load it into
        // INTERPRETER_BYTECODE_ARRAY_REGISTER.
        let shared_function_info = R11;
        masm.load_tagged_field(
            shared_function_info,
            field_operand(closure, offset_of!(JSFunction, shared_function_info) as i32),
        );
        reset_shared_function_info_age(masm, shared_function_info);
        // The bytecode array could have been flushed from the shared function info,
        // if so, call into compile_lazy.
        let mut is_baseline = Label::new();
        let mut compile_lazy = Label::new();
        get_shared_function_info_bytecode_or_baseline(
            masm,
            shared_function_info,
            INTERPRETER_BYTECODE_ARRAY_REGISTER,
            SCRATCH_REGISTER,
            is_baseline.p(),
            compile_lazy.p(),
        );
        // Validate the parameter count. This protects against an attacker swapping
        // the bytecode (or the dispatch handle) such that the parameter count of the
        // dispatch entry doesn't match the one of the BytecodeArray.
        // TODO(saelo): instead of this validation step, it would probably be nicer
        // if we could store the BytecodeArray directly in the dispatch entry and
        // load it from there. Then we can easily guarantee that the parameter count
        // of the entry matches the parameter count of the bytecode.
        let dispatch_handle = JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER;
        masm.load_parameter_count_from_js_dispatch_table(R8, dispatch_handle);
        masm.cmpw_register_operand(
            R8,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, parameter_size) as i32),
        );
        masm.sbx_check(Condition::Equal, AbortReason::JSSignatureMismatch);
        let mut push_stack_frame = Label::new();
        let feedback_cell = R8;
        masm.load_feedback_cell(feedback_cell, closure);
        let feedback_vector = RBX;
        masm.load_feedback_vector_from_cell(
            feedback_vector,
            feedback_cell,
            RCX,
            push_stack_frame.p(),
            LabelDistance::Near,
        );
        reset_feedback_vector_osr_urgency(masm, feedback_vector, SCRATCH_REGISTER);
        // Increment invocation count for the function.
        masm.incl::<Operand>(field_operand(feedback_vector, offset_of!(FeedbackVector, invocation_count) as i32));
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done below).

        // Note: By omitting the above code in jitless mode we also disable:
        // - kFlagsLogNextExecution: only used for logging/profiling; and
        // - kInvocationCountOffset: only used for tiering heuristics and code
        //   coverage.
        masm.bind(push_stack_frame.p());
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.pushq(RBP); // Caller's frame pointer.
        Assembler::movq::<Register, Register>(&*masm, RBP, RSP);
        masm.push_register(CONTEXT_REGISTER); // Callee's context.
        masm.push_register(JAVA_SCRIPT_CALL_TARGET_REGISTER); // Callee's JS function.
        masm.push_register(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
        // Load initial bytecode offset.
        masm.move_(INTERPRETER_BYTECODE_OFFSET_REGISTER, (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize);
        // Push bytecode array and Smi tagged bytecode offset.
        masm.push_register(INTERPRETER_BYTECODE_ARRAY_REGISTER);
        masm.smi_tag_with_src(RCX, INTERPRETER_BYTECODE_OFFSET_REGISTER);
        masm.push_register(RCX);
        // Push feedback vector.
        masm.push_register(feedback_vector);
        // Allocate the local and temporary register file on the stack.
        let mut stack_overflow = Label::new();
        // Load frame size from the BytecodeArray object.
        masm.movl::<Register, Operand>(
            RCX,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, frame_size) as i32),
        );
        masm.movzxwl(
            R11,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, max_arguments) as i32),
        );
        masm.leaq(R11, {
            rt::local!(v = Operand::construct_with_index(RCX, R11, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        // Do a stack check to ensure we don't go over the limit.
        Assembler::movq::<Register, Register>(&*masm, RAX, RSP);
        masm.subq_ps::<Register, Register>(RAX, R11);
        Assembler::cmpq::<Register, Operand>(&*masm, RAX, masm.stack_limit_as_operand(StackLimitKind::RealStackLimit));
        masm.j(Condition::Below, stack_overflow.p(), LabelDistance::Far);
        // If ok, push undefined as the initial value for all register file entries.
        let mut loop_header = Label::new();
        let mut loop_check = Label::new();
        masm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        masm.jmp(loop_check.p(), LabelDistance::Near);
        masm.bind(loop_header.p());
        // TODO(rmcilroy): Consider doing more than one push per loop iteration.
        masm.push_register(INTERPRETER_ACCUMULATOR_REGISTER);
        // Continue loop if not done.
        masm.bind(loop_check.p());
        masm.subq_ps::<Register, Immediate>(RCX, Immediate::new(SYSTEM_POINTER_SIZE));
        masm.j(Condition::GreaterEqual, loop_header.p(), LabelDistance::Near);
        // If the bytecode array has a valid incoming new target or generator object
        // register, initialize it with incoming value which was passed in rdx.
        let mut no_incoming_new_target_or_generator_register = Label::new();
        masm.movsxlq_operand(
            RCX,
            field_operand(
                INTERPRETER_BYTECODE_ARRAY_REGISTER,
                offset_of!(BytecodeArray, incoming_new_target_or_generator_register) as i32,
            ),
        );
        masm.testl::<Register, Register>(RCX, RCX);
        masm.j(Condition::ZERO, no_incoming_new_target_or_generator_register.p(), LabelDistance::Near);
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
                *v
            },
            RDX,
        );
        masm.bind(no_incoming_new_target_or_generator_register.p());
        // Reduce interrupt budget.
        let mut budget_interrupt = Label::new();
        let mut after_budget_check = Label::new();
        masm.smi_untag_field(
            R11,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, length) as i32),
        );
        masm.subl_operand(field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32), R11);
        masm.j(Condition::Less, budget_interrupt.p(), LabelDistance::Far);
        masm.bind(after_budget_check.p());
        // Perform interrupt stack check.
        // TODO(solanes): Merge with the real stack limit check above.
        let mut stack_check_interrupt = Label::new();
        let mut after_stack_check_interrupt = Label::new();
        Assembler::cmpq::<Register, Operand>(
            &*masm,
            RSP,
            masm.stack_limit_as_operand(StackLimitKind::InterruptStackLimit),
        );
        masm.j(Condition::Below, stack_check_interrupt.p(), LabelDistance::Far);
        masm.bind(after_stack_check_interrupt.p());
        // The accumulator is already loaded with undefined.

        // Load the dispatch table into a register and dispatch to the bytecode
        // handler at the current bytecode offset.
        let mut do_dispatch = Label::new();
        masm.bind(do_dispatch.p());
        masm.move_external_reference(
            INTERPRETER_DISPATCH_TABLE_REGISTER,
            ExternalReference::interpreter_dispatch_table_address(masm.isolate()),
        );
        masm.movzxbq(SCRATCH_REGISTER, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::Times1,
                    0
                )
            );
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, JAVA_SCRIPT_CALL_CODE_START_REGISTER, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_DISPATCH_TABLE_REGISTER,
                    SCRATCH_REGISTER,
                    ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                    0
                )
            );
            *v
        });
        // X64 has this location as the interpreter_entry_return_offset for CET
        // shadow stack rather than after `call`. InterpreterEnterBytecode will
        // jump to this location and call JAVA_SCRIPT_CALL_CODE_START_REGISTER, which
        // will form the valid shadow stack.
        masm.record_comment(
            string_view::of(c"--- InterpreterEntryPC point ---"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_556_VALUE.p() }),
        );
        if matches!(mode, InterpreterEntryTrampolineMode::Default) {
            masm.isolate().heap_mut().set_interpreter_entry_return_pc_offset_i32(masm.pc_offset());
        } else {
            rt::dcheck!(matches!(mode, InterpreterEntryTrampolineMode::ForProfiling));
            // Both versions must be the same up to this point otherwise the builtins
            // will not be interchangable.
            check_eq!(
                masm.isolate().heap_mut().interpreter_entry_return_pc_offset().value(),
                masm.pc_offset(),
                c"masm->isolate()->heap()->interpreter_entry_return_pc_offset().value() == masm->pc_offset()"
            );
        }
        Assembler::call_register(&*masm, JAVA_SCRIPT_CALL_CODE_START_REGISTER);
        // Any returns to the entry trampoline are either due to the return bytecode
        // or the interpreter tail calling a builtin and then a dispatch.

        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.smi_untag_unsigned_with_src(INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        // Either return, or advance to the next bytecode and dispatch.
        let mut do_return = Label::new();
        masm.movzxbq(RBX, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::Times1,
                    0
                )
            );
            *v
        });
        advance_bytecode_offset_or_return(
            masm,
            INTERPRETER_BYTECODE_ARRAY_REGISTER,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            RBX,
            RCX,
            R8,
            do_return.p(),
        );
        masm.jmp(do_dispatch.p(), LabelDistance::Far);
        masm.bind(do_return.p());
        // The return value is in rax.
        leave_interpreter_frame(masm, RBX, RCX);
        Assembler::ret(&*masm, 0);
        masm.bind(budget_interrupt.p());
        masm.push_operand({
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        masm.call_runtime_with_num_arguments(FunctionId::BytecodeBudgetInterrupt_Ignition, 1);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again.
        Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.move_(INTERPRETER_BYTECODE_OFFSET_REGISTER, (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize);
        masm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        masm.jmp(after_budget_check.p(), LabelDistance::Far);
        masm.bind(stack_check_interrupt.p());
        // Modify the bytecode offset in the stack to be FUNCTION_ENTRY_BYTECODE_OFFSET
        // for the call to the StackGuard.
        masm.move_operand(
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            Smi::from_int(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG + FUNCTION_ENTRY_BYTECODE_OFFSET),
        );
        masm.call_runtime(FunctionId::StackGuard);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again. Also, restore the bytecode offset in the stack to its
        // previous value.
        Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.move_(INTERPRETER_BYTECODE_OFFSET_REGISTER, (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize);
        masm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        masm.smi_tag_with_src(RCX, INTERPRETER_BYTECODE_OFFSET_REGISTER);
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            RCX,
        );
        masm.jmp(after_stack_check_interrupt.p(), LabelDistance::Far);
        masm.bind(compile_lazy.p());
        masm.tail_call_builtin(builtin::CompileLazy);
        masm.int3(); // Should not return.
        masm.bind(is_baseline.p());
        masm.generate_tail_call_to_returned_code(FunctionId::InstallBaselineCode, JumpMode::Jump);
        masm.bind(stack_overflow.p());
        masm.call_runtime(FunctionId::ThrowStackOverflow);
        masm.int3(); // Should not return.
    }
}

pub unsafe fn generate_interpreter_push_args(
    masm: Ptr<MacroAssembler>,
    num_args: Register,
    start_address: Register,
    scratch: Register,
) {
    // Find the argument with lowest address.
    Assembler::movq::<Register, Register>(&*masm, scratch, num_args);
    masm.negq(scratch);
    masm.leaq(start_address, {
        rt::local!(
            v = Operand::construct_with_index(
                start_address,
                scratch,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                SYSTEM_POINTER_SIZE
            )
        );
        *v
    });
    // Push the arguments.
    masm.push_array(start_address, num_args, scratch, PushArrayOrder::Reverse);
}

impl Generate {
    pub unsafe fn InterpreterPushArgsThenCallImpl(
        masm: *mut MacroAssembler,
        receiver_mode: ConvertReceiverMode,
        mode: InterpreterPushArgsMode,
    ) {
        let masm = Ptr::new(masm);
        rt::dcheck!(!matches!(mode, InterpreterPushArgsMode::ArrayFunction));
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rbx : the address of the first argument to be pushed. Subsequent
        //           arguments should be consecutive above this, in the same order as
        //           they are to be pushed onto the stack.
        //  -- rdi : the target to call (can be any Object).
        // -----------------------------------
        let mut stack_overflow = Label::new();
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // The spread argument should not be pushed.
            masm.decl::<Register>(RAX);
        }
        masm.movl::<Register, Register>(RCX, RAX);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            masm.decl::<Register>(RCX); // Exclude receiver.
        }
        // Add a stack check before pushing arguments.
        masm.stack_overflow_check(RCX, stack_overflow.p(), LabelDistance::Far);
        // Pop return address to allow tail-call after pushing arguments.
        masm.pop_return_address_to(SCRATCH_REGISTER);
        // rbx and rdx will be modified.
        generate_interpreter_push_args(masm, RCX, RBX, RDX);
        // Push "undefined" as the receiver arg if we need to.
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            masm.push_root(RootIndex::UndefinedValue);
        }
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Pass the spread in the register rbx.
            // rbx already points to the penultime argument, the spread
            // is below that.
            Assembler::movq::<Register, Operand>(&*masm, RBX, {
                rt::local!(v = Operand::construct(RBX, -SYSTEM_POINTER_SIZE));
                *v
            });
        }
        // Call the target.
        masm.push_return_address_from(SCRATCH_REGISTER); // Re-push return address.
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            masm.tail_call_builtin(builtin::CallWithSpread);
        } else {
            masm.tail_call_builtin(Builtins::Call(receiver_mode));
        }
        // Throw stack overflow exception.
        masm.bind(stack_overflow.p());
        masm.tail_call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
    }

    pub unsafe fn InterpreterPushArgsThenConstructImpl(masm: *mut MacroAssembler, mode: InterpreterPushArgsMode) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        //  -- rbx : the allocation site feedback if available, undefined otherwise
        //  -- rcx : the address of the first argument to be pushed. Subsequent
        //           arguments should be consecutive above this, in the same order as
        //           they are to be pushed onto the stack.
        // -----------------------------------
        let mut stack_overflow = Label::new();
        // Add a stack check before pushing arguments.
        masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Far);
        // Pop return address to allow tail-call after pushing arguments.
        masm.pop_return_address_to(SCRATCH_REGISTER);
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // The spread argument should not be pushed.
            masm.decl::<Register>(RAX);
        }
        // rcx and r8 will be modified.
        let argc_without_receiver = R11;
        masm.leaq(argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        generate_interpreter_push_args(masm, argc_without_receiver, RCX, R8);
        // Push slot for the receiver to be constructed.
        masm.push_immediate(Immediate::new(0));
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Pass the spread in the register rbx.
            Assembler::movq::<Register, Operand>(&*masm, RBX, {
                rt::local!(v = Operand::construct(RCX, -SYSTEM_POINTER_SIZE));
                *v
            });
            // Push return address in preparation for the tail-call.
            masm.push_return_address_from(SCRATCH_REGISTER);
        } else {
            masm.push_return_address_from(SCRATCH_REGISTER);
        }
        if matches!(mode, InterpreterPushArgsMode::ArrayFunction) {
            // Tail call to the array construct stub (still in the caller
            // context at this point).
            // Jump to the constructor function (rax, rbx, rdx passed on).
            masm.tail_call_builtin(builtin::ArrayConstructorImpl);
        } else if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Call the constructor (rax, rdx, rdi passed on).
            masm.tail_call_builtin(builtin::ConstructWithSpread);
        } else {
            rt::dcheck!(matches!(mode, InterpreterPushArgsMode::Other));
            // Call the constructor (rax, rdx, rdi passed on).
            masm.tail_call_builtin(builtin::Construct);
        }
        // Throw stack overflow exception.
        masm.bind(stack_overflow.p());
        masm.tail_call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
    }

    pub unsafe fn ConstructForwardAllArgsImpl(masm: *mut MacroAssembler, which_frame: ForwardWhichFrame) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        // -----------------------------------
        let mut stack_overflow = Label::new();
        // Load the frame pointer into rcx.
        match which_frame {
            ForwardWhichFrame::CurrentFrame => {
                Assembler::movq::<Register, Register>(&*masm, RCX, RBP);
            }
            ForwardWhichFrame::ParentFrame => {
                Assembler::movq::<Register, Operand>(&*masm, RCX, {
                    rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CALLER_FP_OFFSET));
                    *v
                });
            }
        }
        // Load the argument count into rax.
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RCX, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // Add a stack check before copying arguments.
        masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Far);
        // Pop return address to allow tail-call after forwarding arguments.
        masm.pop_return_address_to(SCRATCH_REGISTER);
        // Point rcx to the base of the argument list to forward, excluding the
        // receiver.
        masm.addq::<Register, Immediate>(
            RCX,
            Immediate::new((CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP + 1) * SYSTEM_POINTER_SIZE),
        );
        // Copy the arguments on the stack. r8 is a scratch register.
        let argc_without_receiver = R11;
        masm.leaq(argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        masm.push_array(RCX, argc_without_receiver, R8, PushArrayOrder::Normal);
        // Push slot for the receiver to be constructed.
        masm.push_immediate(Immediate::new(0));
        masm.push_return_address_from(SCRATCH_REGISTER);
        // Call the constructor (rax, rdx, rdi passed on).
        masm.tail_call_builtin(builtin::Construct);
        // Throw stack overflow exception.
        masm.bind(stack_overflow.p());
        masm.tail_call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
    }
}

pub unsafe fn new_implicit_receiver(masm: Ptr<MacroAssembler>) {
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : the new target
    //  -- rdi : the constructor to call (checked to be a JSFunction)
    //
    //  Stack:
    //  -- Implicit Receiver
    //  -- [arguments without receiver]
    //  -- Implicit Receiver
    //  -- Context
    //  -- FastConstructMarker
    //  -- frame_pointer
    // -----------------------------------
    let implicit_receiver = RCX;
    // Save live registers.
    masm.smi_tag(RAX);
    masm.push_register(RAX); // Number of arguments
    masm.push_register(RDX); // new_target
    masm.push_register(RDI); // Target
    masm.call_builtin(builtin::FastNewObject);
    // Save result.
    Assembler::movq::<Register, Register>(&*masm, implicit_receiver, RAX);
    // Restore live registers.
    masm.pop(RDI);
    masm.pop(RDX);
    masm.pop(RAX);
    masm.smi_untag_unsigned(RAX);
    // Patch implicit receiver (in arguments)
    // first argument
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        implicit_receiver,
    );
    // Patch second implicit (in construct frame)
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::IMPLICIT_RECEIVER_OFFSET));
            *v
        },
        implicit_receiver,
    );
    // Restore context.
    Assembler::movq::<Register, Operand>(&*masm, RSI, {
        rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::CONTEXT_OFFSET));
        *v
    });
}

impl Generate {
    pub unsafe fn InterpreterPushArgsThenFastConstructFunction(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target
        //  -- rdi : the constructor to call (checked to be a JSFunction)
        //  -- rcx : the address of the first argument to be pushed. Subsequent
        //           arguments should be consecutive above this, in the same order as
        //           they are to be pushed onto the stack.
        // -----------------------------------
        // Check if target has a [[Construct]] internal method.
        let mut non_constructor = Label::new();
        masm.load_map(SCRATCH_REGISTER, RDI);
        masm.testb_operand(
            field_operand(SCRATCH_REGISTER, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as i32),
        );
        masm.j(Condition::ZERO, non_constructor.p(), LabelDistance::Far);
        // Add a stack check before pushing arguments.
        let mut stack_overflow = Label::new();
        masm.stack_overflow_check(RAX, stack_overflow.p(), LabelDistance::Far);
        // Enter a construct frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.enter_frame(StackFrame::FAST_CONSTRUCT);
        masm.push_register(RSI);
        // Implicit receiver stored in the construct frame.
        masm.push_root(RootIndex::TdzHoleValue);
        // Push arguments + implicit receiver.
        let argc_without_receiver = R11;
        masm.leaq(argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        generate_interpreter_push_args(masm, argc_without_receiver, RCX, R12);
        // Implicit receiver as part of the arguments (patched later if needed).
        masm.push_root(RootIndex::TdzHoleValue);
        // Check if it is a builtin call.
        let mut builtin_call = Label::new();
        let shared_function_info = TaggedRegister::new(SCRATCH_REGISTER);
        masm.load_tagged_field_tagged_register(
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        masm.testl::<Operand, Immediate>(
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new(<BitField<bool, 23, 1>>::MASK_BOOL as i32),
        );
        masm.j(Condition::NOT_ZERO, builtin_call.p(), LabelDistance::Far);
        // Check if we need to create an implicit receiver.
        let mut not_create_implicit_receiver = Label::new();
        masm.movl::<Register, Operand>(
            SCRATCH_REGISTER,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
        );
        masm.decode_field::<{ DECODE_FIELD_SHIFT_FUNCTION_KIND }, { DECODE_FIELD_MASK_FUNCTION_KIND }>(
            SCRATCH_REGISTER,
        );
        masm.jump_if_is_in_range(
            SCRATCH_REGISTER,
            FunctionKind::DefaultDerivedConstructor as u32,
            FunctionKind::DerivedConstructor as u32,
            not_create_implicit_receiver.p(),
            LabelDistance::Near,
        );
        new_implicit_receiver(masm);
        masm.bind(not_create_implicit_receiver.p());
        // Call the function.
        masm.invoke_function(RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        // ----------- S t a t e -------------
        //  -- rax     constructor result
        //
        //  Stack:
        //  -- Implicit Receiver
        //  -- Context
        //  -- FastConstructMarker
        //  -- frame_pointer
        // -----------------------------------

        let mut deopt_entry = Label::new();
        masm.bind(deopt_entry.p());
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 section 13.2.2-7
        // on page 74.
        let mut use_receiver = Label::new();
        let mut do_throw = Label::new();
        let mut leave_and_return = Label::new();
        let mut check_result = Label::new();
        // If the result is undefined, we'll use the implicit receiver. Otherwise we
        // do a smi check and fall through to check if the return value is a valid
        // receiver.
        masm.jump_if_not_root(RAX, RootIndex::UndefinedValue, check_result.p(), LabelDistance::Near);
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        masm.bind(use_receiver.p());
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::IMPLICIT_RECEIVER_OFFSET));
            *v
        });
        masm.jump_if_root(RAX, RootIndex::TdzHoleValue, do_throw.p(), LabelDistance::Near);
        masm.bind(leave_and_return.p());
        masm.leave_frame(StackFrame::FAST_CONSTRUCT);
        Assembler::ret(&*masm, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        masm.bind(check_result.p());
        masm.jump_if_smi(RAX, use_receiver.p(), LabelDistance::Near);
        // Check if the type of the result is not an object in the ECMA sense.
        masm.jump_if_js_any_is_not_primitive(
            RAX,
            RCX,
            leave_and_return.p(),
            LabelDistance::Near,
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
        );
        masm.jmp(use_receiver.p(), LabelDistance::Far);
        masm.bind(do_throw.p());
        Assembler::movq::<Register, Operand>(&*masm, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        masm.call_runtime(FunctionId::ThrowConstructorReturnedNonObject);
        // We don't return here.
        masm.int3();
        masm.bind(builtin_call.p());
        // TODO(victorgomes): Check the possibility to turn this into a tailcall.
        masm.invoke_function(RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        masm.leave_frame(StackFrame::FAST_CONSTRUCT);
        Assembler::ret(&*masm, 0);
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        masm.bind(non_constructor.p());
        masm.tail_call_builtin(builtin::ConstructedNonConstructable);
        // Throw stack overflow exception.
        masm.bind(stack_overflow.p());
        masm.tail_call_runtime(FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        masm.int3();
        generate_call_to_adapt_shadow_stack_for_deopt(masm, false);
        // Store offset of return address for deoptimizer.
        masm.isolate().heap_mut().set_construct_stub_invoke_deopt_pc_offset_i32(masm.pc_offset());
        masm.jmp(deopt_entry.p(), LabelDistance::Far);
    }
}

pub unsafe fn generate_interpreter_enter_bytecode(masm: Ptr<MacroAssembler>) {
    masm.assert_in_sandboxed_execution_mode();
    // Set the return address to the correct point in the interpreter entry
    // trampoline.
    let mut builtin_trampoline = Label::new();
    let mut trampoline_loaded = Label::new();
    let interpreter_entry_return_pc_offset = masm.isolate().heap_mut().interpreter_entry_return_pc_offset();
    // DCHECK_NE(interpreter_entry_return_pc_offset, Smi::zero());
    // If the SFI function_data is an InterpreterData, the function will have a
    // custom copy of the interpreter entry trampoline for profiling. If so,
    // get the custom trampoline, otherwise grab the entry address of the global
    // trampoline.
    Assembler::movq::<Register, Operand>(&*masm, RBX, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
        *v
    });
    let shared_function_info = RBX;
    masm.load_tagged_field(
        shared_function_info,
        field_operand(RBX, offset_of!(JSFunction, shared_function_info) as i32),
    );
    let mut is_interpreter_data = Label::new();
    masm.load_trusted_unknown_pointer_field(
        RBX,
        field_operand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
        SCRATCH_REGISTER,
        Ptr::to(&mut initializer_list::of(&[tuple::with_3_values_0(
            instance_types::INTERPRETER_DATA_TYPE,
            is_interpreter_data.p(),
            LabelDistance::Near,
        )])),
        Ptr::null(),
    );
    masm.jmp(builtin_trampoline.p(), LabelDistance::Near);
    masm.bind(is_interpreter_data.p());
    masm.load_interpreter_data_interpreter_trampoline(RBX, RBX);
    masm.load_code_instruction_start(RBX, RBX, JS_ENTRYPOINT_TAG);
    masm.jmp(trampoline_loaded.p(), LabelDistance::Near);
    masm.bind(builtin_trampoline.p());
    // TODO(jgruber): Replace this by a lookup in the builtin entry table.
    Assembler::movq::<Register, Operand>(
        &*masm,
        RBX,
        masm.external_reference_as_operand_external_reference(
            ExternalReference::address_of_interpreter_entry_trampoline_instruction_start(masm.isolate()),
            SCRATCH_REGISTER,
        ),
    );
    masm.bind(trampoline_loaded.p());
    masm.addq::<Register, Immediate>(RBX, Immediate::new(interpreter_entry_return_pc_offset.value()));
    Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, RBX);
    // Initialize dispatch table register.
    masm.move_external_reference(
        INTERPRETER_DISPATCH_TABLE_REGISTER,
        ExternalReference::interpreter_dispatch_table_address(masm.isolate()),
    );
    // Get the bytecode array pointer from the frame.
    Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
        *v
    });
    if FlagValues::DEBUG_CODE.to_value() {
        // Check function data field is actually a BytecodeArray object.
        masm.is_object_type(INTERPRETER_BYTECODE_ARRAY_REGISTER, instance_types::BYTECODE_ARRAY_TYPE, SCRATCH_REGISTER);
    }
    // Get the target bytecode offset from the frame.
    masm.smi_untag_unsigned_with_src(INTERPRETER_BYTECODE_OFFSET_REGISTER, {
        rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
        *v
    });
    if FlagValues::DEBUG_CODE.to_value() {
        let mut okay = Label::new();
        Assembler::cmpq::<Register, Immediate>(
            &*masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG),
        );
        masm.j(Condition::GreaterEqual, okay.p(), LabelDistance::Near);
        masm.int3();
        masm.bind(okay.p());
    }
    // Dispatch to the target bytecode.
    masm.movzxbq(SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct_with_index(
                INTERPRETER_BYTECODE_ARRAY_REGISTER,
                INTERPRETER_BYTECODE_OFFSET_REGISTER,
                ScaleFactor::Times1,
                0
            )
        );
        *v
    });
    Assembler::movq::<Register, Operand>(&*masm, JAVA_SCRIPT_CALL_CODE_START_REGISTER, {
        rt::local!(
            v = Operand::construct_with_index(
                INTERPRETER_DISPATCH_TABLE_REGISTER,
                SCRATCH_REGISTER,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                0
            )
        );
        *v
    });
    // Jump to the interpreter entry, and call JAVA_SCRIPT_CALL_CODE_START_REGISTER.
    masm.jmp_register(RBX, /* notrack= */ true);
}

impl Generate {
    pub unsafe fn InterpreterEnterAtNextBytecode(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        masm.isolate().heap_mut().set_deopt_pc_offset_after_adapt_shadow_stack_i32(masm.pc_offset());
        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.smi_untag_unsigned_with_src(INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        let mut enter_bytecode = Label::new();
        let mut function_entry_bytecode = Label::new();
        Assembler::cmpq::<Register, Immediate>(
            &*masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG + FUNCTION_ENTRY_BYTECODE_OFFSET),
        );
        masm.j(Condition::Equal, function_entry_bytecode.p(), LabelDistance::Far);
        // Load the current bytecode.
        masm.movzxbq(RBX, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::Times1,
                    0
                )
            );
            *v
        });
        // Advance to the next bytecode.
        let mut if_return = Label::new();
        advance_bytecode_offset_or_return(
            masm,
            INTERPRETER_BYTECODE_ARRAY_REGISTER,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            RBX,
            RCX,
            R8,
            if_return.p(),
        );
        masm.bind(enter_bytecode.p());
        // Convert new bytecode offset to a Smi and save in the stackframe.
        masm.smi_tag(INTERPRETER_BYTECODE_OFFSET_REGISTER);
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
        );
        generate_interpreter_enter_bytecode(masm);
        masm.bind(function_entry_bytecode.p());
        // If the code deoptimizes during the implicit function entry stack interrupt
        // check, it will have a bailout ID of FUNCTION_ENTRY_BYTECODE_OFFSET, which is
        // not a valid bytecode offset. Detect this case and advance to the first
        // actual bytecode.
        masm.move_(INTERPRETER_BYTECODE_OFFSET_REGISTER, (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize);
        masm.jmp(enter_bytecode.p(), LabelDistance::Far);
        // We should never take the if_return path.
        masm.bind(if_return.p());
        masm.abort(AbortReason::InvalidBytecodeAdvance);
    }

    pub unsafe fn InterpreterEnterAtBytecode(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        masm.isolate().heap_mut().set_deopt_pc_offset_after_adapt_shadow_stack_i32(masm.pc_offset());
        generate_interpreter_enter_bytecode(masm);
    }

    pub unsafe fn BaselineOutOfLinePrologue(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let feedback_cell = R8;
        let feedback_vector = R9;
        let return_address = R11;
        let descriptor = Builtins::CallInterfaceDescriptorFor(builtin::BaselineOutOfLinePrologue);
        let closure =
            descriptor.get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::Closure as i32);
        // Load the feedback cell and vector from the closure.
        masm.load_tagged_field(feedback_cell, field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32));
        masm.load_tagged_field(feedback_vector, field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32));
        reset_feedback_vector_osr_urgency(masm, feedback_vector, SCRATCH_REGISTER);
        // Increment invocation count for the function.
        masm.incl::<Operand>(field_operand(feedback_vector, offset_of!(FeedbackVector, invocation_count) as i32));
        // Save the return address, so that we can push it to the end of the newly
        // set-up frame once we're done setting it up.
        masm.pop_return_address_to(return_address);
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.enter_frame(StackFrame::BASELINE);
        // Callee's
        // context.
        masm.push_register(
            descriptor
                .get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::CalleeContext as i32),
        );
        let callee_js_function =
            descriptor.get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::Closure as i32);
        // DCHECK_EQ(callee_js_function, JAVA_SCRIPT_CALL_TARGET_REGISTER);
        // DCHECK_EQ(callee_js_function, JS_FUNCTION_REGISTER);
        reset_js_function_age(masm, callee_js_function);
        masm.push_register(callee_js_function); // Callee's JS function.
        masm.push_register(descriptor.get_register_parameter(
            BaselineOutOfLinePrologueDescriptorParameterIndices::JavaScriptCallArgCount as i32,
        )); // Actual argument count.
        // We'll use the bytecode for both code age/OSR resetting, and pushing
        // onto the frame, so load it into a register.
        let bytecode_array = descriptor.get_register_parameter(
            BaselineOutOfLinePrologueDescriptorParameterIndices::InterpreterBytecodeArray as i32,
        );
        masm.push_register(bytecode_array);
        masm.push_register(feedback_cell);
        masm.push_register(feedback_vector);
        let new_target = descriptor.get_register_parameter(
            BaselineOutOfLinePrologueDescriptorParameterIndices::JavaScriptCallNewTarget as i32,
        );
        let mut call_stack_guard = Label::new();
        let frame_size = descriptor
            .get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::StackFrameSize as i32);
        // Stack check. This folds the checks for both the interrupt stack limit
        // check and the real stack limit into one by just checking for the
        // interrupt limit. The interrupt limit is either equal to the real stack
        // limit or tighter. By ensuring we have space until that limit after
        // building the frame we can quickly precheck both at once.
        //
        // TODO(v8:11429): Backport this folded check to the
        // InterpreterEntryTrampoline.
        masm.move_register(SCRATCH_REGISTER, RSP);
        // DCHECK_NE(frame_size, new_target);
        masm.subq_ps::<Register, Register>(SCRATCH_REGISTER, frame_size);
        Assembler::cmpq::<Register, Operand>(
            &*masm,
            SCRATCH_REGISTER,
            masm.stack_limit_as_operand(StackLimitKind::InterruptStackLimit),
        );
        masm.j(Condition::Below, call_stack_guard.p(), LabelDistance::Far);
        // Push the return address back onto the stack for return.
        masm.push_return_address_from(return_address);
        // Return to caller pushed pc, without any frame teardown.
        masm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        masm.ret();
        masm.bind(call_stack_guard.p());
        {
            // Push the baseline code return address now, as if it had been pushed by
            // the call to this builtin.
            masm.push_return_address_from(return_address);
            let _inner_frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            // Save incoming new target or generator
            masm.push_register(new_target);
            masm.push_dispatch_handle(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            masm.smi_tag(frame_size);
            masm.push_register(frame_size);
            masm.call_runtime_with_num_arguments(FunctionId::StackGuardWithGap, 1);
            masm.pop_dispatch_handle(JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            masm.pop(new_target);
        }
        // Return to caller pushed pc, without any frame teardown.
        masm.load_root(INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        masm.ret();
    }

    pub unsafe fn BaselineOutOfLinePrologueDeopt(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // We're here because we got deopted during BaselineOutOfLinePrologue's stack
        // check. Undo all its frame creation and call into the interpreter instead.

        // Drop feedback vector.
        masm.pop(SCRATCH_REGISTER);
        // Drop bytecode offset (was the feedback vector but got replaced during
        // deopt).
        masm.pop(SCRATCH_REGISTER);
        // Drop bytecode array
        masm.pop(SCRATCH_REGISTER);
        // argc.
        masm.pop(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
        // Closure.
        masm.pop(JAVA_SCRIPT_CALL_TARGET_REGISTER);
        // Context.
        masm.pop(CONTEXT_REGISTER);
        // Drop frame pointer
        masm.leave_frame(StackFrame::BASELINE);
        // Enter the interpreter.
        masm.tail_call_builtin(builtin::InterpreterEntryTrampoline);
    }
}

pub unsafe fn generate_continue_to_builtin_helper(
    masm: Ptr<MacroAssembler>,
    javascript_builtin: bool,
    with_result: bool,
) {
    generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
    masm.isolate().heap_mut().set_deopt_pc_offset_after_adapt_shadow_stack_i32(masm.pc_offset());
    let config = RegisterConfiguration::default();
    let allocatable_register_count = config.num_allocatable_general_registers();
    if with_result {
        if javascript_builtin {
            // SCRATCH_REGISTER is not included in the allocateable registers.
            Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, RAX);
        } else {
            // Overwrite the hole inserted by the deoptimizer with the return value
            // from the LAZY deopt point.
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(
                        v = Operand::construct(
                            RSP,
                            config
                                .num_allocatable_general_registers()
                                .wrapping_mul(SYSTEM_POINTER_SIZE)
                                .wrapping_add(BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE)
                        )
                    );
                    *v
                },
                RAX,
            );
        }
    }
    let mut i = allocatable_register_count.wrapping_sub(1);
    while i >= 0 {
        let code = config.get_allocatable_general_code(i);
        masm.popq(RegisterBase::from_code(code as i8));
        if javascript_builtin && code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.code() as i32 {
            masm.smi_untag_unsigned(RegisterBase::from_code(code as i8));
        }
        i -= 1;
    }
    if with_result && javascript_builtin {
        // Overwrite the hole inserted by the deoptimizer with the return value from
        // the LAZY deopt point. rax contains the arguments count, the return value
        // from LAZY is always the last argument.
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSP,
                        RAX,
                        ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                        BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE
                            - kJSArgcReceiverSlots * SYSTEM_POINTER_SIZE
                    )
                );
                *v
            },
            SCRATCH_REGISTER,
        );
    }
    Assembler::movq::<Register, Operand>(&*masm, RBP, {
        rt::local!(v = Operand::construct(RSP, BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE_FROM_FP));
        *v
    });
    let offset_to_pc = BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE_FROM_FP - SYSTEM_POINTER_SIZE;
    masm.popq_operand({
        rt::local!(v = Operand::construct(RSP, offset_to_pc));
        *v
    });
    masm.drop_(offset_to_pc / SYSTEM_POINTER_SIZE);
    // Replace the builtin index Smi on the stack with the instruction start
    // address of the builtin from the builtins table, and then jump to this
    // address
    masm.popq(SCRATCH_REGISTER);
    Assembler::movq::<Register, Operand>(
        &*masm,
        SCRATCH_REGISTER,
        masm.entry_from_builtin_index_as_operand(SCRATCH_REGISTER),
    );
    masm.jmp_register(SCRATCH_REGISTER, false);
}

impl Generate {
    pub unsafe fn ContinueToCodeStubBuiltin(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_continue_to_builtin_helper(masm, false, false);
    }

    pub unsafe fn ContinueToCodeStubBuiltinWithResult(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_continue_to_builtin_helper(masm, false, true);
    }

    pub unsafe fn ContinueToJavaScriptBuiltin(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_continue_to_builtin_helper(masm, true, false);
    }

    pub unsafe fn ContinueToJavaScriptBuiltinWithResult(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_continue_to_builtin_helper(masm, true, true);
    }

    pub unsafe fn NotifyDeoptimized(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // Enter an internal frame.
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.call_runtime(FunctionId::NotifyDeoptimized);
            // Tear down internal frame.
        }
        // DCHECK_EQ(INTERPRETER_ACCUMULATOR_REGISTER.code(), rax.code());
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RSP, PC_ON_STACK_SIZE));
            *v
        });
        Assembler::ret(&*masm, add_argument_padding_slots(1).wrapping_mul(SYSTEM_POINTER_SIZE)); // Remove rax and padding.
    }
}

pub unsafe fn generate_call(
    masm: Ptr<MacroAssembler>,
    argc: Register,
    target: Register,
    mode: ConvertReceiverMode,
    error_string_root: optional_2<RootIndex>,
) {
    let map = TaggedRegister::new(RCX);
    let instance_type = RDX;
    // DCHECK(!are_aliased(argc, target, map.reg(), instance_type));
    let mut not_a_function = Label::new();
    let mut non_callable = Label::new();
    let mut class_constructor = Label::new();
    masm.jump_if_smi(target, non_callable.p(), LabelDistance::Far);
    masm.load_map_tagged_register(map, target);
    masm.cmp_instance_type_range_tagged_register(
        map,
        instance_type,
        instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
        instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
    );
    masm.j(Condition::Above, not_a_function.p(), LabelDistance::Far);
    // Nearly all targets are functions. So this is the code of
    // Builtins::call_function(mode) and not a jump to it.
    // DCHECK_EQ(target, rdi);
    // DCHECK_EQ(argc, rax);
    generate_call_function(masm, mode);
    masm.bind(not_a_function.p());
    masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32));
    masm.tail_call_builtin_with_cc(builtin::CallBoundFunction, Condition::Equal);
    // Check if target has a [[Call]] internal method.
    let flags = RCX;
    rt::dcheck!(!are_aliased(argc, target, flags));
    masm.movzxbl::<Operand>(flags, field_operand_tagged_register(map, offset_of!(Map, bit_field) as i32));
    masm.testl::<Register, Immediate>(flags, Immediate::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as i32));
    masm.j(Condition::ZERO, non_callable.p(), LabelDistance::Near);
    // Check if target is a proxy and call CallProxy external builtin
    masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_PROXY_TYPE as i32));
    masm.tail_call_builtin_with_cc(builtin::CallProxy, Condition::Equal);
    // Check if target is a wrapped function and call CallWrappedFunction external
    // builtin
    masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_WRAPPED_FUNCTION_TYPE as i32));
    masm.tail_call_builtin_with_cc(builtin::CallWrappedFunction, Condition::Equal);
    // ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList)
    // Check that the function is not a "classConstructor".
    masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32));
    masm.j(Condition::Equal, class_constructor.p(), LabelDistance::Far);
    // 2. Call to something else, which might have a [[Call]] internal method (if
    // not we raise an exception).
    // Overwrite the original receiver with the (original) target.
    let args = StackArgumentsAccessor::new(RAX);
    Assembler::movq::<Operand, Register>(&*masm, args.get_receiver_operand(), target);
    // Let the "call_as_function_delegate" take care of the rest.
    masm.load_native_context_slot(target, ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX as i32);
    masm.tail_call_builtin(Builtins::CallFunction(ConvertReceiverMode::NotNullOrUndefined));
    // 3. Call to something that is not callable.
    masm.bind(non_callable.p());
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        if !error_string_root.has_value() {
            // Use the simpler error for Call
            masm.push_register(target);
            masm.call_runtime(FunctionId::ThrowCalledNonCallable);
        } else {
            // Use the more specific error for Function.prototype.call/apply
            masm.load_root(RDX, *error_string_root.value_mut());
            masm.push_register(target);
            masm.push_register(RDX);
            masm.call_runtime(FunctionId::ThrowTargetNonFunction);
            masm.trap();
        }
    }
    // 4. The function is a "classConstructor", need to raise an exception.
    masm.bind(class_constructor.p());
    let _frame = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
    masm.push_register(target);
    masm.call_runtime(FunctionId::ThrowConstructorNonCallableError);
    masm.trap();
}

impl Generate {
    pub unsafe fn FunctionPrototypeApply(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax     : argc
        //  -- rsp[0]  : return address
        //  -- rsp[1]  : receiver
        //  -- rsp[2]  : thisArg
        //  -- rsp[3]  : argArray
        // -----------------------------------

        // 1. Load receiver into rdi, argArray into rbx (if present), remove all
        // arguments from the stack (including the receiver), and push thisArg (if
        // present) instead.
        let mut no_arg_array = Label::new();
        let mut no_this_arg = Label::new();
        let args = StackArgumentsAccessor::new(RAX);
        masm.load_root(RDX, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(&*masm, RBX, RDX);
        Assembler::movq::<Register, Operand>(&*masm, RDI, args.index(0));
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(0)));
        masm.j(Condition::Equal, no_this_arg.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RDX, args.index(1));
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(1)));
        masm.j(Condition::Equal, no_arg_array.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RBX, args.index(2));
        masm.bind(no_arg_array.p());
        masm.bind(no_this_arg.p());
        masm.drop_arguments_and_push_new_receiver(RAX, RDX, RCX);
        // ----------- S t a t e -------------
        //  -- rbx     : argArray
        //  -- rdi     : receiver
        //  -- rsp[0]  : return address
        //  -- rsp[8]  : thisArg
        // -----------------------------------

        // 2. We don't need to check explicitly for callable receiver here,
        // since that's the first thing the Call/CallWithArrayLike builtins
        // will do.

        // 3. Tail call with no arguments if argArray is null or undefined.
        let mut no_arguments = Label::new();
        masm.jump_if_root(RBX, RootIndex::NullValue, no_arguments.p(), LabelDistance::Near);
        masm.jump_if_root(RBX, RootIndex::UndefinedValue, no_arguments.p(), LabelDistance::Near);
        // 4a. Apply the receiver to the given argArray.
        masm.tail_call_builtin(builtin::CallWithArrayLike);
        // 4b. The argArray is either null or undefined, so we tail call without any
        // arguments to the receiver. Since we did not create a frame for
        // Function.prototype.apply() yet, we use a normal Call builtin here.
        masm.bind(no_arguments.p());
        masm.move_(RAX, js_parameter_count(0) as isize);
        let target = RDI;
        generate_call(
            masm,
            RAX,
            target,
            ConvertReceiverMode::Any,
            optional_2::from_value(RootIndex::Function_prototype_apply_string),
        );
    }

    pub unsafe fn FunctionPrototypeCall(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // Stack Layout:
        // rsp[0]           : Return address
        // rsp[8]           : Argument 0 (receiver: callable to call)
        // rsp[16]          : Argument 1
        //  ...
        // rsp[8 * n]       : Argument n-1
        // rsp[8 * (n + 1)] : Argument n
        // rax contains the number of arguments, n.

        // 1. Get the callable to call (passed as receiver) from the stack.
        let args = StackArgumentsAccessor::new(RAX);
        Assembler::movq::<Register, Operand>(&*masm, RDI, args.get_receiver_operand());
        // 2. Save the return address and drop the callable.
        masm.pop_return_address_to(RBX);
        masm.pop(SCRATCH_REGISTER);
        // 3. Make sure we have at least one argument.
        let mut done = Label::new();
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(0)));
        masm.j(Condition::Greater, done.p(), LabelDistance::Near);
        masm.push_root(RootIndex::UndefinedValue);
        masm.incq::<Register>(RAX);
        masm.bind(done.p());
        // 4. Push back the return address one slot down on the stack (overwriting the
        // original callable), making the original first argument the new receiver.
        masm.push_return_address_from(RBX);
        masm.decq(RAX); // One fewer argument (first argument is new receiver).
        // 5. Call the callable.
        // Since we did not create a frame for Function.prototype.call() yet,
        // we use a normal Call builtin here.

        let target = RDI;
        generate_call(
            masm,
            RAX,
            target,
            ConvertReceiverMode::Any,
            optional_2::from_value(RootIndex::Function_prototype_call_string),
        );
    }

    pub unsafe fn ReflectApply(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax     : argc
        //  -- rsp[0]  : return address
        //  -- rsp[8]  : receiver
        //  -- rsp[16] : target         (if argc >= 1)
        //  -- rsp[24] : thisArgument   (if argc >= 2)
        //  -- rsp[32] : argumentsList  (if argc == 3)
        // -----------------------------------

        // 1. Load target into rdi (if present), argumentsList into rbx (if present),
        // remove all arguments from the stack (including the receiver), and push
        // thisArgument (if present) instead.
        let mut done = Label::new();
        let args = StackArgumentsAccessor::new(RAX);
        masm.load_root(RDI, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(&*masm, RDX, RDI);
        Assembler::movq::<Register, Register>(&*masm, RBX, RDI);
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(1)));
        masm.j(Condition::Below, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RDI, args.index(1)); // target
        masm.j(Condition::Equal, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RDX, args.index(2)); // thisArgument
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(3)));
        masm.j(Condition::Below, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RBX, args.index(3)); // argumentsList
        masm.bind(done.p());
        masm.drop_arguments_and_push_new_receiver(RAX, RDX, RCX);
        // ----------- S t a t e -------------
        //  -- rbx     : argumentsList
        //  -- rdi     : target
        //  -- rsp[0]  : return address
        //  -- rsp[8]  : thisArgument
        // -----------------------------------

        // 2. We don't need to check explicitly for callable target here,
        // since that's the first thing the Call/CallWithArrayLike builtins
        // will do.

        // 3. Apply the target to the given argumentsList.
        masm.tail_call_builtin(builtin::CallWithArrayLike);
    }

    pub unsafe fn ReflectConstruct(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax     : argc
        //  -- rsp[0]  : return address
        //  -- rsp[8]  : receiver
        //  -- rsp[16] : target
        //  -- rsp[24] : argumentsList
        //  -- rsp[32] : new.target (optional)
        // -----------------------------------

        // 1. Load target into rdi (if present), argumentsList into rbx (if present),
        // new.target into rdx (if present, otherwise use target), remove all
        // arguments from the stack (including the receiver), and push thisArgument
        // (if present) instead.
        let mut done = Label::new();
        let args = StackArgumentsAccessor::new(RAX);
        masm.load_root(RDI, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(&*masm, RDX, RDI);
        Assembler::movq::<Register, Register>(&*masm, RBX, RDI);
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(1)));
        masm.j(Condition::Below, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RDI, args.index(1)); // target
        Assembler::movq::<Register, Register>(&*masm, RDX, RDI); // new.target defaults to target
        masm.j(Condition::Equal, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RBX, args.index(2)); // argumentsList
        Assembler::cmpq::<Register, Immediate>(&*masm, RAX, Immediate::new(js_parameter_count(3)));
        masm.j(Condition::Below, done.p(), LabelDistance::Near);
        Assembler::movq::<Register, Operand>(&*masm, RDX, args.index(3)); // new.target
        masm.bind(done.p());
        masm.drop_arguments_and_push_new_receiver_operand(RAX, masm.root_as_operand(RootIndex::UndefinedValue), RCX);
        // ----------- S t a t e -------------
        //  -- rbx     : argumentsList
        //  -- rdx     : new.target
        //  -- rdi     : target
        //  -- rsp[0]  : return address
        //  -- rsp[8]  : receiver (undefined)
        // -----------------------------------

        // 2. We don't need to check explicitly for constructor target here,
        // since that's the first thing the Construct/ConstructWithArrayLike
        // builtins will do.

        // 3. We don't need to check explicitly for constructor new.target here,
        // since that's the second thing the Construct/ConstructWithArrayLike
        // builtins will do.

        // 4. Construct the target with the given new.target and argumentsList.
        masm.tail_call_builtin(builtin::ConstructWithArrayLike);
    }
}

/// Allocate new stack space for |count| arguments and shift all existing
/// arguments already on the stack. |pointer_to_new_space_out| points to the
/// first free slot on the stack to copy additional arguments to and
/// |argc_in_out| is updated to include |count|.
pub unsafe fn generate_allocate_space_and_shift_existing_arguments(
    masm: Ptr<MacroAssembler>,
    count: Register,
    argc_in_out: Register,
    pointer_to_new_space_out: Register,
    scratch1: Register,
    scratch2: Register,
) {
    // DCHECK(!are_aliased(count, argc_in_out, pointer_to_new_space_out, scratch1, scratch2, SCRATCH_REGISTER));
    // Use pointer_to_new_space_out as scratch until we set it to the correct
    // value at the end.
    let old_rsp = pointer_to_new_space_out;
    let new_space = SCRATCH_REGISTER;
    Assembler::movq::<Register, Register>(&*masm, old_rsp, RSP);
    masm.leaq(new_space, {
        rt::local!(v = Operand::construct_with_scale(count, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
        *v
    });
    masm.allocate_stack_space(new_space);
    let copy_count = argc_in_out;
    let current = scratch2;
    let value = SCRATCH_REGISTER;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    masm.move_(current, 0);
    masm.jmp(entry.p(), LabelDistance::Far);
    masm.bind(loop_.p());
    Assembler::movq::<Register, Operand>(&*masm, value, {
        rt::local!(v = Operand::construct_with_index(old_rsp, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
        *v
    });
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct_with_index(RSP, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        },
        value,
    );
    masm.incq::<Register>(current);
    masm.bind(entry.p());
    Assembler::cmpq::<Register, Register>(&*masm, current, copy_count);
    masm.j(Condition::LessEqual, loop_.p(), LabelDistance::Near);
    // Point to the next free slot above the shifted arguments (copy_count + 1
    // slot for the return address).
    masm.leaq(pointer_to_new_space_out, {
        rt::local!(
            v = Operand::construct_with_index(
                RSP,
                copy_count,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                SYSTEM_POINTER_SIZE
            )
        );
        *v
    });
    // We use addl instead of addq here because we can omit REX.W, saving 1 byte.
    // We are especially constrained here because we are close to reaching the
    // limit for a near jump to the stackoverflow label, so every byte counts.
    masm.addl::<Register, Register>(argc_in_out, count); // Update total number of arguments.
}

impl Generate {
    /// TODO(v8:11615): Observe Code::MAX_ARGUMENTS in CallOrConstructVarargs
    pub unsafe fn CallOrConstructVarargs(masm: *mut MacroAssembler, target_builtin: Builtin) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rdi    : target
        //  -- rax    : number of parameters on the stack
        //  -- rbx    : arguments list (a FixedArray)
        //  -- rcx    : len (number of elements to push from args)
        //  -- rdx    : new.target (for [[Construct]])
        //  -- rsp[0] : return address
        // -----------------------------------

        if FlagValues::DEBUG_CODE.to_value() {
            // Allow rbx to be a FixedArray, or a FixedDoubleArray if rcx == 0.
            let mut ok = Label::new();
            let mut fail = Label::new();
            let map = R9;
            masm.load_map(map, RBX);
            masm.cmp_instance_type(map, instance_types::FIXED_ARRAY_TYPE);
            masm.j(Condition::Equal, ok.p(), LabelDistance::Far);
            masm.cmp_instance_type(map, instance_types::FIXED_DOUBLE_ARRAY_TYPE);
            masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
            masm.cmp(RCX, 0);
            masm.j(Condition::Equal, ok.p(), LabelDistance::Far);
            // Fall through.
            masm.bind(fail.p());
            masm.abort(AbortReason::OperandIsNotAFixedArray);
            masm.bind(ok.p());
        }
        let mut stack_overflow = Label::new();
        masm.stack_overflow_check(RCX, stack_overflow.p(), LabelDistance::Near);
        // Push additional arguments onto the stack.
        // Move the arguments already in the stack,
        // including the receiver and the return address.
        // rcx: Number of arguments to make room for.
        // rax: Number of arguments already on the stack.
        // r8: Points to first free slot on the stack after arguments were shifted.
        generate_allocate_space_and_shift_existing_arguments(masm, RCX, RAX, R8, R9, R12);
        // Copy the additional arguments onto the stack.
        let value = R12;
        let src = RBX;
        let dest = R8;
        let num = RCX;
        let current = R9;
        masm.move_(current, 0);
        let mut done = Label::new();
        let mut push = Label::new();
        let mut loop_ = Label::new();
        masm.bind(loop_.p());
        masm.cmpl::<Register, Register>(current, num);
        masm.j(Condition::Equal, done.p(), LabelDistance::Near);
        // Turn the hole into undefined as we go.
        masm.load_tagged_field(
            value,
            field_operand_register(
                src,
                current,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
        masm.compare_root_register(value, RootIndex::TheHoleValue, ComparisonMode::Default);
        masm.j(Condition::NotEqual, push.p(), LabelDistance::Near);
        masm.load_root(value, RootIndex::UndefinedValue);
        masm.bind(push.p());
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct_with_index(dest, current, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
                *v
            },
            value,
        );
        masm.incl::<Register>(current);
        masm.jmp(loop_.p(), LabelDistance::Far);
        masm.bind(done.p());
        // Tail-call to the actual Call or Construct builtin.
        masm.tail_call_builtin(target_builtin);
        masm.bind(stack_overflow.p());
        // Rewrite the stack frame to capture target, arguments list and length
        // Pop return address
        masm.pop(SCRATCH_REGISTER);
        // - receiver already on the stack.
        const { assert!(SuperSpreadArgs::RECEIVER_OFFSET_FROM_END == 4) };
        // - target
        const { assert!(SuperSpreadArgs::TARGET_OFFSET_FROM_END == 3) };
        masm.push_register(RDI);
        // - arguments list
        const { assert!(SuperSpreadArgs::ARGLIST_OFFSET_FROM_END == 2) };
        masm.push_register(RBX);
        // - len of arguments list
        const { assert!(SuperSpreadArgs::ARGLIST_LENGTH_OFFSET_FROM_END == 1) };
        masm.smi_tag(RCX);
        masm.push_register(RCX);
        // - return address
        masm.push_register(SCRATCH_REGISTER);
        // - adjust arg count
        masm.addq::<Register, Immediate>(RAX, Immediate::new(SuperSpreadArgs::NUM_EXTRA_ARGS - 1));
        masm.tail_call_runtime(FunctionId::VarargStackOverflow);
    }

    pub unsafe fn CallOrConstructForwardVarargs(
        masm: *mut MacroAssembler,
        mode: CallOrConstructMode,
        target_builtin: Builtin,
    ) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (for [[Construct]] calls)
        //  -- rdi : the target to call (can be any Object)
        //  -- rcx : start index (to support rest parameters)
        // -----------------------------------

        // Check if new.target has a [[Construct]] internal method.
        if matches!(mode, CallOrConstructMode::Construct) {
            let mut new_target_constructor = Label::new();
            let mut new_target_not_constructor = Label::new();
            masm.jump_if_smi(RDX, new_target_not_constructor.p(), LabelDistance::Near);
            masm.load_map(RBX, RDX);
            masm.testb_operand(
                field_operand(RBX, offset_of!(Map, bit_field) as i32),
                Immediate::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as i32),
            );
            masm.j(Condition::NOT_ZERO, new_target_constructor.p(), LabelDistance::Near);
            masm.bind(new_target_not_constructor.p());
            {
                let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
                masm.enter_frame(StackFrame::INTERNAL);
                masm.push_register(RDX);
                masm.call_runtime(FunctionId::ThrowNotConstructor);
            }
            masm.bind(new_target_constructor.p());
        }
        let mut stack_done = Label::new();
        let mut stack_overflow = Label::new();
        Assembler::movq::<Register, Operand>(&*masm, R8, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        masm.decq(R8); // Exclude receiver.
        masm.subl::<Register, Register>(R8, RCX);
        masm.j(Condition::LessEqual, stack_done.p(), LabelDistance::Far);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments already in the stack
        //  -- rbp : point to the caller stack frame
        //  -- rcx : start index (to support rest parameters)
        //  -- rdx : the new target (for [[Construct]] calls)
        //  -- rdi : the target to call (can be any Object)
        //  -- r8  : number of arguments to copy, i.e. arguments count - start index
        // -----------------------------------

        // Check for stack overflow.
        masm.stack_overflow_check(R8, stack_overflow.p(), LabelDistance::Near);
        // Forward the arguments from the caller frame.
        // Move the arguments already in the stack,
        // including the receiver and the return address.
        // r8: Number of arguments to make room for.
        // rax: Number of arguments already on the stack.
        // r9: Points to first free slot on the stack after arguments were shifted.
        generate_allocate_space_and_shift_existing_arguments(masm, R8, RAX, R9, R12, R15);
        // Point to the first argument to copy (skipping receiver).
        masm.leaq(RCX, {
            rt::local!(
                v = Operand::construct_with_scale(
                    RCX,
                    ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                    CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + SYSTEM_POINTER_SIZE
                )
            );
            *v
        });
        masm.addq::<Register, Register>(RCX, RBP);
        // Copy the additional caller arguments onto the stack.
        // TODO(victorgomes): Consider using forward order as potentially more cache
        // friendly.
        let src = RCX;
        let dest = R9;
        let num = R8;
        let mut loop_ = Label::new();
        masm.bind(loop_.p());
        masm.decq(num);
        Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(src, num, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
            *v
        });
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct_with_index(dest, num, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
        masm.j(Condition::NOT_ZERO, loop_.p(), LabelDistance::Far);
        masm.bind(stack_done.p());
        // Tail-call to the actual Call or Construct builtin.
        masm.tail_call_builtin(target_builtin);
        masm.bind(stack_overflow.p());
        masm.tail_call_runtime(FunctionId::ThrowStackOverflow);
    }

    pub unsafe fn CallFunction(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        let masm = Ptr::new(masm);
        generate_call_function(masm, mode);
    }
}

/// The code of Builtins::call_function(mode).
pub unsafe fn generate_call_function(masm: Ptr<MacroAssembler>, mode: ConvertReceiverMode) {
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdi : the function to call (checked to be a JSFunction)
    // -----------------------------------

    let args = StackArgumentsAccessor::new(RAX);
    // Enter the context of the function; ToObject has to run in the function
    // context, and we also need to take the global proxy from the function
    // context in case of conversion.
    masm.load_tagged_field(RSI, field_operand(RDI, offset_of!(JSFunction, context) as i32));
    // We need to convert the receiver for non-native sloppy mode functions.
    let jump_if_strict_or_native = move |target: Ptr<Label>| {
        let shared_function_info = TaggedRegister::new(RDX);
        masm.load_tagged_field_tagged_register(
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        masm.testl::<Operand, Immediate>(
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new((<BitField<bool, 5, 1>>::MASK_BOOL | <BitField<bool, 6, 1>>::MASK_BOOL) as i32),
        );
        masm.j(Condition::NOT_ZERO, target, LabelDistance::Far);
    };
    let mut done_convert = Label::new();
    if matches!(mode, ConvertReceiverMode::NullOrUndefined) {
        jump_if_strict_or_native(done_convert.p());
        // Patch receiver to global proxy.
        masm.load_global_proxy(RCX);
        Assembler::movq::<Operand, Register>(&*masm, args.get_receiver_operand(), RCX);
        masm.bind(done_convert.p());
        masm.invoke_function_code(RDI, NO_REG, RAX, InvokeType::Jump, ArgumentAdaptionMode::Adapt);
        return;
    }
    // Objects stay as they are in all functions. If the receiver isn't likely to
    // be undefined, it is likely to be an object, so look at the receiver first.
    // The caller has just loaded the function from it, while no other part of a
    // call needs the SharedFunctionInfo.
    let mut maybe_primitive = Label::new();
    if matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
        Assembler::movq::<Register, Operand>(&*masm, RCX, args.get_receiver_operand());
        masm.jump_if_smi(RCX, maybe_primitive.p(), LabelDistance::Far);
        masm.jump_if_js_any_is_primitive(RCX, RBX, maybe_primitive.p(), LabelDistance::Far);
    } else {
        jump_if_strict_or_native(done_convert.p());
        masm.jmp(maybe_primitive.p(), LabelDistance::Far);
    }
    masm.bind(done_convert.p());
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdi : the function to call (checked to be a JSFunction)
    //  -- rsi : the function context.
    // -----------------------------------

    masm.invoke_function_code(RDI, NO_REG, RAX, InvokeType::Jump, ArgumentAdaptionMode::Adapt);
    masm.bind(maybe_primitive.p());
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdi : the function to call (checked to be a JSFunction)
    //  -- rsi : the function context.
    // -----------------------------------

    let mut convert_to_object = Label::new();
    let mut convert_receiver = Label::new();
    if matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
        jump_if_strict_or_native(done_convert.p());
        Assembler::movq::<Register, Operand>(&*masm, RCX, args.get_receiver_operand());
    } else {
        Assembler::movq::<Register, Operand>(&*masm, RCX, args.get_receiver_operand());
        masm.jump_if_smi(RCX, convert_to_object.p(), LabelDistance::Near);
        masm.jump_if_js_any_is_not_primitive(
            RCX,
            RBX,
            done_convert.p(),
            LabelDistance::Far,
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
        );
        let mut convert_global_proxy = Label::new();
        masm.jump_if_root(RCX, RootIndex::UndefinedValue, convert_global_proxy.p(), LabelDistance::Near);
        masm.jump_if_not_root(RCX, RootIndex::NullValue, convert_to_object.p(), LabelDistance::Near);
        masm.bind(convert_global_proxy.p());
        // Patch receiver to global proxy.
        masm.load_global_proxy(RCX);
        masm.jmp(convert_receiver.p(), LabelDistance::Far);
    }
    masm.bind(convert_to_object.p());
    {
        // Convert receiver using ToObject.
        // TODO(bmeurer): Inline the allocation here to avoid building the frame
        // in the fast case? (fall back to AllocateInNewSpace?)
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        masm.smi_tag(RAX);
        masm.push_register(RAX);
        masm.push_register(RDI);
        Assembler::movq::<Register, Register>(&*masm, RAX, RCX);
        masm.push_register(RSI);
        masm.call_builtin(builtin::ToObject);
        masm.pop(RSI);
        Assembler::movq::<Register, Register>(&*masm, RCX, RAX);
        masm.pop(RDI);
        masm.pop(RAX);
        masm.smi_untag_unsigned(RAX);
    }
    masm.bind(convert_receiver.p());
    Assembler::movq::<Operand, Register>(&*masm, args.get_receiver_operand(), RCX);
    masm.jmp(done_convert.p(), LabelDistance::Far);
}

pub unsafe fn generate_push_bound_arguments(masm: Ptr<MacroAssembler>) {
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    // -----------------------------------

    // Load [[BoundArguments]] into rcx and length of that into rbx.
    let mut no_bound_arguments = Label::new();
    masm.load_tagged_field(RCX, field_operand(RDI, offset_of!(JSBoundFunction, bound_arguments) as i32));
    masm.movl::<Register, Operand>(RBX, field_operand(RCX, offset_of!(FixedArray, base.base.length) as i32));
    masm.testl::<Register, Register>(RBX, RBX);
    masm.j(Condition::ZERO, no_bound_arguments.p(), LabelDistance::Far);
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    //  -- rcx : the [[BoundArguments]] (implemented as FixedArray)
    //  -- rbx : the number of [[BoundArguments]] (checked to be non-zero)
    // -----------------------------------

    // Check the stack for overflow.
    let mut stack_overflow = Label::new();
    masm.stack_overflow_check(RBX, stack_overflow.p(), LabelDistance::Near);
    let mut done = Label::new();
    masm.jmp(done.p(), LabelDistance::Near);
    masm.bind(stack_overflow.p());
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.enter_frame(StackFrame::INTERNAL);
        masm.call_runtime(FunctionId::ThrowStackOverflow);
    }
    masm.bind(done.p());
    // Save Return Address and Receiver into registers.
    masm.pop(R8);
    masm.pop(R10);
    // Push [[BoundArguments]] to the stack.
    let mut loop_ = Label::new();
    masm.addq::<Register, Register>(RAX, RBX); // Adjust effective number of arguments.
    masm.bind(loop_.p());
    // Instead of doing decl(rbx) here subtract TAGGED_SIZE from the header
    // offset in order to be able to move decl(rbx) right before the loop
    // condition. This is necessary in order to avoid flags corruption by
    // pointer decompression code.
    masm.load_tagged_field(
        R12,
        field_operand_register(
            RCX,
            RBX,
            ScaleFactor::TIMES_TAGGED_SIZE,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
        ),
    );
    masm.push_register(R12);
    masm.decl::<Register>(RBX);
    masm.j(Condition::Greater, loop_.p(), LabelDistance::Far);
    // Recover Receiver and Return Address.
    masm.push_register(R10);
    masm.push_register(R8);
    masm.bind(no_bound_arguments.p());
}

impl Generate {
    pub unsafe fn CallBoundFunctionImpl(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the function to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Patch the receiver to [[BoundThis]].
        let args = StackArgumentsAccessor::new(RAX);
        masm.load_tagged_field(RBX, field_operand(RDI, offset_of!(JSBoundFunction, bound_this) as i32));
        Assembler::movq::<Operand, Register>(&*masm, args.get_receiver_operand(), RBX);
        // Push the [[BoundArguments]] onto the stack.
        generate_push_bound_arguments(masm);
        // Call the [[BoundTargetFunction]] via the Call builtin.
        masm.load_tagged_field(RDI, field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32));
        masm.tail_call_builtin(Builtins::Call(ConvertReceiverMode::Any));
    }

    pub unsafe fn Call(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the target to call (can be any Object)
        // -----------------------------------
        let target = RDI;
        generate_call(masm, RAX, target, mode, optional_2::from_nullopt_t(NULLOPT));
    }

    pub unsafe fn ConstructFunction(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSFunction)
        // -----------------------------------
        // Calling convention for function specific ConstructStubs require
        // rbx to contain either an AllocationSite or undefined.
        masm.load_root(RBX, RootIndex::UndefinedValue);
        // Jump to JSBuiltinsConstructStub or JSConstructStubGeneric.
        let shared_function_info = TaggedRegister::new(RCX);
        masm.load_tagged_field_tagged_register(
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        masm.testl::<Operand, Immediate>(
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new(<BitField<bool, 23, 1>>::MASK_BOOL as i32),
        );
        masm.tail_call_builtin_with_cc(builtin::JSBuiltinsConstructStub, Condition::NOT_ZERO);
        masm.tail_call_builtin(builtin::JSConstructStubGeneric);
    }

    pub unsafe fn ConstructBoundFunction(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Push the [[BoundArguments]] onto the stack.
        generate_push_bound_arguments(masm);
        // Patch new.target to [[BoundTargetFunction]] if new.target equals target.
        let mut done = Label::new();
        Assembler::cmpq::<Register, Register>(&*masm, RDI, RDX);
        masm.j(Condition::NotEqual, done.p(), LabelDistance::Near);
        masm.load_tagged_field(RDX, field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32));
        masm.bind(done.p());
        // Construct the [[BoundTargetFunction]] via the Construct builtin.
        masm.load_tagged_field(RDI, field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32));
        masm.tail_call_builtin(builtin::Construct);
    }

    pub unsafe fn Construct(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        // -----------------------------------
        let argc = RAX;
        let target = RDI;
        let map = RCX;
        let instance_type = R8;
        // DCHECK(!are_aliased(argc, target, map, instance_type));
        let args = StackArgumentsAccessor::new(argc);
        // Check if target is a Smi.
        let mut non_constructor = Label::new();
        masm.jump_if_smi(target, non_constructor.p(), LabelDistance::Far);
        // Check if target has a [[Construct]] internal method.
        masm.load_map(map, target);
        masm.testb_operand(
            field_operand(map, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitField::<bool, 5, 1, u8>::MASK_BOOL as i32),
        );
        masm.j(Condition::ZERO, non_constructor.p(), LabelDistance::Far);
        // Dispatch based on instance type.
        masm.cmp_instance_type_range(
            map,
            instance_type,
            instance_types::FIRST_JS_FUNCTION_TYPE,
            instance_types::LAST_JS_FUNCTION_TYPE,
        );
        masm.tail_call_builtin_with_cc(builtin::ConstructFunction, Condition::BelowEqual);
        // Only dispatch to bound functions after checking whether they are
        // constructors.
        masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32));
        masm.tail_call_builtin_with_cc(builtin::ConstructBoundFunction, Condition::Equal);
        // Only dispatch to proxies after checking whether they are constructors.
        masm.cmpw_register(instance_type, Immediate::new(instance_types::JS_PROXY_TYPE as i32));
        masm.tail_call_builtin_with_cc(builtin::ConstructProxy, Condition::Equal);
        // Called Construct on an exotic Object with a [[Construct]] internal method.
        // Overwrite the original receiver with the (original) target.
        Assembler::movq::<Operand, Register>(&*masm, args.get_receiver_operand(), target);
        // Let the "call_as_constructor_delegate" take care of the rest.
        masm.load_native_context_slot(target, ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32);
        masm.tail_call_builtin(Builtins::CallFunction(ConvertReceiverMode::Any));
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        masm.bind(non_constructor.p());
        masm.tail_call_builtin(builtin::ConstructedNonConstructable);
    }
}

pub unsafe fn generate_osr_entry(masm: Ptr<MacroAssembler>, entry_address: Register) {
    // Drop the return address on the stack and jump to the OSR entry
    // point of the function.
    masm.drop_(1);
    // TODO(sroettger): Use the notrack prefix since not all OSR entries emit an
    // endbr instruction yet.
    masm.jmp_register(entry_address, /* notrack= */ true);
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OsrSourceTier {
    Interpreter,
    Baseline,
    Maglev,
}

pub unsafe fn on_stack_replacement(
    masm: Ptr<MacroAssembler>,
    source: OsrSourceTier,
    maybe_target_code: Register,
    expected_param_count: Register,
) {
    let mut jump_to_optimized_code = Label::new();
    // If maybe_target_code is not null, no need to call into runtime.
    masm.testq_register::<Register>(maybe_target_code, maybe_target_code);
    masm.j(Condition::NotEqual, jump_to_optimized_code.p(), LabelDistance::Near);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Preserve arguments
        masm.push_register(expected_param_count);
        masm.call_runtime(FunctionId::CompileOptimizedOSR);
        // DCHECK_EQ(maybe_target_code, rax);
        masm.pop(expected_param_count);
    }
    // If the code object is null, just return to the caller.
    masm.testq_register::<Register>(RAX, RAX);
    masm.j(Condition::NotEqual, jump_to_optimized_code.p(), LabelDistance::Near);
    Assembler::ret(&*masm, 0);
    masm.bind(jump_to_optimized_code.p());
    if matches!(source, OsrSourceTier::Maglev) {
        // Maglev doesn't enter OSR'd code itself, since OSR depends on the
        // unoptimized (~= Ignition) stack frame layout. Instead, return to Maglev
        // code and let it deoptimize.
        Assembler::ret(&*masm, 0);
        return;
    }
    let scratch = RCX;
    check!(
        !are_aliased(maybe_target_code, expected_param_count, scratch),
        c"!AreAliased(maybe_target_code, expected_param_count, scratch)"
    );
    // OSR entry tracing.
    let mut next = Label::new();
    Assembler::cmpb_operand_operand_immediate(
        &*masm,
        masm.external_reference_as_operand_external_reference(
            ExternalReference::address_of_log_or_trace_osr(),
            SCRATCH_REGISTER,
        ),
        Immediate::new(0),
    );
    masm.j(Condition::Equal, next.p(), LabelDistance::Near);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Preserve arguments
        masm.push_register(maybe_target_code);
        masm.push_register(expected_param_count);
        masm.call_runtime_with_num_arguments(FunctionId::LogOrTraceOptimizedOSREntry, 0);
        masm.pop(expected_param_count);
        masm.pop(maybe_target_code);
    }
    masm.bind(next.p());
    // The code may have been marked for deoptimization since the caller loaded
    // it, e.g. by a GC during the budget interrupt. Return to the caller in that
    // case. There are no further runtime calls between here and OSR entry.
    let mut not_marked = Label::new();
    masm.test_code_is_marked_for_deoptimization(maybe_target_code);
    masm.j(Condition::ZERO, not_marked.p(), LabelDistance::Near);
    Assembler::ret(&*masm, 0);
    masm.bind(not_marked.p());
    if matches!(source, OsrSourceTier::Interpreter) {
        // Drop the handler frame that is be sitting on top of the actual
        // JavaScript frame.
        masm.leave();
    }
    // The optimized code doesn't count calls, so the counts of the function lack
    // the calls of this activation from here on. Count these activations.
    let mut done = Label::new();
    let feedback_vector = R8;
    // DCHECK(!are_aliased(maybe_target_code, expected_param_count, scratch, feedback_vector));
    Assembler::movq::<Register, Operand>(&*masm, feedback_vector, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
        *v
    });
    // Uses rcx, which is {scratch}.
    masm.load_feedback_vector(feedback_vector, feedback_vector, done.p(), LabelDistance::Near);
    masm.movzxbl::<Operand>(
        scratch,
        field_operand(feedback_vector, offset_of!(FeedbackVector, osr_entry_count) as i32),
    );
    masm.incl::<Register>(scratch);
    masm.testb_register(scratch, scratch);
    masm.j(Condition::ZERO, done.p(), LabelDistance::Near);
    masm.movb_operand(field_operand(feedback_vector, offset_of!(FeedbackVector, osr_entry_count) as i32), scratch);
    masm.bind(done.p());
    // Check we are actually jumping to an OSR code object. This among other
    // things ensures that the object contains deoptimization data below.
    masm.movl::<Register, Operand>(scratch, field_operand(maybe_target_code, Code::OSR_OFFSET_OFFSET as i32));
    masm.cmpl::<Register, Immediate>(scratch, Immediate::new(BytecodeOffset::none().to_int()));
    masm.sbx_check(Condition::NotEqual, AbortReason::ExpectedOsrCode);
    // Check the target has a matching parameter count. This ensures that the OSR
    // code will correctly tear down our frame when leaving.
    masm.movzxwq::<Operand>(scratch, field_operand(maybe_target_code, Code::PARAMETER_COUNT_OFFSET as i32));
    masm.smi_untag(expected_param_count);
    Assembler::cmpq::<Register, Register>(&*masm, scratch, expected_param_count);
    masm.sbx_check(Condition::Equal, AbortReason::OsrUnexpectedStackSize);
    masm.load_protected_pointer_field(
        scratch,
        field_operand(maybe_target_code, Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32),
    );
    // Load the OSR entrypoint offset from the deoptimization data.
    masm.smi_untag_field(
        scratch,
        field_operand(
            scratch,
            TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::offset_of_element_at(
                DeoptimizationData::OSR_PC_OFFSET_INDEX,
            ),
        ),
    );
    masm.load_code_instruction_start(maybe_target_code, maybe_target_code, JS_ENTRYPOINT_TAG);
    // Compute the target address = code_entry + osr_offset
    masm.addq::<Register, Register>(maybe_target_code, scratch);
    generate_osr_entry(masm, maybe_target_code);
}

impl Generate {
    pub unsafe fn InterpreterOnStackReplacement(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        const { assert!(OnStackReplacementDescriptorParameterIndices::ParameterCount as i32 == 2) };
        on_stack_replacement(
            masm,
            OsrSourceTier::Interpreter,
            OnStackReplacementDescriptor::maybe_target_code_register(),
            OnStackReplacementDescriptor::expected_parameter_count_register(),
        );
    }

    pub unsafe fn BaselineOnStackReplacement(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        const { assert!(OnStackReplacementDescriptorParameterIndices::ParameterCount as i32 == 2) };
        Assembler::movq::<Register, Operand>(&*masm, CONTEXT_REGISTER, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::CONTEXT_OFFSET));
            *v
        });
        on_stack_replacement(
            masm,
            OsrSourceTier::Baseline,
            OnStackReplacementDescriptor::maybe_target_code_register(),
            OnStackReplacementDescriptor::expected_parameter_count_register(),
        );
    }

    pub unsafe fn MaglevFunctionEntryStackCheck(masm: *mut MacroAssembler, save_new_target: bool) {
        let masm = Ptr::new(masm);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            if save_new_target {
                pointer_compression_is_enabled();
                masm.push_register(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            }
            masm.push_register(RAX);
            masm.call_runtime_with_num_arguments(FunctionId::StackGuardWithGap, 1);
            if save_new_target {
                masm.pop(JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            }
        }
        masm.ret();
    }
}

pub unsafe fn generate_restore_frame_description_registers(masm: Ptr<MacroAssembler>, frame_description: Register) {
    // Set the xmm (simd / double) registers.
    let config = RegisterConfiguration::default();
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    let mut i: i32 = 0;
    while i < config.num_allocatable_simd128_registers() {
        let code = config.get_allocatable_simd128_code(i);
        let xmm_reg = RegisterBase::<XMMRegister>::from_code(code as i8);
        let src_offset = code.wrapping_mul(SIMD128_SIZE).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_xmm_register(&*masm, xmm_reg, {
            rt::local!(v = Operand::construct(frame_description, src_offset));
            *v
        });
        i += 1;
    }
    // Restore the non-xmm registers from the stack.
    let mut i = NUM_REGISTERS as i32 - 1;
    while i >= 0 {
        'next: {
            let r = RegisterBase::<Register>::from_code(i as i8);
            // Do not restore rsp and SCRATCH_REGISTER.
            if r.eq(RSP.base) || r.eq(SCRATCH_REGISTER.base) {
                break 'next;
            }
            masm.popq(r);
        }
        i -= 1;
    }
}

/// Returns the offset beyond the last saved FP register.
pub unsafe fn save_wasm_params(masm: Ptr<MacroAssembler>) -> i32 {
    // Save all parameter registers (see wasm-linkage.h). They might be
    // overwritten in the subsequent runtime call. We don't have any callee-saved
    // registers in wasm, so no need to store anything else.
    const {
        assert!(
            (WasmLiftoffSetupFrameConstants::NUMBER_OF_SAVED_GP_PARAM_REGS + 1) as usize
                == rt::len(GP_PARAM_REGISTERS.p()),
            "frame size mismatch"
        )
    };
    for reg in rt::values_in(GP_PARAM_REGISTERS.p()) {
        masm.push_register(reg);
    }
    masm.allocate_stack_space_i32(SIMD128_SIZE.wrapping_mul(rt::len(FP_PARAM_REGISTERS.p()) as i32));
    let mut offset: i32 = 0;
    for reg in rt::values_in(FP_PARAM_REGISTERS.p()) {
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, offset));
                *v
            },
            reg,
        );
        offset = offset.wrapping_add(SIMD128_SIZE);
    }
    offset
}

/// Consumes the offset beyond the last saved FP register (as returned by
/// {save_wasm_params}).
pub unsafe fn restore_wasm_params(masm: Ptr<MacroAssembler>, mut offset: i32) {
    let range = reversed_array::<XMMRegister>(FP_PARAM_REGISTERS.p());
    let begin = range.begin_2();
    let end = range.end_2();
    while ne(begin, end) {
        let reg = *begin.deref();
        offset = offset.wrapping_sub(SIMD128_SIZE);
        Assembler::movdqu_xmm_register(&*masm, reg, {
            rt::local!(v = Operand::construct(RSP, offset));
            *v
        });
        begin.inc();
    }
    rt::dcheck!(0 == offset);
    masm.addq::<Register, Immediate>(
        RSP,
        Immediate::new(SIMD128_SIZE.wrapping_mul(rt::len(FP_PARAM_REGISTERS.p()) as i32)),
    );
    let range_2 = reversed_array::<Register>(GP_PARAM_REGISTERS.p());
    let begin_2 = range_2.begin_2();
    let end_2 = range_2.end_2();
    while ne(begin_2, end_2) {
        let reg = *begin_2.deref();
        masm.pop(reg);
        begin_2.inc();
    }
}

impl Generate {
    /// When this builtin is called, the topmost stack entry is the calling pc.
    /// This is replaced with the following:
    ///
    /// [     calling pc      ]  <-- rsp; popped by {ret}.
    /// [   alignment slot    ]  (only if V8_X64_16BYTE_STACK_ALIGNMENT_BOOL)
    /// [   feedback vector   ]
    /// [ Wasm instance data  ]
    /// [  WASM frame marker  ]
    /// [      saved rbp      ]  <-- rbp; this is where "calling pc" used to be.
    pub unsafe fn WasmLiftoffFrameSetup(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let func_index = LIFTOFF_FRAME_SETUP_FUNCTION_REG;
        let vector = R15;
        let calling_pc = RDI;
        masm.pop(calling_pc);
        masm.push_register(RBP);
        masm.move_register(RBP, RSP);
        masm.push_immediate(Immediate::new(StackFrame::type_to_marker(StackFrame::WASM)));
        masm.load_tagged_field(
            vector,
            field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::FEEDBACK_VECTORS_OFFSET as i32),
        );
        masm.load_tagged_field(
            vector,
            field_operand_register(
                vector,
                func_index,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
        let mut allocate_vector = Label::new();
        let mut done = Label::new();
        masm.jump_if_smi(vector, allocate_vector.p(), LabelDistance::Far);
        masm.bind(done.p());
        // Increment the total invocation count of the function.
        masm.smi_add_constant(field_operand(vector, FixedArray::offset_of_data_start_fixed_array()), Smi::from_int(1));
        masm.push_register(WASM_IMPLICIT_ARG_REGISTER);
        masm.push_register(vector);
        masm.push_register(calling_pc);
        Assembler::ret(&*masm, 0);
        masm.bind(allocate_vector.p());
        // Feedback vector doesn't exist yet. Call the runtime to allocate it.
        // We temporarily change the frame type for this, because we need special
        // handling by the stack walker in case of GC.
        // For the runtime call, we create the following stack layout:
        //
        // [ reserved slot for NativeModule ]  <-- arg[2]
        // [  ("declared") function index   ]  <-- arg[1] for runtime func.
        // [       Wasm instance data       ]  <-- arg[0]
        // [ ...spilled Wasm parameters...  ]
        // [           calling pc           ]
        // [   WASM_LIFTOFF_SETUP marker    ]
        // [           saved rbp            ]
        Assembler::movq::<Operand, Immediate>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, TypedFrameConstants::FRAME_TYPE_OFFSET));
                *v
            },
            Immediate::new(StackFrame::type_to_marker(StackFrame::WASM_LIFTOFF_SETUP)),
        );
        masm.set_has_frame(true);
        masm.push_register(calling_pc);
        let offset = save_wasm_params(masm);
        // Arguments to the runtime function: instance data, func_index.
        masm.push_register(WASM_IMPLICIT_ARG_REGISTER);
        masm.smi_tag(func_index);
        masm.push_register(func_index);
        // Allocate a stack slot where the runtime function can spill a pointer
        // to the NativeModule.
        masm.push_register(RSP);
        masm.move_smi(CONTEXT_REGISTER, Smi::zero());
        masm.call_runtime_with_num_arguments(FunctionId::WasmAllocateFeedbackVector, 3);
        Assembler::movq::<Register, Register>(&*masm, vector, RETURN_REGISTER0);
        restore_wasm_params(masm, offset);
        masm.pop(calling_pc);
        // Restore correct frame type.
        Assembler::movq::<Operand, Immediate>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, TypedFrameConstants::FRAME_TYPE_OFFSET));
                *v
            },
            Immediate::new(StackFrame::type_to_marker(StackFrame::WASM)),
        );
        masm.jmp(done.p(), LabelDistance::Far);
    }

    pub unsafe fn WasmCompileLazy(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // The function index was pushed to the stack by the caller as int32.
        masm.pop(R15);
        // Convert to Smi for the runtime call.
        masm.smi_tag(R15);
        {
            let _hard_abort = rt::scoped(HardAbortScope::new(masm.cast())); // Avoid calls to Abort.
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            // Save all parameters and restore them before jumping to the generated code
            // later. The spilled parameters are *not* visited by GC, but the
            // `WasmCompileLazy` runtime function does not trigger GC except for
            // exceptions (and then we unwind before using the spilled values).
            let offset = save_wasm_params(masm);
            // Push arguments for the runtime function.
            masm.push_register(WASM_IMPLICIT_ARG_REGISTER);
            masm.push_register(R15);
            // Initialize the JavaScript context with 0. c_entry will use it to
            // set the current context on the isolate.
            masm.move_smi(CONTEXT_REGISTER, Smi::zero());
            masm.call_runtime_with_num_arguments(FunctionId::WasmCompileLazy, 2);
            // The runtime function returns the jump table slot offset as a Smi. Use
            // that to compute the jump target in r15.
            masm.smi_untag_unsigned(RETURN_REGISTER0);
            Assembler::movq::<Register, Register>(&*masm, R15, RETURN_REGISTER0);
            restore_wasm_params(masm, offset);
            // After the instance data register has been restored, we can add the jump
            // table start to the jump table offset already stored in r15.
            masm.addq::<Register, Operand>(
                R15,
                field_mem_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::JUMP_TABLE_START_OFFSET as i32),
            );
        }
        // Finally, jump to the jump table slot for the function.
        masm.jmp_register(R15, false);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugBreakKind {
    /// Breakpoint or stepping (WasmDebugBreak).
    Break,
    /// Trap in debug code or trap handler (WasmTrapHandlerThrowTrap).
    Trap,
}

pub unsafe fn generate_wasm_debug_break_or_trap(masm: Ptr<MacroAssembler>, kind: DebugBreakKind) {
    let _hard_abort = rt::scoped(HardAbortScope::new(masm.cast())); // Avoid calls to Abort.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::WASM_DEBUG_BREAK));
        // Save all parameter registers. They might hold live values, we restore
        // them after the runtime call (for Break), or allow DevTools to inspect
        // them at trap sites (for Trap).
        // Note: For non-debug execution, saving registers and creating a
        // WASM_DEBUG_BREAK frame for trap handler traps might be redundant, but
        // traps are cold exceptional paths so this negligible overhead is fine to
        // keep the landing pad and trap handling unified.
        let range = reversed(WasmDebugBreakFrameConstants::PUSHED_GP_REGS);
        let begin = range.begin_2();
        let end = range.end_2();
        while begin.ne(end) {
            let reg = begin.deref();
            masm.push_register(reg);
            begin.inc();
        }
        let fp_stack_size = SIMD128_SIZE * WasmDebugBreakFrameConstants::NUM_PUSHED_FP_REGISTERS;
        masm.allocate_stack_space_i32(fp_stack_size);
        let mut offset = fp_stack_size;
        let range_2 = reversed(WasmDebugBreakFrameConstants::PUSHED_FP_REGS);
        let begin_2 = range_2.begin_2();
        let end_2 = range_2.end_2();
        while begin_2.ne(end_2) {
            let reg = begin_2.deref();
            offset = offset.wrapping_sub(SIMD128_SIZE);
            Assembler::movdqu(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, offset));
                    *v
                },
                reg,
            );
            begin_2.inc();
        }
        // Load instance data.
        Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct(RBP, 0));
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, WASM_IMPLICIT_ARG_REGISTER, {
            rt::local!(v = Operand::construct(SCRATCH_REGISTER, WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET));
            *v
        });
        masm.load_tagged_field(
            CONTEXT_REGISTER,
            field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32),
        );
        if matches!(kind, DebugBreakKind::Trap) {
            // Reason was pushed before the frame.
            // [rbp+0]=saved rbp, [rbp+8]=return address, [rbp+16]=reason.
            masm.pushq_operand({
                rt::local!(v = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
                *v
            });
            masm.call_runtime_with_num_arguments(FunctionId::ThrowWasmError, 1);
            masm.int3();
        } else {
            masm.call_runtime_with_num_arguments(FunctionId::WasmDebugBreak, 0);
            // Restore registers.
            let begin_3 = PUSHED_FP_REGS_STATIC.p().begin();
            let end_3 = PUSHED_FP_REGS_STATIC.p().end();
            while begin_3.ne(end_3) {
                let reg = begin_3.deref();
                Assembler::movdqu_xmm_register(&*masm, reg, {
                    rt::local!(v = Operand::construct(RSP, offset));
                    *v
                });
                offset = offset.wrapping_add(SIMD128_SIZE);
                begin_3.inc();
            }
            masm.addq::<Register, Immediate>(RSP, Immediate::new(fp_stack_size));
            let begin_4 = PUSHED_GP_REGS_STATIC.p().begin();
            let end_4 = PUSHED_GP_REGS_STATIC.p().end();
            while begin_4.ne(end_4) {
                let reg = begin_4.deref();
                masm.pop(reg);
                begin_4.inc();
            }
        }
    }
    if matches!(kind, DebugBreakKind::Break) {
        Assembler::ret(&*masm, 0);
    }
}

impl Generate {
    pub unsafe fn WasmDebugBreak(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_wasm_debug_break_or_trap(masm, DebugBreakKind::Break);
    }

    pub unsafe fn WasmTrapHandlerThrowTrap(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_wasm_debug_break_or_trap(masm, DebugBreakKind::Trap);
    }
}

pub unsafe fn load_jump_buffer(masm: Ptr<MacroAssembler>, stack: Register, load_pc: bool) {
    Assembler::movq::<Register, Operand>(&*masm, RSP, {
        rt::local!(v = Operand::construct(stack, STACK_SP_OFFSET));
        *v
    });
    Assembler::movq::<Register, Operand>(&*masm, RBP, {
        rt::local!(v = Operand::construct(stack, STACK_FP_OFFSET));
        *v
    });
    if load_pc {
        masm.jmp_operand(
            {
                rt::local!(v = Operand::construct(stack, STACK_PC_OFFSET));
                *v
            },
            false,
        );
    }
    // The stack limit is set separately under the ExecutionAccess lock.
}

pub unsafe fn load_target_jump_buffer(masm: Ptr<MacroAssembler>, target_stack: Register) {
    rt::local!(gc_scan_slot_place = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
    masm.move_operand_isize(*gc_scan_slot_place, 0);
    // Switch stack!
    load_jump_buffer(masm, target_stack, false);
}

/// Updates the stack limit and central stack info, and validates the switch.
pub unsafe fn switch_stacks(
    masm: Ptr<MacroAssembler>,
    fn_: ExternalReference,
    target_stack: Register,
    saved_pc: Ptr<Label>,
    maybe_suspender: Register,
    keep: initializer_list<Register>,
) {
    for reg in rt::values(keep.begin(), keep.end()) {
        masm.push_register(reg);
    }
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        // DCHECK(target_stack.is_valid());
        masm.move_register(C_ARG_REGS.p()[1], target_stack);
        let is_return = eq(fn_, ExternalReference::wasm_return_jspi_stack())
            || eq(fn_, ExternalReference::wasm_return_wasmfx_stack());
        // DCHECK_IMPLIES(is_return, maybe_suspender == no_reg);
        let num_args: i32 = if is_return {
            2
        } else if maybe_suspender.is_valid() {
            6
        } else {
            5
        };
        masm.prepare_call_c_function(num_args);
        if maybe_suspender.is_valid() {
            // DCHECK_NE(maybe_suspender, C_ARG_REGS[1]);
            masm.move_register(C_ARG_REGS.p()[5], maybe_suspender);
        }
        if !is_return {
            masm.move_register(C_ARG_REGS.p()[2], RSP);
            masm.move_register(C_ARG_REGS.p()[3], RBP);
            masm.leaq(C_ARG_REGS.p()[4], Operand::new(saved_pc, 0));
        }
        masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
        masm.call_c_function(fn_, num_args, SetIsolateDataSlots::Yes, Ptr::null());
    }
    let range = reversed(keep);
    let begin = range.begin_2();
    let end = range.end_2();
    while ne(begin, end) {
        let reg = *begin.deref();
        masm.pop(reg);
        begin.inc();
    }
}

pub unsafe fn reload_parent_stack(
    masm: Ptr<MacroAssembler>,
    promise: Register,
    return_value: Register,
    context: Register,
    tmp1: Register,
    tmp2: Register,
) {
    // DCHECK_NE(tmp1, tmp2);
    let active_stack = tmp1;
    masm.load_root_relative(active_stack, IsolateData::active_stack_offset());
    let parent = tmp2;
    masm.move_operand_register(parent, {
        rt::local!(v = Operand::construct(active_stack, STACK_PARENT_OFFSET));
        *v
    });
    // Switch stack!
    switch_stacks(
        masm,
        ExternalReference::wasm_return_jspi_stack(),
        parent,
        Ptr::null(),
        NO_REG,
        initializer_list::of(&[promise, return_value, context, parent]),
    );
    Assembler::movq::<Register, Operand>(&*masm, tmp1, {
        rt::local!(v = Operand::construct(parent, STACK_PC_OFFSET));
        *v
    });
    load_jump_buffer(masm, parent, false);
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::PARENT_RETURN_ADDRESS_OFFSET));
            *v
        },
        tmp1,
    );
}

/// Loads the context field of the WasmTrustedInstanceData or WasmImportData
/// depending on the data's type, and places the result in the input register.
pub unsafe fn get_context_from_implicit_arg(masm: Ptr<MacroAssembler>, data: Register) {
    masm.load_tagged_field(SCRATCH_REGISTER, field_operand(data, offset_of!(HeapObject, map) as i32));
    masm.cmp_instance_type(SCRATCH_REGISTER, instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE);
    let mut instance = Label::new();
    let mut end = Label::new();
    masm.j(Condition::Equal, instance.p(), LabelDistance::Far);
    masm.load_tagged_field(data, field_operand(data, offset_of!(WasmImportData, native_context) as i32));
    masm.jmp(end.p(), LabelDistance::Far);
    masm.bind(instance.p());
    masm.load_tagged_field(data, field_operand(data, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32));
    masm.bind(end.p());
}

pub unsafe fn restore_parent_suspender(masm: Ptr<MacroAssembler>, tmp1: Register) {
    let suspender = tmp1;
    masm.load_root_relative(suspender, IsolateData::active_suspender_offset());
    masm.load_protected_pointer_field(
        suspender,
        field_operand(suspender, offset_of!(WasmSuspenderObject, parent) as i32),
    );
    masm.store_root_relative(IsolateData::active_suspender_offset(), suspender);
}

pub unsafe fn reset_wasm_jspi_frame_stack_slots(masm: Ptr<MacroAssembler>) {
    masm.move_smi(SCRATCH_REGISTER, Smi::zero());
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
            *v
        },
        SCRATCH_REGISTER,
    );
}

pub unsafe fn switch_to_allocated_stack(
    masm: Ptr<MacroAssembler>,
    wasm_instance: Register,
    wrapper_buffer: Register,
    original_fp: Register,
    new_wrapper_buffer: Register,
    scratch: Register,
    suspend: Ptr<Label>,
) {
    reset_wasm_jspi_frame_stack_slots(masm);
    let stack = new_wrapper_buffer;
    masm.load_root_relative(stack, IsolateData::active_suspender_offset());
    Assembler::movq::<Register, Operand>(
        &*masm,
        stack,
        field_operand(stack, offset_of!(WasmSuspenderObject, stack) as i32),
    );
    switch_stacks(
        masm,
        ExternalReference::wasm_start_stack(),
        stack,
        suspend,
        NO_REG,
        initializer_list::of(&[WASM_IMPLICIT_ARG_REGISTER, wrapper_buffer]),
    );
    let target_stack = scratch;
    masm.load_root_relative(target_stack, IsolateData::active_stack_offset());
    // Save the old stack's rbp in r9, and use it to access the parameters in
    // the parent frame.
    Assembler::movq::<Register, Register>(&*masm, original_fp, RBP);
    load_target_jump_buffer(masm, target_stack);
    // Return address slot. The builtin itself returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    masm.push_immediate(Immediate::new(NULL_ADDRESS as i32));
    // Push the loaded rbp. We know it is null, because there is no frame yet,
    // so we could also push 0 directly. In any case we need to push it, because
    // this marks the base of the stack segment for the stack frame iterator.
    masm.enter_frame(StackFrame::WASM_JSPI);
    let stack_space = WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE
        + JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIZE;
    masm.allocate_stack_space_i32(stack_space);
    Assembler::movq::<Register, Register>(&*masm, new_wrapper_buffer, RSP);
    // Copy data needed for return handling from old wrapper buffer to new one.
    // WRAPPER_BUFFER_REF_RETURN_COUNT will be copied too, because 8 bytes are copied
    // at the same time.
    const {
        assert!(
            JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_REF_RETURN_COUNT
                == JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_RETURN_COUNT + 4
        )
    };
    Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_RETURN_COUNT as i32)
        );
        *v
    });
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(
                v = Operand::construct(
                    new_wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_RETURN_COUNT as i32
                )
            );
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct(
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIG_REPRESENTATION_ARRAY as i32
            )
        );
        *v
    });
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(
                v = Operand::construct(
                    new_wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIG_REPRESENTATION_ARRAY as i32
                )
            );
            *v
        },
        SCRATCH_REGISTER,
    );
}

pub unsafe fn switch_back_and_return_promise(
    masm: Ptr<MacroAssembler>,
    tmp1: Register,
    tmp2: Register,
    mode: Promise,
    return_promise: Ptr<Label>,
) {
    // The return value of the wasm function becomes the parameter of the
    // FulfillPromise builtin, and the promise is the return value of this
    // wrapper.
    if SWITCH_BACK_AND_RETURN_PROMISE_DESC_GUARD.begin() {
        *SWITCH_BACK_AND_RETURN_PROMISE_DESC.start().m() = FulfillPromiseDescriptor::new();
        SWITCH_BACK_AND_RETURN_PROMISE_DESC_GUARD.end();
    }
    let promise = StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::get_register_parameter(0);
    let return_value = StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::get_register_parameter(1);
    if matches!(mode, Promise::Promise) {
        Assembler::movq::<Register, Register>(&*masm, return_value, RETURN_REGISTER0);
        masm.load_root_relative(promise, IsolateData::active_suspender_offset());
        masm.load_tagged_field(promise, field_operand(promise, offset_of!(WasmSuspenderObject, promise) as i32));
    }
    Assembler::movq::<Register, Operand>(&*masm, CONTEXT_REGISTER, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
        *v
    });
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    reload_parent_stack(masm, promise, return_value, CONTEXT_REGISTER, tmp1, tmp2);
    restore_parent_suspender(masm, tmp1);
    if matches!(mode, Promise::Promise) {
        masm.move_operand_isize(
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
                *v
            },
            1,
        );
        masm.push_register(promise);
        masm.call_builtin(builtin::FulfillPromise);
        masm.pop(promise);
    }
    masm.bind(return_promise);
    // The initial wrapper and a resume callback have different argument cleanup.
    masm.jmp_operand(
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::PARENT_RETURN_ADDRESS_OFFSET));
            *v
        },
        false,
    );
}

/// The return value of the wasm function becomes the parameter of the
/// FulfillPromise builtin, and the promise is the return value of this
/// wrapper.
pub static SWITCH_BACK_AND_RETURN_PROMISE_DESC: rt::Late<FulfillPromiseDescriptor> = rt::Late::zeroed();

pub static SWITCH_BACK_AND_RETURN_PROMISE_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn generate_exception_handling_landing_pad(masm: Ptr<MacroAssembler>, return_promise: Ptr<Label>) {
    let catch_handler = masm.pc_offset();
    masm.endbr64();
    // Restore rsp to free the reserved stack slots for the sections.
    masm.leaq(RSP, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::LAST_SPILL_OFFSET));
        *v
    });
    // The exception becomes the parameter of the reject_promise builtin, and the
    // promise is the return value of this wrapper.
    if GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD.begin() {
        *GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC.start().m() = RejectPromiseDescriptor::new();
        GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD.end();
    }
    let promise = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(0);
    let reason = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(1);
    let debug_event = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(2);
    Assembler::movq::<Register, Register>(&*masm, reason, RETURN_REGISTER0);
    masm.load_root_relative(promise, IsolateData::active_suspender_offset());
    masm.load_tagged_field(promise, field_operand(promise, offset_of!(WasmSuspenderObject, promise) as i32));
    Assembler::movq::<Register, Operand>(&*masm, CONTEXT_REGISTER, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
        *v
    });
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    reload_parent_stack(masm, promise, reason, CONTEXT_REGISTER, R8, RDI);
    restore_parent_suspender(masm, R8);
    masm.move_operand_isize(
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
            *v
        },
        1,
    );
    masm.push_register(promise);
    masm.load_root(debug_event, RootIndex::TrueValue);
    masm.call_builtin(builtin::RejectPromise);
    masm.pop(promise);
    // Run the rest of the wrapper normally (switch to the old stack,
    // deconstruct the frame, ...).
    masm.jmp(return_promise, LabelDistance::Far);
    masm.isolate().builtins().SetJSPIPromptHandlerOffset(catch_handler);
}

/// The exception becomes the parameter of the reject_promise builtin, and the
/// promise is the return value of this wrapper.
pub static GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC: rt::Late<RejectPromiseDescriptor> = rt::Late::zeroed();

pub static GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn js_to_wasm_wrapper_helper(masm: Ptr<MacroAssembler>, mode: Promise) {
    let stack_switch = matches!(mode, Promise::Promise | Promise::StressSwitch);
    let mut stack_overflow = Label::new();
    // The first GP parameter holds the trusted instance data or the import data.
    // This is handled specially.
    let stack_params_offset = (rt::len(GP_PARAM_REGISTERS.p()) as i32)
        .wrapping_sub(1)
        .wrapping_mul(SYSTEM_POINTER_SIZE)
        .wrapping_add((rt::len(FP_PARAM_REGISTERS.p()) as i32).wrapping_mul(DOUBLE_SIZE));
    masm.enter_frame(if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    masm.allocate_stack_space_i32(WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
    // Load the implicit argument (instance data or import data) from the frame.
    Assembler::movq::<Register, Operand>(&*masm, WASM_IMPLICIT_ARG_REGISTER, {
        rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::IMPLICIT_ARG_OFFSET));
        *v
    });
    let mut wrapper_buffer = WasmJSToWasmWrapperDescriptor::wrapper_buffer_register();
    let original_fp: Register = if stack_switch { R9 } else { RBP };
    let new_wrapper_buffer: Register = if stack_switch { RBX } else { wrapper_buffer };
    let mut suspend = Label::new();
    if stack_switch {
        switch_to_allocated_stack(
            masm,
            WASM_IMPLICIT_ARG_REGISTER,
            wrapper_buffer,
            original_fp,
            new_wrapper_buffer,
            RAX,
            suspend.p(),
        );
    }
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_OFFSET));
            *v
        },
        new_wrapper_buffer,
    );
    if stack_switch {
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
                *v
            },
            WASM_IMPLICIT_ARG_REGISTER,
        );
        let result_array = SCRATCH_REGISTER;
        Assembler::movq::<Register, Operand>(&*masm, result_array, {
            rt::local!(v = Operand::construct(original_fp, JSToWasmWrapperFrameConstants::RESULT_ARRAY_PARAM_OFFSET));
            *v
        });
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
                *v
            },
            result_array,
        );
        masm.move_operand_isize(
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
                *v
            },
            0,
        );
    }
    // Calculate the stack space required for return values.
    let result_size = RAX;
    Assembler::movq::<Register, Operand>(&*masm, result_size, {
        rt::local!(
            v = Operand::construct(
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_STACK_RETURN_BUFFER_SIZE as i32
            )
        );
        *v
    });
    masm.shlq_register(result_size, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
    // params_start should not alias with any parameter registers.
    let params_start = R11;
    Assembler::movq::<Register, Operand>(&*masm, params_start, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_PARAM_START as i32)
        );
        *v
    });
    let params_end = RCX;
    Assembler::movq::<Register, Operand>(&*masm, params_end, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_PARAM_END as i32)
        );
        *v
    });
    // Preemptive Stack Overflow Check:
    // Before allocating stack space for return values or pushing stack
    // parameters (which could blindly overflow past the real stack limit,
    // triggering DCHECK failures or crashes due to stack overflow), we calculate
    // the total upcoming stack footprint and check if it fits.
    // LocationAllocatorForParams reserves a fixed-size region of
    // `stack_params_offset` bytes at `[params_start, params_start +
    // stack_params_offset)` for all GP and FP register parameters (even if
    // unused), and places stack parameters starting at `params_start +
    // stack_params_offset`. Thus `params_end - params_start -
    // stack_params_offset` is the exact stack parameter size (>= 0).
    let total_space = RDX;
    Assembler::movq::<Register, Register>(&*masm, total_space, params_end);
    masm.subq_ps::<Register, Register>(total_space, params_start);
    masm.subq_ps::<Register, Immediate>(total_space, Immediate::new(stack_params_offset));
    masm.addq::<Register, Register>(total_space, result_size);
    // Compare rsp - total_space with the real stack limit.
    // Note: rsp - total_space will not underflow because rsp is a valid stack
    // pointer (far above 0) and total_space is bounded by Wasm limits (~tens of
    // KiB). Thus, the unsigned comparison (below) against the real stack limit
    // is safe.
    let hypothetical_rsp = SCRATCH_REGISTER;
    Assembler::movq::<Register, Register>(&*masm, hypothetical_rsp, RSP);
    masm.subq_ps::<Register, Register>(hypothetical_rsp, total_space);
    Assembler::cmpq::<Register, Operand>(
        &*masm,
        hypothetical_rsp,
        masm.stack_limit_as_operand(StackLimitKind::RealStackLimit),
    );
    masm.j(Condition::Below, stack_overflow.p(), LabelDistance::Far);
    // Allocate stack space for return values.
    masm.subq_ps::<Register, Register>(RSP, result_size);
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(
                v = Operand::construct(
                    new_wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_STACK_RETURN_BUFFER_START as i32
                )
            );
            *v
        },
        RSP,
    );
    let call_target = RDI;
    masm.load_wasm_code_pointer(call_target, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_CALL_TARGET as i32)
        );
        *v
    });
    // Push stack parameters on the stack.
    let last_stack_param = RBX;
    masm.leaq(last_stack_param, {
        rt::local!(v = Operand::construct(params_start, stack_params_offset));
        *v
    });
    let mut loop_start = Label::new();
    masm.bind(loop_start.p());
    let mut finish_stack_params = Label::new();
    Assembler::cmpq::<Register, Register>(&*masm, last_stack_param, params_end);
    masm.j(Condition::AboveEqual, finish_stack_params.p(), LabelDistance::Far);
    // Push parameter
    masm.subq_ps::<Register, Immediate>(params_end, Immediate::new(SYSTEM_POINTER_SIZE));
    masm.pushq_operand({
        rt::local!(v = Operand::construct(params_end, 0));
        *v
    });
    masm.jmp(loop_start.p(), LabelDistance::Far);
    masm.bind(finish_stack_params.p());
    let mut next_offset: i32 = 0;
    let mut i: usize = 1;
    while i < rt::len(GP_PARAM_REGISTERS.p()) {
        // Check that {params_start} does not overlap with any of the parameter
        // registers, so that we don't overwrite it by accident with the loads
        // below.
        // DCHECK_NE(params_start, wasm::GP_PARAM_REGISTERS[i]);
        Assembler::movq::<Register, Operand>(&*masm, *GP_PARAM_REGISTERS.p().cast::<Register>().add(i), {
            rt::local!(v = Operand::construct(params_start, next_offset));
            *v
        });
        next_offset = next_offset.wrapping_add(SYSTEM_POINTER_SIZE);
        i += 1;
    }
    let mut i: usize = 0;
    while i < rt::len(FP_PARAM_REGISTERS.p()) {
        masm.movsd::<XMMRegister, Operand>(*FP_PARAM_REGISTERS.p().cast::<XMMRegister>().add(i), {
            rt::local!(v = Operand::construct(params_start, next_offset));
            *v
        });
        next_offset = next_offset.wrapping_add(DOUBLE_SIZE);
        i += 1;
    }
    rt::dcheck!(next_offset == stack_params_offset);
    // We do the call without a signature check here, since the wrapper loaded the
    // signature from the same trusted object as the call target to set up the
    // stack layout. We could add a signature hash and pass it through to verify
    // it here, but an attacker that could corrupt the signature could also
    // corrupt that signature hash (which is outside of the sandbox).
    masm.call_wasm_code_pointer_no_signature_check(call_target);
    wrapper_buffer = RCX;
    Assembler::movq::<Register, Operand>(&*masm, wrapper_buffer, {
        rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_OFFSET));
        *v
    });
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_FP_RETURN_REGISTER1 as i32
                )
            );
            *v
        },
        FP_RETURN_REGISTERS.p()[0],
    );
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_FP_RETURN_REGISTER2 as i32
                )
            );
            *v
        },
        FP_RETURN_REGISTERS.p()[1],
    );
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_GP_RETURN_REGISTER1 as i32
                )
            );
            *v
        },
        GP_RETURN_REGISTERS.p()[0],
    );
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_GP_RETURN_REGISTER2 as i32
                )
            );
            *v
        },
        GP_RETURN_REGISTERS.p()[1],
    );
    // Call the return value builtin with
    // rax: wasm instance.
    // rbx: the result JSArray for multi-return.
    // rcx: pointer to the byte buffer which contains all parameters.
    if stack_switch {
        Assembler::movq::<Register, Operand>(&*masm, RBX, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    } else {
        Assembler::movq::<Register, Operand>(&*masm, RBX, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::RESULT_ARRAY_PARAM_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    }
    get_context_from_implicit_arg(masm, RAX);
    masm.call_builtin(builtin::JSToWasmHandleReturns);
    let mut return_promise = Label::new();
    if stack_switch {
        switch_back_and_return_promise(masm, R8, RDI, mode, return_promise.p());
        masm.trap(); // Unreachable.
    }
    masm.bind(suspend.p());
    masm.endbr64();
    masm.leave_frame(if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    Assembler::ret(&*masm, 0);
    // Catch handler for the stack-switching wrapper: reject the promise with the
    // thrown exception.
    if matches!(mode, Promise::Promise) {
        generate_exception_handling_landing_pad(masm, return_promise.p());
    }
    // OOL code for handling stack overflow.
    masm.bind(stack_overflow.p());
    if stack_switch {
        Assembler::movq::<Register, Operand>(&*masm, CONTEXT_REGISTER, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    } else {
        Assembler::movq::<Register, Operand>(&*masm, CONTEXT_REGISTER, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    }
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    masm.align_stack_pointer();
    masm.call_runtime(FunctionId::ThrowStackOverflow);
    masm.trap();
}

impl Generate {
    pub unsafe fn JSToWasmWrapperAsm(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        js_to_wasm_wrapper_helper(masm, Promise::NoPromise);
    }

    pub unsafe fn WasmReturnPromiseOnSuspendAsm(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        js_to_wasm_wrapper_helper(masm, Promise::Promise);
    }

    pub unsafe fn JSToWasmStressSwitchStacksAsm(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        js_to_wasm_wrapper_helper(masm, Promise::StressSwitch);
    }

    pub unsafe fn WasmToJsWrapperAsm(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // Pop the return address into a scratch register and push it later again. The
        // return address has to be on top of the stack after all registers have been
        // pushed, so that the return instruction can find it.
        masm.popq(SCRATCH_REGISTER);
        let required_stack_space = (rt::len(FP_PARAM_REGISTERS.p()) as i32).wrapping_mul(DOUBLE_SIZE);
        masm.subq_ps::<Register, Immediate>(RSP, Immediate::new(required_stack_space));
        let mut i: i32 = 0;
        while i < rt::len(FP_PARAM_REGISTERS.p()) as i32 {
            masm.movsd::<Operand, XMMRegister>(
                {
                    rt::local!(v = Operand::construct(RSP, i.wrapping_mul(DOUBLE_SIZE)));
                    *v
                },
                *FP_PARAM_REGISTERS.p().cast::<XMMRegister>().offset(i as isize),
            );
            i += 1;
        }
        // Push the GP registers in reverse order so that they are on the stack like
        // in an array, with the first item being at the lowest address.
        let mut i: usize = rt::len(GP_PARAM_REGISTERS.p()) - 1;
        while i > 0 {
            masm.pushq(*GP_PARAM_REGISTERS.p().cast::<Register>().add(i));
            i -= 1;
        }
        // Signature slot.
        masm.pushq(RAX);
        // Push the return address again.
        masm.pushq(SCRATCH_REGISTER);
        masm.tail_call_builtin(builtin::WasmToJsWrapperCSA);
    }

    pub unsafe fn WasmTrapHandlerLandingPad(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // Push MessageTemplate::kNone as trap reason for WasmTrapHandlerThrowTrap;
        // the runtime will determine the actual trap reason from the trapping
        // instruction.
        masm.push_smi(Smi::from_int(MessageTemplate::None as i32));
        masm.addq::<Register, Immediate>(
            WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER,
            Immediate::new(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET),
        );
        masm.pushq(WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER);
        masm.tail_call_builtin(builtin::WasmTrapHandlerThrowTrap);
    }

    pub unsafe fn WasmSuspend(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // Set up the stackframe.
        masm.enter_frame(StackFrame::WASM_JSPI);
        let suspender = RAX;
        masm.allocate_stack_space_i32(WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
        // Set a sentinel value for the spill slots visited by the GC.
        reset_wasm_jspi_frame_stack_slots(masm);
        let mut resume = Label::new();
        let mut parent = RDX;
        masm.load_protected_pointer_field(
            parent,
            field_operand(suspender, offset_of!(WasmSuspenderObject, parent) as i32),
        );
        let target_stack = RCX;
        Assembler::movq::<Register, Operand>(
            &*masm,
            target_stack,
            field_operand(parent, offset_of!(WasmSuspenderObject, stack) as i32),
        );
        // Switch stacks.
        switch_stacks(
            masm,
            ExternalReference::wasm_suspend_stack(),
            target_stack,
            resume.p(),
            NO_REG,
            initializer_list::of(&[target_stack, suspender, parent]),
        );
        masm.store_root_relative(IsolateData::active_suspender_offset(), parent);
        {
            parent = NO_REG;
        }
        masm.load_tagged_field(
            RETURN_REGISTER0,
            field_operand(suspender, offset_of!(WasmSuspenderObject, promise) as i32),
        );
        rt::local!(gc_scan_slot_place = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
        masm.move_operand_isize(*gc_scan_slot_place, 0);
        load_jump_buffer(masm, target_stack, true);
        masm.trap();
        masm.bind(resume.p());
        masm.endbr64();
        masm.leave_frame(StackFrame::WASM_JSPI);
        Assembler::ret(&*masm, 0);
    }
}

// Resume the suspender stored in the closure. We generate two variants of this
// builtin: the onFulfilled variant resumes execution at the saved PC and
// forwards the value, the onRejected variant throws the value.

pub unsafe fn generate_wasm_resume_helper(masm: Ptr<MacroAssembler>, on_resume: OnResume) {
    Assembler::cmpq::<Register, Immediate>(
        &*masm,
        JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
        Immediate::new(js_parameter_count(1)),
    );
    masm.check(Condition::Equal, AbortReason::JSSignatureMismatch);
    masm.enter_frame(StackFrame::WASM_JSPI);
    let mut closure = JS_FUNCTION_REGISTER; // rdi
    masm.allocate_stack_space_i32(WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
    // Set a sentinel value for the spill slots visited by the GC.
    reset_wasm_jspi_frame_stack_slots(masm);
    // -------------------------------------------
    // Load suspender from closure.
    // -------------------------------------------
    let mut sfi = closure;
    masm.load_tagged_field(sfi, field_mem_operand(closure, offset_of!(JSFunction, shared_function_info) as i32));
    let resume_data = sfi;
    masm.load_tagged_field(
        resume_data,
        field_operand(sfi, offset_of!(SharedFunctionInfo, untrusted_function_data) as i32),
    );
    // Already move the suspender in the correct argument register for the C call.
    let mut suspender = C_ARG_REGS.p()[2];
    // DCHECK(!are_aliased(suspender, resume_data));
    masm.load_trusted_pointer_field(
        suspender,
        field_operand(resume_data, offset_of!(WasmResumeData, trusted_suspender) as i32),
        CppHeapPointerTagRange::new(WASM_SUSPENDER_TRUSTED_POINTER_TAG),
        SCRATCH_REGISTER,
    );
    closure = NO_REG;
    sfi = NO_REG;
    // -------------------------------------------
    // Save current state.
    // -------------------------------------------
    let mut suspend = Label::new();
    let active_stack = R9;
    masm.load_root_relative(active_stack, IsolateData::active_stack_offset());
    // -------------------------------------------
    // Call the C function.
    // -------------------------------------------
    let target_stack = RBX;
    Assembler::movq::<Register, Operand>(
        &*masm,
        target_stack,
        field_operand(suspender, offset_of!(WasmSuspenderObject, stack) as i32),
    );
    switch_stacks(
        masm,
        ExternalReference::wasm_resume_jspi_stack(),
        target_stack,
        suspend.p(),
        suspender,
        initializer_list::of(&[target_stack]),
    );
    suspender = NO_REG;
    // -------------------------------------------
    // Load state from target jmpbuf (longjmp).
    // -------------------------------------------
    // Move resolved value to return register.
    Assembler::movq::<Register, Operand>(&*masm, RETURN_REGISTER0, {
        rt::local!(v = Operand::construct(RBP, 3 * SYSTEM_POINTER_SIZE));
        *v
    });
    masm.move_operand_isize(
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
            *v
        },
        0,
    );
    if matches!(on_resume, OnResume::Throw) {
        // Switch to the target stack without restoring the PC.
        load_jump_buffer(masm, target_stack, false);
        // Pop this frame now. The unwinder expects that the first WASM_JSPI
        // frame is the outermost one.
        masm.leave_frame(StackFrame::WASM_JSPI);
        // Forward the onRejected value to Throw.
        masm.pushq(RETURN_REGISTER0);
        masm.move_smi(CONTEXT_REGISTER, Smi::zero());
        masm.call_runtime(FunctionId::Throw);
    } else {
        // Resume the stack normally.
        load_jump_buffer(masm, target_stack, true);
    }
    masm.trap();
    masm.bind(suspend.p());
    masm.endbr64();
    masm.load_root(RETURN_REGISTER0, RootIndex::UndefinedValue);
    masm.leave_frame(StackFrame::WASM_JSPI);
    // Pop receiver + parameter.
    Assembler::ret(&*masm, 2 * SYSTEM_POINTER_SIZE);
}

impl Generate {
    pub unsafe fn WasmResume(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_wasm_resume_helper(masm, OnResume::Continue);
    }

    pub unsafe fn WasmReject(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_wasm_resume_helper(masm, OnResume::Throw);
    }

    pub unsafe fn WasmFXResume(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.enter_frame(StackFrame::WASM_STACK_EXIT);
        let target_stack = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(0);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(1);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            return_.p(),
            NO_REG,
            initializer_list::of(&[target_stack, arg_buffer]),
        );
        load_jump_buffer(masm, target_stack, true);
        masm.trap();
        masm.bind(return_.p());
        masm.endbr64();
        // Return the arg buffer.
        Assembler::movq::<Register, Register>(
            &*masm,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32_5(0),
        );
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        Assembler::ret(&*masm, 0);
    }

    pub unsafe fn WasmFXResumeThrow(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.enter_frame(StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_2(0);
        let tag = StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_2(1);
        let array = StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_2(2);
        let trusted_instance_data =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_2(3);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the arguments of the runtime call pushed on the
        // stack.
        Assembler::cmpq::<Operand, Immediate>(
            &*masm,
            {
                rt::local!(v = Operand::construct(target_stack, STACK_FP_OFFSET));
                *v
            },
            Immediate::new(NULL_ADDRESS as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        masm.j(Condition::Equal, retire_and_throw.p(), LabelDistance::Far);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            return_.p(),
            NO_REG,
            initializer_list::of(&[target_stack, tag, array, trusted_instance_data]),
        );
        // Switch to the target stack without restoring the PC.
        load_jump_buffer(masm, target_stack, false);
        masm.pushq(tag);
        masm.pushq(array);
        masm.pushq(trusted_instance_data);
        masm.jmp(throw_.p(), LabelDistance::Far);
        masm.bind(retire_and_throw.p());
        masm.pushq(tag);
        masm.pushq(array);
        masm.pushq(trusted_instance_data);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            masm.prepare_call_c_function(2);
            masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.move_register(C_ARG_REGS.p()[1], target_stack);
            masm.call_c_function(ExternalReference::wasm_retire_stack(), 2, SetIsolateDataSlots::Yes, Ptr::null());
        }
        masm.bind(throw_.p());
        // Throw the exception.
        masm.move_smi(CONTEXT_REGISTER, Smi::zero());
        masm.call_runtime(FunctionId::WasmThrow);
        masm.trap();
        masm.bind(return_.p());
        masm.endbr64();
        // Return the arg buffer.
        masm.move_register(
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32_5(0),
        );
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        Assembler::ret(&*masm, 0);
    }

    pub unsafe fn WasmFXResumeThrowRef(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.enter_frame(StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::get_register_parameter_i32_3(0);
        let exnref = StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::get_register_parameter_i32_3(1);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the exnref pushed on the stack.
        Assembler::cmpq::<Operand, Immediate>(
            &*masm,
            {
                rt::local!(v = Operand::construct(target_stack, STACK_FP_OFFSET));
                *v
            },
            Immediate::new(NULL_ADDRESS as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        masm.j(Condition::Equal, retire_and_throw.p(), LabelDistance::Far);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            return_.p(),
            NO_REG,
            initializer_list::of(&[target_stack, exnref]),
        );
        // Switch to the target stack without restoring the PC.
        load_jump_buffer(masm, target_stack, false);
        masm.pushq(exnref);
        masm.jmp(throw_.p(), LabelDistance::Far);
        masm.bind(retire_and_throw.p());
        masm.pushq(exnref);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            masm.prepare_call_c_function(2);
            masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.move_register(C_ARG_REGS.p()[1], target_stack);
            masm.call_c_function(ExternalReference::wasm_retire_stack(), 2, SetIsolateDataSlots::Yes, Ptr::null());
        }
        masm.bind(throw_.p());
        // Throw the exnref. The builtin expects to be called from a wasm frame, so
        // leave this frame first and tail call WasmThrowRef.
        masm.pop(StaticCallInterfaceDescriptor::<WasmThrowRefDescriptor>::get_register_parameter(0));
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        masm.tail_call_builtin(builtin::WasmThrowRef);
        masm.trap();
        masm.bind(return_.p());
        masm.endbr64();
        // Return the arg buffer.
        masm.move_register(
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32_5(0),
        );
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        Assembler::ret(&*masm, 0);
    }

    pub unsafe fn WasmFXSuspend(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.enter_frame(StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_4(0);
        let mut cont = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_4(1);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_4(2);
        rt::local!(sig = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
        let mut resume = Label::new();
        masm.push_register(arg_buffer);
        masm.push_register(cont);
        masm.push_register(CONTEXT_REGISTER);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            masm.prepare_call_c_function(8);
            // DCHECK_NE(C_ARG_REGS[4], cont);
            masm.move_register(C_ARG_REGS.p()[4], tag);
            masm.move_register(C_ARG_REGS.p()[5], cont);
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                arg_buffer,
            );
            masm.move_operand_register(SCRATCH_REGISTER, *sig);
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
                    *v
                },
                SCRATCH_REGISTER,
            );
            masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.move_register(C_ARG_REGS.p()[1], RSP);
            masm.move_register(C_ARG_REGS.p()[2], RBP);
            masm.leaq(C_ARG_REGS.p()[3], Operand::new(resume.p(), 0));
            masm.call_c_function(
                ExternalReference::wasm_suspend_wasmfx_stack(),
                8,
                SetIsolateDataSlots::Yes,
                Ptr::null(),
            );
        }
        let target_stack = RBX;
        masm.move_register(target_stack, RETURN_REGISTER0);
        masm.pop(CONTEXT_REGISTER);
        cont = RETURN_REGISTER0;
        masm.pop(cont);
        masm.pop(arg_buffer);
        let mut ok = Label::new();
        // Do not use {jump_if} for the null check as it emits a {cmpl}.
        masm.testq_register::<Register>(target_stack, target_stack);
        masm.j(Condition::NOT_ZERO, ok.p(), LabelDistance::Far);
        // No handler found.
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        masm.tail_call_builtin(builtin::ThrowWasmTrapSuspend);
        masm.bind(ok.p());
        load_jump_buffer(masm, target_stack, true);
        masm.trap();
        masm.bind(resume.p());
        masm.endbr64();
        masm.move_register(
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(1),
        );
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        Assembler::ret(
            &*masm,
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_stack_parameter_count::<
                3,
                FirstInvalidRegisterHelper<3, 1>,
                FirstInvalidRegisterHelper<3, 2>,
                2,
                FirstInvalidRegisterHelper_2<3>,
                3,
                (),
                0,
                (),
                0,
                (),
                0,
                WasmFXSuspendDescriptor,
                { WasmFXSuspendDescriptor::MAX_REGISTER_PARAMS },
            >()
            .wrapping_mul(SYSTEM_POINTER_SIZE),
        );
    }

    pub unsafe fn WasmFXSwitch(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.enter_frame(StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_2(0);
        let cont = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_2(1);
        let target_stack_reg = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_2(2);
        let arg_buffer_reg = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_2(3);
        rt::local!(sig_op = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
        let mut resume = Label::new();
        masm.push_register(CONTEXT_REGISTER);
        masm.push_operand({
            rt::local!(v = Operand::construct(target_stack_reg, StackMemory::arg_buffer_offset() as i32));
            *v
        });
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            masm.prepare_call_c_function(9);
            masm.move_register(C_ARG_REGS.p()[4], tag);
            masm.move_register(C_ARG_REGS.p()[5], cont);
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                target_stack_reg,
            );
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
                    *v
                },
                arg_buffer_reg,
            );
            Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, *sig_op);
            Assembler::movq::<Operand, Register>(
                &*masm,
                {
                    rt::local!(v = Operand::construct(RSP, 2 * SYSTEM_POINTER_SIZE));
                    *v
                },
                SCRATCH_REGISTER,
            );
            masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.move_register(C_ARG_REGS.p()[1], RSP);
            masm.move_register(C_ARG_REGS.p()[2], RBP);
            masm.leaq(C_ARG_REGS.p()[3], Operand::new(resume.p(), 0));
            masm.call_c_function(
                ExternalReference::wasm_switch_wasmfx_stack(),
                9,
                SetIsolateDataSlots::Yes,
                Ptr::null(),
            );
        }
        let mut ok = Label::new();
        // Standard jump_if macro does a 32bit compare, not 64bit.
        masm.testq_register::<Register>(RETURN_REGISTER0, RETURN_REGISTER0);
        masm.j(Condition::NOT_ZERO, ok.p(), LabelDistance::Far);
        // No handler found.
        masm.drop_(1); // Drop the pushed arg buffer.
        masm.pop(CONTEXT_REGISTER); // Retrieve saved context.
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        masm.tail_call_builtin(builtin::ThrowWasmTrapSuspend);
        masm.bind(ok.p());
        let target_stack = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(0);
        masm.move_register(target_stack, RETURN_REGISTER0);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(1);
        masm.pop(arg_buffer); // Retrieve pushed arg buffer.
        masm.pop(SCRATCH_REGISTER); // Discard saved context.
        // DCHECK(!are_aliased(arg_buffer, target_stack, rsp, rbp));
        load_jump_buffer(masm, target_stack, true);
        masm.trap();
        masm.bind(resume.p());
        masm.endbr64();
        masm.move_register(
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_3(1),
        );
        masm.leave_frame(StackFrame::WASM_STACK_EXIT);
        Assembler::ret(
            &*masm,
            StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_stack_parameter_count::<
                4,
                FirstInvalidRegisterHelper<4, 1>,
                FirstInvalidRegisterHelper<4, 2>,
                2,
                FirstInvalidRegisterHelper<4, 3>,
                3,
                FirstInvalidRegisterHelper_2<4>,
                4,
                (),
                0,
                (),
                0,
                WasmFXSwitchDescriptor,
                { WasmFXSwitchDescriptor::MAX_REGISTER_PARAMS },
            >()
            .wrapping_mul(SYSTEM_POINTER_SIZE),
        );
    }

    pub unsafe fn WasmFXReturn(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32_5(0);
        let active_stack = RBX;
        // DCHECK_NE(arg_buffer, active_stack);
        masm.load_root_relative(active_stack, IsolateData::active_stack_offset());
        let parent = RCX;
        // DCHECK_NE(arg_buffer, parent);
        masm.move_operand_register(parent, {
            rt::local!(v = Operand::construct(active_stack, STACK_PARENT_OFFSET));
            *v
        });
        switch_stacks(
            masm,
            ExternalReference::wasm_return_wasmfx_stack(),
            parent,
            Ptr::null(),
            NO_REG,
            initializer_list::of(&[parent, arg_buffer]),
        );
        load_jump_buffer(masm, parent, true);
        masm.trap();
    }

    pub unsafe fn WasmOnStackReplace(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        rt::local!(osr_target_slot = Operand::construct(RBP, -OSR_TARGET_OFFSET));
        Assembler::movq::<Register, Operand>(&*masm, SCRATCH_REGISTER, *osr_target_slot);
        masm.move_operand_isize(*osr_target_slot, 0);
        masm.jmp_register(SCRATCH_REGISTER, false);
    }
}

pub const OLD_SP_REGISTER: Register = R12;

pub unsafe fn switch_to_the_central_stack_if_needed(masm: Ptr<MacroAssembler>, r12_stack_slot_index: i32) {
    // Store r12 value on the stack to restore on exit from the builtin.
    Assembler::movq::<Operand, Register>(
        &*masm,
        exit_frame_stack_slot_operand(r12_stack_slot_index.wrapping_mul(SYSTEM_POINTER_SIZE)),
        R12,
    );
    // OLD_SP_REGISTER used as a switch flag, if it is zero - no switch performed
    // if it is not zero, it contains old sp value.
    masm.move_(OLD_SP_REGISTER, 0);
    // Using arg1-2 regs as temporary registers, because they will be rewritten
    // before exiting to native code anyway.
    // DCHECK(!are_aliased(C_ARG_REGS[0], C_ARG_REGS[1], OLD_SP_REGISTER, rax, rbx, r15));
    let mut do_not_need_to_switch = Label::new();
    Assembler::cmpb_operand_operand_immediate(
        &*masm,
        masm.as_mem_operand(IsolateFieldId::IsOnCentralStackFlag),
        Immediate::new(0),
    );
    masm.j(Condition::NOT_ZERO, do_not_need_to_switch.p(), LabelDistance::Far);
    // Perform switching to the central stack.

    Assembler::movq::<Register, Register>(&*masm, OLD_SP_REGISTER, RSP);
    let central_stack_sp = C_ARG_REGS.p()[1];
    // DCHECK(!are_aliased(central_stack_sp, argc_input));
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.pushq(ARGC_INPUT);
        masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
        masm.move_register(C_ARG_REGS.p()[1], OLD_SP_REGISTER);
        masm.prepare_call_c_function(2);
        masm.call_c_function(
            ExternalReference::wasm_switch_to_the_central_stack(),
            2,
            SetIsolateDataSlots::No,
            Ptr::null(),
        );
        Assembler::movq::<Register, Register>(&*masm, central_stack_sp, RETURN_REGISTER0);
        masm.popq(ARGC_INPUT);
    }
    masm.subq_ps::<Register, Immediate>(central_stack_sp, Immediate::new(RETURN_ADDRESS_SLOT_OFFSET));
    Assembler::movq::<Register, Register>(&*masm, RSP, central_stack_sp);
    // rsp should be aligned by 16 bytes,
    // but it is not guaranteed for stored SP.
    masm.align_stack_pointer();
    // Update the sp saved in the frame.
    // It will be used to calculate the callee pc during GC.
    // The pc is going to be on the new stack segment, so rewrite it here.
    Assembler::movq::<Operand, Register>(
        &*masm,
        {
            rt::local!(v = Operand::construct(RBP, ExitFrameConstants::SP_OFFSET));
            *v
        },
        RSP,
    );
    masm.bind(do_not_need_to_switch.p());
}

pub const ARGC_INPUT: Register = RAX;

pub const RETURN_ADDRESS_SLOT_OFFSET: i32 = 1 * SYSTEM_POINTER_SIZE;

pub unsafe fn switch_from_the_central_stack_if_needed(masm: Ptr<MacroAssembler>, r12_stack_slot_index: i32) {
    let mut no_stack_change = Label::new();
    masm.cmpq(OLD_SP_REGISTER, 0);
    masm.j(Condition::Equal, no_stack_change.p(), LabelDistance::Far);
    Assembler::movq::<Register, Register>(&*masm, RSP, OLD_SP_REGISTER);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.pushq(RETURN_REGISTER0);
        masm.pushq(RETURN_REGISTER1);
        masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
        masm.prepare_call_c_function(1);
        masm.call_c_function(
            ExternalReference::wasm_switch_from_the_central_stack(),
            1,
            SetIsolateDataSlots::No,
            Ptr::null(),
        );
        masm.popq(RETURN_REGISTER1);
        masm.popq(RETURN_REGISTER0);
    }
    masm.bind(no_stack_change.p());
    // Restore previous value of r12.
    Assembler::movq::<Register, Operand>(
        &*masm,
        R12,
        exit_frame_stack_slot_operand(r12_stack_slot_index.wrapping_mul(SYSTEM_POINTER_SIZE)),
    );
}

impl Generate {
    pub unsafe fn CEntry(
        masm: *mut MacroAssembler,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
        switch_to_central_stack: bool,
    ) {
        let masm = Ptr::new(masm);
        check!(result_size == 1 || result_size == 2, c"result_size == 1 || result_size == 2");
        // TODO(422994386): At the moment, all C++ code expects to run unsandboxed.
        // In the future, we should be able to also run C++ builtins and runtime
        // functions in sandboxed execution mode. At that point, we'll either need a
        // dedicated c_entry variants for switching out of sandboxed execution mode or
        // we'll need to perform the mode switch at the start of the CPP function.
        // The latter is only possible if we do not want/need to eventually require
        // going through dedicated trampoline builtins for switching the sandboxing
        // mode, so that needs to be taken into account.
        masm.exit_sandbox();
        // This builtins transitions out of sandboxed execution mode.
        masm.set_sandboxing_mode_for_current_builtin(CodeSandboxingMode::Unsandboxed);
        // rax: number of arguments including receiver
        // rbx: pointer to C function  (C callee-saved)
        // rbp: frame pointer of calling JS frame (restored after C call)
        // rsp: stack pointer  (restored after C call)
        // rsi: current context (restored)
        //
        // If argv_mode == ArgvMode::Register:
        // r15: pointer to the first argument

        let switch_to_the_central_stack_slots: i32 = if switch_to_central_stack { 1 } else { 0 };
        // Simple results are returned in rax, and a struct of two pointers are
        // returned in rax+rdx.
        let reserved_stack_slots = switch_to_the_central_stack_slots;
        let _cmp = result_size <= MAX_REGISTER_RESULT_SIZE;
        rt::check!(_cmp, v8_fatal, c"result_size <= kMaxRegisterResultSize");
        let r12_spill_slot = reserved_stack_slots - 1;
        masm.enter_exit_frame(
            reserved_stack_slots,
            if builtin_exit_frame { StackFrame::BUILTIN_EXIT } else { StackFrame::EXIT },
        );
        // For --prof, see TickSample::IncludeCEntryFrame.
        Assembler::movq::<Operand, Register>(&*masm, masm.as_mem_operand(IsolateFieldId::CFunction), RBX);
        // Set up argv in a callee-saved register. It is reused below so it must be
        // retained across the C call. In case of ArgvMode::Register, r15 has
        // already been set by the caller.
        if matches!(argv_mode, ArgvMode::Stack) {
            let offset = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP - RECEIVER_ON_STACK_SIZE;
            masm.leaq(ARGV_REGISTER, {
                rt::local!(v = Operand::construct_with_index(RBP, RAX, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, offset));
                *v
            });
        }
        // rbx: pointer to builtin function  (C callee-saved).
        // rbp: frame pointer of exit frame  (restored after C call).
        // rsp: stack pointer (restored after C call).
        // rax: number of arguments including receiver
        // r15: argv pointer (C callee-saved).

        if switch_to_central_stack {
            switch_to_the_central_stack_if_needed(masm, r12_spill_slot);
        }
        // Check stack alignment.
        if FlagValues::DEBUG_CODE.to_value() {
            masm.check_stack_alignment();
        }
        // Call C function. The arguments object will be created by stubs declared by
        // DECLARE_RUNTIME_FUNCTION().
        if result_size <= MAX_REGISTER_RESULT_SIZE {
            // Pass a pointer to the Arguments object as the first argument.
            // Return result in single register (rax), or a register pair (rax, rdx).
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[0], RAX); // argc.
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[1], ARGV_REGISTER); // argv.
            masm.move_external_reference(C_ARG_REGS.p()[2], ExternalReference::isolate_address());
        } else {
            unreachable!();
        }
        Assembler::call_register(&*masm, RBX);
        // Result is in rax or rdx:rax - do not destroy these registers!

        // Check result for exception sentinel.
        let mut exception_returned = Label::new();
        // The returned value may be a trusted object, living outside of the main
        // pointer compression cage, so we need to use full pointer comparison here.
        masm.compare_root_register(RAX, RootIndex::Exception, ComparisonMode::FullPointer);
        masm.j(Condition::Equal, exception_returned.p(), LabelDistance::Far);
        if switch_to_central_stack {
            switch_from_the_central_stack_if_needed(masm, r12_spill_slot);
        }
        // Check that there is no exception, otherwise we
        // should have returned the exception sentinel.
        if FlagValues::DEBUG_CODE.to_value() {
            let mut okay = Label::new();
            masm.load_root(SCRATCH_REGISTER, RootIndex::TheHoleValue);
            Assembler::cmp_tagged::<Register, Operand>(
                &*masm,
                SCRATCH_REGISTER,
                masm.as_mem_operand(IsolateFieldId::Exception),
            );
            masm.j(Condition::Equal, okay.p(), LabelDistance::Near);
            masm.int3();
            masm.bind(okay.p());
        }
        masm.leave_exit_frame();
        if matches!(argv_mode, ArgvMode::Stack) {
            // Drop arguments and the receiver from the caller stack.
            masm.pop_return_address_to(RCX);
            masm.leaq(RSP, {
                rt::local!(v = Operand::construct(ARGV_REGISTER, RECEIVER_ON_STACK_SIZE));
                *v
            });
            masm.push_return_address_from(RCX);
        }
        masm.enter_sandbox();
        Assembler::ret(&*masm, 0);
        // Handling of exception.
        masm.bind(exception_returned.p());
        // Ask the runtime for help to determine the handler. This will set rax to
        // contain the current exception, don't clobber it.
        let find_handler = ExternalReference::create_function_id(FunctionId::UnwindAndFindExceptionHandler);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            masm.move_(C_ARG_REGS.p()[0], 0); // argc.
            masm.move_(C_ARG_REGS.p()[1], 0); // argv.
            masm.move_external_reference(C_ARG_REGS.p()[2], ExternalReference::isolate_address());
            masm.prepare_call_c_function(3);
            masm.call_c_function(find_handler, 3, SetIsolateDataSlots::No, Ptr::null());
        }
        masm.enter_sandbox();
        // Retrieve the handler context, SP and FP.
        Assembler::movq::<Register, Operand>(&*masm, RSI, masm.as_mem_operand(IsolateFieldId::PendingHandlerContext));
        Assembler::movq::<Register, Operand>(&*masm, RSP, masm.as_mem_operand(IsolateFieldId::PendingHandlerSP));
        Assembler::movq::<Register, Operand>(&*masm, RBP, masm.as_mem_operand(IsolateFieldId::PendingHandlerFP));
        // If the handler is a JS frame, restore the context to the frame. Note that
        // the context will be set to (rsi == 0) for non-JS frames.
        let mut skip = Label::new();
        masm.testq_register::<Register>(RSI, RSI);
        masm.j(Condition::ZERO, skip.p(), LabelDistance::Near);
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, StandardFrameConstants::CONTEXT_OFFSET));
                *v
            },
            RSI,
        );
        masm.bind(skip.p());
        // Clear c_entry_fp, like we do in `leave_exit_frame`.
        masm.move_operand_isize(masm.as_mem_operand(IsolateFieldId::CEntryFP), 0);
        // Compute the handler entry address and jump to it.
        Assembler::movq::<Register, Operand>(
            &*masm,
            RDI,
            masm.as_mem_operand(IsolateFieldId::PendingHandlerEntrypoint),
        );
        masm.jmp_register(RDI, false);
    }
}

/// Simple results are returned in rax, and a struct of two pointers are
/// returned in rax+rdx.
pub const MAX_REGISTER_RESULT_SIZE: i32 = 2;

/// Set up argv in a callee-saved register. It is reused below so it must be
/// retained across the C call. In case of ArgvMode::Register, r15 has
/// already been set by the caller.
pub const ARGV_REGISTER: Register = R15;

impl Generate {
    pub unsafe fn WasmHandleStackOverflow(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let frame_base = WasmHandleStackOverflowDescriptor::frame_base_register();
        let gap = WasmHandleStackOverflowDescriptor::gap_register();
        let parameter_slots_size = WasmHandleStackOverflowDescriptor::parameter_slots_size_register();
        {
            // DCHECK_NE(C_ARG_REGS[1], frame_base);
            // DCHECK_NE(C_ARG_REGS[3], frame_base);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[5], parameter_slots_size);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[3], gap);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[1], RSP);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[2], frame_base);
            masm.subq_ps::<Register, Register>(C_ARG_REGS.p()[2], C_ARG_REGS.p()[1]);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[4], RBP);
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.pushq(C_ARG_REGS.p()[3]);
            masm.prepare_call_c_function(6);
            masm.move_external_reference(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.call_c_function(ExternalReference::wasm_grow_stack(), 6, SetIsolateDataSlots::Yes, Ptr::null());
            masm.popq(gap);
            // DCHECK_NE(RETURN_REGISTER0, gap);
        }
        let mut call_runtime = Label::new();
        // wasm_grow_stack returns zero if it cannot grow a stack.
        masm.testq_register::<Register>(RETURN_REGISTER0, RETURN_REGISTER0);
        masm.j(Condition::ZERO, call_runtime.p(), LabelDistance::Near);
        // Calculate old FP - SP offset to adjust FP accordingly to new SP.
        masm.subq_ps::<Register, Register>(RBP, RSP);
        masm.addq::<Register, Register>(RBP, RETURN_REGISTER0);
        Assembler::movq::<Register, Register>(&*masm, RSP, RETURN_REGISTER0);
        Assembler::ret(&*masm, 0);
        // If wasm_grow_stack returns zero, interruption or stack overflow
        // should be handled by runtime call.
        masm.bind(call_runtime.p());
        Assembler::movq::<Register, Operand>(&*masm, WASM_IMPLICIT_ARG_REGISTER, {
            rt::local!(v = Operand::construct(RBP, WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET));
            *v
        });
        masm.load_tagged_field(
            CONTEXT_REGISTER,
            field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32),
        );
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        masm.enter_frame(StackFrame::INTERNAL);
        masm.smi_tag(gap);
        masm.pushq(gap);
        masm.call_runtime(FunctionId::WasmStackGuard);
        masm.leave_frame(StackFrame::INTERNAL);
        Assembler::ret(&*masm, 0);
    }

    pub unsafe fn WasmReturnFromSegment(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let gp_saves = RegListBase::<Register>::new();
        for r in rt::values_in(GP_RETURN_REGISTERS.p()) {
            gp_saves.set(r);
        }
        let fp_saves = RegListBase::<XMMRegister>::new();
        for r in rt::values_in(FP_RETURN_REGISTERS.p()) {
            fp_saves.set(r);
        }
        masm.push_all(gp_saves);
        masm.push_all_xmm_register(fp_saves, SIMD128_SIZE);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            let saved_size = (gp_saves.count() as i32)
                .wrapping_mul(SYSTEM_POINTER_SIZE)
                .wrapping_add((fp_saves.count() as i32).wrapping_mul(SIMD128_SIZE));
            masm.leaq(C_ARG_REGS.p()[1], {
                rt::local!(v = Operand::construct(RSP, saved_size));
                *v
            });
            masm.prepare_call_c_function(2);
            masm.load_address(C_ARG_REGS.p()[0], ExternalReference::isolate_address());
            masm.call_c_function(ExternalReference::wasm_shrink_stack(), 2, SetIsolateDataSlots::Yes, Ptr::null());
        }
        Assembler::movq::<Register, Register>(&*masm, RBP, RETURN_REGISTER0);
        masm.pop_all_xmm_register(fp_saves, SIMD128_SIZE);
        masm.pop_all(gp_saves);
        Assembler::movq::<Register, Register>(&*masm, RSP, RBP);
        masm.popq(RBP);
        Assembler::ret(&*masm, 0);
    }

    pub unsafe fn DoubleToI(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let mut check_negative = Label::new();
        let mut process_64_bits = Label::new();
        let mut done = Label::new();
        // Account for return address and saved regs.
        let argument_offset: i32 = 4 * SYSTEM_POINTER_SIZE;
        rt::local!(mantissa_operand = Operand::construct(RSP, argument_offset));
        rt::local!(exponent_operand = Operand::construct(RSP, argument_offset + DOUBLE_SIZE / 2));
        // The result is returned on the stack.
        let return_operand = *mantissa_operand;
        let scratch1 = RBX;
        // Since we must use rcx for shifts below, use some other register (rax)
        // to calculate the result if ecx is the requested return register.
        let result_reg = RAX;
        // Save ecx if it isn't the return register and therefore volatile, or if it
        // is the return register, then save the temp register we use in its stead
        // for the result.
        let save_reg = RAX;
        masm.pushq(RCX);
        masm.pushq(scratch1);
        masm.pushq(save_reg);
        masm.movl::<Register, Operand>(scratch1, *mantissa_operand);
        masm.movsd::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, *mantissa_operand);
        masm.movl::<Register, Operand>(RCX, *exponent_operand);
        masm.andl_register::<Immediate>(RCX, Immediate::new(HeapNumber::EXPONENT_MASK as i32));
        masm.shrl_register(RCX, Immediate::new(HeapNumber::EXPONENT_SHIFT));
        masm.leal(result_reg, {
            rt::local!(v = Operand::construct(RCX, -HeapNumber::EXPONENT_BIAS));
            *v
        });
        masm.cmpl::<Register, Immediate>(result_reg, Immediate::new(HeapNumber::MANTISSA_BITS));
        masm.j(Condition::Below, process_64_bits.p(), LabelDistance::Near);
        // Result is entirely in lower 32-bits of mantissa
        let delta = HeapNumber::EXPONENT_BIAS + Double::PHYSICAL_SIGNIFICAND_SIZE;
        masm.subl::<Register, Immediate>(RCX, Immediate::new(delta));
        masm.xorl_register::<Register>(result_reg, result_reg);
        masm.cmpl::<Register, Immediate>(RCX, Immediate::new(31));
        masm.j(Condition::Above, done.p(), LabelDistance::Near);
        masm.shll_cl_register(scratch1);
        masm.jmp(check_negative.p(), LabelDistance::Near);
        masm.bind(process_64_bits.p());
        masm.cvttsd2siq(result_reg, SCRATCH_DOUBLE_REG);
        masm.jmp(done.p(), LabelDistance::Near);
        // If the double was negative, negate the integer result.
        masm.bind(check_negative.p());
        masm.movl::<Register, Register>(result_reg, scratch1);
        masm.negl(result_reg);
        masm.cmpl::<Operand, Immediate>(*exponent_operand, Immediate::new(0));
        masm.cmovl(Condition::Greater, result_reg, scratch1);
        // Restore registers
        masm.bind(done.p());
        masm.movl::<Operand, Register>(return_operand, result_reg);
        masm.popq(save_reg);
        masm.popq(scratch1);
        masm.popq(RCX);
        Assembler::ret(&*masm, 0);
    }

    // TODO(jgruber): Instead of explicitly setting up implicit_args on the stack
    // in CallApiCallback, we could use the calling convention to set up the stack
    // correctly in the first place.
    //
    // TODO(jgruber): I suspect that most of CallApiCallback could be implemented
    // as a C++ trampoline, vastly simplifying the assembly implementation.

    pub unsafe fn CallApiCallbackImpl(masm: *mut MacroAssembler, mode: CallApiCallbackMode) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        // CallApiCallbackMode::kOptimizedNoProfiling/kOptimized modes:
        //  -- rdx                 : api function address
        // Both modes:
        //  -- rcx                 : arguments count (not including the receiver)
        //  -- rbx                 : FunctionTemplateInfo
        //  -- rsi                 : context
        //  -- rsp[0]              : return address
        //  -- rsp[8]              : argument 0 (receiver)
        //  -- rsp[16]             : argument 1
        //  -- ...
        //  -- rsp[argc * 8]       : argument (argc - 1)
        //  -- rsp[(argc + 1) * 8] : argument argc
        // -----------------------------------

        let function_callback_info_arg = C_ARG_REGS.p()[0];
        let mut api_function_address = NO_REG;
        let scratch = RAX;
        let mut scratch2 = NO_REG;
        let argc: Register;
        let func_templ: Register;
        let mut topmost_script_having_context: Register;
        match mode {
            CallApiCallbackMode::Generic => {
                scratch2 = R9;
                argc = CallApiCallbackGenericDescriptor::actual_arguments_count_register();
                topmost_script_having_context =
                    CallApiCallbackGenericDescriptor::topmost_script_having_context_register();
                func_templ = CallApiCallbackGenericDescriptor::function_template_info_register();
            }
            CallApiCallbackMode::OptimizedNoProfiling | CallApiCallbackMode::Optimized => {
                // Caller context is always equal to current context because we don't
                // inline Api calls cross-context.
                topmost_script_having_context = CONTEXT_REGISTER;
                api_function_address = CallApiCallbackOptimizedDescriptor::api_function_address_register();
                argc = CallApiCallbackOptimizedDescriptor::actual_arguments_count_register();
                func_templ = CallApiCallbackOptimizedDescriptor::function_template_info_register();
            }
        }
        // DCHECK(!are_aliased(api_function_address, topmost_script_having_context, argc, func_templ, scratch, scratch2,
        //     SCRATCH_REGISTER));
        const {
            assert!(
                FunctionCallbackArguments::TARGET_INDEX as u32
                    - FunctionCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX as u32
                    == 3
            )
        };
        const {
            assert!(
                FunctionCallbackArguments::ISOLATE_INDEX as u32
                    - FunctionCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX as u32
                    == 0
            )
        };
        // Set up v8::FunctionCallbackInfo's Api arguments on the stack as follows:
        //
        //  Current state            |  Target state
        // --------------------------+--------------------------------------------
        //                           |  ...    JS arguments
        //                           |  sp[5]: receiver        <- RECEIVER_INDEX
        //                           |  sp[4]: target          <- TARGET_INDEX
        //                           |  sp[3]: context         <- CONTEXT_INDEX
        //  ...    JS arguments      |  sp[2]: undefined       <- RETURN_VALUE_INDEX
        //  sp[1]: receiver          |  sp[1]: isolate         <- ISOLATE_INDEX
        //  sp[0]: return address    |  sp[0]: return address
        //

        masm.store_root_relative(IsolateData::topmost_script_having_context_offset(), topmost_script_having_context);
        masm.pop_return_address_to(scratch);
        masm.load_address(SCRATCH_REGISTER, ExternalReference::isolate_address());
        masm.push_register(func_templ); // TARGET_INDEX
        masm.push_register(CONTEXT_REGISTER); // CONTEXT_INDEX
        masm.push_root(RootIndex::UndefinedValue); // RETURN_VALUE_INDEX
        masm.push_register(SCRATCH_REGISTER); // ISOLATE_INDEX
        masm.push_return_address_from(scratch);
        if matches!(mode, CallApiCallbackMode::Generic) {
            {
                api_function_address = reassign_register(topmost_script_having_context.p());
            }
            masm.load_external_pointer_field(
                api_function_address,
                field_operand(func_templ, offset_of!(FunctionTemplateInfo, callback) as i32),
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
                scratch,
                IsolateRootLocation::InRootRegister,
            );
        }
        masm.enter_exit_frame(
            ApiCallbackExitFrameConstants::get_extra_slots_count_from(),
            StackFrame::API_CALLBACK_EXIT,
        );
        rt::local!(argc_operand = Operand::construct(RBP, ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET));
        // ARGC_INDEX
        // TODO(ishell): pass JSParameterCount(argc) to simplify things on the
        // caller end.
        Assembler::movq::<Operand, Register>(&*masm, *argc_operand, argc);
        masm.record_comment(
            string_view::of(c"v8::FunctionCallback's argument."),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1857_VALUE.p() }),
        );
        masm.leaq(function_callback_info_arg, {
            rt::local!(v = Operand::construct(RBP, ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_OFFSET));
            *v
        });
        // DCHECK(!are_aliased(api_function_address, function_callback_info_arg));
        let thunk_ref = ExternalReference::invoke_function_callback(mode);
        let no_thunk_arg = NO_REG;
        rt::local!(return_value_operand = Operand::construct(RBP, ApiCallbackExitFrameConstants::RETURN_VALUE_OFFSET));
        let slots_to_drop_on_return =
            ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_API_ARGS_LENGTH + kJSArgcReceiverSlots;
        let with_profiling = !matches!(mode, CallApiCallbackMode::OptimizedNoProfiling);
        let handle_interceptor_result = false;
        call_api_function_and_return(
            masm,
            with_profiling,
            api_function_address,
            thunk_ref,
            no_thunk_arg,
            slots_to_drop_on_return,
            argc_operand,
            *return_value_operand,
            handle_interceptor_result,
        );
    }

    pub unsafe fn CallApiAccessorImpl(masm: *mut MacroAssembler, for_interceptor: bool, for_setter: bool) {
        let masm = Ptr::new(masm);
        // ----------- S t a t e -------------
        //  -- rsi                 : context
        //  -- rdi (rcx on Win)    : name
        //  -- rbx                 : accessor info / interceptor info
        //  -- sp[4]               : value (only for setter case)
        //  -- sp[3]               : should_throw_on_error (only for setter case)
        //  -- sp[1]               : holder
        //  -- sp[0]               : return address
        // -----------------------------------

        let mut value_arg = NO_REG;
        let mut callback = CallApiGetterDescriptor::callback_register();
        let scratch = RAX;
        // All variants pass callback in the same register.
        let _cmp = cmp_eq_impl_register(callback, CallApiSetterDescriptor::callback_register());
        rt::check!(_cmp, v8_fatal, c"callback == CallApiSetterDescriptor::CallbackRegister()");
        let name_arg: Register;
        let property_callback_info_arg: Register;
        if for_setter {
            // setter(Local<Name>, Local<Value>, const PropertyCallbackInfo<void>&);
            name_arg = C_ARG_REGS.p()[0];
            value_arg = C_ARG_REGS.p()[1];
            property_callback_info_arg = C_ARG_REGS.p()[2];
        } else {
            // getter(Local<Name>, const PropertyCallbackInfo<void>&);
            name_arg = C_ARG_REGS.p()[0];
            property_callback_info_arg = C_ARG_REGS.p()[1];
        }
        // |name| is already in the required register.
        let _cmp = cmp_eq_impl_register(name_arg, CallApiGetterDescriptor::name_register());
        rt::check!(_cmp, v8_fatal, c"name_arg == CallApiGetterDescriptor::NameRegister()");
        let _cmp = cmp_eq_impl_register(name_arg, CallApiSetterDescriptor::name_register());
        rt::check!(_cmp, v8_fatal, c"name_arg == CallApiSetterDescriptor::NameRegister()");
        // |callback| is allowed to clash with |value_arg| because the latter
        // will be used only after the former is no longer necessary.
        // DCHECK(!are_aliased(name_arg, value_arg, property_callback_info_arg, callback, scratch, SCRATCH_REGISTER));
        const {
            assert!(
                PropertyCallbackArguments::VALUE_INDEX as u32 - PropertyCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX
                    == 5
            )
        };
        const {
            assert!(
                PropertyCallbackArguments::CALLBACK_INFO_INDEX as u32
                    - PropertyCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX
                    == 2
            )
        };
        const {
            assert!(
                PropertyCallbackArguments::RETURN_VALUE_INDEX as u32
                    - PropertyCallbackInfo::<Value>::FIRST_API_ARGUMENT_INDEX
                    == 1
            )
        };
        // Set up v8::PropertyCallbackInfo's arguments on the stack as follows:
        //
        //  Current state            |  Target state
        // --------------------------+--------------------------------------------
        //                           |  ...
        //                           |  sp[6]: value (setter)  <- VALUE_INDEX
        //                           |  sp[5]: throw? (setter) <- kShouldThrow..Index
        //  ...                      |  sp[4]: holder          <- HOLDER_INDEX
        //  sp[3]: value (setter)    |  sp[3]: callback info   <- CALLBACK_INFO_INDEX
        //  sp[2]: throw? (setter)   |  sp[2]: undefined       <- kReturnValueIndex
        //  sp[1]: holder            |  sp[1]: isolate         <- ISOLATE_INDEX
        //  sp[0]: return address    |  sp[0]: return address
        //

        let default_value: RootIndex = if for_setter { RootIndex::TrueValue } else { RootIndex::UndefinedValue };
        masm.pop_return_address_to(scratch);
        masm.load_address(SCRATCH_REGISTER, ExternalReference::isolate_address());
        masm.push_register(callback); // CALLBACK_INFO_INDEX
        masm.push_root(default_value); // RETURN_VALUE_INDEX
        masm.push_register(SCRATCH_REGISTER); // ISOLATE_INDEX
        masm.push_return_address_from(scratch);
        // Context register must not clash with the registers used so far.
        // DCHECK(!are_aliased(CONTEXT_REGISTER, name_arg, callback, scratch));
        masm.enter_exit_frame(
            ApiAccessorExitFrameConstants::get_extra_slots_count_from(),
            StackFrame::API_NAMED_ACCESSOR_EXIT,
        );
        // At this point the context register is allowed to be corrupted, it will
        // be restored by leave_exit_frame.
        if FlagValues::DEBUG_CODE.to_value() {
            Assembler::movq::<Register, Immediate>(&*masm, CONTEXT_REGISTER, Immediate::new(ZAP_VALUE as i32));
        }
        // PROPERTY_KEY_INDEX
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, ApiAccessorExitFrameConstants::PROPERTY_KEY_OFFSET));
                *v
            },
            name_arg,
        );
        // The context register (rsi) might overlap with property_callback_info_arg
        // but the context value has been saved in enter_exit_frame and thus it could
        // be used to pass arguments.
        // property_callback_info_arg = v8::PropertyCallbackInfo&
        masm.leaq(property_callback_info_arg, {
            rt::local!(v = Operand::construct(RBP, ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_OFFSET));
            *v
        });
        // DCHECK(!are_aliased(name_arg, value_arg, property_callback_info_arg, callback, scratch));
        // name_arg = Local<Name>(&name), which is &args_array[PROPERTY_KEY_INDEX].
        const { assert!(PropertyCallbackArguments::PROPERTY_KEY_INDEX == 0) };
        Assembler::movq::<Register, Register>(&*masm, name_arg, property_callback_info_arg);
        if for_setter {
            // value_arg = Local<Value>(&value), which is &args[VALUE_INDEX].
            const { assert!(PropertyCallbackArguments::VALUE_INDEX != 0) };
            masm.leaq(value_arg, {
                rt::local!(
                    v = Operand::construct(
                        property_callback_info_arg,
                        PropertyCallbackArguments::VALUE_INDEX * SYSTEM_POINTER_SIZE
                    )
                );
                *v
            });
        }
        masm.record_comment(
            string_view::of(c"Load api_function_address"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1611_VALUE.p() }),
        );
        let api_function_address = callback;
        let no_thunk_arg = NO_REG;
        let thunk_ref: ExternalReference;
        if for_interceptor {
            if for_setter {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_setter_callback();
                }
                masm.load_external_pointer_field(
                    api_function_address,
                    field_operand(callback, offset_of!(InterceptorInfo, setter) as i32),
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                    SCRATCH_REGISTER,
                    IsolateRootLocation::InRootRegister,
                );
            } else {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_getter_callback();
                }
                masm.load_external_pointer_field(
                    api_function_address,
                    field_operand(callback, offset_of!(InterceptorInfo, getter) as i32),
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                    SCRATCH_REGISTER,
                    IsolateRootLocation::InRootRegister,
                );
            }
        } else {
            rt::dcheck!(!for_setter);
            {
                thunk_ref = ExternalReference::invoke_accessor_getter_callback();
            }
            masm.load_external_pointer_field(
                api_function_address,
                field_operand(callback, offset_of!(AccessorInfo, getter) as i32),
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
                SCRATCH_REGISTER,
                IsolateRootLocation::InRootRegister,
            );
        }
        callback = NO_REG;
        rt::local!(return_value_operand = Operand::construct(RBP, ApiAccessorExitFrameConstants::RETURN_VALUE_OFFSET));
        let slots_to_drop_on_return: i32 = if for_setter {
            ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_SETTER_API_ARGS_LENGTH
        } else {
            ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_GETTER_API_ARGS_LENGTH
        };
        let use_stack_space_constant: Ptr<Operand> = Ptr::null();
        let with_profiling = true;
        let handle_interceptor_result = for_interceptor;
        call_api_function_and_return(
            masm,
            with_profiling,
            api_function_address,
            thunk_ref,
            no_thunk_arg,
            slots_to_drop_on_return,
            use_stack_space_constant,
            *return_value_operand,
            handle_interceptor_result,
        );
    }

    pub unsafe fn DirectCEntry(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.int3(); // Unused on this architecture.
    }
}

pub unsafe fn generate_deoptimization_entry(masm: Ptr<MacroAssembler>, deopt_kind: DeoptimizeKind) {
    masm.exit_sandbox();
    // This builtins transitions out of sandboxed execution mode.
    masm.set_sandboxing_mode_for_current_builtin(CodeSandboxingMode::Unsandboxed);
    // Save all xmm (simd / double) registers, they will later be copied to the
    // deoptimizer's FrameDescription.
    masm.allocate_stack_space_i32(XMM_REGS_SIZE);
    let config = RegisterConfiguration::default();
    rt::dcheck!(NUM_REGISTERS as i32 >= config.num_allocatable_simd128_registers());
    rt::dcheck!(config.num_allocatable_simd128_registers() == config.num_allocatable_double_registers());
    let mut i: i32 = 0;
    while i < config.num_allocatable_simd128_registers() {
        let code = config.get_allocatable_simd128_code(i);
        let xmm_reg = RegisterBase::<XMMRegister>::from_code(code as i8);
        let offset = code.wrapping_mul(SIMD128_SIZE);
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, offset));
                *v
            },
            xmm_reg,
        );
        i += 1;
    }
    // Save all general purpose registers, they will later be copied to the
    // deoptimizer's FrameDescription.
    for i in 0..NUMBER_OF_REGISTERS {
        masm.pushq(RegisterBase::from_code(i as i8));
    }
    Assembler::movq::<Operand, Register>(&*masm, masm.as_mem_operand(IsolateFieldId::CEntryFP), RBP);
    // Get the address of the location in the code object
    // and compute the fp-to-sp delta in register arg5.
    Assembler::movq::<Register, Operand>(&*masm, C_ARG_REGS.p()[2], {
        rt::local!(v = Operand::construct(RSP, CURRENT_OFFSET_TO_RETURN_ADDRESS));
        *v
    });
    // Load the fp-to-sp-delta.
    masm.leaq(C_ARG_REGS.p()[3], {
        rt::local!(v = Operand::construct(RSP, CURRENT_OFFSET_TO_PARENT_SP));
        *v
    });
    masm.subq_ps::<Register, Register>(C_ARG_REGS.p()[3], RBP);
    masm.negq(C_ARG_REGS.p()[3]);
    // Allocate a new deoptimizer object.
    masm.prepare_call_c_function(5);
    masm.move_(RAX, 0);
    let mut context_check = Label::new();
    Assembler::movq::<Register, Operand>(&*masm, RDI, {
        rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET));
        *v
    });
    masm.jump_if_smi(RDI, context_check.p(), LabelDistance::Far);
    Assembler::movq::<Register, Operand>(&*masm, RAX, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
        *v
    });
    masm.bind(context_check.p());
    Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[0], RAX);
    masm.move_(C_ARG_REGS.p()[1], deopt_kind as isize);
    // r8 is C_ARG_REGS[4] on Linux.
    masm.load_address(R8, ExternalReference::isolate_address());
    {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        masm.call_c_function(ExternalReference::new_deoptimizer_function(), 5, SetIsolateDataSlots::Yes, Ptr::null());
    }
    // Preserve deoptimizer object in register rax and get the input
    // frame descriptor pointer.
    Assembler::movq::<Register, Operand>(&*masm, RBX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::input_offset()));
        *v
    });
    // Fill in the input registers.
    let mut i = NUM_REGISTERS as i32 - 1;
    while i >= 0 {
        let offset = i.wrapping_mul(SYSTEM_POINTER_SIZE).wrapping_add(FrameDescription::registers_offset());
        masm.pop_quad({
            rt::local!(v = Operand::construct(RBX, offset));
            *v
        });
        i -= 1;
    }
    // Fill in the xmm (simd / double) input registers.
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    for i in 0..NUM_REGISTERS as i32 {
        let dst_offset = (i * SIMD128_SIZE).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_xmm_register(&*masm, SCRATCH_DOUBLE_REG, {
            rt::local!(v = Operand::construct(RSP, i * SIMD128_SIZE));
            *v
        });
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBX, dst_offset));
                *v
            },
            SCRATCH_DOUBLE_REG,
        );
    }
    masm.addq::<Register, Immediate>(RSP, Immediate::new(XMM_REGS_SIZE));
    // Mark the stack as not iterable for the CPU profiler which won't be able to
    // walk the stack without the return address.
    masm.movb_operand_immediate(masm.external_reference_as_operand(IsolateFieldId::StackIsIterable), Immediate::new(0));
    // Remove the return address from the stack.
    masm.addq::<Register, Immediate>(RSP, Immediate::new(PC_ON_STACK_SIZE));
    // Compute a pointer to the unwinding limit in register rcx; that is
    // the first stack slot not part of the input frame.
    Assembler::movq::<Register, Operand>(&*masm, RCX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_size_offset()));
        *v
    });
    masm.addq::<Register, Register>(RCX, RSP);
    // Unwind the stack down to - but not including - the unwinding
    // limit and copy the contents of the activation frame to the input
    // frame description.
    masm.leaq(RDX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_content_offset()));
        *v
    });
    let mut pop_loop_header = Label::new();
    masm.jmp(pop_loop_header.p(), LabelDistance::Far);
    let mut pop_loop = Label::new();
    masm.bind(pop_loop.p());
    masm.pop_operand({
        rt::local!(v = Operand::construct(RDX, 0));
        *v
    });
    masm.addq::<Register, Immediate>(RDX, Immediate::new(size_of::<isize>() as i32));
    masm.bind(pop_loop_header.p());
    Assembler::cmpq::<Register, Register>(&*masm, RCX, RSP);
    masm.j(Condition::NotEqual, pop_loop.p(), LabelDistance::Far);
    // Compute the output frame in the deoptimizer.
    masm.pushq(RAX);
    masm.prepare_call_c_function(2);
    Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[0], RAX);
    masm.load_address(C_ARG_REGS.p()[1], ExternalReference::isolate_address());
    {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        masm.call_c_function(
            ExternalReference::compute_output_frames_function(),
            2,
            SetIsolateDataSlots::Yes,
            Ptr::null(),
        );
    }
    masm.popq(RAX);
    Assembler::movq::<Register, Operand>(&*masm, RSP, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::caller_frame_top_offset()));
        *v
    });
    // Replace the current (input) frame with the output frames.
    let mut outer_push_loop = Label::new();
    let mut inner_push_loop = Label::new();
    let mut outer_loop_header = Label::new();
    let mut inner_loop_header = Label::new();
    // Outer loop state: rax = current FrameDescription**, rdx = one past the
    // last FrameDescription**.
    masm.movl::<Register, Operand>(RDX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::output_count_offset()));
        *v
    });
    Assembler::movq::<Register, Operand>(&*masm, RAX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::output_offset()));
        *v
    });
    masm.leaq(RDX, {
        rt::local!(v = Operand::construct_with_index(RAX, RDX, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, 0));
        *v
    });
    masm.jmp(outer_loop_header.p(), LabelDistance::Far);
    masm.bind(outer_push_loop.p());
    // Inner loop state: rbx = current FrameDescription*, rcx = loop index.
    Assembler::movq::<Register, Operand>(&*masm, RBX, {
        rt::local!(v = Operand::construct(RAX, 0));
        *v
    });
    Assembler::movq::<Register, Operand>(&*masm, RCX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_size_offset()));
        *v
    });
    masm.jmp(inner_loop_header.p(), LabelDistance::Far);
    masm.bind(inner_push_loop.p());
    masm.subq_ps::<Register, Immediate>(RCX, Immediate::new(size_of::<isize>() as i32));
    masm.push_operand({
        rt::local!(
            v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times1, FrameDescription::frame_content_offset())
        );
        *v
    });
    masm.bind(inner_loop_header.p());
    masm.testq_register::<Register>(RCX, RCX);
    masm.j(Condition::NOT_ZERO, inner_push_loop.p(), LabelDistance::Far);
    masm.addq::<Register, Immediate>(RAX, Immediate::new(SYSTEM_POINTER_SIZE));
    masm.bind(outer_loop_header.p());
    Assembler::cmpq::<Register, Register>(&*masm, RAX, RDX);
    masm.j(Condition::Below, outer_push_loop.p(), LabelDistance::Far);
    // Push pc and continuation from the last output frame.
    masm.push_quad({
        rt::local!(v = Operand::construct(RBX, FrameDescription::pc_offset()));
        *v
    });
    Assembler::movq::<Register, Operand>(&*masm, RAX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::continuation_offset()));
        *v
    });
    // Skip pushing the continuation if it is zero. This is used as a marker for
    // wasm deopts that do not use a builtin call to finish the deopt.
    let mut push_registers = Label::new();
    masm.testq_register::<Register>(RAX, RAX);
    masm.j(Condition::ZERO, push_registers.p(), LabelDistance::Far);
    masm.push_register(RAX);
    masm.bind(push_registers.p());
    // Push the registers from the last output frame.
    for i in 0..NUMBER_OF_REGISTERS {
        let r = RegisterBase::<Register>::from_code(i as i8);
        // Do not restore rsp and SCRATCH_REGISTER.
        if r.eq(RSP.base) || r.eq(SCRATCH_REGISTER.base) {
            continue;
        }
        let offset = i.wrapping_mul(SYSTEM_POINTER_SIZE).wrapping_add(FrameDescription::registers_offset());
        masm.push_quad({
            rt::local!(v = Operand::construct(RBX, offset));
            *v
        });
    }
    generate_restore_frame_description_registers(masm, RBX);
    masm.movb_operand_immediate(masm.external_reference_as_operand(IsolateFieldId::StackIsIterable), Immediate::new(1));
    masm.enter_sandbox();
    // Return to the continuation point.
    Assembler::ret(&*masm, 0);
}

/// Save all xmm (simd / double) registers, they will later be copied to the
/// deoptimizer's FrameDescription.
pub const XMM_REGS_SIZE: i32 = SIMD128_SIZE * NUM_REGISTERS as i32;

/// Save all general purpose registers, they will later be copied to the
/// deoptimizer's FrameDescription.
pub const NUMBER_OF_REGISTERS: i32 = NUM_REGISTERS as i32;

pub const CURRENT_OFFSET_TO_RETURN_ADDRESS: i32 =
    NUM_REGISTERS as i32 * SYSTEM_POINTER_SIZE + SIMD128_SIZE * NUM_REGISTERS as i32;

pub const CURRENT_OFFSET_TO_PARENT_SP: i32 =
    NUM_REGISTERS as i32 * SYSTEM_POINTER_SIZE + SIMD128_SIZE * NUM_REGISTERS as i32 + PC_ON_STACK_SIZE;

impl Generate {
    pub unsafe fn DeoptimizationEntry_Eager(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_deoptimization_entry(masm, DeoptimizeKind::Eager);
    }

    pub unsafe fn DeoptimizationEntry_Lazy(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_deoptimization_entry(masm, DeoptimizeKind::Lazy);
    }

    pub unsafe fn DeoptimizationEntry_LazyAfterFastCall(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        // We get here directly after returning from a call to an API function from
        // generated code. As such, we'll have left sandboxed execution mode for the
        // call but haven't yet entered it again. Do so now.
        masm.enter_sandbox();
        // The deoptimizer may have been triggered right after the return of a fast
        // API call. In that case, exception handling and possible stack unwinding
        // did not happen yet.
        // We check here if a there is a pending exception by comparing the
        // exception stored in the isolate with the no-exception sentinel
        // (the_hole_value). If there is an exception, we call PropagateException to
        // trigger stack unwinding.
        let mut no_exception = Label::new();
        Assembler::movq::<Register, Operand>(&*masm, RAX, masm.as_mem_operand(IsolateFieldId::Exception));
        masm.compare_root_register(RAX, RootIndex::TheHoleValue, ComparisonMode::Default);
        masm.j(Condition::Equal, no_exception.p(), LabelDistance::Far);
        masm.enter_frame(StackFrame::INTERNAL);
        let callee_save_registers = RegListBase::<Register> { regs: 61448, _of: PhantomData };
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        masm.push_all_xmm_register(callee_save_fp_registers, STACK_SAVED_SAVED_FP_SIZE);
        masm.push_all(callee_save_registers);
        masm.move_(CONTEXT_REGISTER, Context::NO_CONTEXT as isize);
        // We have to reset IsolateData::fast_c_call_caller_fp(), because otherwise
        // the  stack unwinder thinks that we are still within the fast C call.
        if FlagValues::DEBUG_CODE.to_value() {
            Assembler::movq::<Register, Operand>(
                &*masm,
                RAX,
                masm.external_reference_as_operand(IsolateFieldId::FastCCallCallerFP),
            );
            masm.testq_register::<Register>(RAX, RAX);
        }
        Assembler::movq::<Operand, Immediate>(
            &*masm,
            masm.external_reference_as_operand(IsolateFieldId::FastCCallCallerFP),
            Immediate::new(0),
        );
        masm.call_runtime(FunctionId::PropagateException);
        masm.pop_all(callee_save_registers);
        masm.pop_all_xmm_register(callee_save_fp_registers, STACK_SAVED_SAVED_FP_SIZE);
        masm.leave_frame(StackFrame::INTERNAL);
        masm.tail_call_builtin(builtin::DeoptimizationEntry_Lazy);
        masm.bind(no_exception.p());
        // LINT.IfChange(DeoptAfterFastCallSetReturnValue)
        // Deoptimization expects that the return value of the API call is in the
        // return register. As we only allow deoptimization if the return type is
        // void, the return value is always `undefined`.
        // TODO(crbug.com/418936518): Handle the return value in an actual
        // deoptimization continuation.
        masm.load_root(RETURN_REGISTER0, RootIndex::UndefinedValue);
        // LINT.ThenChange()
        masm.tail_call_builtin(builtin::DeoptimizationEntry_Lazy);
    }

    /// If there is baseline code on the shared function info, converts an
    /// interpreter frame into a baseline frame and continues execution in baseline
    /// code. Otherwise execution continues with bytecode.
    pub unsafe fn InterpreterOnStackReplacement_ToBaseline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let mut start = Label::new();
        masm.bind(start.p());
        // Get function from the frame.
        let closure = RDI;
        Assembler::movq::<Register, Operand>(&*masm, closure, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        // Get the InstructionStream object from the shared function info.
        let code_obj = RBX;
        let shared_function_info = code_obj;
        masm.load_tagged_field(
            shared_function_info,
            field_operand(closure, offset_of!(JSFunction, shared_function_info) as i32),
        );
        reset_shared_function_info_age(masm, shared_function_info);
        masm.load_trusted_pointer_field(
            code_obj,
            field_operand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            SCRATCH_REGISTER,
        );
        // For OSR entry it is safe to assume we always have baseline code.
        if FlagValues::DEBUG_CODE.to_value() {
            masm.is_object_type(code_obj, instance_types::CODE_TYPE, SCRATCH_REGISTER);
        }
        assert_code_is_baseline(masm, code_obj, R11);
        // Load the feedback cell and feedback vector.
        let mut feedback_cell = R8;
        let mut feedback_vector = R11;
        masm.load_tagged_field(feedback_cell, field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32));
        masm.load_tagged_field(feedback_vector, field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32));
        let mut install_baseline_code = Label::new();
        // Check if feedback vector is valid. If not, call prepare for baseline to
        // allocate it.
        masm.is_object_type(feedback_vector, instance_types::FEEDBACK_VECTOR_TYPE, SCRATCH_REGISTER);
        masm.j(Condition::NotEqual, install_baseline_code.p(), LabelDistance::Far);
        // Save bytecode offset from the stack frame.
        masm.smi_untag_unsigned_with_src(INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        // Replace bytecode offset with feedback cell.
        const {
            assert!(InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP == BaselineFrameConstants::FEEDBACK_CELL_FROM_FP)
        };
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, BaselineFrameConstants::FEEDBACK_CELL_FROM_FP));
                *v
            },
            feedback_cell,
        );
        feedback_cell = NO_REG;
        // Update feedback vector cache.
        const {
            assert!(
                UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP
                    == UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP
            )
        };
        Assembler::movq::<Operand, Register>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP));
                *v
            },
            feedback_vector,
        );
        feedback_vector = NO_REG;
        // Compute baseline pc for bytecode offset.
        let get_baseline_pc = R11;
        masm.load_address(get_baseline_pc, ExternalReference::baseline_pc_for_next_executed_bytecode());
        masm.subq_ps::<Register, Immediate>(
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG),
        );
        // Get bytecode array from the stack frame.
        Assembler::movq::<Register, Operand>(&*masm, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.pushq(INTERPRETER_ACCUMULATOR_REGISTER);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.prepare_call_c_function(3);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[0], code_obj);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[1], INTERPRETER_BYTECODE_OFFSET_REGISTER);
            Assembler::movq::<Register, Register>(&*masm, C_ARG_REGS.p()[2], INTERPRETER_BYTECODE_ARRAY_REGISTER);
            masm.call_c_function_register(
                get_baseline_pc,
                3,
                SetIsolateDataSlots::Yes,
                Ptr::null(),
                CodeSandboxingMode::Unsandboxed,
            );
        }
        masm.load_code_instruction_start(code_obj, code_obj, JS_ENTRYPOINT_TAG);
        masm.addq::<Register, Register>(code_obj, RETURN_REGISTER0);
        masm.popq(INTERPRETER_ACCUMULATOR_REGISTER);
        generate_osr_entry(masm, code_obj);
        masm.trap(); // Unreachable.
        masm.bind(install_baseline_code.p());
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            masm.pushq(INTERPRETER_ACCUMULATOR_REGISTER);
            masm.push_register(closure);
            masm.call_runtime_with_num_arguments(FunctionId::InstallBaselineCode, 1);
            masm.popq(INTERPRETER_ACCUMULATOR_REGISTER);
        }
        // Retry from the start after installing baseline code.
        masm.jmp(start.p(), LabelDistance::Far);
    }

    pub unsafe fn RestartFrameTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        masm.isolate().heap_mut().set_deopt_pc_offset_after_adapt_shadow_stack_i32(masm.pc_offset());
        // Restart the current frame:
        // - Look up current function on the frame.
        // - Leave the frame.
        // - Restart the frame by calling the function.

        Assembler::movq::<Register, Operand>(&*masm, RDI, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(&*masm, RAX, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // If the actual argument count for the previous invocation is smaller than
        // the formal parameter count then use the latter as the actual argument
        // count for the next invocation instead of the former.
        // This approach avoids dropping adapted parameters for simplicity while
        // keeping the caller stack balanced after the call.
        Assembler::movq::<Register, Operand>(&*masm, RCX, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        masm.movzxwq::<Operand>(RCX, field_operand(RCX, offset_of!(BytecodeArray, parameter_size) as i32));
        Assembler::cmpq::<Register, Register>(&*masm, RAX, RCX);
        masm.cmovq(Condition::LESS_THAN, RAX, RCX);
        masm.leave_frame(StackFrame::INTERPRETED);
        // The arguments are already in the stack, but we might need to adapt them
        // if the function signature changed.
        masm.invoke_function(RDI, NO_REG, RAX, InvokeType::Jump, ArgumentAdaptionMode::Adapt);
    }
}
