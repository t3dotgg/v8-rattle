// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/x64/builtins-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_SETTER_CALLBACK_TAG,
    FUNCTION_TEMPLATE_INFO_CALLBACK_TAG, HEAP_OBJECT_TAG, NULL_ADDRESS, TagRange, pointer_compression_is_enabled,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ne, reverse_iterator};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleLabel;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::bit_field::{
    BitFieldBool0U8, BitFieldBool23, BitFieldBool5U32, BitFieldBool5U8, BitFieldBool6U32, BitFieldU32_0_3,
};
use crate::src::base::iterator::{reversed, reversed_array};
use crate::src::base::logging::{check, check_eq, cmp_le_impl_i32, unreachable, v8_fatal};
use crate::src::base::numbers::double::Double;
use crate::src::builtins::builtins::{
    Builtin, Builtins, CallOrConstructMode, ForwardWhichFrame, Generate, InterpreterEntryTrampolineMode,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1242_VALUE, SOURCE_LOCATION_IMPL_1641_VALUE, SOURCE_LOCATION_IMPL_882_VALUE,
};
use crate::src::builtins::copies::src::base::logging::cmp_eq_impl_register;
use crate::src::builtins::copies::src::codegen::x64::macro_assembler_x64::{
    DECODE_FIELD_MASK_CODE_KIND, DECODE_FIELD_MASK_FUNCTION_KIND, DECODE_FIELD_SHIFT_CODE_KIND,
    DECODE_FIELD_SHIFT_FUNCTION_KIND,
};
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::codegen::assembler::{AssemblerBase, SlotDescriptor};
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
use crate::src::codegen::macro_assembler_base::{HardAbortScope, MacroAssemblerBase};
use crate::src::codegen::register::{add_argument_padding_slots, are_aliased};
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseIterator, RegListBaseReverseIterator};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    STACK_SAVED_SAVED_FP_SIZE, SharedMacroAssemblerBase,
};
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
    SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, TAGGED_SIZE, ZAP_VALUE, js_parameter_count, kJSArgcReceiverSlots,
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
use crate::src::execution::isolate::Isolate;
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
use crate::src::heap::heap::Heap;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBaseTrustedFixedArray};
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::map::Map;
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

impl Generate {
    // For interpreter_entry_return_pc_offset. TODO(jkummerow): Drop.

    pub unsafe fn Adaptor(masm: *mut MacroAssembler, formal_parameter_count: i32, address: usize) {
        MacroAssembler::code_entry(masm);
        MacroAssembler::load_address(
            masm,
            JAVA_SCRIPT_CALL_EXTRA_ARG1_REGISTER,
            ExternalReference::create_usize(address, ExternalReferenceType::BUILTIN_CALL),
        );
        MacroAssembler::tail_call_builtin(masm, Builtins::AdaptorWithBuiltinExitFrame(formal_parameter_count));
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
    masm: *mut MacroAssembler,
    array: Register,
    argc: Register,
    scratch: Register,
    element_type: ArgumentsElementType,
) {
    let counter = scratch;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    Assembler::leaq(masm as *mut Assembler, counter, {
        rt::local!(v = Operand::construct(argc, -kJSArgcReceiverSlots));
        *v
    });
    Assembler::jmp(masm as *mut Assembler, &raw mut entry, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    rt::local!(value = Operand::construct_with_index(array, counter, ScaleFactor::times_system_pointer_size, 0));
    if matches!(element_type, ArgumentsElementType::Handle) {
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, *value);
        {
            rt::local!(t = Operand::construct(SCRATCH_REGISTER, 0));
            *value = *t;
        }
    }
    MacroAssembler::push_operand(masm, *value);
    Assembler::bind(masm as *mut Assembler, &raw mut entry);
    Assembler::decq(masm as *mut Assembler, counter);
    Assembler::j(masm as *mut Assembler, Condition::greater_equal, &raw mut loop_, LabelDistance::Near);
}

pub unsafe fn generate_js_builtins_construct_stub_helper(masm: *mut MacroAssembler) {
    // ----------- S t a t e -------------
    //  -- rax: number of arguments
    //  -- rdi: constructor function
    //  -- rdx: new target
    //  -- rsi: context
    // -----------------------------------

    let mut stack_overflow = Label::new();
    MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Far);
    // Enter a construct frame.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::CONSTRUCT));
        // Preserve the incoming parameters on the stack.
        MacroAssembler::push_register(masm, RSI);
        MacroAssembler::push_register(masm, RAX);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // invoke_function.

        // Set up pointer to first argument (skip receiver).
        Assembler::leaq(masm as *mut Assembler, RBX, {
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
        MacroAssembler::push_root(masm, RootIndex::TdzHoleValue);
        // Call the function.
        // rax: number of arguments (untagged)
        // rdi: constructor function
        // rdx: new target
        MacroAssembler::invoke_function(masm, RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        // Restore arguments count from the frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        // Leave construct frame.
    }
    // Remove caller arguments from the stack and return.
    MacroAssembler::drop_arguments_with_scratch(masm, RBX, RCX);
    Assembler::ret(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
        Assembler::int3(masm as *mut Assembler); // This should be unreachable.
    }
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
pub unsafe fn generate_call_to_adapt_shadow_stack_for_deopt(masm: *mut MacroAssembler, add_jump: bool) {}

impl Generate {
    /// The construct stub for ES5 constructor functions and ES6 class constructors.
    pub unsafe fn JSConstructStubGeneric(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax: number of arguments (untagged)
        //  -- rdi: constructor function
        //  -- rdx: new target
        //  -- rsi: context
        //  -- sp[...]: constructor arguments
        // -----------------------------------

        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        // Enter a construct frame.
        MacroAssembler::enter_frame(masm, StackFrame::CONSTRUCT);
        let mut post_instantiation_deopt_entry = Label::new();
        let mut not_create_implicit_receiver = Label::new();
        // Preserve the incoming parameters on the stack.
        MacroAssembler::push_register(masm, RSI);
        MacroAssembler::push_register(masm, RAX);
        MacroAssembler::push_register(masm, RDI);
        MacroAssembler::push_root(masm, RootIndex::TheHoleValue);
        MacroAssembler::push_register(masm, RDX);
        // ----------- S t a t e -------------
        //  --         sp[0*SYSTEM_POINTER_SIZE]: new target
        //  --         sp[1*SYSTEM_POINTER_SIZE]: padding
        //  -- rdi and sp[2*SYSTEM_POINTER_SIZE]: constructor function
        //  --         sp[3*SYSTEM_POINTER_SIZE]: argument count
        //  --         sp[4*SYSTEM_POINTER_SIZE]: context
        // -----------------------------------

        let shared_function_info = TaggedRegister::new(RBX);
        MacroAssembler::load_tagged_field_tagged_register(
            masm,
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        Assembler::movl::<Register, Operand>(
            masm as *mut Assembler,
            RBX,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
        );
        MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_FUNCTION_KIND }, { DECODE_FIELD_MASK_FUNCTION_KIND }>(
            masm, RBX,
        );
        MacroAssembler::jump_if_is_in_range(
            masm,
            RBX,
            FunctionKind::DefaultDerivedConstructor as u32,
            FunctionKind::DerivedConstructor as u32,
            &raw mut not_create_implicit_receiver,
            LabelDistance::Near,
        );
        // If not derived class constructor: Allocate the new receiver object.
        MacroAssembler::call_builtin(masm, builtin::FastNewObject);
        Assembler::jmp(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry, LabelDistance::Near);
        // Else: use TdzHoleValue as receiver for constructor call
        Assembler::bind(masm as *mut Assembler, &raw mut not_create_implicit_receiver);
        MacroAssembler::load_root(masm, RAX, RootIndex::TdzHoleValue);
        // ----------- S t a t e -------------
        //  -- rax                          implicit receiver
        //  -- Slot 4 / sp[0*SYSTEM_POINTER_SIZE]  new target
        //  -- Slot 3 / sp[1*SYSTEM_POINTER_SIZE]  padding
        //  -- Slot 2 / sp[2*SYSTEM_POINTER_SIZE]  constructor function
        //  -- Slot 1 / sp[3*SYSTEM_POINTER_SIZE]  number of arguments
        //  -- Slot 0 / sp[4*SYSTEM_POINTER_SIZE]  context
        // -----------------------------------
        Assembler::bind(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry);
        // Restore new target.
        MacroAssembler::pop(masm, RDX);
        // Push the allocated receiver to the stack.
        MacroAssembler::push_register(masm, RAX);
        // We need two copies because we may have to return the original one
        // and the calling conventions dictate that the called function pops the
        // receiver. The second copy is pushed after the arguments, we saved in r8
        // since rax needs to store the number of arguments before
        // InvokingFunction.
        Assembler::movq::<Register, Register>(masm as *mut Assembler, R8, RAX);
        // Set up pointer to first argument (skip receiver).
        Assembler::leaq(masm as *mut Assembler, RBX, {
            rt::local!(
                v = Operand::construct(RBP, CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + SYSTEM_POINTER_SIZE)
            );
            *v
        });
        // Restore constructor function and argument count.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RDI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONSTRUCTOR_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        // Check if we have enough stack space to push all arguments.
        // Argument count in rax.
        let mut stack_overflow = Label::new();
        MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Far);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // invoke_function.

        // Copy arguments to the expression stack.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        generate_push_arguments(masm, RBX, RAX, RCX, ArgumentsElementType::Raw);
        // Push implicit receiver.
        MacroAssembler::push_register(masm, R8);
        // Call the function.
        MacroAssembler::invoke_function(masm, RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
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
        MacroAssembler::jump_if_not_root(
            masm,
            RAX,
            RootIndex::UndefinedValue,
            &raw mut check_result,
            result_check_distance,
        );
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        Assembler::bind(masm as *mut Assembler, &raw mut use_receiver);
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RSP, 0 * SYSTEM_POINTER_SIZE));
            *v
        });
        MacroAssembler::jump_if_root(masm, RAX, RootIndex::TdzHoleValue, &raw mut do_throw, result_check_distance);
        Assembler::bind(masm as *mut Assembler, &raw mut leave_and_return);
        // Restore the arguments count.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::LENGTH_OFFSET));
            *v
        });
        MacroAssembler::leave_frame(masm, StackFrame::CONSTRUCT);
        // Remove caller arguments from the stack and return.
        MacroAssembler::drop_arguments_with_scratch(masm, RBX, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        Assembler::bind(masm as *mut Assembler, &raw mut check_result);
        MacroAssembler::jump_if_smi(masm, RAX, &raw mut use_receiver, LabelDistance::Near);
        // Check if the type of the result is not an object in the ECMA sense.
        MacroAssembler::jump_if_js_any_is_not_primitive(
            masm,
            RAX,
            RCX,
            &raw mut leave_and_return,
            LabelDistance::Near,
            Condition::UnsignedGreaterThanEqual,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut use_receiver, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut do_throw);
        // Restore context from the frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        MacroAssembler::call_runtime(masm, FunctionId::ThrowConstructorReturnedNonObject);
        // We don't return here.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        // Restore the context from the frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        // Since the address below is returned into instead of being called directly,
        // special code to get that address on the shadow stack is necessary to avoid
        // a security exception.
        generate_call_to_adapt_shadow_stack_for_deopt(masm, false);
        // Deoptimizer enters here.
        Heap::set_construct_stub_create_deopt_pc_offset_i32(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry, LabelDistance::Near);
    }

    pub unsafe fn JSBuiltinsConstructStub(masm: *mut MacroAssembler) {
        generate_js_builtins_construct_stub_helper(masm);
    }

    pub unsafe fn ConstructedNonConstructable(masm: *mut MacroAssembler) {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        MacroAssembler::push_register(masm, RDI);
        MacroAssembler::call_runtime(masm, FunctionId::ThrowConstructedNonConstructable);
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
pub unsafe fn generate_js_entry_variant(masm: *mut MacroAssembler, type_: StackFrameType, entry_trampoline: Builtin) {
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
        AssemblerBase::record_cfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c".cfi_startproc".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        );
        Assembler::pushq(masm as *mut Assembler, RBP);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBP, RSP);
        // The layout of the stack at this point is:
        // [rbp + 8]  : Return address of js_entry back to C++ (Invoke).
        // [rbp]      : Saved rbp of the caller (Invoke).
        //
        // We lock the CFA to rbp + 16.
        // We tell GDB that the saved rbp is at cfa - 16 (which is [rbp]).
        AssemblerBase::record_cfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c".cfi_def_cfa rbp, 16".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
        );
        AssemblerBase::record_cfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c".cfi_offset rbp, -16".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
        );
        // Push the stack frame type.
        MacroAssembler::push_immediate(masm, Immediate::new(StackFrame::type_to_marker(type_)));
        // Reserve a slot for the context. It is filled after the root register has
        // been set up.
        MacroAssembler::allocate_stack_space_i32(masm, SYSTEM_POINTER_SIZE);
        // Save callee-saved registers (X64/X32/Win64 calling conventions).
        Assembler::pushq(masm as *mut Assembler, R12);
        Assembler::pushq(masm as *mut Assembler, R13);
        Assembler::pushq(masm as *mut Assembler, R14);
        Assembler::pushq(masm as *mut Assembler, R15);
        Assembler::pushq(masm as *mut Assembler, RBX);
        // Initialize the root register.
        // C calling convention. The first argument is passed in C_ARG_REGS[0].
        Assembler::movq::<Register, Register>(masm as *mut Assembler, ROOT_REGISTER, (*C_ARG_REGS.p())[0]);
        // Initialize the pointer cage base register.
        MacroAssembler::load_root_relative(masm, PTR_COMPR_CAGE_BASE_REGISTER, IsolateData::cage_base_offset());
    }
    // Save copies of the top frame descriptor on the stack.
    let c_entry_fp_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::CEntryFP);
    const { assert!(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET == -3 * SYSTEM_POINTER_SIZE + -5 * SYSTEM_POINTER_SIZE) };
    MacroAssembler::push_operand(masm, c_entry_fp_operand);
    // Clear c_entry_fp, now we've pushed its previous value to the stack.
    // If the c_entry_fp is not already zero and we don't clear it, the
    // StackFrameIteratorForProfiler will assume we are executing C++ and miss
    // the JS frames on top.
    // Do the same for the fast C call fp and pc.
    MacroAssembler::move_operand_isize(masm, c_entry_fp_operand, 0);
    let fast_c_call_fp_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::FastCCallCallerFP);
    MacroAssembler::push_operand(masm, fast_c_call_fp_operand);
    MacroAssembler::move_operand_isize(masm, fast_c_call_fp_operand, 0);
    let fast_c_call_pc_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::FastCCallCallerPC);
    MacroAssembler::push_operand(masm, fast_c_call_pc_operand);
    MacroAssembler::move_operand_isize(masm, fast_c_call_pc_operand, 0);
    // Store the context address in the previously-reserved slot.
    let context_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::Context);
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, context_operand);
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, OFFSET_TO_CONTEXT_SLOT));
            *v
        },
        SCRATCH_REGISTER,
    );
    // If this is the outermost JS call, set js_entry_sp value.
    let js_entry_sp_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::JSEntrySP);
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, js_entry_sp_operand);
    Assembler::testq_register::<Register>(masm as *mut Assembler, RAX, RAX);
    Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut not_outermost_js, LabelDistance::Far);
    MacroAssembler::push_immediate(masm, Immediate::new(JsFrameMarker::OUTERMOST_JSENTRY_FRAME as i32));
    Assembler::movq::<Register, Register>(masm as *mut Assembler, RAX, RBP);
    Assembler::movq::<Operand, Register>(masm as *mut Assembler, js_entry_sp_operand, RAX);
    let mut cont = Label::new();
    Assembler::jmp(masm as *mut Assembler, &raw mut cont, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut not_outermost_js);
    MacroAssembler::push_immediate(masm, Immediate::new(JsFrameMarker::INNER_JSENTRY_FRAME as i32));
    Assembler::bind(masm as *mut Assembler, &raw mut cont);
    // Jump to a faked try block that does the invoke, with a faked catch
    // block that sets the exception.
    Assembler::jmp(masm as *mut Assembler, &raw mut invoke, LabelDistance::Far);
    MacroAssembler::bind_exception_handler(masm, &raw mut handler_entry);
    // Exception handlers are always invoked in sandboxed execution mode, but
    // this code runs unsandboxed, so here we need to manually exit_sandbox().
    MacroAssembler::exit_sandbox(masm);
    // Store the current pc as the handler offset. It's used later to create the
    // handler table.
    Builtins::SetJSEntryHandlerOffset(
        Isolate::builtins(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        handler_entry.pos(),
    );
    // Caught exception: Store result (exception) in the exception
    // field in the JSEnv and return a failure sentinel.
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        MacroAssembler::as_mem_operand(masm, IsolateFieldId::Exception),
        RAX,
    );
    MacroAssembler::load_root(masm, RAX, RootIndex::Exception);
    Assembler::jmp(masm as *mut Assembler, &raw mut exit, LabelDistance::Far);
    // Invoke: Link this frame into the handler chain.
    Assembler::bind(masm as *mut Assembler, &raw mut invoke);
    MacroAssembler::push_stack_handler(masm);
    // Invoke the function by calling through JS entry trampoline builtin and
    // pop the faked function when we return.
    MacroAssembler::call_builtin(masm, entry_trampoline);
    // Unlink this frame from the handler chain.
    MacroAssembler::pop_stack_handler(masm);
    Assembler::bind(masm as *mut Assembler, &raw mut exit);
    // Check if the current stack frame is marked as the outermost JS frame.
    MacroAssembler::pop(masm, RBX);
    Assembler::cmpq::<Register, Immediate>(
        masm as *mut Assembler,
        RBX,
        Immediate::new(JsFrameMarker::OUTERMOST_JSENTRY_FRAME as i32),
    );
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut not_outermost_js_2, LabelDistance::Far);
    MacroAssembler::move_operand_isize(masm, js_entry_sp_operand, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut not_outermost_js_2);
    // Restore the top frame descriptor from the stack.
    MacroAssembler::pop_operand(masm, MacroAssembler::as_mem_operand(masm, IsolateFieldId::FastCCallCallerPC));
    MacroAssembler::pop_operand(masm, MacroAssembler::as_mem_operand(masm, IsolateFieldId::FastCCallCallerFP));
    MacroAssembler::pop_operand(masm, c_entry_fp_operand);
    Assembler::popq(masm as *mut Assembler, RBX);
    Assembler::popq(masm as *mut Assembler, R15);
    Assembler::popq(masm as *mut Assembler, R14);
    Assembler::popq(masm as *mut Assembler, R13);
    Assembler::popq(masm as *mut Assembler, R12);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(2 * SYSTEM_POINTER_SIZE)); // remove markers
    // Restore frame pointer and return.
    Assembler::popq(masm as *mut Assembler, RBP);
    Assembler::ret(masm as *mut Assembler, 0);
    AssemblerBase::record_cfi(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c".cfi_endproc".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    );
}

pub const OFFSET_TO_CONTEXT_SLOT: i32 = -2 * SYSTEM_POINTER_SIZE;

impl Generate {
    pub unsafe fn JSEntry(masm: *mut MacroAssembler) {
        generate_js_entry_variant(masm, StackFrame::ENTRY, builtin::JSEntryTrampoline);
    }

    pub unsafe fn JSConstructEntry(masm: *mut MacroAssembler) {
        generate_js_entry_variant(masm, StackFrame::CONSTRUCT_ENTRY, builtin::JSConstructEntryTrampoline);
    }

    pub unsafe fn JSRunMicrotasksEntry(masm: *mut MacroAssembler) {
        generate_js_entry_variant(masm, StackFrame::ENTRY, builtin::RunMicrotasksTrampoline);
    }
}

pub unsafe fn generate_js_entry_trampoline_helper(masm: *mut MacroAssembler, is_construct: bool) {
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
    MacroAssembler::enter_sandbox(masm);
    MacroAssemblerBase::set_sandboxing_mode_for_current_builtin(
        masm as *mut MacroAssemblerBase,
        CodeSandboxingMode::Sandboxed,
    );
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

        Assembler::movq::<Register, Register>(masm as *mut Assembler, RDI, (*C_ARG_REGS.p())[2]);
        MacroAssembler::move_register(masm, RDX, (*C_ARG_REGS.p())[1]);
        // rdi : function
        // rdx : new_target

        // Clear the context before we push it when entering the internal frame.
        MacroAssembler::move_(masm, RSI, 0);
        // Enter an internal frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Setup the context (we need to use the caller context from the isolate).
        let context_operand = MacroAssembler::as_mem_operand(masm, IsolateFieldId::Context);
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSI, context_operand);
        // Push the function onto the stack.
        MacroAssembler::push_register(masm, RDI);
        // Load the number of arguments and setup pointer to the arguments.
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RAX, R8);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBX, R9);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, R9, (*C_ARG_REGS.p())[3]); // Temporarily saving the receiver.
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
        MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Near);
        Assembler::jmp(masm as *mut Assembler, &raw mut enough_stack_space, LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut enough_stack_space);
        // Copy arguments to the stack.
        // Register rbx points to array of pointers to handle locations.
        // Push the values of these handles.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        generate_push_arguments(masm, RBX, RAX, RCX, ArgumentsElementType::Handle);
        // Push the receiver.
        MacroAssembler::push_register(masm, R9);
        // Invoke the builtin code.
        let builtin: Builtin = if is_construct { builtin::Construct } else { Builtins::Call(ConvertReceiverMode::Any) };
        MacroAssembler::call_builtin(masm, builtin);
        // Exit the internal frame. Notice that this also removes the empty
        // context and the function left on the stack by the code
        // invocation.
    }
    // TODO(350324877): here exit_sandbox doesn't need to preserve all registers.
    MacroAssembler::exit_sandbox(masm);
    Assembler::ret(masm as *mut Assembler, 0);
}

impl Generate {
    pub unsafe fn JSEntryTrampoline(masm: *mut MacroAssembler) { generate_js_entry_trampoline_helper(masm, false); }

    pub unsafe fn JSConstructEntryTrampoline(masm: *mut MacroAssembler) {
        generate_js_entry_trampoline_helper(masm, true);
    }

    pub unsafe fn RunMicrotasksTrampoline(masm: *mut MacroAssembler) {
        // C_ARG_REGS[1]: microtask_queue
        Assembler::movq::<Register, Register>(
            masm as *mut Assembler,
            RunMicrotasksDescriptor::microtask_queue_register(),
            (*C_ARG_REGS.p())[1],
        );
        MacroAssembler::tail_call_builtin(masm, builtin::RunMicrotasks);
    }
}

pub unsafe fn assert_code_is_baseline_allow_clobber(masm: *mut MacroAssembler, code: Register, scratch: Register) {
    // Verify that the code kind is baseline code via the CodeKind.
    Assembler::movl::<Register, Operand>(
        masm as *mut Assembler,
        scratch,
        field_operand(code, Code::FLAGS_OFFSET as i32),
    );
    MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_CODE_KIND }, { DECODE_FIELD_MASK_CODE_KIND }>(masm, scratch);
    Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, scratch, Immediate::new(CodeKind::BASELINE as i32));
    MacroAssembler::sbx_check(masm, Condition::equal, AbortReason::ExpectedBaselineData);
}

pub unsafe fn assert_code_is_baseline(masm: *mut MacroAssembler, code: Register, scratch: Register) {
    assert_code_is_baseline_allow_clobber(masm, code, scratch);
}

pub unsafe fn get_shared_function_info_bytecode_or_baseline(
    masm: *mut MacroAssembler,
    sfi: Register,
    bytecode: Register,
    scratch1: Register,
    is_baseline: *mut Label,
    is_unavailable: *mut Label,
) {
    let mut is_interpreter_data = Label::new();
    let mut is_bytecode_array = Label::new();
    let mut is_code = Label::new();
    let data = bytecode;
    MacroAssembler::load_trusted_unknown_pointer_field(
        masm,
        data,
        field_operand(sfi, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
        scratch1,
        &initializer_list::<TupleLabel> {
            __begin: &[
                TupleLabel::with_u(
                    instance_types::INTERPRETER_DATA_TYPE,
                    &raw mut is_interpreter_data,
                    LabelDistance::Near,
                ),
                TupleLabel::with_u(
                    instance_types::BYTECODE_ARRAY_TYPE,
                    &raw mut is_bytecode_array,
                    LabelDistance::Near,
                ),
                TupleLabel::with_u(instance_types::CODE_TYPE, &raw mut is_code, LabelDistance::Near),
            ] as *const [TupleLabel; 3] as *const TupleLabel,
            __size: 3,
        },
        std::ptr::null_mut::<Label>(),
    );
    // Fallthrough means none of the types matched or the field was invalid.
    // The destination register is zeroed.
    Assembler::jmp(masm as *mut Assembler, is_unavailable, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut is_code);
    assert_code_is_baseline(masm, data, scratch1);
    Assembler::jmp(masm as *mut Assembler, is_baseline, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut is_interpreter_data);
    MacroAssembler::load_interpreter_data_bytecode_array(masm, bytecode, data);
    Assembler::bind(masm as *mut Assembler, &raw mut is_bytecode_array);
    // In this case, the bytecode register already contains the bytecode array.
}

impl Generate {
    pub unsafe fn ResumeGeneratorTrampoline(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax    : the value to pass to the generator
        //  -- rdx    : the JSGeneratorObject to resume
        //  -- rsp[0] : return address
        // -----------------------------------

        // Store input value into generator object.
        MacroAssembler::store_tagged_field_register(
            masm,
            field_operand(RDX, offset_of!(JSGeneratorObject, input_or_debug_pos) as i32),
            RAX,
        );
        let object = WriteBarrierDescriptor::object_register();
        MacroAssembler::move_register(masm, object, RDX);
        MacroAssembler::record_write_field(
            masm,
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
        MacroAssembler::load_tagged_field(
            masm,
            RDI,
            field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32),
        );
        MacroAssembler::load_tagged_field(masm, RSI, field_operand(RDI, offset_of!(JSFunction, context) as i32));
        // Flood function if we are stepping.
        let mut prepare_step_in_if_stepping = Label::new();
        let mut prepare_step_in_suspended_generator = Label::new();
        let mut stepping_prepared = Label::new();
        let debug_hook = ExternalReference::debug_hook_on_function_call_address(MacroAssemblerBase::isolate(
            masm as *const MacroAssemblerBase,
        ));
        let debug_hook_operand =
            MacroAssembler::external_reference_as_operand_external_reference(masm, debug_hook, SCRATCH_REGISTER);
        Assembler::cmpb_operand_operand_immediate(masm as *mut Assembler, debug_hook_operand, Immediate::new(0));
        Assembler::j(
            masm as *mut Assembler,
            Condition::not_equal,
            &raw mut prepare_step_in_if_stepping,
            LabelDistance::Far,
        );
        // Flood function if we need to continue stepping in the suspended generator.
        let debug_suspended_generator = ExternalReference::debug_suspended_generator_address(
            MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase),
        );
        let debug_suspended_generator_operand = MacroAssembler::external_reference_as_operand_external_reference(
            masm,
            debug_suspended_generator,
            SCRATCH_REGISTER,
        );
        Assembler::cmpq::<Register, Operand>(masm as *mut Assembler, RDX, debug_suspended_generator_operand);
        Assembler::j(
            masm as *mut Assembler,
            Condition::equal,
            &raw mut prepare_step_in_suspended_generator,
            LabelDistance::Far,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut stepping_prepared);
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
        Assembler::movl::<Register, Operand>(
            masm as *mut Assembler,
            R15,
            field_operand(RDI, offset_of!(JSFunction, dispatch_handle) as i32),
        );
        MacroAssembler::load_entrypoint_and_parameter_count_from_js_dispatch_table(masm, RCX, argc, R15);
        let mut stack_overflow = Label::new();
        MacroAssembler::stack_overflow_check(masm, argc, &raw mut stack_overflow, LabelDistance::Far);
        MacroAssembler::pop_return_address_to(masm, return_address);
        // Сopy the function arguments from the generator object's register file.
        let mut push_arguments = Label::new();
        let mut done_loop = Label::new();
        let mut loop_ = Label::new();
        // In case the formal parameter count is kDontAdaptArgumentsSentinel the
        // actual arguments count should be set accordingly.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, argc, Immediate::new(js_parameter_count(0)));
        Assembler::j(masm as *mut Assembler, Condition::GreaterThan, &raw mut push_arguments, LabelDistance::Near);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, argc, Immediate::new(js_parameter_count(0)));
        Assembler::jmp(masm as *mut Assembler, &raw mut done_loop, LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut push_arguments);
        MacroAssembler::load_tagged_field(
            masm,
            params_array,
            field_operand(RDX, offset_of!(JSGeneratorObject, parameters_and_registers) as i32),
        );
        // Exclude receiver.
        Assembler::leal(masm as *mut Assembler, index, {
            rt::local!(v = Operand::construct(argc, -1));
            *v
        });
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::decl::<Register>(masm as *mut Assembler, index);
        Assembler::j(masm as *mut Assembler, Condition::LessThan, &raw mut done_loop, LabelDistance::Near);
        MacroAssembler::push_tagged_field(
            masm,
            field_operand_register(
                params_array,
                index,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
            decompr_scratch1,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut loop_, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut done_loop);
        // Push the receiver.
        MacroAssembler::push_tagged_field(
            masm,
            field_operand(RDX, offset_of!(JSGeneratorObject, receiver) as i32),
            decompr_scratch1,
        );
        // Underlying function needs to have bytecode available.
        if FlagValues::DEBUG_CODE.to_bool() {
            let mut is_baseline = Label::new();
            let mut is_unavailable = Label::new();
            let mut ok = Label::new();
            let scratch = reassign_register::<Register>(&raw mut params_array);
            MacroAssembler::load_tagged_field(
                masm,
                scratch,
                field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
            );
            get_shared_function_info_bytecode_or_baseline(
                masm,
                scratch,
                scratch,
                SCRATCH_REGISTER,
                &raw mut is_baseline,
                &raw mut is_unavailable,
            );
            Assembler::jmp(masm as *mut Assembler, &raw mut ok, LabelDistance::Far);
            Assembler::bind(masm as *mut Assembler, &raw mut is_unavailable);
            MacroAssembler::abort(masm, AbortReason::MissingBytecodeArray);
            Assembler::bind(masm as *mut Assembler, &raw mut is_baseline);
            MacroAssembler::is_object_type(masm, scratch, instance_types::CODE_TYPE, scratch);
            Assembler::bind(masm as *mut Assembler, &raw mut ok);
        }
        // Resume (Ignition/TurboFan) generator object.
        MacroAssembler::push_return_address_from(masm, return_address);
        // We abuse new.target both to indicate that this is a resume call and to
        // pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructable.
        // Actual arguments count and code start are already initialized above.
        Assembler::jmp_register(masm as *mut Assembler, RCX, false);
        Assembler::bind(masm as *mut Assembler, &raw mut prepare_step_in_if_stepping);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            MacroAssembler::push_register(masm, RDX);
            MacroAssembler::push_register(masm, RDI);
            // Push hole as receiver since we do not use it for stepping.
            MacroAssembler::push_root(masm, RootIndex::TheHoleValue);
            MacroAssembler::call_runtime(masm, FunctionId::DebugOnFunctionCall);
            MacroAssembler::pop(masm, RDX);
            MacroAssembler::load_tagged_field(
                masm,
                RDI,
                field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32),
            );
        }
        Assembler::jmp(masm as *mut Assembler, &raw mut stepping_prepared, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut prepare_step_in_suspended_generator);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            MacroAssembler::push_register(masm, RDX);
            MacroAssembler::call_runtime(masm, FunctionId::DebugPrepareStepInSuspendedGenerator);
            MacroAssembler::pop(masm, RDX);
            MacroAssembler::load_tagged_field(
                masm,
                RDI,
                field_operand(RDX, offset_of!(JSGeneratorObject, function) as i32),
            );
        }
        Assembler::jmp(masm as *mut Assembler, &raw mut stepping_prepared, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
            Assembler::int3(masm as *mut Assembler); // This should be unreachable.
        }
    }
}

pub unsafe fn leave_interpreter_frame(masm: *mut MacroAssembler, scratch1: Register, scratch2: Register) {
    let params_size = scratch1;
    // Get the size of the formal parameters (in bytes).
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, params_size, {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
        *v
    });
    Assembler::movzxwl(
        masm as *mut Assembler,
        params_size,
        field_operand(params_size, offset_of!(BytecodeArray, parameter_size) as i32),
    );
    let actual_params_size = scratch2;
    // Compute the size of the actual parameters (in bytes).
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, actual_params_size, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
        *v
    });
    // If actual is bigger than formal, then we should use it to free up the stack
    // arguments.
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, params_size, actual_params_size);
    Assembler::cmovq(masm as *mut Assembler, Condition::LessThan, params_size, actual_params_size);
    // Leave the frame (also dropping the register file).
    Assembler::leave(masm as *mut Assembler);
    // Drop receiver + arguments.
    MacroAssembler::drop_arguments_with_scratch(masm, params_size, scratch2);
}

/// Tail-call |function_id| if |actual_state| == |expected_state|
/// Advance the current bytecode offset. This simulates what all bytecode
/// handlers do upon completion of the underlying operation. Will bail out to a
/// label if the bytecode (without prefix) is a return bytecode. Will not advance
/// the bytecode offset if the current bytecode is a JumpLoop, instead just
/// re-executing the JumpLoop to jump to the correct bytecode.
pub unsafe fn advance_bytecode_offset_or_return(
    masm: *mut MacroAssembler,
    bytecode_array: Register,
    bytecode_offset: Register,
    bytecode: Register,
    scratch1: Register,
    scratch2: Register,
    if_return: *mut Label,
) {
    let bytecode_size_table = scratch1;
    // The bytecode offset value will be increased by one in wide and extra wide
    // cases. In the case of having a wide or extra wide JumpLoop bytecode, we
    // will restore the original bytecode. In order to simplify the code, we have
    // a backup of it.
    let original_bytecode_offset = scratch2;
    Assembler::movq::<Register, Register>(masm as *mut Assembler, original_bytecode_offset, bytecode_offset);
    MacroAssembler::move_external_reference(
        masm,
        bytecode_size_table,
        ExternalReference::bytecode_size_table_address(),
    );
    // Check if the bytecode is a Wide or ExtraWide prefix bytecode.
    let mut process_bytecode = Label::new();
    let mut extra_wide = Label::new();
    const { assert!(0 == Bytecode::Wide as i32) };
    const { assert!(1 == Bytecode::ExtraWide as i32) };
    const { assert!(2 == Bytecode::DebugBreakWide as i32) };
    const { assert!(3 == Bytecode::DebugBreakExtraWide as i32) };
    Assembler::cmpb(masm as *mut Assembler, bytecode, Immediate::new(3));
    Assembler::j(masm as *mut Assembler, Condition::above, &raw mut process_bytecode, LabelDistance::Near);
    // The code to load the next bytecode is common to both wide and extra wide.
    // We can hoist them up here. incl has to happen before testb since it
    // modifies the ZF flag.
    Assembler::incl::<Register>(masm as *mut Assembler, bytecode_offset);
    Assembler::testb_immediate(masm as *mut Assembler, bytecode, Immediate::new(1));
    Assembler::movzxbq(masm as *mut Assembler, bytecode, {
        rt::local!(v = Operand::construct_with_index(bytecode_array, bytecode_offset, ScaleFactor::times_1, 0));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut extra_wide, LabelDistance::Near);
    // Update table to the wide scaled table.
    Assembler::addq::<Register, Immediate>(
        masm as *mut Assembler,
        bytecode_size_table,
        Immediate::new(BYTE_SIZE * Bytecodes::BYTECODE_COUNT),
    );
    Assembler::jmp(masm as *mut Assembler, &raw mut process_bytecode, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut extra_wide);
    // Update table to the extra wide scaled table.
    Assembler::addq::<Register, Immediate>(
        masm as *mut Assembler,
        bytecode_size_table,
        Immediate::new(2 * BYTE_SIZE * Bytecodes::BYTECODE_COUNT),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut process_bytecode);
    Assembler::cmpb(masm as *mut Assembler, bytecode, Immediate::new(Bytecode::Return as i32));
    Assembler::j(masm as *mut Assembler, Condition::equal, if_return, LabelDistance::Far);
    Assembler::cmpb(masm as *mut Assembler, bytecode, Immediate::new(Bytecode::SuspendGenerator as i32));
    Assembler::j(masm as *mut Assembler, Condition::equal, if_return, LabelDistance::Far);
    // If this is a JumpLoop, re-execute it to perform the jump to the beginning
    // of the loop.
    let mut end = Label::new();
    let mut not_jump_loop = Label::new();
    Assembler::cmpb(masm as *mut Assembler, bytecode, Immediate::new(Bytecode::JumpLoop as i32));
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut not_jump_loop, LabelDistance::Near);
    // We need to restore the original bytecode_offset since we might have
    // increased it to skip the wide / extra-wide prefix bytecode.
    Assembler::movq::<Register, Register>(masm as *mut Assembler, bytecode_offset, original_bytecode_offset);
    Assembler::jmp(masm as *mut Assembler, &raw mut end, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut not_jump_loop);
    // Otherwise, load the size of the current bytecode and advance the offset.
    Assembler::movzxbl::<Operand>(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct_with_index(bytecode_size_table, bytecode, ScaleFactor::times_1, 0));
        *v
    });
    Assembler::addl::<Register, Register>(masm as *mut Assembler, bytecode_offset, SCRATCH_REGISTER);
    Assembler::bind(masm as *mut Assembler, &raw mut end);
}

pub unsafe fn reset_shared_function_info_age(masm: *mut MacroAssembler, sfi: Register) {
    Assembler::movw_operand_immediate(
        masm as *mut Assembler,
        field_operand(sfi, offset_of!(SharedFunctionInfo, age) as i32),
        Immediate::new(0),
    );
}

pub unsafe fn reset_js_function_age(masm: *mut MacroAssembler, js_function: Register) {
    let shared_function_info = SCRATCH_REGISTER;
    MacroAssembler::load_tagged_field(
        masm,
        shared_function_info,
        field_operand(js_function, offset_of!(JSFunction, shared_function_info) as i32),
    );
    reset_shared_function_info_age(masm, shared_function_info);
}

pub unsafe fn reset_feedback_vector_osr_urgency(
    masm: *mut MacroAssembler,
    feedback_vector: Register,
    scratch: Register,
) {
    Assembler::movb(
        masm as *mut Assembler,
        scratch,
        field_operand(feedback_vector, offset_of!(FeedbackVector, osr_state) as i32),
    );
    Assembler::andb(masm as *mut Assembler, scratch, Immediate::new(!(BitFieldU32_0_3::MASK_U32 as i32)));
    Assembler::movb_operand(
        masm as *mut Assembler,
        field_operand(feedback_vector, offset_of!(FeedbackVector, osr_state) as i32),
        scratch,
    );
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
        let closure = RDI;
        MacroAssembler::assert_in_sandboxed_execution_mode(masm);
        // Get the bytecode array from the function object and load it into
        // INTERPRETER_BYTECODE_ARRAY_REGISTER.
        let shared_function_info = R11;
        MacroAssembler::load_tagged_field(
            masm,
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
            &raw mut is_baseline,
            &raw mut compile_lazy,
        );
        // Validate the parameter count. This protects against an attacker swapping
        // the bytecode (or the dispatch handle) such that the parameter count of the
        // dispatch entry doesn't match the one of the BytecodeArray.
        // TODO(saelo): instead of this validation step, it would probably be nicer
        // if we could store the BytecodeArray directly in the dispatch entry and
        // load it from there. Then we can easily guarantee that the parameter count
        // of the entry matches the parameter count of the bytecode.
        let dispatch_handle = JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER;
        MacroAssembler::load_parameter_count_from_js_dispatch_table(masm, R8, dispatch_handle);
        Assembler::cmpw_register_operand(
            masm as *mut Assembler,
            R8,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, parameter_size) as i32),
        );
        MacroAssembler::sbx_check(masm, Condition::equal, AbortReason::JSSignatureMismatch);
        let mut push_stack_frame = Label::new();
        let feedback_cell = R8;
        MacroAssembler::load_feedback_cell(masm, feedback_cell, closure);
        let feedback_vector = RBX;
        MacroAssembler::load_feedback_vector_from_cell(
            masm,
            feedback_vector,
            feedback_cell,
            RCX,
            &raw mut push_stack_frame,
            LabelDistance::Near,
        );
        reset_feedback_vector_osr_urgency(masm, feedback_vector, SCRATCH_REGISTER);
        // Increment invocation count for the function.
        Assembler::incl::<Operand>(
            masm as *mut Assembler,
            field_operand(feedback_vector, offset_of!(FeedbackVector, invocation_count) as i32),
        );
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done below).

        // Note: By omitting the above code in jitless mode we also disable:
        // - kFlagsLogNextExecution: only used for logging/profiling; and
        // - kInvocationCountOffset: only used for tiering heuristics and code
        //   coverage.
        Assembler::bind(masm as *mut Assembler, &raw mut push_stack_frame);
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        Assembler::pushq(masm as *mut Assembler, RBP); // Caller's frame pointer.
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBP, RSP);
        MacroAssembler::push_register(masm, CONTEXT_REGISTER); // Callee's context.
        MacroAssembler::push_register(masm, JAVA_SCRIPT_CALL_TARGET_REGISTER); // Callee's JS function.
        MacroAssembler::push_register(masm, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
        // Load initial bytecode offset.
        MacroAssembler::move_(
            masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize,
        );
        // Push bytecode array and Smi tagged bytecode offset.
        MacroAssembler::push_register(masm, INTERPRETER_BYTECODE_ARRAY_REGISTER);
        MacroAssembler::smi_tag_with_src(masm, RCX, INTERPRETER_BYTECODE_OFFSET_REGISTER);
        MacroAssembler::push_register(masm, RCX);
        // Push feedback vector.
        MacroAssembler::push_register(masm, feedback_vector);
        // Allocate the local and temporary register file on the stack.
        let mut stack_overflow = Label::new();
        // Load frame size from the BytecodeArray object.
        Assembler::movl::<Register, Operand>(
            masm as *mut Assembler,
            RCX,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, frame_size) as i32),
        );
        Assembler::movzxwl(
            masm as *mut Assembler,
            R11,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, max_arguments) as i32),
        );
        Assembler::leaq(masm as *mut Assembler, R11, {
            rt::local!(v = Operand::construct_with_index(RCX, R11, ScaleFactor::times_system_pointer_size, 0));
            *v
        });
        // Do a stack check to ensure we don't go over the limit.
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RAX, RSP);
        Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, RAX, R11);
        Assembler::cmpq::<Register, Operand>(
            masm as *mut Assembler,
            RAX,
            MacroAssembler::stack_limit_as_operand(masm, StackLimitKind::RealStackLimit),
        );
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut stack_overflow, LabelDistance::Far);
        // If ok, push undefined as the initial value for all register file entries.
        let mut loop_header = Label::new();
        let mut loop_check = Label::new();
        MacroAssembler::load_root(masm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        Assembler::jmp(masm as *mut Assembler, &raw mut loop_check, LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut loop_header);
        // TODO(rmcilroy): Consider doing more than one push per loop iteration.
        MacroAssembler::push_register(masm, INTERPRETER_ACCUMULATOR_REGISTER);
        // Continue loop if not done.
        Assembler::bind(masm as *mut Assembler, &raw mut loop_check);
        Assembler::subq_ps::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(SYSTEM_POINTER_SIZE));
        Assembler::j(masm as *mut Assembler, Condition::greater_equal, &raw mut loop_header, LabelDistance::Near);
        // If the bytecode array has a valid incoming new target or generator object
        // register, initialize it with incoming value which was passed in rdx.
        let mut no_incoming_new_target_or_generator_register = Label::new();
        Assembler::movsxlq_operand(
            masm as *mut Assembler,
            RCX,
            field_operand(
                INTERPRETER_BYTECODE_ARRAY_REGISTER,
                offset_of!(BytecodeArray, incoming_new_target_or_generator_register) as i32,
            ),
        );
        Assembler::testl::<Register, Register>(masm as *mut Assembler, RCX, RCX);
        Assembler::j(
            masm as *mut Assembler,
            Condition::zero,
            &raw mut no_incoming_new_target_or_generator_register,
            LabelDistance::Near,
        );
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::times_system_pointer_size, 0));
                *v
            },
            RDX,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut no_incoming_new_target_or_generator_register);
        // Reduce interrupt budget.
        let mut budget_interrupt = Label::new();
        let mut after_budget_check = Label::new();
        MacroAssembler::smi_untag_field(
            masm,
            R11,
            field_operand(INTERPRETER_BYTECODE_ARRAY_REGISTER, offset_of!(BytecodeArray, length) as i32),
        );
        Assembler::subl_operand(
            masm as *mut Assembler,
            field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
            R11,
        );
        Assembler::j(masm as *mut Assembler, Condition::less, &raw mut budget_interrupt, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut after_budget_check);
        // Perform interrupt stack check.
        // TODO(solanes): Merge with the real stack limit check above.
        let mut stack_check_interrupt = Label::new();
        let mut after_stack_check_interrupt = Label::new();
        Assembler::cmpq::<Register, Operand>(
            masm as *mut Assembler,
            RSP,
            MacroAssembler::stack_limit_as_operand(masm, StackLimitKind::InterruptStackLimit),
        );
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut stack_check_interrupt, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut after_stack_check_interrupt);
        // The accumulator is already loaded with undefined.

        // Load the dispatch table into a register and dispatch to the bytecode
        // handler at the current bytecode offset.
        let mut do_dispatch = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut do_dispatch);
        MacroAssembler::move_external_reference(
            masm,
            INTERPRETER_DISPATCH_TABLE_REGISTER,
            ExternalReference::interpreter_dispatch_table_address(MacroAssemblerBase::isolate(
                masm as *const MacroAssemblerBase,
            )),
        );
        Assembler::movzxbq(masm as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::times_1,
                    0
                )
            );
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, JAVA_SCRIPT_CALL_CODE_START_REGISTER, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_DISPATCH_TABLE_REGISTER,
                    SCRATCH_REGISTER,
                    ScaleFactor::times_system_pointer_size,
                    0
                )
            );
            *v
        });
        // X64 has this location as the interpreter_entry_return_offset for CET
        // shadow stack rather than after `call`. InterpreterEnterBytecode will
        // jump to this location and call JAVA_SCRIPT_CALL_CODE_START_REGISTER, which
        // will form the valid shadow stack.
        AssemblerBase::record_comment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--- InterpreterEntryPC point ---".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1641_VALUE.p() }),
        );
        if matches!(mode, InterpreterEntryTrampolineMode::Default) {
            Heap::set_interpreter_entry_return_pc_offset_i32(
                Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
                AssemblerBase::pc_offset(masm as *const AssemblerBase),
            );
        } else {
            // Both versions must be the same up to this point otherwise the builtins
            // will not be interchangable.
            check_eq!(
                Heap::interpreter_entry_return_pc_offset(Isolate::heap(MacroAssemblerBase::isolate(
                    masm as *const MacroAssemblerBase
                )))
                .value(),
                AssemblerBase::pc_offset(masm as *const AssemblerBase),
                c"masm->isolate()->heap()->interpreter_entry_return_pc_offset().value() == masm->pc_offset()"
            );
        }
        Assembler::call_register(masm as *mut Assembler, JAVA_SCRIPT_CALL_CODE_START_REGISTER);
        // Any returns to the entry trampoline are either due to the return bytecode
        // or the interpreter tail calling a builtin and then a dispatch.

        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        MacroAssembler::smi_untag_unsigned_with_src(masm, INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        // Either return, or advance to the next bytecode and dispatch.
        let mut do_return = Label::new();
        Assembler::movzxbq(masm as *mut Assembler, RBX, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::times_1,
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
            &raw mut do_return,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut do_dispatch, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut do_return);
        // The return value is in rax.
        leave_interpreter_frame(masm, RBX, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut budget_interrupt);
        MacroAssembler::push_operand(masm, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::BytecodeBudgetInterrupt_Ignition, 1);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        MacroAssembler::move_(
            masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize,
        );
        MacroAssembler::load_root(masm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        Assembler::jmp(masm as *mut Assembler, &raw mut after_budget_check, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_check_interrupt);
        // Modify the bytecode offset in the stack to be FUNCTION_ENTRY_BYTECODE_OFFSET
        // for the call to the StackGuard.
        MacroAssembler::move_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            Smi::from_int(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG + FUNCTION_ENTRY_BYTECODE_OFFSET),
        );
        MacroAssembler::call_runtime(masm, FunctionId::StackGuard);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again. Also, restore the bytecode offset in the stack to its
        // previous value.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        MacroAssembler::move_(
            masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize,
        );
        MacroAssembler::load_root(masm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        MacroAssembler::smi_tag_with_src(masm, RCX, INTERPRETER_BYTECODE_OFFSET_REGISTER);
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            RCX,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut after_stack_check_interrupt, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut compile_lazy);
        MacroAssembler::tail_call_builtin(masm, builtin::CompileLazy);
        Assembler::int3(masm as *mut Assembler); // Should not return.
        Assembler::bind(masm as *mut Assembler, &raw mut is_baseline);
        MacroAssembler::generate_tail_call_to_returned_code(masm, FunctionId::InstallBaselineCode, JumpMode::Jump);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
        Assembler::int3(masm as *mut Assembler); // Should not return.
    }
}

pub unsafe fn generate_interpreter_push_args(
    masm: *mut MacroAssembler,
    num_args: Register,
    start_address: Register,
    scratch: Register,
) {
    // Find the argument with lowest address.
    Assembler::movq::<Register, Register>(masm as *mut Assembler, scratch, num_args);
    Assembler::negq(masm as *mut Assembler, scratch);
    Assembler::leaq(masm as *mut Assembler, start_address, {
        rt::local!(
            v = Operand::construct_with_index(
                start_address,
                scratch,
                ScaleFactor::times_system_pointer_size,
                SYSTEM_POINTER_SIZE
            )
        );
        *v
    });
    // Push the arguments.
    MacroAssembler::push_array(masm, start_address, num_args, scratch, PushArrayOrder::Reverse);
}

impl Generate {
    pub unsafe fn InterpreterPushArgsThenCallImpl(
        masm: *mut MacroAssembler,
        receiver_mode: ConvertReceiverMode,
        mode: InterpreterPushArgsMode,
    ) {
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
            Assembler::decl::<Register>(masm as *mut Assembler, RAX);
        }
        Assembler::movl::<Register, Register>(masm as *mut Assembler, RCX, RAX);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            Assembler::decl::<Register>(masm as *mut Assembler, RCX); // Exclude receiver.
        }
        // Add a stack check before pushing arguments.
        MacroAssembler::stack_overflow_check(masm, RCX, &raw mut stack_overflow, LabelDistance::Far);
        // Pop return address to allow tail-call after pushing arguments.
        MacroAssembler::pop_return_address_to(masm, SCRATCH_REGISTER);
        // rbx and rdx will be modified.
        generate_interpreter_push_args(masm, RCX, RBX, RDX);
        // Push "undefined" as the receiver arg if we need to.
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            MacroAssembler::push_root(masm, RootIndex::UndefinedValue);
        }
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Pass the spread in the register rbx.
            // rbx already points to the penultime argument, the spread
            // is below that.
            Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
                rt::local!(v = Operand::construct(RBX, -SYSTEM_POINTER_SIZE));
                *v
            });
        }
        // Call the target.
        MacroAssembler::push_return_address_from(masm, SCRATCH_REGISTER); // Re-push return address.
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            MacroAssembler::tail_call_builtin(masm, builtin::CallWithSpread);
        } else {
            MacroAssembler::tail_call_builtin(masm, Builtins::Call(receiver_mode));
        }
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::tail_call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
    }

    pub unsafe fn InterpreterPushArgsThenConstructImpl(masm: *mut MacroAssembler, mode: InterpreterPushArgsMode) {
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
        MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Far);
        // Pop return address to allow tail-call after pushing arguments.
        MacroAssembler::pop_return_address_to(masm, SCRATCH_REGISTER);
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // The spread argument should not be pushed.
            Assembler::decl::<Register>(masm as *mut Assembler, RAX);
        }
        // rcx and r8 will be modified.
        let argc_without_receiver = R11;
        Assembler::leaq(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        generate_interpreter_push_args(masm, argc_without_receiver, RCX, R8);
        // Push slot for the receiver to be constructed.
        MacroAssembler::push_immediate(masm, Immediate::new(0));
        if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Pass the spread in the register rbx.
            Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
                rt::local!(v = Operand::construct(RCX, -SYSTEM_POINTER_SIZE));
                *v
            });
            // Push return address in preparation for the tail-call.
            MacroAssembler::push_return_address_from(masm, SCRATCH_REGISTER);
        } else {
            MacroAssembler::push_return_address_from(masm, SCRATCH_REGISTER);
        }
        if matches!(mode, InterpreterPushArgsMode::ArrayFunction) {
            // Tail call to the array construct stub (still in the caller
            // context at this point).
            // Jump to the constructor function (rax, rbx, rdx passed on).
            MacroAssembler::tail_call_builtin(masm, builtin::ArrayConstructorImpl);
        } else if matches!(mode, InterpreterPushArgsMode::WithFinalSpread) {
            // Call the constructor (rax, rdx, rdi passed on).
            MacroAssembler::tail_call_builtin(masm, builtin::ConstructWithSpread);
        } else {
            // Call the constructor (rax, rdx, rdi passed on).
            MacroAssembler::tail_call_builtin(masm, builtin::Construct);
        }
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::tail_call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
    }

    pub unsafe fn ConstructForwardAllArgsImpl(masm: *mut MacroAssembler, which_frame: ForwardWhichFrame) {
        // ----------- S t a t e -------------
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        // -----------------------------------
        let mut stack_overflow = Label::new();
        // Load the frame pointer into rcx.
        match which_frame {
            ForwardWhichFrame::CurrentFrame => {
                Assembler::movq::<Register, Register>(masm as *mut Assembler, RCX, RBP);
            }
            ForwardWhichFrame::ParentFrame => {
                Assembler::movq::<Register, Operand>(masm as *mut Assembler, RCX, {
                    rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CALLER_FP_OFFSET));
                    *v
                });
            }
        }
        // Load the argument count into rax.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RCX, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // Add a stack check before copying arguments.
        MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Far);
        // Pop return address to allow tail-call after forwarding arguments.
        MacroAssembler::pop_return_address_to(masm, SCRATCH_REGISTER);
        // Point rcx to the base of the argument list to forward, excluding the
        // receiver.
        Assembler::addq::<Register, Immediate>(
            masm as *mut Assembler,
            RCX,
            Immediate::new((CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP + 1) * SYSTEM_POINTER_SIZE),
        );
        // Copy the arguments on the stack. r8 is a scratch register.
        let argc_without_receiver = R11;
        Assembler::leaq(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        MacroAssembler::push_array(masm, RCX, argc_without_receiver, R8, PushArrayOrder::Normal);
        // Push slot for the receiver to be constructed.
        MacroAssembler::push_immediate(masm, Immediate::new(0));
        MacroAssembler::push_return_address_from(masm, SCRATCH_REGISTER);
        // Call the constructor (rax, rdx, rdi passed on).
        MacroAssembler::tail_call_builtin(masm, builtin::Construct);
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::tail_call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
    }
}

pub unsafe fn new_implicit_receiver(masm: *mut MacroAssembler) {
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
    MacroAssembler::smi_tag(masm, RAX);
    MacroAssembler::push_register(masm, RAX); // Number of arguments
    MacroAssembler::push_register(masm, RDX); // new_target
    MacroAssembler::push_register(masm, RDI); // Target
    MacroAssembler::call_builtin(masm, builtin::FastNewObject);
    // Save result.
    Assembler::movq::<Register, Register>(masm as *mut Assembler, implicit_receiver, RAX);
    // Restore live registers.
    MacroAssembler::pop(masm, RDI);
    MacroAssembler::pop(masm, RDX);
    MacroAssembler::pop(masm, RAX);
    MacroAssembler::smi_untag_unsigned(masm, RAX);
    // Patch implicit receiver (in arguments)
    // first argument
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        implicit_receiver,
    );
    // Patch second implicit (in construct frame)
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::IMPLICIT_RECEIVER_OFFSET));
            *v
        },
        implicit_receiver,
    );
    // Restore context.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSI, {
        rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::CONTEXT_OFFSET));
        *v
    });
}

impl Generate {
    pub unsafe fn InterpreterPushArgsThenFastConstructFunction(masm: *mut MacroAssembler) {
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
        MacroAssembler::load_map(masm, SCRATCH_REGISTER, RDI);
        Assembler::testb_operand(
            masm as *mut Assembler,
            field_operand(SCRATCH_REGISTER, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitFieldBool5U8::MASK_BOOL as i32),
        );
        Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut non_constructor, LabelDistance::Far);
        // Add a stack check before pushing arguments.
        let mut stack_overflow = Label::new();
        MacroAssembler::stack_overflow_check(masm, RAX, &raw mut stack_overflow, LabelDistance::Far);
        // Enter a construct frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        MacroAssembler::enter_frame(masm, StackFrame::FAST_CONSTRUCT);
        MacroAssembler::push_register(masm, RSI);
        // Implicit receiver stored in the construct frame.
        MacroAssembler::push_root(masm, RootIndex::TdzHoleValue);
        // Push arguments + implicit receiver.
        let argc_without_receiver = R11;
        Assembler::leaq(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v = Operand::construct(RAX, -kJSArgcReceiverSlots));
            *v
        });
        generate_interpreter_push_args(masm, argc_without_receiver, RCX, R12);
        // Implicit receiver as part of the arguments (patched later if needed).
        MacroAssembler::push_root(masm, RootIndex::TdzHoleValue);
        // Check if it is a builtin call.
        let mut builtin_call = Label::new();
        let shared_function_info = TaggedRegister::new(SCRATCH_REGISTER);
        MacroAssembler::load_tagged_field_tagged_register(
            masm,
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new(BitFieldBool23::MASK_BOOL as i32),
        );
        Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut builtin_call, LabelDistance::Far);
        // Check if we need to create an implicit receiver.
        let mut not_create_implicit_receiver = Label::new();
        Assembler::movl::<Register, Operand>(
            masm as *mut Assembler,
            SCRATCH_REGISTER,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
        );
        MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_FUNCTION_KIND }, { DECODE_FIELD_MASK_FUNCTION_KIND }>(
            masm,
            SCRATCH_REGISTER,
        );
        MacroAssembler::jump_if_is_in_range(
            masm,
            SCRATCH_REGISTER,
            FunctionKind::DefaultDerivedConstructor as u32,
            FunctionKind::DerivedConstructor as u32,
            &raw mut not_create_implicit_receiver,
            LabelDistance::Near,
        );
        new_implicit_receiver(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut not_create_implicit_receiver);
        // Call the function.
        MacroAssembler::invoke_function(masm, RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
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
        Assembler::bind(masm as *mut Assembler, &raw mut deopt_entry);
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
        MacroAssembler::jump_if_not_root(
            masm,
            RAX,
            RootIndex::UndefinedValue,
            &raw mut check_result,
            LabelDistance::Near,
        );
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        Assembler::bind(masm as *mut Assembler, &raw mut use_receiver);
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, FastConstructFrameConstants::IMPLICIT_RECEIVER_OFFSET));
            *v
        });
        MacroAssembler::jump_if_root(masm, RAX, RootIndex::TdzHoleValue, &raw mut do_throw, LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut leave_and_return);
        MacroAssembler::leave_frame(masm, StackFrame::FAST_CONSTRUCT);
        Assembler::ret(masm as *mut Assembler, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        Assembler::bind(masm as *mut Assembler, &raw mut check_result);
        MacroAssembler::jump_if_smi(masm, RAX, &raw mut use_receiver, LabelDistance::Near);
        // Check if the type of the result is not an object in the ECMA sense.
        MacroAssembler::jump_if_js_any_is_not_primitive(
            masm,
            RAX,
            RCX,
            &raw mut leave_and_return,
            LabelDistance::Near,
            Condition::UnsignedGreaterThanEqual,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut use_receiver, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut do_throw);
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSI, {
            rt::local!(v = Operand::construct(RBP, ConstructFrameConstants::CONTEXT_OFFSET));
            *v
        });
        MacroAssembler::call_runtime(masm, FunctionId::ThrowConstructorReturnedNonObject);
        // We don't return here.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut builtin_call);
        // TODO(victorgomes): Check the possibility to turn this into a tailcall.
        MacroAssembler::invoke_function(masm, RDI, RDX, RAX, InvokeType::Call, ArgumentAdaptionMode::Adapt);
        MacroAssembler::leave_frame(masm, StackFrame::FAST_CONSTRUCT);
        Assembler::ret(masm as *mut Assembler, 0);
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        Assembler::bind(masm as *mut Assembler, &raw mut non_constructor);
        MacroAssembler::tail_call_builtin(masm, builtin::ConstructedNonConstructable);
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::tail_call_runtime(masm, FunctionId::ThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        generate_call_to_adapt_shadow_stack_for_deopt(masm, false);
        // Store offset of return address for deoptimizer.
        Heap::set_construct_stub_invoke_deopt_pc_offset_i32(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut deopt_entry, LabelDistance::Far);
    }
}

pub unsafe fn generate_interpreter_enter_bytecode(masm: *mut MacroAssembler) {
    MacroAssembler::assert_in_sandboxed_execution_mode(masm);
    // Set the return address to the correct point in the interpreter entry
    // trampoline.
    let mut builtin_trampoline = Label::new();
    let mut trampoline_loaded = Label::new();
    let interpreter_entry_return_pc_offset = Heap::interpreter_entry_return_pc_offset(Isolate::heap(
        MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase),
    ));
    // If the SFI function_data is an InterpreterData, the function will have a
    // custom copy of the interpreter entry trampoline for profiling. If so,
    // get the custom trampoline, otherwise grab the entry address of the global
    // trampoline.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
        *v
    });
    let shared_function_info = RBX;
    MacroAssembler::load_tagged_field(
        masm,
        shared_function_info,
        field_operand(RBX, offset_of!(JSFunction, shared_function_info) as i32),
    );
    let mut is_interpreter_data = Label::new();
    MacroAssembler::load_trusted_unknown_pointer_field(
        masm,
        RBX,
        field_operand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
        SCRATCH_REGISTER,
        &initializer_list::<TupleLabel> {
            __begin: &[TupleLabel::with_u(
                instance_types::INTERPRETER_DATA_TYPE,
                &raw mut is_interpreter_data,
                LabelDistance::Near,
            )] as *const [TupleLabel; 1] as *const TupleLabel,
            __size: 1,
        },
        std::ptr::null_mut::<Label>(),
    );
    Assembler::jmp(masm as *mut Assembler, &raw mut builtin_trampoline, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut is_interpreter_data);
    MacroAssembler::load_interpreter_data_interpreter_trampoline(masm, RBX, RBX);
    MacroAssembler::load_code_instruction_start(masm, RBX, RBX, JS_ENTRYPOINT_TAG);
    Assembler::jmp(masm as *mut Assembler, &raw mut trampoline_loaded, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut builtin_trampoline);
    // TODO(jgruber): Replace this by a lookup in the builtin entry table.
    Assembler::movq::<Register, Operand>(
        masm as *mut Assembler,
        RBX,
        MacroAssembler::external_reference_as_operand_external_reference(
            masm,
            ExternalReference::address_of_interpreter_entry_trampoline_instruction_start(MacroAssemblerBase::isolate(
                masm as *const MacroAssemblerBase,
            )),
            SCRATCH_REGISTER,
        ),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut trampoline_loaded);
    Assembler::addq::<Register, Immediate>(
        masm as *mut Assembler,
        RBX,
        Immediate::new(interpreter_entry_return_pc_offset.value()),
    );
    Assembler::movq::<Register, Register>(masm as *mut Assembler, SCRATCH_REGISTER, RBX);
    // Initialize dispatch table register.
    MacroAssembler::move_external_reference(
        masm,
        INTERPRETER_DISPATCH_TABLE_REGISTER,
        ExternalReference::interpreter_dispatch_table_address(MacroAssemblerBase::isolate(
            masm as *const MacroAssemblerBase,
        )),
    );
    // Get the bytecode array pointer from the frame.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
        *v
    });
    if FlagValues::DEBUG_CODE.to_bool() {
        // Check function data field is actually a BytecodeArray object.
        MacroAssembler::is_object_type(
            masm,
            INTERPRETER_BYTECODE_ARRAY_REGISTER,
            instance_types::BYTECODE_ARRAY_TYPE,
            SCRATCH_REGISTER,
        );
    }
    // Get the target bytecode offset from the frame.
    MacroAssembler::smi_untag_unsigned_with_src(masm, INTERPRETER_BYTECODE_OFFSET_REGISTER, {
        rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
        *v
    });
    if FlagValues::DEBUG_CODE.to_bool() {
        let mut okay = Label::new();
        Assembler::cmpq::<Register, Immediate>(
            masm as *mut Assembler,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG),
        );
        Assembler::j(masm as *mut Assembler, Condition::greater_equal, &raw mut okay, LabelDistance::Near);
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut okay);
    }
    // Dispatch to the target bytecode.
    Assembler::movzxbq(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct_with_index(
                INTERPRETER_BYTECODE_ARRAY_REGISTER,
                INTERPRETER_BYTECODE_OFFSET_REGISTER,
                ScaleFactor::times_1,
                0
            )
        );
        *v
    });
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, JAVA_SCRIPT_CALL_CODE_START_REGISTER, {
        rt::local!(
            v = Operand::construct_with_index(
                INTERPRETER_DISPATCH_TABLE_REGISTER,
                SCRATCH_REGISTER,
                ScaleFactor::times_system_pointer_size,
                0
            )
        );
        *v
    });
    // Jump to the interpreter entry, and call JAVA_SCRIPT_CALL_CODE_START_REGISTER.
    Assembler::jmp_register(masm as *mut Assembler, RBX, /* notrack= */ true);
}

impl Generate {
    pub unsafe fn InterpreterEnterAtNextBytecode(masm: *mut MacroAssembler) {
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        Heap::set_deopt_pc_offset_after_adapt_shadow_stack_i32(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        MacroAssembler::smi_untag_unsigned_with_src(masm, INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        let mut enter_bytecode = Label::new();
        let mut function_entry_bytecode = Label::new();
        Assembler::cmpq::<Register, Immediate>(
            masm as *mut Assembler,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG + FUNCTION_ENTRY_BYTECODE_OFFSET),
        );
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut function_entry_bytecode, LabelDistance::Far);
        // Load the current bytecode.
        Assembler::movzxbq(masm as *mut Assembler, RBX, {
            rt::local!(
                v = Operand::construct_with_index(
                    INTERPRETER_BYTECODE_ARRAY_REGISTER,
                    INTERPRETER_BYTECODE_OFFSET_REGISTER,
                    ScaleFactor::times_1,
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
            &raw mut if_return,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut enter_bytecode);
        // Convert new bytecode offset to a Smi and save in the stackframe.
        MacroAssembler::smi_tag(masm, INTERPRETER_BYTECODE_OFFSET_REGISTER);
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
                *v
            },
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
        );
        generate_interpreter_enter_bytecode(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut function_entry_bytecode);
        // If the code deoptimizes during the implicit function entry stack interrupt
        // check, it will have a bailout ID of FUNCTION_ENTRY_BYTECODE_OFFSET, which is
        // not a valid bytecode offset. Detect this case and advance to the first
        // actual bytecode.
        MacroAssembler::move_(
            masm,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as isize,
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut enter_bytecode, LabelDistance::Far);
        // We should never take the if_return path.
        Assembler::bind(masm as *mut Assembler, &raw mut if_return);
        MacroAssembler::abort(masm, AbortReason::InvalidBytecodeAdvance);
    }

    pub unsafe fn InterpreterEnterAtBytecode(masm: *mut MacroAssembler) {
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        Heap::set_deopt_pc_offset_after_adapt_shadow_stack_i32(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        generate_interpreter_enter_bytecode(masm);
    }

    pub unsafe fn BaselineOutOfLinePrologue(masm: *mut MacroAssembler) {
        let feedback_cell = R8;
        let feedback_vector = R9;
        let return_address = R11;
        let descriptor = Builtins::CallInterfaceDescriptorFor(builtin::BaselineOutOfLinePrologue);
        let closure =
            descriptor.get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::Closure as i32);
        // Load the feedback cell and vector from the closure.
        MacroAssembler::load_tagged_field(
            masm,
            feedback_cell,
            field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32),
        );
        MacroAssembler::load_tagged_field(
            masm,
            feedback_vector,
            field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32),
        );
        reset_feedback_vector_osr_urgency(masm, feedback_vector, SCRATCH_REGISTER);
        // Increment invocation count for the function.
        Assembler::incl::<Operand>(
            masm as *mut Assembler,
            field_operand(feedback_vector, offset_of!(FeedbackVector, invocation_count) as i32),
        );
        // Save the return address, so that we can push it to the end of the newly
        // set-up frame once we're done setting it up.
        MacroAssembler::pop_return_address_to(masm, return_address);
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        MacroAssembler::enter_frame(masm, StackFrame::BASELINE);
        // Callee's
        // context.
        MacroAssembler::push_register(
            masm,
            descriptor
                .get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::CalleeContext as i32),
        );
        let callee_js_function =
            descriptor.get_register_parameter(BaselineOutOfLinePrologueDescriptorParameterIndices::Closure as i32);
        reset_js_function_age(masm, callee_js_function);
        MacroAssembler::push_register(masm, callee_js_function); // Callee's JS function.
        MacroAssembler::push_register(
            masm,
            descriptor.get_register_parameter(
                BaselineOutOfLinePrologueDescriptorParameterIndices::JavaScriptCallArgCount as i32,
            ),
        ); // Actual argument count.
        // We'll use the bytecode for both code age/OSR resetting, and pushing
        // onto the frame, so load it into a register.
        let bytecode_array = descriptor.get_register_parameter(
            BaselineOutOfLinePrologueDescriptorParameterIndices::InterpreterBytecodeArray as i32,
        );
        MacroAssembler::push_register(masm, bytecode_array);
        MacroAssembler::push_register(masm, feedback_cell);
        MacroAssembler::push_register(masm, feedback_vector);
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
        MacroAssembler::move_register(masm, SCRATCH_REGISTER, RSP);
        Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, SCRATCH_REGISTER, frame_size);
        Assembler::cmpq::<Register, Operand>(
            masm as *mut Assembler,
            SCRATCH_REGISTER,
            MacroAssembler::stack_limit_as_operand(masm, StackLimitKind::InterruptStackLimit),
        );
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut call_stack_guard, LabelDistance::Far);
        // Push the return address back onto the stack for return.
        MacroAssembler::push_return_address_from(masm, return_address);
        // Return to caller pushed pc, without any frame teardown.
        MacroAssembler::load_root(masm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        MacroAssembler::ret(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut call_stack_guard);
        {
            // Push the baseline code return address now, as if it had been pushed by
            // the call to this builtin.
            MacroAssembler::push_return_address_from(masm, return_address);
            let _inner_frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            // Save incoming new target or generator
            MacroAssembler::push_register(masm, new_target);
            MacroAssembler::push_dispatch_handle(masm, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            MacroAssembler::smi_tag(masm, frame_size);
            MacroAssembler::push_register(masm, frame_size);
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::StackGuardWithGap, 1);
            MacroAssembler::pop_dispatch_handle(masm, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, RCX);
            MacroAssembler::pop(masm, new_target);
        }
        // Return to caller pushed pc, without any frame teardown.
        MacroAssembler::load_root(masm, INTERPRETER_ACCUMULATOR_REGISTER, RootIndex::UndefinedValue);
        MacroAssembler::ret(masm);
    }

    pub unsafe fn BaselineOutOfLinePrologueDeopt(masm: *mut MacroAssembler) {
        // We're here because we got deopted during BaselineOutOfLinePrologue's stack
        // check. Undo all its frame creation and call into the interpreter instead.

        // Drop feedback vector.
        MacroAssembler::pop(masm, SCRATCH_REGISTER);
        // Drop bytecode offset (was the feedback vector but got replaced during
        // deopt).
        MacroAssembler::pop(masm, SCRATCH_REGISTER);
        // Drop bytecode array
        MacroAssembler::pop(masm, SCRATCH_REGISTER);
        // argc.
        MacroAssembler::pop(masm, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER);
        // Closure.
        MacroAssembler::pop(masm, JAVA_SCRIPT_CALL_TARGET_REGISTER);
        // Context.
        MacroAssembler::pop(masm, CONTEXT_REGISTER);
        // Drop frame pointer
        MacroAssembler::leave_frame(masm, StackFrame::BASELINE);
        // Enter the interpreter.
        MacroAssembler::tail_call_builtin(masm, builtin::InterpreterEntryTrampoline);
    }
}

pub unsafe fn generate_continue_to_builtin_helper(
    masm: *mut MacroAssembler,
    javascript_builtin: bool,
    with_result: bool,
) {
    generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
    Heap::set_deopt_pc_offset_after_adapt_shadow_stack_i32(
        Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        AssemblerBase::pc_offset(masm as *const AssemblerBase),
    );
    let config = RegisterConfiguration::default();
    let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(config);
    if with_result {
        if javascript_builtin {
            // SCRATCH_REGISTER is not included in the allocateable registers.
            Assembler::movq::<Register, Register>(masm as *mut Assembler, SCRATCH_REGISTER, RAX);
        } else {
            // Overwrite the hole inserted by the deoptimizer with the return value
            // from the LAZY deopt point.
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(
                        v = Operand::construct(
                            RSP,
                            RegisterConfiguration::num_allocatable_general_registers(config)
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
        let code = RegisterConfiguration::get_allocatable_general_code(config, i);
        Assembler::popq(masm as *mut Assembler, RegisterBase::<Register>::from_code(code as i8));
        if javascript_builtin && code == JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER.base.code() as i32 {
            MacroAssembler::smi_untag_unsigned(masm, RegisterBase::<Register>::from_code(code as i8));
        }
        i -= 1;
    }
    if with_result && javascript_builtin {
        // Overwrite the hole inserted by the deoptimizer with the return value from
        // the LAZY deopt point. rax contains the arguments count, the return value
        // from LAZY is always the last argument.
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(
                    v = Operand::construct_with_index(
                        RSP,
                        RAX,
                        ScaleFactor::times_system_pointer_size,
                        BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE
                            - kJSArgcReceiverSlots * SYSTEM_POINTER_SIZE
                    )
                );
                *v
            },
            SCRATCH_REGISTER,
        );
    }
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBP, {
        rt::local!(v = Operand::construct(RSP, BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE_FROM_FP));
        *v
    });
    let offset_to_pc = BuiltinContinuationFrameConstants::FIXED_FRAME_SIZE_FROM_FP - SYSTEM_POINTER_SIZE;
    Assembler::popq_operand(masm as *mut Assembler, {
        rt::local!(v = Operand::construct(RSP, offset_to_pc));
        *v
    });
    MacroAssembler::drop(masm, offset_to_pc / SYSTEM_POINTER_SIZE);
    // Replace the builtin index Smi on the stack with the instruction start
    // address of the builtin from the builtins table, and then jump to this
    // address
    Assembler::popq(masm as *mut Assembler, SCRATCH_REGISTER);
    Assembler::movq::<Register, Operand>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        MacroAssembler::entry_from_builtin_index_as_operand(masm, SCRATCH_REGISTER),
    );
    Assembler::jmp_register(masm as *mut Assembler, SCRATCH_REGISTER, false);
}

impl Generate {
    pub unsafe fn ContinueToCodeStubBuiltin(masm: *mut MacroAssembler) {
        generate_continue_to_builtin_helper(masm, false, false);
    }

    pub unsafe fn ContinueToCodeStubBuiltinWithResult(masm: *mut MacroAssembler) {
        generate_continue_to_builtin_helper(masm, false, true);
    }

    pub unsafe fn ContinueToJavaScriptBuiltin(masm: *mut MacroAssembler) {
        generate_continue_to_builtin_helper(masm, true, false);
    }

    pub unsafe fn ContinueToJavaScriptBuiltinWithResult(masm: *mut MacroAssembler) {
        generate_continue_to_builtin_helper(masm, true, true);
    }

    pub unsafe fn NotifyDeoptimized(masm: *mut MacroAssembler) {
        // Enter an internal frame.
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            MacroAssembler::call_runtime(masm, FunctionId::NotifyDeoptimized);
            // Tear down internal frame.
        }
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RSP, PC_ON_STACK_SIZE));
            *v
        });
        Assembler::ret(masm as *mut Assembler, add_argument_padding_slots(1).wrapping_mul(SYSTEM_POINTER_SIZE)); // Remove rax and padding.
    }
}

pub unsafe fn generate_call(
    masm: *mut MacroAssembler,
    argc: Register,
    target: Register,
    mode: ConvertReceiverMode,
    mut error_string_root: optional<RootIndex>,
) {
    let mut map = RCX;
    let instance_type = RDX;
    let mut non_callable = Label::new();
    let mut class_constructor = Label::new();
    MacroAssembler::jump_if_smi(masm, target, &raw mut non_callable, LabelDistance::Far);
    MacroAssembler::load_map(masm, map, target);
    MacroAssembler::cmp_instance_type_range(
        masm,
        map,
        instance_type,
        instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
        instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
    );
    MacroAssembler::tail_call_builtin_with_cc(masm, Builtins::CallFunction(mode), Condition::below_equal);
    Assembler::cmpw_register(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32),
    );
    MacroAssembler::tail_call_builtin_with_cc(masm, builtin::CallBoundFunction, Condition::equal);
    // Check if target has a [[Call]] internal method.
    let flags = RCX;
    Assembler::movzxbl::<Operand>(masm as *mut Assembler, flags, field_operand(map, offset_of!(Map, bit_field) as i32));
    map = NO_REG;
    Assembler::testl::<Register, Immediate>(
        masm as *mut Assembler,
        flags,
        Immediate::new(BitFieldBool0U8::MASK_BOOL as i32),
    );
    Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut non_callable, LabelDistance::Near);
    // Check if target is a proxy and call CallProxy external builtin
    Assembler::cmpw_register(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_PROXY_TYPE as i32),
    );
    MacroAssembler::tail_call_builtin_with_cc(masm, builtin::CallProxy, Condition::equal);
    // Check if target is a wrapped function and call CallWrappedFunction external
    // builtin
    Assembler::cmpw_register(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_WRAPPED_FUNCTION_TYPE as i32),
    );
    MacroAssembler::tail_call_builtin_with_cc(masm, builtin::CallWrappedFunction, Condition::equal);
    // ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList)
    // Check that the function is not a "classConstructor".
    Assembler::cmpw_register(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32),
    );
    Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut class_constructor, LabelDistance::Far);
    // 2. Call to something else, which might have a [[Call]] internal method (if
    // not we raise an exception).
    // Overwrite the original receiver with the (original) target.
    let args = StackArgumentsAccessor::new(RAX);
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        StackArgumentsAccessor::get_receiver_operand(&raw const args),
        target,
    );
    // Let the "call_as_function_delegate" take care of the rest.
    MacroAssembler::load_native_context_slot(masm, target, ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX as i32);
    MacroAssembler::tail_call_builtin(masm, Builtins::CallFunction(ConvertReceiverMode::NotNullOrUndefined));
    // 3. Call to something that is not callable.
    Assembler::bind(masm as *mut Assembler, &raw mut non_callable);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        if !error_string_root.base.base.base.base.base.has_value() {
            // Use the simpler error for Call
            MacroAssembler::push_register(masm, target);
            MacroAssembler::call_runtime(masm, FunctionId::ThrowCalledNonCallable);
        } else {
            // Use the more specific error for Function.prototype.call/apply
            MacroAssembler::load_root(masm, RDX, *optional::<RootIndex>::value_mut(&raw mut error_string_root));
            MacroAssembler::push_register(masm, target);
            MacroAssembler::push_register(masm, RDX);
            MacroAssembler::call_runtime(masm, FunctionId::ThrowTargetNonFunction);
            MacroAssembler::trap(masm);
        }
    }
    // 4. The function is a "classConstructor", need to raise an exception.
    Assembler::bind(masm as *mut Assembler, &raw mut class_constructor);
    {
        let _frame = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        MacroAssembler::push_register(masm, target);
        MacroAssembler::call_runtime(masm, FunctionId::ThrowConstructorNonCallableError);
        MacroAssembler::trap(masm);
    }
}

impl Generate {
    pub unsafe fn FunctionPrototypeApply(masm: *mut MacroAssembler) {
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
        MacroAssembler::load_root(masm, RDX, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBX, RDX);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDI,
            StackArgumentsAccessor::index(&raw const args, 0),
        );
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(0)));
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut no_this_arg, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDX,
            StackArgumentsAccessor::index(&raw const args, 1),
        );
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(1)));
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut no_arg_array, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RBX,
            StackArgumentsAccessor::index(&raw const args, 2),
        );
        Assembler::bind(masm as *mut Assembler, &raw mut no_arg_array);
        Assembler::bind(masm as *mut Assembler, &raw mut no_this_arg);
        MacroAssembler::drop_arguments_and_push_new_receiver(masm, RAX, RDX, RCX);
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
        MacroAssembler::jump_if_root(masm, RBX, RootIndex::NullValue, &raw mut no_arguments, LabelDistance::Near);
        MacroAssembler::jump_if_root(masm, RBX, RootIndex::UndefinedValue, &raw mut no_arguments, LabelDistance::Near);
        // 4a. Apply the receiver to the given argArray.
        MacroAssembler::tail_call_builtin(masm, builtin::CallWithArrayLike);
        // 4b. The argArray is either null or undefined, so we tail call without any
        // arguments to the receiver. Since we did not create a frame for
        // Function.prototype.apply() yet, we use a normal Call builtin here.
        Assembler::bind(masm as *mut Assembler, &raw mut no_arguments);
        MacroAssembler::move_(masm, RAX, js_parameter_count(0) as isize);
        let target = RDI;
        generate_call(
            masm,
            RAX,
            target,
            ConvertReceiverMode::Any,
            optional::<RootIndex>::from_v(RootIndex::Function_prototype_apply_string),
        );
    }

    pub unsafe fn FunctionPrototypeCall(masm: *mut MacroAssembler) {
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
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDI,
            StackArgumentsAccessor::get_receiver_operand(&raw const args),
        );
        // 2. Save the return address and drop the callable.
        MacroAssembler::pop_return_address_to(masm, RBX);
        MacroAssembler::pop(masm, SCRATCH_REGISTER);
        // 3. Make sure we have at least one argument.
        let mut done = Label::new();
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(0)));
        Assembler::j(masm as *mut Assembler, Condition::greater, &raw mut done, LabelDistance::Near);
        MacroAssembler::push_root(masm, RootIndex::UndefinedValue);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // 4. Push back the return address one slot down on the stack (overwriting the
        // original callable), making the original first argument the new receiver.
        MacroAssembler::push_return_address_from(masm, RBX);
        Assembler::decq(masm as *mut Assembler, RAX); // One fewer argument (first argument is new receiver).
        // 5. Call the callable.
        // Since we did not create a frame for Function.prototype.call() yet,
        // we use a normal Call builtin here.

        let target = RDI;
        generate_call(
            masm,
            RAX,
            target,
            ConvertReceiverMode::Any,
            optional::<RootIndex>::from_v(RootIndex::Function_prototype_call_string),
        );
    }

    pub unsafe fn ReflectApply(masm: *mut MacroAssembler) {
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
        MacroAssembler::load_root(masm, RDI, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RDX, RDI);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBX, RDI);
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(1)));
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDI,
            StackArgumentsAccessor::index(&raw const args, 1),
        ); // target
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDX,
            StackArgumentsAccessor::index(&raw const args, 2),
        ); // thisArgument
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(3)));
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RBX,
            StackArgumentsAccessor::index(&raw const args, 3),
        ); // argumentsList
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MacroAssembler::drop_arguments_and_push_new_receiver(masm, RAX, RDX, RCX);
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
        MacroAssembler::tail_call_builtin(masm, builtin::CallWithArrayLike);
    }

    pub unsafe fn ReflectConstruct(masm: *mut MacroAssembler) {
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
        MacroAssembler::load_root(masm, RDI, RootIndex::UndefinedValue);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RDX, RDI);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBX, RDI);
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(1)));
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDI,
            StackArgumentsAccessor::index(&raw const args, 1),
        ); // target
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RDX, RDI); // new.target defaults to target
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RBX,
            StackArgumentsAccessor::index(&raw const args, 2),
        ); // argumentsList
        Assembler::cmpq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(js_parameter_count(3)));
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDX,
            StackArgumentsAccessor::index(&raw const args, 3),
        ); // new.target
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MacroAssembler::drop_arguments_and_push_new_receiver_operand(
            masm,
            RAX,
            MacroAssembler::root_as_operand(masm, RootIndex::UndefinedValue),
            RCX,
        );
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
        MacroAssembler::tail_call_builtin(masm, builtin::ConstructWithArrayLike);
    }
}

/// Allocate new stack space for |count| arguments and shift all existing
/// arguments already on the stack. |pointer_to_new_space_out| points to the
/// first free slot on the stack to copy additional arguments to and
/// |argc_in_out| is updated to include |count|.
pub unsafe fn generate_allocate_space_and_shift_existing_arguments(
    masm: *mut MacroAssembler,
    count: Register,
    argc_in_out: Register,
    pointer_to_new_space_out: Register,
    scratch1: Register,
    scratch2: Register,
) {
    // Use pointer_to_new_space_out as scratch until we set it to the correct
    // value at the end.
    let old_rsp = pointer_to_new_space_out;
    let new_space = SCRATCH_REGISTER;
    Assembler::movq::<Register, Register>(masm as *mut Assembler, old_rsp, RSP);
    Assembler::leaq(masm as *mut Assembler, new_space, {
        rt::local!(v = Operand::construct_with_scale(count, ScaleFactor::times_system_pointer_size, 0));
        *v
    });
    MacroAssembler::allocate_stack_space(masm, new_space);
    let copy_count = argc_in_out;
    let current = scratch2;
    let value = SCRATCH_REGISTER;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    MacroAssembler::move_(masm, current, 0);
    Assembler::jmp(masm as *mut Assembler, &raw mut entry, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, value, {
        rt::local!(v = Operand::construct_with_index(old_rsp, current, ScaleFactor::times_system_pointer_size, 0));
        *v
    });
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct_with_index(RSP, current, ScaleFactor::times_system_pointer_size, 0));
            *v
        },
        value,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, current);
    Assembler::bind(masm as *mut Assembler, &raw mut entry);
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, current, copy_count);
    Assembler::j(masm as *mut Assembler, Condition::less_equal, &raw mut loop_, LabelDistance::Near);
    // Point to the next free slot above the shifted arguments (copy_count + 1
    // slot for the return address).
    Assembler::leaq(masm as *mut Assembler, pointer_to_new_space_out, {
        rt::local!(
            v = Operand::construct_with_index(
                RSP,
                copy_count,
                ScaleFactor::times_system_pointer_size,
                SYSTEM_POINTER_SIZE
            )
        );
        *v
    });
    // We use addl instead of addq here because we can omit REX.W, saving 1 byte.
    // We are especially constrained here because we are close to reaching the
    // limit for a near jump to the stackoverflow label, so every byte counts.
    Assembler::addl::<Register, Register>(masm as *mut Assembler, argc_in_out, count); // Update total number of arguments.
}

impl Generate {
    /// static
    /// TODO(v8:11615): Observe Code::MAX_ARGUMENTS in CallOrConstructVarargs
    pub unsafe fn CallOrConstructVarargs(masm: *mut MacroAssembler, target_builtin: Builtin) {
        // ----------- S t a t e -------------
        //  -- rdi    : target
        //  -- rax    : number of parameters on the stack
        //  -- rbx    : arguments list (a FixedArray)
        //  -- rcx    : len (number of elements to push from args)
        //  -- rdx    : new.target (for [[Construct]])
        //  -- rsp[0] : return address
        // -----------------------------------

        if FlagValues::DEBUG_CODE.to_bool() {
            // Allow rbx to be a FixedArray, or a FixedDoubleArray if rcx == 0.
            let mut ok = Label::new();
            let mut fail = Label::new();
            let map = R9;
            MacroAssembler::load_map(masm, map, RBX);
            MacroAssembler::cmp_instance_type(masm, map, instance_types::FIXED_ARRAY_TYPE);
            Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut ok, LabelDistance::Far);
            MacroAssembler::cmp_instance_type(masm, map, instance_types::FIXED_DOUBLE_ARRAY_TYPE);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut fail, LabelDistance::Far);
            MacroAssembler::cmp(masm, RCX, 0);
            Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut ok, LabelDistance::Far);
            // Fall through.
            Assembler::bind(masm as *mut Assembler, &raw mut fail);
            MacroAssembler::abort(masm, AbortReason::OperandIsNotAFixedArray);
            Assembler::bind(masm as *mut Assembler, &raw mut ok);
        }
        let mut stack_overflow = Label::new();
        MacroAssembler::stack_overflow_check(masm, RCX, &raw mut stack_overflow, LabelDistance::Near);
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
        MacroAssembler::move_(masm, current, 0);
        let mut done = Label::new();
        let mut push = Label::new();
        let mut loop_ = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::cmpl::<Register, Register>(masm as *mut Assembler, current, num);
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Near);
        // Turn the hole into undefined as we go.
        MacroAssembler::load_tagged_field(
            masm,
            value,
            field_operand_register(
                src,
                current,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
        MacroAssembler::compare_root_register(masm, value, RootIndex::TheHoleValue, ComparisonMode::Default);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut push, LabelDistance::Near);
        MacroAssembler::load_root(masm, value, RootIndex::UndefinedValue);
        Assembler::bind(masm as *mut Assembler, &raw mut push);
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(dest, current, ScaleFactor::times_system_pointer_size, 0));
                *v
            },
            value,
        );
        Assembler::incl::<Register>(masm as *mut Assembler, current);
        Assembler::jmp(masm as *mut Assembler, &raw mut loop_, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Tail-call to the actual Call or Construct builtin.
        MacroAssembler::tail_call_builtin(masm, target_builtin);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        // Rewrite the stack frame to capture target, arguments list and length
        // Pop return address
        MacroAssembler::pop(masm, SCRATCH_REGISTER);
        // - receiver already on the stack.
        const { assert!(SuperSpreadArgs::RECEIVER_OFFSET_FROM_END == 4) };
        // - target
        const { assert!(SuperSpreadArgs::TARGET_OFFSET_FROM_END == 3) };
        MacroAssembler::push_register(masm, RDI);
        // - arguments list
        const { assert!(SuperSpreadArgs::ARGLIST_OFFSET_FROM_END == 2) };
        MacroAssembler::push_register(masm, RBX);
        // - len of arguments list
        const { assert!(SuperSpreadArgs::ARGLIST_LENGTH_OFFSET_FROM_END == 1) };
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::push_register(masm, RCX);
        // - return address
        MacroAssembler::push_register(masm, SCRATCH_REGISTER);
        // - adjust arg count
        Assembler::addq::<Register, Immediate>(
            masm as *mut Assembler,
            RAX,
            Immediate::new(SuperSpreadArgs::NUM_EXTRA_ARGS - 1),
        );
        MacroAssembler::tail_call_runtime(masm, FunctionId::VarargStackOverflow);
    }

    pub unsafe fn CallOrConstructForwardVarargs(
        masm: *mut MacroAssembler,
        mode: CallOrConstructMode,
        target_builtin: Builtin,
    ) {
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
            MacroAssembler::jump_if_smi(masm, RDX, &raw mut new_target_not_constructor, LabelDistance::Near);
            MacroAssembler::load_map(masm, RBX, RDX);
            Assembler::testb_operand(
                masm as *mut Assembler,
                field_operand(RBX, offset_of!(Map, bit_field) as i32),
                Immediate::new(BitFieldBool5U8::MASK_BOOL as i32),
            );
            Assembler::j(
                masm as *mut Assembler,
                Condition::not_zero,
                &raw mut new_target_constructor,
                LabelDistance::Near,
            );
            Assembler::bind(masm as *mut Assembler, &raw mut new_target_not_constructor);
            {
                let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
                MacroAssembler::enter_frame(masm, StackFrame::INTERNAL);
                MacroAssembler::push_register(masm, RDX);
                MacroAssembler::call_runtime(masm, FunctionId::ThrowNotConstructor);
            }
            Assembler::bind(masm as *mut Assembler, &raw mut new_target_constructor);
        }
        let mut stack_done = Label::new();
        let mut stack_overflow = Label::new();
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        Assembler::decq(masm as *mut Assembler, R8); // Exclude receiver.
        Assembler::subl::<Register, Register>(masm as *mut Assembler, R8, RCX);
        Assembler::j(masm as *mut Assembler, Condition::less_equal, &raw mut stack_done, LabelDistance::Far);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments already in the stack
        //  -- rbp : point to the caller stack frame
        //  -- rcx : start index (to support rest parameters)
        //  -- rdx : the new target (for [[Construct]] calls)
        //  -- rdi : the target to call (can be any Object)
        //  -- r8  : number of arguments to copy, i.e. arguments count - start index
        // -----------------------------------

        // Check for stack overflow.
        MacroAssembler::stack_overflow_check(masm, R8, &raw mut stack_overflow, LabelDistance::Near);
        // Forward the arguments from the caller frame.
        // Move the arguments already in the stack,
        // including the receiver and the return address.
        // r8: Number of arguments to make room for.
        // rax: Number of arguments already on the stack.
        // r9: Points to first free slot on the stack after arguments were shifted.
        generate_allocate_space_and_shift_existing_arguments(masm, R8, RAX, R9, R12, R15);
        // Point to the first argument to copy (skipping receiver).
        Assembler::leaq(masm as *mut Assembler, RCX, {
            rt::local!(
                v = Operand::construct_with_scale(
                    RCX,
                    ScaleFactor::times_system_pointer_size,
                    CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + SYSTEM_POINTER_SIZE
                )
            );
            *v
        });
        Assembler::addq::<Register, Register>(masm as *mut Assembler, RCX, RBP);
        // Copy the additional caller arguments onto the stack.
        // TODO(victorgomes): Consider using forward order as potentially more cache
        // friendly.
        let src = RCX;
        let dest = R9;
        let num = R8;
        let mut loop_ = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::decq(masm as *mut Assembler, num);
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(src, num, ScaleFactor::times_system_pointer_size, 0));
            *v
        });
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(dest, num, ScaleFactor::times_system_pointer_size, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
        Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut loop_, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_done);
        // Tail-call to the actual Call or Construct builtin.
        MacroAssembler::tail_call_builtin(masm, target_builtin);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::tail_call_runtime(masm, FunctionId::ThrowStackOverflow);
    }

    pub unsafe fn CallFunction(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the function to call (checked to be a JSFunction)
        // -----------------------------------

        let args = StackArgumentsAccessor::new(RAX);
        MacroAssembler::load_tagged_field(
            masm,
            RDX,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        // -----------------------------------

        // Enter the context of the function; ToObject has to run in the function
        // context, and we also need to take the global proxy from the function
        // context in case of conversion.
        MacroAssembler::load_tagged_field(masm, RSI, field_operand(RDI, offset_of!(JSFunction, context) as i32));
        // We need to convert the receiver for non-native sloppy mode functions.
        let mut done_convert = Label::new();
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            field_operand(RDX, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new((BitFieldBool5U32::MASK_BOOL | BitFieldBool6U32::MASK_BOOL) as i32),
        );
        Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut done_convert, LabelDistance::Far);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        //  -- rsi : the function context.
        // -----------------------------------

        if matches!(mode, ConvertReceiverMode::NullOrUndefined) {
            // Patch receiver to global proxy.
            MacroAssembler::load_global_proxy(masm, RCX);
        } else {
            let mut convert_to_object = Label::new();
            let mut convert_receiver = Label::new();
            Assembler::movq::<Register, Operand>(
                masm as *mut Assembler,
                RCX,
                StackArgumentsAccessor::get_receiver_operand(&raw const args),
            );
            MacroAssembler::jump_if_smi(masm, RCX, &raw mut convert_to_object, LabelDistance::Near);
            MacroAssembler::jump_if_js_any_is_not_primitive(
                masm,
                RCX,
                RBX,
                &raw mut done_convert,
                LabelDistance::Near,
                Condition::UnsignedGreaterThanEqual,
            );
            if !matches!(mode, ConvertReceiverMode::NotNullOrUndefined) {
                let mut convert_global_proxy = Label::new();
                MacroAssembler::jump_if_root(
                    masm,
                    RCX,
                    RootIndex::UndefinedValue,
                    &raw mut convert_global_proxy,
                    LabelDistance::Near,
                );
                MacroAssembler::jump_if_not_root(
                    masm,
                    RCX,
                    RootIndex::NullValue,
                    &raw mut convert_to_object,
                    LabelDistance::Near,
                );
                Assembler::bind(masm as *mut Assembler, &raw mut convert_global_proxy);
                // Patch receiver to global proxy.
                MacroAssembler::load_global_proxy(masm, RCX);
                Assembler::jmp(masm as *mut Assembler, &raw mut convert_receiver, LabelDistance::Far);
            }
            Assembler::bind(masm as *mut Assembler, &raw mut convert_to_object);
            {
                // Convert receiver using ToObject.
                // TODO(bmeurer): Inline the allocation here to avoid building the frame
                // in the fast case? (fall back to AllocateInNewSpace?)
                let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
                MacroAssembler::smi_tag(masm, RAX);
                MacroAssembler::push_register(masm, RAX);
                MacroAssembler::push_register(masm, RDI);
                Assembler::movq::<Register, Register>(masm as *mut Assembler, RAX, RCX);
                MacroAssembler::push_register(masm, RSI);
                MacroAssembler::call_builtin(masm, builtin::ToObject);
                MacroAssembler::pop(masm, RSI);
                Assembler::movq::<Register, Register>(masm as *mut Assembler, RCX, RAX);
                MacroAssembler::pop(masm, RDI);
                MacroAssembler::pop(masm, RAX);
                MacroAssembler::smi_untag_unsigned(masm, RAX);
            }
            MacroAssembler::load_tagged_field(
                masm,
                RDX,
                field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
            );
            Assembler::bind(masm as *mut Assembler, &raw mut convert_receiver);
        }
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            StackArgumentsAccessor::get_receiver_operand(&raw const args),
            RCX,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut done_convert);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        //  -- rsi : the function context.
        // -----------------------------------

        MacroAssembler::invoke_function_code(masm, RDI, NO_REG, RAX, InvokeType::Jump, ArgumentAdaptionMode::Adapt);
    }
}

pub unsafe fn generate_push_bound_arguments(masm: *mut MacroAssembler) {
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    // -----------------------------------

    // Load [[BoundArguments]] into rcx and length of that into rbx.
    let mut no_bound_arguments = Label::new();
    MacroAssembler::load_tagged_field(
        masm,
        RCX,
        field_operand(RDI, offset_of!(JSBoundFunction, bound_arguments) as i32),
    );
    Assembler::movl::<Register, Operand>(
        masm as *mut Assembler,
        RBX,
        field_operand(RCX, offset_of!(FixedArray, base.base.length) as i32),
    );
    Assembler::testl::<Register, Register>(masm as *mut Assembler, RBX, RBX);
    Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut no_bound_arguments, LabelDistance::Far);
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    //  -- rcx : the [[BoundArguments]] (implemented as FixedArray)
    //  -- rbx : the number of [[BoundArguments]] (checked to be non-zero)
    // -----------------------------------

    // Check the stack for overflow.
    let mut stack_overflow = Label::new();
    MacroAssembler::stack_overflow_check(masm, RBX, &raw mut stack_overflow, LabelDistance::Near);
    let mut done = Label::new();
    Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        MacroAssembler::enter_frame(masm, StackFrame::INTERNAL);
        MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut done);
    // Save Return Address and Receiver into registers.
    MacroAssembler::pop(masm, R8);
    MacroAssembler::pop(masm, R10);
    // Push [[BoundArguments]] to the stack.
    let mut loop_ = Label::new();
    Assembler::addq::<Register, Register>(masm as *mut Assembler, RAX, RBX); // Adjust effective number of arguments.
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    // Instead of doing decl(rbx) here subtract TAGGED_SIZE from the header
    // offset in order to be able to move decl(rbx) right before the loop
    // condition. This is necessary in order to avoid flags corruption by
    // pointer decompression code.
    MacroAssembler::load_tagged_field(
        masm,
        R12,
        field_operand_register(
            RCX,
            RBX,
            ScaleFactor::times_tagged_size,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(TAGGED_SIZE),
        ),
    );
    MacroAssembler::push_register(masm, R12);
    Assembler::decl::<Register>(masm as *mut Assembler, RBX);
    Assembler::j(masm as *mut Assembler, Condition::greater, &raw mut loop_, LabelDistance::Far);
    // Recover Receiver and Return Address.
    MacroAssembler::push_register(masm, R10);
    MacroAssembler::push_register(masm, R8);
    Assembler::bind(masm as *mut Assembler, &raw mut no_bound_arguments);
}

impl Generate {
    pub unsafe fn CallBoundFunctionImpl(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the function to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Patch the receiver to [[BoundThis]].
        let args = StackArgumentsAccessor::new(RAX);
        MacroAssembler::load_tagged_field(
            masm,
            RBX,
            field_operand(RDI, offset_of!(JSBoundFunction, bound_this) as i32),
        );
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            StackArgumentsAccessor::get_receiver_operand(&raw const args),
            RBX,
        );
        // Push the [[BoundArguments]] onto the stack.
        generate_push_bound_arguments(masm);
        // Call the [[BoundTargetFunction]] via the Call builtin.
        MacroAssembler::load_tagged_field(
            masm,
            RDI,
            field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32),
        );
        MacroAssembler::tail_call_builtin(masm, Builtins::Call(ConvertReceiverMode::Any));
    }

    pub unsafe fn Call(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the target to call (can be any Object)
        // -----------------------------------
        let target = RDI;
        generate_call(masm, RAX, target, mode, optional::<RootIndex>::from_nullopt_t_root_index(NULLOPT));
    }

    pub unsafe fn ConstructFunction(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSFunction)
        // -----------------------------------
        // Calling convention for function specific ConstructStubs require
        // rbx to contain either an AllocationSite or undefined.
        MacroAssembler::load_root(masm, RBX, RootIndex::UndefinedValue);
        // Jump to JSBuiltinsConstructStub or JSConstructStubGeneric.
        let shared_function_info = TaggedRegister::new(RCX);
        MacroAssembler::load_tagged_field_tagged_register(
            masm,
            shared_function_info,
            field_operand(RDI, offset_of!(JSFunction, shared_function_info) as i32),
        );
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            field_operand_tagged_register(shared_function_info, offset_of!(SharedFunctionInfo, flags) as i32),
            Immediate::new(BitFieldBool23::MASK_BOOL as i32),
        );
        MacroAssembler::tail_call_builtin_with_cc(masm, builtin::JSBuiltinsConstructStub, Condition::not_zero);
        MacroAssembler::tail_call_builtin(masm, builtin::JSConstructStubGeneric);
    }

    pub unsafe fn ConstructBoundFunction(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Push the [[BoundArguments]] onto the stack.
        generate_push_bound_arguments(masm);
        // Patch new.target to [[BoundTargetFunction]] if new.target equals target.
        let mut done = Label::new();
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RDI, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut done, LabelDistance::Near);
        MacroAssembler::load_tagged_field(
            masm,
            RDX,
            field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32),
        );
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Construct the [[BoundTargetFunction]] via the Construct builtin.
        MacroAssembler::load_tagged_field(
            masm,
            RDI,
            field_operand(RDI, offset_of!(JSBoundFunction, bound_target_function) as i32),
        );
        MacroAssembler::tail_call_builtin(masm, builtin::Construct);
    }

    pub unsafe fn Construct(masm: *mut MacroAssembler) {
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
        let args = StackArgumentsAccessor::new(argc);
        // Check if target is a Smi.
        let mut non_constructor = Label::new();
        MacroAssembler::jump_if_smi(masm, target, &raw mut non_constructor, LabelDistance::Far);
        // Check if target has a [[Construct]] internal method.
        MacroAssembler::load_map(masm, map, target);
        Assembler::testb_operand(
            masm as *mut Assembler,
            field_operand(map, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitFieldBool5U8::MASK_BOOL as i32),
        );
        Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut non_constructor, LabelDistance::Far);
        // Dispatch based on instance type.
        MacroAssembler::cmp_instance_type_range(
            masm,
            map,
            instance_type,
            instance_types::FIRST_JS_FUNCTION_TYPE,
            instance_types::LAST_JS_FUNCTION_TYPE,
        );
        MacroAssembler::tail_call_builtin_with_cc(masm, builtin::ConstructFunction, Condition::below_equal);
        // Only dispatch to bound functions after checking whether they are
        // constructors.
        Assembler::cmpw_register(
            masm as *mut Assembler,
            instance_type,
            Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32),
        );
        MacroAssembler::tail_call_builtin_with_cc(masm, builtin::ConstructBoundFunction, Condition::equal);
        // Only dispatch to proxies after checking whether they are constructors.
        Assembler::cmpw_register(
            masm as *mut Assembler,
            instance_type,
            Immediate::new(instance_types::JS_PROXY_TYPE as i32),
        );
        MacroAssembler::tail_call_builtin_with_cc(masm, builtin::ConstructProxy, Condition::equal);
        // Called Construct on an exotic Object with a [[Construct]] internal method.
        // Overwrite the original receiver with the (original) target.
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            StackArgumentsAccessor::get_receiver_operand(&raw const args),
            target,
        );
        // Let the "call_as_constructor_delegate" take care of the rest.
        MacroAssembler::load_native_context_slot(masm, target, ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32);
        MacroAssembler::tail_call_builtin(masm, Builtins::CallFunction(ConvertReceiverMode::Any));
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        Assembler::bind(masm as *mut Assembler, &raw mut non_constructor);
        MacroAssembler::tail_call_builtin(masm, builtin::ConstructedNonConstructable);
    }
}

pub unsafe fn generate_osr_entry(masm: *mut MacroAssembler, entry_address: Register) {
    // Drop the return address on the stack and jump to the OSR entry
    // point of the function.
    MacroAssembler::drop(masm, 1);
    // TODO(sroettger): Use the notrack prefix since not all OSR entries emit an
    // endbr instruction yet.
    Assembler::jmp_register(masm as *mut Assembler, entry_address, /* notrack= */ true);
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OsrSourceTier {
    Interpreter,
    Baseline,
    Maglev,
}

pub unsafe fn on_stack_replacement(
    masm: *mut MacroAssembler,
    source: OsrSourceTier,
    maybe_target_code: Register,
    expected_param_count: Register,
) {
    let mut jump_to_optimized_code = Label::new();
    // If maybe_target_code is not null, no need to call into runtime.
    Assembler::testq_register::<Register>(masm as *mut Assembler, maybe_target_code, maybe_target_code);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut jump_to_optimized_code, LabelDistance::Near);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Preserve arguments
        MacroAssembler::push_register(masm, expected_param_count);
        MacroAssembler::call_runtime(masm, FunctionId::CompileOptimizedOSR);
        MacroAssembler::pop(masm, expected_param_count);
    }
    // If the code object is null, just return to the caller.
    Assembler::testq_register::<Register>(masm as *mut Assembler, RAX, RAX);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut jump_to_optimized_code, LabelDistance::Near);
    Assembler::ret(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut jump_to_optimized_code);
    if matches!(source, OsrSourceTier::Maglev) {
        // Maglev doesn't enter OSR'd code itself, since OSR depends on the
        // unoptimized (~= Ignition) stack frame layout. Instead, return to Maglev
        // code and let it deoptimize.
        Assembler::ret(masm as *mut Assembler, 0);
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
        masm as *mut Assembler,
        MacroAssembler::external_reference_as_operand_external_reference(
            masm,
            ExternalReference::address_of_log_or_trace_osr(),
            SCRATCH_REGISTER,
        ),
        Immediate::new(0),
    );
    Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut next, LabelDistance::Near);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
        // Preserve arguments
        MacroAssembler::push_register(masm, maybe_target_code);
        MacroAssembler::push_register(masm, expected_param_count);
        MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::LogOrTraceOptimizedOSREntry, 0);
        MacroAssembler::pop(masm, expected_param_count);
        MacroAssembler::pop(masm, maybe_target_code);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut next);
    // The code may have been marked for deoptimization since the caller loaded
    // it, e.g. by a GC during the budget interrupt. Return to the caller in that
    // case. There are no further runtime calls between here and OSR entry.
    let mut not_marked = Label::new();
    MacroAssembler::test_code_is_marked_for_deoptimization(masm, maybe_target_code);
    Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut not_marked, LabelDistance::Near);
    Assembler::ret(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut not_marked);
    if matches!(source, OsrSourceTier::Interpreter) {
        // Drop the handler frame that is be sitting on top of the actual
        // JavaScript frame.
        Assembler::leave(masm as *mut Assembler);
    }
    // Check we are actually jumping to an OSR code object. This among other
    // things ensures that the object contains deoptimization data below.
    Assembler::movl::<Register, Operand>(
        masm as *mut Assembler,
        scratch,
        field_operand(maybe_target_code, Code::OSR_OFFSET_OFFSET as i32),
    );
    Assembler::cmpl::<Register, Immediate>(
        masm as *mut Assembler,
        scratch,
        Immediate::new(BytecodeOffset::none().to_int()),
    );
    MacroAssembler::sbx_check(masm, Condition::not_equal, AbortReason::ExpectedOsrCode);
    // Check the target has a matching parameter count. This ensures that the OSR
    // code will correctly tear down our frame when leaving.
    Assembler::movzxwq::<Operand>(
        masm as *mut Assembler,
        scratch,
        field_operand(maybe_target_code, Code::PARAMETER_COUNT_OFFSET as i32),
    );
    MacroAssembler::smi_untag(masm, expected_param_count);
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, scratch, expected_param_count);
    MacroAssembler::sbx_check(masm, Condition::equal, AbortReason::OsrUnexpectedStackSize);
    MacroAssembler::load_protected_pointer_field(
        masm,
        scratch,
        field_operand(maybe_target_code, Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32),
    );
    // Load the OSR entrypoint offset from the deoptimization data.
    MacroAssembler::smi_untag_field(
        masm,
        scratch,
        field_operand(
            scratch,
            TaggedArrayBaseTrustedFixedArray::offset_of_element_at(DeoptimizationData::OSR_PC_OFFSET_INDEX),
        ),
    );
    MacroAssembler::load_code_instruction_start(masm, maybe_target_code, maybe_target_code, JS_ENTRYPOINT_TAG);
    // Compute the target address = code_entry + osr_offset
    Assembler::addq::<Register, Register>(masm as *mut Assembler, maybe_target_code, scratch);
    generate_osr_entry(masm, maybe_target_code);
}

impl Generate {
    pub unsafe fn InterpreterOnStackReplacement(masm: *mut MacroAssembler) {
        const { assert!(OnStackReplacementDescriptorParameterIndices::ParameterCount as i32 == 2) };
        on_stack_replacement(
            masm,
            OsrSourceTier::Interpreter,
            OnStackReplacementDescriptor::maybe_target_code_register(),
            OnStackReplacementDescriptor::expected_parameter_count_register(),
        );
    }

    pub unsafe fn BaselineOnStackReplacement(masm: *mut MacroAssembler) {
        const { assert!(OnStackReplacementDescriptorParameterIndices::ParameterCount as i32 == 2) };
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, CONTEXT_REGISTER, {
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
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            if save_new_target {
                pointer_compression_is_enabled();
                MacroAssembler::push_register(masm, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            }
            MacroAssembler::push_register(masm, RAX);
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::StackGuardWithGap, 1);
            if save_new_target {
                MacroAssembler::pop(masm, JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER);
            }
        }
        MacroAssembler::ret(masm);
    }
}

pub unsafe fn generate_restore_frame_description_registers(masm: *mut MacroAssembler, frame_description: Register) {
    // Set the xmm (simd / double) registers.
    let config = RegisterConfiguration::default();
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    let mut i: i32 = 0;
    while i < RegisterConfiguration::num_allocatable_simd128_registers(config) {
        let code = RegisterConfiguration::get_allocatable_simd128_code(config, i);
        let xmm_reg = RegisterBase::<XMMRegister>::from_code(code as i8);
        let src_offset = code.wrapping_mul(SIMD128_SIZE).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_xmm_register(masm as *mut Assembler, xmm_reg, {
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
            if r.base.eq(RSP.base) || r.base.eq(SCRATCH_REGISTER.base) {
                break 'next;
            }
            Assembler::popq(masm as *mut Assembler, r);
        }
        i -= 1;
    }
}

/// Returns the offset beyond the last saved FP register.
pub unsafe fn save_wasm_params(masm: *mut MacroAssembler) -> i32 {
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
        MacroAssembler::push_register(masm, reg);
    }
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE.wrapping_mul(rt::len(FP_PARAM_REGISTERS.p()) as i32));
    let mut offset: i32 = 0;
    for reg in rt::values_in(FP_PARAM_REGISTERS.p()) {
        Assembler::movdqu(
            masm as *mut Assembler,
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
pub unsafe fn restore_wasm_params(masm: *mut MacroAssembler, mut offset: i32) {
    let range = reversed_array::<XMMRegister>(FP_PARAM_REGISTERS.p());
    let mut begin = range.begin();
    let end = range.end();
    while ne::<XMMRegister>(begin, end) {
        let reg = *begin.deref_2();
        offset = offset.wrapping_sub(SIMD128_SIZE);
        Assembler::movdqu_xmm_register(masm as *mut Assembler, reg, {
            rt::local!(v = Operand::construct(RSP, offset));
            *v
        });
        reverse_iterator::<*const XMMRegister>::inc_2(&raw mut begin);
    }
    Assembler::addq::<Register, Immediate>(
        masm as *mut Assembler,
        RSP,
        Immediate::new(SIMD128_SIZE.wrapping_mul(rt::len(FP_PARAM_REGISTERS.p()) as i32)),
    );
    let range_2 = reversed_array::<Register>(GP_PARAM_REGISTERS.p());
    let mut begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while ne::<Register>(begin_2, end_2) {
        let reg = *begin_2.deref_2();
        MacroAssembler::pop(masm, reg);
        reverse_iterator::<*const Register>::inc_2(&raw mut begin_2);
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
        let func_index = LIFTOFF_FRAME_SETUP_FUNCTION_REG;
        let vector = R15;
        let calling_pc = RDI;
        MacroAssembler::pop(masm, calling_pc);
        MacroAssembler::push_register(masm, RBP);
        MacroAssembler::move_register(masm, RBP, RSP);
        MacroAssembler::push_immediate(masm, Immediate::new(StackFrame::type_to_marker(StackFrame::WASM)));
        MacroAssembler::load_tagged_field(
            masm,
            vector,
            field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::FEEDBACK_VECTORS_OFFSET as i32),
        );
        MacroAssembler::load_tagged_field(
            masm,
            vector,
            field_operand_register(
                vector,
                func_index,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
        let mut allocate_vector = Label::new();
        let mut done = Label::new();
        MacroAssembler::jump_if_smi(masm, vector, &raw mut allocate_vector, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Increment the total invocation count of the function.
        MacroAssembler::smi_add_constant(
            masm,
            field_operand(vector, FixedArray::offset_of_data_start_fixed_array()),
            Smi::from_int(1),
        );
        MacroAssembler::push_register(masm, WASM_IMPLICIT_ARG_REGISTER);
        MacroAssembler::push_register(masm, vector);
        MacroAssembler::push_register(masm, calling_pc);
        Assembler::ret(masm as *mut Assembler, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut allocate_vector);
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
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, TypedFrameConstants::FRAME_TYPE_OFFSET));
                *v
            },
            Immediate::new(StackFrame::type_to_marker(StackFrame::WASM_LIFTOFF_SETUP)),
        );
        MacroAssemblerBase::set_has_frame(masm as *mut MacroAssemblerBase, true);
        MacroAssembler::push_register(masm, calling_pc);
        let offset = save_wasm_params(masm);
        // Arguments to the runtime function: instance data, func_index.
        MacroAssembler::push_register(masm, WASM_IMPLICIT_ARG_REGISTER);
        MacroAssembler::smi_tag(masm, func_index);
        MacroAssembler::push_register(masm, func_index);
        // Allocate a stack slot where the runtime function can spill a pointer
        // to the NativeModule.
        MacroAssembler::push_register(masm, RSP);
        MacroAssembler::move_smi(masm, CONTEXT_REGISTER, Smi::zero());
        MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::WasmAllocateFeedbackVector, 3);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, vector, RETURN_REGISTER0);
        restore_wasm_params(masm, offset);
        MacroAssembler::pop(masm, calling_pc);
        // Restore correct frame type.
        Assembler::movq::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, TypedFrameConstants::FRAME_TYPE_OFFSET));
                *v
            },
            Immediate::new(StackFrame::type_to_marker(StackFrame::WASM)),
        );
        Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
    }

    pub unsafe fn WasmCompileLazy(masm: *mut MacroAssembler) {
        // The function index was pushed to the stack by the caller as int32.
        MacroAssembler::pop(masm, R15);
        // Convert to Smi for the runtime call.
        MacroAssembler::smi_tag(masm, R15);
        {
            let _hard_abort = rt::scoped(HardAbortScope::new(masm as *mut MacroAssemblerBase)); // Avoid calls to Abort.
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            // Save all parameters and restore them before jumping to the generated code
            // later. The spilled parameters are *not* visited by GC, but the
            // `WasmCompileLazy` runtime function does not trigger GC except for
            // exceptions (and then we unwind before using the spilled values).
            let offset = save_wasm_params(masm);
            // Push arguments for the runtime function.
            MacroAssembler::push_register(masm, WASM_IMPLICIT_ARG_REGISTER);
            MacroAssembler::push_register(masm, R15);
            // Initialize the JavaScript context with 0. c_entry will use it to
            // set the current context on the isolate.
            MacroAssembler::move_smi(masm, CONTEXT_REGISTER, Smi::zero());
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::WasmCompileLazy, 2);
            // The runtime function returns the jump table slot offset as a Smi. Use
            // that to compute the jump target in r15.
            MacroAssembler::smi_untag_unsigned(masm, RETURN_REGISTER0);
            Assembler::movq::<Register, Register>(masm as *mut Assembler, R15, RETURN_REGISTER0);
            restore_wasm_params(masm, offset);
            // After the instance data register has been restored, we can add the jump
            // table start to the jump table offset already stored in r15.
            Assembler::addq::<Register, Operand>(
                masm as *mut Assembler,
                R15,
                field_mem_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::JUMP_TABLE_START_OFFSET as i32),
            );
        }
        // Finally, jump to the jump table slot for the function.
        Assembler::jmp_register(masm as *mut Assembler, R15, false);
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

pub unsafe fn generate_wasm_debug_break_or_trap(masm: *mut MacroAssembler, kind: DebugBreakKind) {
    let _hard_abort = rt::scoped(HardAbortScope::new(masm as *mut MacroAssemblerBase)); // Avoid calls to Abort.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::WASM_DEBUG_BREAK));
        // Save all parameter registers. They might hold live values, we restore
        // them after the runtime call (for Break), or allow DevTools to inspect
        // them at trap sites (for Trap).
        // Note: For non-debug execution, saving registers and creating a
        // WASM_DEBUG_BREAK frame for trap handler traps might be redundant, but
        // traps are cold exceptional paths so this negligible overhead is fine to
        // keep the landing pad and trap handling unified.
        let range = reversed::<RegListBase<Register>, RegListBaseReverseIterator<Register>, RegListBase<Register>>(
            WasmDebugBreakFrameConstants::PUSHED_GP_REGS,
        );
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseReverseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseReverseIterator::<Register>::deref(&raw mut begin);
            MacroAssembler::push_register(masm, reg);
            RegListBaseReverseIterator::<Register>::inc(&raw mut begin);
        }
        let fp_stack_size = SIMD128_SIZE * WasmDebugBreakFrameConstants::NUM_PUSHED_FP_REGISTERS;
        MacroAssembler::allocate_stack_space_i32(masm, fp_stack_size);
        let mut offset = fp_stack_size;
        let range_2 =
            reversed::<RegListBase<XMMRegister>, RegListBaseReverseIterator<XMMRegister>, RegListBase<XMMRegister>>(
                WasmDebugBreakFrameConstants::PUSHED_FP_REGS,
            );
        let mut begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while RegListBaseReverseIterator::<XMMRegister>::ne(&raw mut begin_2, end_2) {
            let reg = RegListBaseReverseIterator::<XMMRegister>::deref(&raw mut begin_2);
            offset = offset.wrapping_sub(SIMD128_SIZE);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, offset));
                    *v
                },
                reg,
            );
            RegListBaseReverseIterator::<XMMRegister>::inc(&raw mut begin_2);
        }
        // Load instance data.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct(RBP, 0));
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, WASM_IMPLICIT_ARG_REGISTER, {
            rt::local!(v = Operand::construct(SCRATCH_REGISTER, WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET));
            *v
        });
        MacroAssembler::load_tagged_field(
            masm,
            CONTEXT_REGISTER,
            field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32),
        );
        if matches!(kind, DebugBreakKind::Trap) {
            // Reason was pushed before the frame.
            // [rbp+0]=saved rbp, [rbp+8]=return address, [rbp+16]=reason.
            Assembler::pushq_operand(masm as *mut Assembler, {
                rt::local!(v = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
                *v
            });
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::ThrowWasmError, 1);
            Assembler::int3(masm as *mut Assembler);
        } else {
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::WasmDebugBreak, 0);
            // Restore registers.
            let mut begin_3 = (*PUSHED_FP_REGS_STATIC.p()).begin();
            let end_3 = (*PUSHED_FP_REGS_STATIC.p()).end();
            while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin_3, end_3) {
                let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin_3);
                Assembler::movdqu_xmm_register(masm as *mut Assembler, reg, {
                    rt::local!(v = Operand::construct(RSP, offset));
                    *v
                });
                offset = offset.wrapping_add(SIMD128_SIZE);
                RegListBaseIterator::<XMMRegister>::inc(&raw mut begin_3);
            }
            Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(fp_stack_size));
            let mut begin_4 = (*PUSHED_GP_REGS_STATIC.p()).begin();
            let end_4 = (*PUSHED_GP_REGS_STATIC.p()).end();
            while RegListBaseIterator::<Register>::ne(&raw mut begin_4, end_4) {
                let reg = RegListBaseIterator::<Register>::deref(&raw mut begin_4);
                MacroAssembler::pop(masm, reg);
                RegListBaseIterator::<Register>::inc(&raw mut begin_4);
            }
        }
    }
    if matches!(kind, DebugBreakKind::Break) {
        Assembler::ret(masm as *mut Assembler, 0);
    }
}

impl Generate {
    pub unsafe fn WasmDebugBreak(masm: *mut MacroAssembler) {
        generate_wasm_debug_break_or_trap(masm, DebugBreakKind::Break);
    }

    pub unsafe fn WasmTrapHandlerThrowTrap(masm: *mut MacroAssembler) {
        generate_wasm_debug_break_or_trap(masm, DebugBreakKind::Trap);
    }
}

pub unsafe fn load_jump_buffer(masm: *mut MacroAssembler, stack: Register, load_pc: bool) {
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSP, {
        rt::local!(v = Operand::construct(stack, STACK_SP_OFFSET));
        *v
    });
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBP, {
        rt::local!(v = Operand::construct(stack, STACK_FP_OFFSET));
        *v
    });
    if load_pc {
        Assembler::jmp_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(stack, STACK_PC_OFFSET));
                *v
            },
            false,
        );
    }
    // The stack limit is set separately under the ExecutionAccess lock.
}

pub unsafe fn load_target_jump_buffer(masm: *mut MacroAssembler, target_stack: Register) {
    rt::local!(gc_scan_slot_place = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
    MacroAssembler::move_operand_isize(masm, *gc_scan_slot_place, 0);
    // Switch stack!
    load_jump_buffer(masm, target_stack, false);
}

/// Updates the stack limit and central stack info, and validates the switch.
pub unsafe fn switch_stacks(
    masm: *mut MacroAssembler,
    fn_: ExternalReference,
    target_stack: Register,
    saved_pc: *mut Label,
    maybe_suspender: Register,
    keep: initializer_list<Register>,
) {
    for reg in rt::values(keep.begin(), keep.end()) {
        MacroAssembler::push_register(masm, reg);
    }
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], target_stack);
        let is_return = eq(fn_, ExternalReference::wasm_return_jspi_stack())
            || eq(fn_, ExternalReference::wasm_return_wasmfx_stack());
        let num_args: i32 = if is_return {
            2
        } else if maybe_suspender.base.is_valid() {
            6
        } else {
            5
        };
        MacroAssembler::prepare_call_c_function(masm, num_args);
        if maybe_suspender.base.is_valid() {
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[5], maybe_suspender);
        }
        if !is_return {
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[2], RSP);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[3], RBP);
            Assembler::leaq(masm as *mut Assembler, (*C_ARG_REGS.p())[4], Operand::new(saved_pc, 0));
        }
        MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
        MacroAssembler::call_c_function(masm, fn_, num_args, SetIsolateDataSlots::Yes, std::ptr::null_mut::<Label>());
    }
    let range = reversed::<initializer_list<Register>, reverse_iterator<*const Register>, Register>(keep);
    let mut begin = range.begin();
    let end = range.end();
    while ne::<Register>(begin, end) {
        let reg = *begin.deref_2();
        MacroAssembler::pop(masm, reg);
        reverse_iterator::<*const Register>::inc_2(&raw mut begin);
    }
}

pub unsafe fn reload_parent_stack(
    masm: *mut MacroAssembler,
    promise: Register,
    return_value: Register,
    context: Register,
    tmp1: Register,
    tmp2: Register,
) {
    let active_stack = tmp1;
    MacroAssembler::load_root_relative(masm, active_stack, IsolateData::active_stack_offset());
    let parent = tmp2;
    MacroAssembler::move_operand_register(masm, parent, {
        rt::local!(v = Operand::construct(active_stack, STACK_PARENT_OFFSET));
        *v
    });
    // Switch stack!
    switch_stacks(
        masm,
        ExternalReference::wasm_return_jspi_stack(),
        parent,
        std::ptr::null_mut::<Label>(),
        NO_REG,
        initializer_list::<Register> {
            __begin: &[promise, return_value, context, parent] as *const [Register; 4] as *const Register,
            __size: 4,
        },
    );
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, tmp1, {
        rt::local!(v = Operand::construct(parent, STACK_PC_OFFSET));
        *v
    });
    load_jump_buffer(masm, parent, false);
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::PARENT_RETURN_ADDRESS_OFFSET));
            *v
        },
        tmp1,
    );
}

/// Loads the context field of the WasmTrustedInstanceData or WasmImportData
/// depending on the data's type, and places the result in the input register.
pub unsafe fn get_context_from_implicit_arg(masm: *mut MacroAssembler, data: Register) {
    MacroAssembler::load_tagged_field(masm, SCRATCH_REGISTER, field_operand(data, offset_of!(HeapObject, map) as i32));
    MacroAssembler::cmp_instance_type(masm, SCRATCH_REGISTER, instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE);
    let mut instance = Label::new();
    let mut end = Label::new();
    Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut instance, LabelDistance::Far);
    MacroAssembler::load_tagged_field(
        masm,
        data,
        field_operand(data, offset_of!(WasmImportData, native_context) as i32),
    );
    Assembler::jmp(masm as *mut Assembler, &raw mut end, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut instance);
    MacroAssembler::load_tagged_field(
        masm,
        data,
        field_operand(data, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut end);
}

pub unsafe fn restore_parent_suspender(masm: *mut MacroAssembler, tmp1: Register) {
    let suspender = tmp1;
    MacroAssembler::load_root_relative(masm, suspender, IsolateData::active_suspender_offset());
    MacroAssembler::load_protected_pointer_field(
        masm,
        suspender,
        field_operand(suspender, offset_of!(WasmSuspenderObject, parent) as i32),
    );
    MacroAssembler::store_root_relative(masm, IsolateData::active_suspender_offset(), suspender);
}

pub unsafe fn reset_wasm_jspi_frame_stack_slots(masm: *mut MacroAssembler) {
    MacroAssembler::move_smi(masm, SCRATCH_REGISTER, Smi::zero());
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
            *v
        },
        SCRATCH_REGISTER,
    );
}

pub unsafe fn switch_to_allocated_stack(
    masm: *mut MacroAssembler,
    wasm_instance: Register,
    wrapper_buffer: Register,
    original_fp: Register,
    new_wrapper_buffer: Register,
    scratch: Register,
    suspend: *mut Label,
) {
    reset_wasm_jspi_frame_stack_slots(masm);
    let stack = new_wrapper_buffer;
    MacroAssembler::load_root_relative(masm, stack, IsolateData::active_suspender_offset());
    Assembler::movq::<Register, Operand>(
        masm as *mut Assembler,
        stack,
        field_operand(stack, offset_of!(WasmSuspenderObject, stack) as i32),
    );
    switch_stacks(
        masm,
        ExternalReference::wasm_start_stack(),
        stack,
        suspend,
        NO_REG,
        initializer_list::<Register> {
            __begin: &[WASM_IMPLICIT_ARG_REGISTER, wrapper_buffer] as *const [Register; 2] as *const Register,
            __size: 2,
        },
    );
    let target_stack = scratch;
    MacroAssembler::load_root_relative(masm, target_stack, IsolateData::active_stack_offset());
    // Save the old stack's rbp in r9, and use it to access the parameters in
    // the parent frame.
    Assembler::movq::<Register, Register>(masm as *mut Assembler, original_fp, RBP);
    load_target_jump_buffer(masm, target_stack);
    // Return address slot. The builtin itself returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    MacroAssembler::push_immediate(masm, Immediate::new(NULL_ADDRESS as i32));
    // Push the loaded rbp. We know it is null, because there is no frame yet,
    // so we could also push 0 directly. In any case we need to push it, because
    // this marks the base of the stack segment for the stack frame iterator.
    MacroAssembler::enter_frame(masm, StackFrame::WASM_JSPI);
    let stack_space = WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE
        + JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIZE;
    MacroAssembler::allocate_stack_space_i32(masm, stack_space);
    Assembler::movq::<Register, Register>(masm as *mut Assembler, new_wrapper_buffer, RSP);
    // Copy data needed for return handling from old wrapper buffer to new one.
    // WRAPPER_BUFFER_REF_RETURN_COUNT will be copied too, because 8 bytes are copied
    // at the same time.
    const {
        assert!(
            JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_REF_RETURN_COUNT
                == JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_RETURN_COUNT + 4
        )
    };
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_RETURN_COUNT as i32)
        );
        *v
    });
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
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
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(
            v = Operand::construct(
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIG_REPRESENTATION_ARRAY as i32
            )
        );
        *v
    });
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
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
    masm: *mut MacroAssembler,
    tmp1: Register,
    tmp2: Register,
    mode: Promise,
    return_promise: *mut Label,
) {
    // The return value of the wasm function becomes the parameter of the
    // FulfillPromise builtin, and the promise is the return value of this
    // wrapper.
    if SWITCH_BACK_AND_RETURN_PROMISE_DESC_GUARD.begin() {
        *SWITCH_BACK_AND_RETURN_PROMISE_DESC.start() = FulfillPromiseDescriptor::new();
        SWITCH_BACK_AND_RETURN_PROMISE_DESC_GUARD.end();
    }
    let promise = StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::get_register_parameter(0);
    let return_value = StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::get_register_parameter(1);
    if matches!(mode, Promise::Promise) {
        Assembler::movq::<Register, Register>(masm as *mut Assembler, return_value, RETURN_REGISTER0);
        MacroAssembler::load_root_relative(masm, promise, IsolateData::active_suspender_offset());
        MacroAssembler::load_tagged_field(
            masm,
            promise,
            field_operand(promise, offset_of!(WasmSuspenderObject, promise) as i32),
        );
    }
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, CONTEXT_REGISTER, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
        *v
    });
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    reload_parent_stack(masm, promise, return_value, CONTEXT_REGISTER, tmp1, tmp2);
    restore_parent_suspender(masm, tmp1);
    if matches!(mode, Promise::Promise) {
        MacroAssembler::move_operand_isize(
            masm,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
                *v
            },
            1,
        );
        MacroAssembler::push_register(masm, promise);
        MacroAssembler::call_builtin(masm, builtin::FulfillPromise);
        MacroAssembler::pop(masm, promise);
    }
    Assembler::bind(masm as *mut Assembler, return_promise);
    // The initial wrapper and a resume callback have different argument cleanup.
    Assembler::jmp_operand(
        masm as *mut Assembler,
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

pub unsafe fn generate_exception_handling_landing_pad(masm: *mut MacroAssembler, return_promise: *mut Label) {
    let catch_handler = AssemblerBase::pc_offset(masm as *const AssemblerBase);
    Assembler::endbr64(masm as *mut Assembler);
    // Restore rsp to free the reserved stack slots for the sections.
    Assembler::leaq(masm as *mut Assembler, RSP, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::LAST_SPILL_OFFSET));
        *v
    });
    // The exception becomes the parameter of the reject_promise builtin, and the
    // promise is the return value of this wrapper.
    if GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD.begin() {
        *GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC.start() = RejectPromiseDescriptor::new();
        GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD.end();
    }
    let promise = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(0);
    let reason = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(1);
    let debug_event = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::get_register_parameter(2);
    Assembler::movq::<Register, Register>(masm as *mut Assembler, reason, RETURN_REGISTER0);
    MacroAssembler::load_root_relative(masm, promise, IsolateData::active_suspender_offset());
    MacroAssembler::load_tagged_field(
        masm,
        promise,
        field_operand(promise, offset_of!(WasmSuspenderObject, promise) as i32),
    );
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, CONTEXT_REGISTER, {
        rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
        *v
    });
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    reload_parent_stack(masm, promise, reason, CONTEXT_REGISTER, R8, RDI);
    restore_parent_suspender(masm, R8);
    MacroAssembler::move_operand_isize(
        masm,
        {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
            *v
        },
        1,
    );
    MacroAssembler::push_register(masm, promise);
    MacroAssembler::load_root(masm, debug_event, RootIndex::TrueValue);
    MacroAssembler::call_builtin(masm, builtin::RejectPromise);
    MacroAssembler::pop(masm, promise);
    // Run the rest of the wrapper normally (switch to the old stack,
    // deconstruct the frame, ...).
    Assembler::jmp(masm as *mut Assembler, return_promise, LabelDistance::Far);
    Builtins::SetJSPIPromptHandlerOffset(
        Isolate::builtins(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        catch_handler,
    );
}

/// The exception becomes the parameter of the reject_promise builtin, and the
/// promise is the return value of this wrapper.
pub static GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC: rt::Late<RejectPromiseDescriptor> = rt::Late::zeroed();

pub static GENERATE_EXCEPTION_HANDLING_LANDING_PAD_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn js_to_wasm_wrapper_helper(masm: *mut MacroAssembler, mode: Promise) {
    let stack_switch = matches!(mode, Promise::Promise | Promise::StressSwitch);
    let mut stack_overflow = Label::new();
    // The first GP parameter holds the trusted instance data or the import data.
    // This is handled specially.
    let stack_params_offset = (rt::len(GP_PARAM_REGISTERS.p()) as i32)
        .wrapping_sub(1)
        .wrapping_mul(SYSTEM_POINTER_SIZE)
        .wrapping_add((rt::len(FP_PARAM_REGISTERS.p()) as i32).wrapping_mul(DOUBLE_SIZE));
    MacroAssembler::enter_frame(masm, if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    MacroAssembler::allocate_stack_space_i32(masm, WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
    // Load the implicit argument (instance data or import data) from the frame.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, WASM_IMPLICIT_ARG_REGISTER, {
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
            &raw mut suspend,
        );
    }
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_OFFSET));
            *v
        },
        new_wrapper_buffer,
    );
    if stack_switch {
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
                *v
            },
            WASM_IMPLICIT_ARG_REGISTER,
        );
        let result_array = SCRATCH_REGISTER;
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, result_array, {
            rt::local!(v = Operand::construct(original_fp, JSToWasmWrapperFrameConstants::RESULT_ARRAY_PARAM_OFFSET));
            *v
        });
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
                *v
            },
            result_array,
        );
        MacroAssembler::move_operand_isize(
            masm,
            {
                rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
                *v
            },
            0,
        );
    }
    // Calculate the stack space required for return values.
    let result_size = RAX;
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, result_size, {
        rt::local!(
            v = Operand::construct(
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_STACK_RETURN_BUFFER_SIZE as i32
            )
        );
        *v
    });
    Assembler::shlq_register(masm as *mut Assembler, result_size, Immediate::new(SYSTEM_POINTER_SIZE_LOG2));
    // params_start should not alias with any parameter registers.
    let params_start = R11;
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, params_start, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_PARAM_START as i32)
        );
        *v
    });
    let params_end = RCX;
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, params_end, {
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
    Assembler::movq::<Register, Register>(masm as *mut Assembler, total_space, params_end);
    Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, total_space, params_start);
    Assembler::subq_ps::<Register, Immediate>(masm as *mut Assembler, total_space, Immediate::new(stack_params_offset));
    Assembler::addq::<Register, Register>(masm as *mut Assembler, total_space, result_size);
    // Compare rsp - total_space with the real stack limit.
    // Note: rsp - total_space will not underflow because rsp is a valid stack
    // pointer (far above 0) and total_space is bounded by Wasm limits (~tens of
    // KiB). Thus, the unsigned comparison (below) against the real stack limit
    // is safe.
    let hypothetical_rsp = SCRATCH_REGISTER;
    Assembler::movq::<Register, Register>(masm as *mut Assembler, hypothetical_rsp, RSP);
    Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, hypothetical_rsp, total_space);
    Assembler::cmpq::<Register, Operand>(
        masm as *mut Assembler,
        hypothetical_rsp,
        MacroAssembler::stack_limit_as_operand(masm, StackLimitKind::RealStackLimit),
    );
    Assembler::j(masm as *mut Assembler, Condition::below, &raw mut stack_overflow, LabelDistance::Far);
    // Allocate stack space for return values.
    Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, RSP, result_size);
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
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
    MacroAssembler::load_wasm_code_pointer(masm, call_target, {
        rt::local!(
            v = Operand::construct(wrapper_buffer, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_CALL_TARGET as i32)
        );
        *v
    });
    // Push stack parameters on the stack.
    let last_stack_param = RBX;
    Assembler::leaq(masm as *mut Assembler, last_stack_param, {
        rt::local!(v = Operand::construct(params_start, stack_params_offset));
        *v
    });
    let mut loop_start = Label::new();
    Assembler::bind(masm as *mut Assembler, &raw mut loop_start);
    let mut finish_stack_params = Label::new();
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, last_stack_param, params_end);
    Assembler::j(masm as *mut Assembler, Condition::above_equal, &raw mut finish_stack_params, LabelDistance::Far);
    // Push parameter
    Assembler::subq_ps::<Register, Immediate>(masm as *mut Assembler, params_end, Immediate::new(SYSTEM_POINTER_SIZE));
    Assembler::pushq_operand(masm as *mut Assembler, {
        rt::local!(v = Operand::construct(params_end, 0));
        *v
    });
    Assembler::jmp(masm as *mut Assembler, &raw mut loop_start, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut finish_stack_params);
    let mut next_offset: i32 = 0;
    let mut i: usize = 1;
    while i < rt::len(GP_PARAM_REGISTERS.p()) {
        // Check that {params_start} does not overlap with any of the parameter
        // registers, so that we don't overwrite it by accident with the loads
        // below.
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            *(GP_PARAM_REGISTERS.p() as *const Register).add(i),
            {
                rt::local!(v = Operand::construct(params_start, next_offset));
                *v
            },
        );
        next_offset = next_offset.wrapping_add(SYSTEM_POINTER_SIZE);
        i += 1;
    }
    let mut i: usize = 0;
    while i < rt::len(FP_PARAM_REGISTERS.p()) {
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            masm as *mut SharedMacroAssemblerBase,
            *(FP_PARAM_REGISTERS.p() as *const XMMRegister).add(i),
            {
                rt::local!(v = Operand::construct(params_start, next_offset));
                *v
            },
        );
        next_offset = next_offset.wrapping_add(DOUBLE_SIZE);
        i += 1;
    }
    // We do the call without a signature check here, since the wrapper loaded the
    // signature from the same trusted object as the call target to set up the
    // stack layout. We could add a signature hash and pass it through to verify
    // it here, but an attacker that could corrupt the signature could also
    // corrupt that signature hash (which is outside of the sandbox).
    MacroAssembler::call_wasm_code_pointer_no_signature_check(masm, call_target);
    wrapper_buffer = RCX;
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, wrapper_buffer, {
        rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_OFFSET));
        *v
    });
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_FP_RETURN_REGISTER1 as i32
                )
            );
            *v
        },
        (*FP_RETURN_REGISTERS.p())[0],
    );
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_FP_RETURN_REGISTER2 as i32
                )
            );
            *v
        },
        (*FP_RETURN_REGISTERS.p())[1],
    );
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_GP_RETURN_REGISTER1 as i32
                )
            );
            *v
        },
        (*GP_RETURN_REGISTERS.p())[0],
    );
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(
                v = Operand::construct(
                    wrapper_buffer,
                    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_GP_RETURN_REGISTER2 as i32
                )
            );
            *v
        },
        (*GP_RETURN_REGISTERS.p())[1],
    );
    // Call the return value builtin with
    // rax: wasm instance.
    // rbx: the result JSArray for multi-return.
    // rcx: pointer to the byte buffer which contains all parameters.
    if stack_switch {
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::RESULT_ARRAY_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    } else {
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::RESULT_ARRAY_PARAM_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    }
    get_context_from_implicit_arg(masm, RAX);
    MacroAssembler::call_builtin(masm, builtin::JSToWasmHandleReturns);
    let mut return_promise = Label::new();
    if stack_switch {
        switch_back_and_return_promise(masm, R8, RDI, mode, &raw mut return_promise);
        MacroAssembler::trap(masm); // Unreachable.
    }
    Assembler::bind(masm as *mut Assembler, &raw mut suspend);
    Assembler::endbr64(masm as *mut Assembler);
    MacroAssembler::leave_frame(masm, if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    Assembler::ret(masm as *mut Assembler, 0);
    // Catch handler for the stack-switching wrapper: reject the promise with the
    // thrown exception.
    if matches!(mode, Promise::Promise) {
        generate_exception_handling_landing_pad(masm, &raw mut return_promise);
    }
    // OOL code for handling stack overflow.
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    if stack_switch {
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, CONTEXT_REGISTER, {
            rt::local!(v = Operand::construct(RBP, WasmJspiFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    } else {
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, CONTEXT_REGISTER, {
            rt::local!(v = Operand::construct(RBP, JSToWasmWrapperFrameConstants::IMPLICIT_ARG_OFFSET));
            *v
        });
    }
    get_context_from_implicit_arg(masm, CONTEXT_REGISTER);
    MacroAssembler::align_stack_pointer(masm);
    MacroAssembler::call_runtime(masm, FunctionId::ThrowStackOverflow);
    MacroAssembler::trap(masm);
}

impl Generate {
    pub unsafe fn JSToWasmWrapperAsm(masm: *mut MacroAssembler) { js_to_wasm_wrapper_helper(masm, Promise::NoPromise); }

    pub unsafe fn WasmReturnPromiseOnSuspendAsm(masm: *mut MacroAssembler) {
        js_to_wasm_wrapper_helper(masm, Promise::Promise);
    }

    pub unsafe fn JSToWasmStressSwitchStacksAsm(masm: *mut MacroAssembler) {
        js_to_wasm_wrapper_helper(masm, Promise::StressSwitch);
    }

    pub unsafe fn WasmToJsWrapperAsm(masm: *mut MacroAssembler) {
        // Pop the return address into a scratch register and push it later again. The
        // return address has to be on top of the stack after all registers have been
        // pushed, so that the return instruction can find it.
        Assembler::popq(masm as *mut Assembler, SCRATCH_REGISTER);
        let required_stack_space = (rt::len(FP_PARAM_REGISTERS.p()) as i32).wrapping_mul(DOUBLE_SIZE);
        Assembler::subq_ps::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(required_stack_space));
        let mut i: i32 = 0;
        while i < rt::len(FP_PARAM_REGISTERS.p()) as i32 {
            SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v = Operand::construct(RSP, i.wrapping_mul(DOUBLE_SIZE)));
                    *v
                },
                *(FP_PARAM_REGISTERS.p() as *const XMMRegister).offset(i as isize),
            );
            i += 1;
        }
        // Push the GP registers in reverse order so that they are on the stack like
        // in an array, with the first item being at the lowest address.
        let mut i: usize = rt::len(GP_PARAM_REGISTERS.p()) - 1;
        while i > 0 {
            Assembler::pushq(masm as *mut Assembler, *(GP_PARAM_REGISTERS.p() as *const Register).add(i));
            i -= 1;
        }
        // Signature slot.
        Assembler::pushq(masm as *mut Assembler, RAX);
        // Push the return address again.
        Assembler::pushq(masm as *mut Assembler, SCRATCH_REGISTER);
        MacroAssembler::tail_call_builtin(masm, builtin::WasmToJsWrapperCSA);
    }

    pub unsafe fn WasmTrapHandlerLandingPad(masm: *mut MacroAssembler) {
        // Push MessageTemplate::kNone as trap reason for WasmTrapHandlerThrowTrap;
        // the runtime will determine the actual trap reason from the trapping
        // instruction.
        MacroAssembler::push_smi(masm, Smi::from_int(MessageTemplate::None as i32));
        Assembler::addq::<Register, Immediate>(
            masm as *mut Assembler,
            WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER,
            Immediate::new(WasmFrameConstants::TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET),
        );
        Assembler::pushq(masm as *mut Assembler, WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER);
        MacroAssembler::tail_call_builtin(masm, builtin::WasmTrapHandlerThrowTrap);
    }

    pub unsafe fn WasmSuspend(masm: *mut MacroAssembler) {
        // Set up the stackframe.
        MacroAssembler::enter_frame(masm, StackFrame::WASM_JSPI);
        let suspender = RAX;
        MacroAssembler::allocate_stack_space_i32(masm, WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
        // Set a sentinel value for the spill slots visited by the GC.
        reset_wasm_jspi_frame_stack_slots(masm);
        let mut resume = Label::new();
        let mut parent = RDX;
        MacroAssembler::load_protected_pointer_field(
            masm,
            parent,
            field_operand(suspender, offset_of!(WasmSuspenderObject, parent) as i32),
        );
        let target_stack = RCX;
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            target_stack,
            field_operand(parent, offset_of!(WasmSuspenderObject, stack) as i32),
        );
        // Switch stacks.
        switch_stacks(
            masm,
            ExternalReference::wasm_suspend_stack(),
            target_stack,
            &raw mut resume,
            NO_REG,
            initializer_list::<Register> {
                __begin: &[target_stack, suspender, parent] as *const [Register; 3] as *const Register,
                __size: 3,
            },
        );
        MacroAssembler::store_root_relative(masm, IsolateData::active_suspender_offset(), parent);
        {
            parent = NO_REG;
        }
        MacroAssembler::load_tagged_field(
            masm,
            RETURN_REGISTER0,
            field_operand(suspender, offset_of!(WasmSuspenderObject, promise) as i32),
        );
        rt::local!(gc_scan_slot_place = Operand::construct(RBP, WasmJspiFrameConstants::GC_SCAN_SLOT_COUNT_OFFSET));
        MacroAssembler::move_operand_isize(masm, *gc_scan_slot_place, 0);
        load_jump_buffer(masm, target_stack, true);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::leave_frame(masm, StackFrame::WASM_JSPI);
        Assembler::ret(masm as *mut Assembler, 0);
    }
}

// Resume the suspender stored in the closure. We generate two variants of this
// builtin: the onFulfilled variant resumes execution at the saved PC and
// forwards the value, the onRejected variant throws the value.

pub unsafe fn generate_wasm_resume_helper(masm: *mut MacroAssembler, on_resume: OnResume) {
    Assembler::cmpq::<Register, Immediate>(
        masm as *mut Assembler,
        JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER,
        Immediate::new(js_parameter_count(1)),
    );
    MacroAssembler::check(masm, Condition::equal, AbortReason::JSSignatureMismatch);
    MacroAssembler::enter_frame(masm, StackFrame::WASM_JSPI);
    let mut closure = JS_FUNCTION_REGISTER; // rdi
    MacroAssembler::allocate_stack_space_i32(masm, WasmJspiFrameConstants::NUM_SPILL_SLOTS * SYSTEM_POINTER_SIZE);
    // Set a sentinel value for the spill slots visited by the GC.
    reset_wasm_jspi_frame_stack_slots(masm);
    // -------------------------------------------
    // Load suspender from closure.
    // -------------------------------------------
    let mut sfi = closure;
    MacroAssembler::load_tagged_field(
        masm,
        sfi,
        field_mem_operand(closure, offset_of!(JSFunction, shared_function_info) as i32),
    );
    let resume_data = sfi;
    MacroAssembler::load_tagged_field(
        masm,
        resume_data,
        field_operand(sfi, offset_of!(SharedFunctionInfo, untrusted_function_data) as i32),
    );
    // Already move the suspender in the correct argument register for the C call.
    let mut suspender = (*C_ARG_REGS.p())[2];
    MacroAssembler::load_trusted_pointer_field(
        masm,
        suspender,
        field_operand(resume_data, offset_of!(WasmResumeData, trusted_suspender) as i32),
        TagRange::new(WASM_SUSPENDER_TRUSTED_POINTER_TAG),
        SCRATCH_REGISTER,
    );
    closure = NO_REG;
    sfi = NO_REG;
    // -------------------------------------------
    // Save current state.
    // -------------------------------------------
    let mut suspend = Label::new();
    let active_stack = R9;
    MacroAssembler::load_root_relative(masm, active_stack, IsolateData::active_stack_offset());
    // -------------------------------------------
    // Call the C function.
    // -------------------------------------------
    let target_stack = RBX;
    Assembler::movq::<Register, Operand>(
        masm as *mut Assembler,
        target_stack,
        field_operand(suspender, offset_of!(WasmSuspenderObject, stack) as i32),
    );
    switch_stacks(
        masm,
        ExternalReference::wasm_resume_jspi_stack(),
        target_stack,
        &raw mut suspend,
        suspender,
        initializer_list::<Register> { __begin: &[target_stack] as *const [Register; 1] as *const Register, __size: 1 },
    );
    suspender = NO_REG;
    // -------------------------------------------
    // Load state from target jmpbuf (longjmp).
    // -------------------------------------------
    // Move resolved value to return register.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RETURN_REGISTER0, {
        rt::local!(v = Operand::construct(RBP, 3 * SYSTEM_POINTER_SIZE));
        *v
    });
    MacroAssembler::move_operand_isize(
        masm,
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
        MacroAssembler::leave_frame(masm, StackFrame::WASM_JSPI);
        // Forward the onRejected value to Throw.
        Assembler::pushq(masm as *mut Assembler, RETURN_REGISTER0);
        MacroAssembler::move_smi(masm, CONTEXT_REGISTER, Smi::zero());
        MacroAssembler::call_runtime(masm, FunctionId::Throw);
    } else {
        // Resume the stack normally.
        load_jump_buffer(masm, target_stack, true);
    }
    MacroAssembler::trap(masm);
    Assembler::bind(masm as *mut Assembler, &raw mut suspend);
    Assembler::endbr64(masm as *mut Assembler);
    MacroAssembler::load_root(masm, RETURN_REGISTER0, RootIndex::UndefinedValue);
    MacroAssembler::leave_frame(masm, StackFrame::WASM_JSPI);
    // Pop receiver + parameter.
    Assembler::ret(masm as *mut Assembler, 2 * SYSTEM_POINTER_SIZE);
}

impl Generate {
    pub unsafe fn WasmResume(masm: *mut MacroAssembler) { generate_wasm_resume_helper(masm, OnResume::Continue); }

    pub unsafe fn WasmReject(masm: *mut MacroAssembler) { generate_wasm_resume_helper(masm, OnResume::Throw); }

    pub unsafe fn WasmFXResume(masm: *mut MacroAssembler) {
        MacroAssembler::enter_frame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(0);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(1);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            NO_REG,
            initializer_list::<Register> {
                __begin: &[target_stack, arg_buffer] as *const [Register; 2] as *const Register,
                __size: 2,
            },
        );
        load_jump_buffer(masm, target_stack, true);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        Assembler::movq::<Register, Register>(
            masm as *mut Assembler,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32(0),
        );
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXResumeThrow(masm: *mut MacroAssembler) {
        MacroAssembler::enter_frame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_4(0);
        let tag = StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_4(1);
        let array = StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_4(2);
        let trusted_instance_data =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::get_register_parameter_i32_4(3);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the arguments of the runtime call pushed on the
        // stack.
        Assembler::cmpq::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(target_stack, STACK_FP_OFFSET));
                *v
            },
            Immediate::new(NULL_ADDRESS as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut retire_and_throw, LabelDistance::Far);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            NO_REG,
            initializer_list::<Register> {
                __begin: &[target_stack, tag, array, trusted_instance_data] as *const [Register; 4] as *const Register,
                __size: 4,
            },
        );
        // Switch to the target stack without restoring the PC.
        load_jump_buffer(masm, target_stack, false);
        Assembler::pushq(masm as *mut Assembler, tag);
        Assembler::pushq(masm as *mut Assembler, array);
        Assembler::pushq(masm as *mut Assembler, trusted_instance_data);
        Assembler::jmp(masm as *mut Assembler, &raw mut throw_, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut retire_and_throw);
        Assembler::pushq(masm as *mut Assembler, tag);
        Assembler::pushq(masm as *mut Assembler, array);
        Assembler::pushq(masm as *mut Assembler, trusted_instance_data);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::prepare_call_c_function(masm, 2);
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], target_stack);
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_retire_stack(),
                2,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::bind(masm as *mut Assembler, &raw mut throw_);
        // Throw the exception.
        MacroAssembler::move_smi(masm, CONTEXT_REGISTER, Smi::zero());
        MacroAssembler::call_runtime(masm, FunctionId::WasmThrow);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        MacroAssembler::move_register(
            masm,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32(0),
        );
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXResumeThrowRef(masm: *mut MacroAssembler) {
        MacroAssembler::enter_frame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::get_register_parameter_i32_2(0);
        let exnref = StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::get_register_parameter_i32_2(1);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the exnref pushed on the stack.
        Assembler::cmpq::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(target_stack, STACK_FP_OFFSET));
                *v
            },
            Immediate::new(NULL_ADDRESS as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut retire_and_throw, LabelDistance::Far);
        let mut return_ = Label::new();
        switch_stacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            NO_REG,
            initializer_list::<Register> {
                __begin: &[target_stack, exnref] as *const [Register; 2] as *const Register,
                __size: 2,
            },
        );
        // Switch to the target stack without restoring the PC.
        load_jump_buffer(masm, target_stack, false);
        Assembler::pushq(masm as *mut Assembler, exnref);
        Assembler::jmp(masm as *mut Assembler, &raw mut throw_, LabelDistance::Far);
        Assembler::bind(masm as *mut Assembler, &raw mut retire_and_throw);
        Assembler::pushq(masm as *mut Assembler, exnref);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::prepare_call_c_function(masm, 2);
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], target_stack);
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_retire_stack(),
                2,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::bind(masm as *mut Assembler, &raw mut throw_);
        // Throw the exnref. The builtin expects to be called from a wasm frame, so
        // leave this frame first and tail call WasmThrowRef.
        MacroAssembler::pop(masm, StaticCallInterfaceDescriptor::<WasmThrowRefDescriptor>::get_register_parameter(0));
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::tail_call_builtin(masm, builtin::WasmThrowRef);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        MacroAssembler::move_register(
            masm,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32(0),
        );
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXSuspend(masm: *mut MacroAssembler) {
        MacroAssembler::enter_frame(masm, StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_3(0);
        let mut cont = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_3(1);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_3(2);
        rt::local!(sig = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
        let mut resume = Label::new();
        MacroAssembler::push_register(masm, arg_buffer);
        MacroAssembler::push_register(masm, cont);
        MacroAssembler::push_register(masm, CONTEXT_REGISTER);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::prepare_call_c_function(masm, 8);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[4], tag);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[5], cont);
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                arg_buffer,
            );
            MacroAssembler::move_operand_register(masm, SCRATCH_REGISTER, *sig);
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
                    *v
                },
                SCRATCH_REGISTER,
            );
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], RSP);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[2], RBP);
            Assembler::leaq(masm as *mut Assembler, (*C_ARG_REGS.p())[3], Operand::new(&raw mut resume, 0));
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_suspend_wasmfx_stack(),
                8,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
        }
        let target_stack = RBX;
        MacroAssembler::move_register(masm, target_stack, RETURN_REGISTER0);
        MacroAssembler::pop(masm, CONTEXT_REGISTER);
        cont = RETURN_REGISTER0;
        MacroAssembler::pop(masm, cont);
        MacroAssembler::pop(masm, arg_buffer);
        let mut ok = Label::new();
        // Do not use {jump_if} for the null check as it emits a {cmpl}.
        Assembler::testq_register::<Register>(masm as *mut Assembler, target_stack, target_stack);
        Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut ok, LabelDistance::Far);
        // No handler found.
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::tail_call_builtin(masm, builtin::ThrowWasmTrapSuspend);
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
        load_jump_buffer(masm, target_stack, true);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::move_register(
            masm,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(1),
        );
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret(
            masm as *mut Assembler,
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
        MacroAssembler::enter_frame(masm, StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_4(0);
        let cont = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_4(1);
        let target_stack_reg = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_4(2);
        let arg_buffer_reg = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::get_register_parameter_i32_4(3);
        rt::local!(sig_op = Operand::construct(RBP, 2 * SYSTEM_POINTER_SIZE));
        let mut resume = Label::new();
        MacroAssembler::push_register(masm, CONTEXT_REGISTER);
        MacroAssembler::push_operand(masm, {
            rt::local!(v = Operand::construct(target_stack_reg, StackMemory::arg_buffer_offset() as i32));
            *v
        });
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::prepare_call_c_function(masm, 9);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[4], tag);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[5], cont);
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                target_stack_reg,
            );
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, SYSTEM_POINTER_SIZE));
                    *v
                },
                arg_buffer_reg,
            );
            Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, *sig_op);
            Assembler::movq::<Operand, Register>(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 2 * SYSTEM_POINTER_SIZE));
                    *v
                },
                SCRATCH_REGISTER,
            );
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], RSP);
            MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[2], RBP);
            Assembler::leaq(masm as *mut Assembler, (*C_ARG_REGS.p())[3], Operand::new(&raw mut resume, 0));
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_switch_wasmfx_stack(),
                9,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
        }
        let mut ok = Label::new();
        // Standard jump_if macro does a 32bit compare, not 64bit.
        Assembler::testq_register::<Register>(masm as *mut Assembler, RETURN_REGISTER0, RETURN_REGISTER0);
        Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut ok, LabelDistance::Far);
        // No handler found.
        MacroAssembler::drop(masm, 1); // Drop the pushed arg buffer.
        MacroAssembler::pop(masm, CONTEXT_REGISTER); // Retrieve saved context.
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::tail_call_builtin(masm, builtin::ThrowWasmTrapSuspend);
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
        let target_stack = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(0);
        MacroAssembler::move_register(masm, target_stack, RETURN_REGISTER0);
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(1);
        MacroAssembler::pop(masm, arg_buffer); // Retrieve pushed arg buffer.
        MacroAssembler::pop(masm, SCRATCH_REGISTER); // Discard saved context.
        load_jump_buffer(masm, target_stack, true);
        MacroAssembler::trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::move_register(
            masm,
            RETURN_REGISTER0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::get_register_parameter_i32_2(1),
        );
        MacroAssembler::leave_frame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret(
            masm as *mut Assembler,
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
        let arg_buffer = StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::get_register_parameter_i32(0);
        let active_stack = RBX;
        MacroAssembler::load_root_relative(masm, active_stack, IsolateData::active_stack_offset());
        let parent = RCX;
        MacroAssembler::move_operand_register(masm, parent, {
            rt::local!(v = Operand::construct(active_stack, STACK_PARENT_OFFSET));
            *v
        });
        switch_stacks(
            masm,
            ExternalReference::wasm_return_wasmfx_stack(),
            parent,
            std::ptr::null_mut::<Label>(),
            NO_REG,
            initializer_list::<Register> {
                __begin: &[parent, arg_buffer] as *const [Register; 2] as *const Register,
                __size: 2,
            },
        );
        load_jump_buffer(masm, parent, true);
        MacroAssembler::trap(masm);
    }

    pub unsafe fn WasmOnStackReplace(masm: *mut MacroAssembler) {
        rt::local!(osr_target_slot = Operand::construct(RBP, -OSR_TARGET_OFFSET));
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, SCRATCH_REGISTER, *osr_target_slot);
        MacroAssembler::move_operand_isize(masm, *osr_target_slot, 0);
        Assembler::jmp_register(masm as *mut Assembler, SCRATCH_REGISTER, false);
    }
}

pub const OLD_SP_REGISTER: Register = R12;

pub unsafe fn switch_to_the_central_stack_if_needed(masm: *mut MacroAssembler, r12_stack_slot_index: i32) {
    // Store r12 value on the stack to restore on exit from the builtin.
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        exit_frame_stack_slot_operand(r12_stack_slot_index.wrapping_mul(SYSTEM_POINTER_SIZE)),
        R12,
    );
    // OLD_SP_REGISTER used as a switch flag, if it is zero - no switch performed
    // if it is not zero, it contains old sp value.
    MacroAssembler::move_(masm, OLD_SP_REGISTER, 0);
    // Using arg1-2 regs as temporary registers, because they will be rewritten
    // before exiting to native code anyway.
    let mut do_not_need_to_switch = Label::new();
    Assembler::cmpb_operand_operand_immediate(
        masm as *mut Assembler,
        MacroAssembler::as_mem_operand(masm, IsolateFieldId::IsOnCentralStackFlag),
        Immediate::new(0),
    );
    Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut do_not_need_to_switch, LabelDistance::Far);
    // Perform switching to the central stack.

    Assembler::movq::<Register, Register>(masm as *mut Assembler, OLD_SP_REGISTER, RSP);
    let central_stack_sp = (*C_ARG_REGS.p())[1];
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        Assembler::pushq(masm as *mut Assembler, ARGC_INPUT);
        MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
        MacroAssembler::move_register(masm, (*C_ARG_REGS.p())[1], OLD_SP_REGISTER);
        MacroAssembler::prepare_call_c_function(masm, 2);
        MacroAssembler::call_c_function(
            masm,
            ExternalReference::wasm_switch_to_the_central_stack(),
            2,
            SetIsolateDataSlots::No,
            std::ptr::null_mut::<Label>(),
        );
        Assembler::movq::<Register, Register>(masm as *mut Assembler, central_stack_sp, RETURN_REGISTER0);
        Assembler::popq(masm as *mut Assembler, ARGC_INPUT);
    }
    Assembler::subq_ps::<Register, Immediate>(
        masm as *mut Assembler,
        central_stack_sp,
        Immediate::new(RETURN_ADDRESS_SLOT_OFFSET),
    );
    Assembler::movq::<Register, Register>(masm as *mut Assembler, RSP, central_stack_sp);
    // rsp should be aligned by 16 bytes,
    // but it is not guaranteed for stored SP.
    MacroAssembler::align_stack_pointer(masm);
    // Update the sp saved in the frame.
    // It will be used to calculate the callee pc during GC.
    // The pc is going to be on the new stack segment, so rewrite it here.
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RBP, ExitFrameConstants::SP_OFFSET));
            *v
        },
        RSP,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut do_not_need_to_switch);
}

pub const ARGC_INPUT: Register = RAX;

pub const RETURN_ADDRESS_SLOT_OFFSET: i32 = 1 * SYSTEM_POINTER_SIZE;

pub unsafe fn switch_from_the_central_stack_if_needed(masm: *mut MacroAssembler, r12_stack_slot_index: i32) {
    let mut no_stack_change = Label::new();
    MacroAssembler::cmpq(masm, OLD_SP_REGISTER, 0);
    Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut no_stack_change, LabelDistance::Far);
    Assembler::movq::<Register, Register>(masm as *mut Assembler, RSP, OLD_SP_REGISTER);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
        Assembler::pushq(masm as *mut Assembler, RETURN_REGISTER0);
        Assembler::pushq(masm as *mut Assembler, RETURN_REGISTER1);
        MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
        MacroAssembler::prepare_call_c_function(masm, 1);
        MacroAssembler::call_c_function(
            masm,
            ExternalReference::wasm_switch_from_the_central_stack(),
            1,
            SetIsolateDataSlots::No,
            std::ptr::null_mut::<Label>(),
        );
        Assembler::popq(masm as *mut Assembler, RETURN_REGISTER1);
        Assembler::popq(masm as *mut Assembler, RETURN_REGISTER0);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut no_stack_change);
    // Restore previous value of r12.
    Assembler::movq::<Register, Operand>(
        masm as *mut Assembler,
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
        check!(result_size == 1 || result_size == 2, c"result_size == 1 || result_size == 2");
        // TODO(422994386): At the moment, all C++ code expects to run unsandboxed.
        // In the future, we should be able to also run C++ builtins and runtime
        // functions in sandboxed execution mode. At that point, we'll either need a
        // dedicated c_entry variants for switching out of sandboxed execution mode or
        // we'll need to perform the mode switch at the start of the CPP function.
        // The latter is only possible if we do not want/need to eventually require
        // going through dedicated trampoline builtins for switching the sandboxing
        // mode, so that needs to be taken into account.
        MacroAssembler::exit_sandbox(masm);
        // This builtins transitions out of sandboxed execution mode.
        MacroAssemblerBase::set_sandboxing_mode_for_current_builtin(
            masm as *mut MacroAssemblerBase,
            CodeSandboxingMode::Unsandboxed,
        );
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
        let _cmp = cmp_le_impl_i32(result_size, MAX_REGISTER_RESULT_SIZE);
        rt::check!(_cmp, v8_fatal, c"result_size <= kMaxRegisterResultSize");
        let r12_spill_slot = reserved_stack_slots - 1;
        MacroAssembler::enter_exit_frame(
            masm,
            reserved_stack_slots,
            if builtin_exit_frame { StackFrame::BUILTIN_EXIT } else { StackFrame::EXIT },
        );
        // For --prof, see TickSample::IncludeCEntryFrame.
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::CFunction),
            RBX,
        );
        // Set up argv in a callee-saved register. It is reused below so it must be
        // retained across the C call. In case of ArgvMode::Register, r15 has
        // already been set by the caller.
        if matches!(argv_mode, ArgvMode::Stack) {
            let offset = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP - RECEIVER_ON_STACK_SIZE;
            Assembler::leaq(masm as *mut Assembler, ARGV_REGISTER, {
                rt::local!(v = Operand::construct_with_index(RBP, RAX, ScaleFactor::times_system_pointer_size, offset));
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
        if FlagValues::DEBUG_CODE.to_bool() {
            MacroAssembler::check_stack_alignment(masm);
        }
        // Call C function. The arguments object will be created by stubs declared by
        // DECLARE_RUNTIME_FUNCTION().
        if result_size <= MAX_REGISTER_RESULT_SIZE {
            // Pass a pointer to the Arguments object as the first argument.
            // Return result in single register (rax), or a register pair (rax, rdx).
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[0], RAX); // argc.
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[1], ARGV_REGISTER); // argv.
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[2], ExternalReference::isolate_address());
        } else {
            unreachable!();
        }
        Assembler::call_register(masm as *mut Assembler, RBX);
        // Result is in rax or rdx:rax - do not destroy these registers!

        // Check result for exception sentinel.
        let mut exception_returned = Label::new();
        // The returned value may be a trusted object, living outside of the main
        // pointer compression cage, so we need to use full pointer comparison here.
        MacroAssembler::compare_root_register(masm, RAX, RootIndex::Exception, ComparisonMode::FullPointer);
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut exception_returned, LabelDistance::Far);
        if switch_to_central_stack {
            switch_from_the_central_stack_if_needed(masm, r12_spill_slot);
        }
        // Check that there is no exception, otherwise we
        // should have returned the exception sentinel.
        if FlagValues::DEBUG_CODE.to_bool() {
            let mut okay = Label::new();
            MacroAssembler::load_root(masm, SCRATCH_REGISTER, RootIndex::TheHoleValue);
            Assembler::cmp_tagged::<Register, Operand>(
                masm as *mut Assembler,
                SCRATCH_REGISTER,
                MacroAssembler::as_mem_operand(masm, IsolateFieldId::Exception),
            );
            Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut okay, LabelDistance::Near);
            Assembler::int3(masm as *mut Assembler);
            Assembler::bind(masm as *mut Assembler, &raw mut okay);
        }
        MacroAssembler::leave_exit_frame(masm);
        if matches!(argv_mode, ArgvMode::Stack) {
            // Drop arguments and the receiver from the caller stack.
            MacroAssembler::pop_return_address_to(masm, RCX);
            Assembler::leaq(masm as *mut Assembler, RSP, {
                rt::local!(v = Operand::construct(ARGV_REGISTER, RECEIVER_ON_STACK_SIZE));
                *v
            });
            MacroAssembler::push_return_address_from(masm, RCX);
        }
        MacroAssembler::enter_sandbox(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        // Handling of exception.
        Assembler::bind(masm as *mut Assembler, &raw mut exception_returned);
        // Ask the runtime for help to determine the handler. This will set rax to
        // contain the current exception, don't clobber it.
        let find_handler = ExternalReference::create_function_id(FunctionId::UnwindAndFindExceptionHandler);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::move_(masm, (*C_ARG_REGS.p())[0], 0); // argc.
            MacroAssembler::move_(masm, (*C_ARG_REGS.p())[1], 0); // argv.
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[2], ExternalReference::isolate_address());
            MacroAssembler::prepare_call_c_function(masm, 3);
            MacroAssembler::call_c_function(
                masm,
                find_handler,
                3,
                SetIsolateDataSlots::No,
                std::ptr::null_mut::<Label>(),
            );
        }
        MacroAssembler::enter_sandbox(masm);
        // Retrieve the handler context, SP and FP.
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RSI,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::PendingHandlerContext),
        );
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RSP,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::PendingHandlerSP),
        );
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RBP,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::PendingHandlerFP),
        );
        // If the handler is a JS frame, restore the context to the frame. Note that
        // the context will be set to (rsi == 0) for non-JS frames.
        let mut skip = Label::new();
        Assembler::testq_register::<Register>(masm as *mut Assembler, RSI, RSI);
        Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut skip, LabelDistance::Near);
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, StandardFrameConstants::CONTEXT_OFFSET));
                *v
            },
            RSI,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut skip);
        // Clear c_entry_fp, like we do in `leave_exit_frame`.
        MacroAssembler::move_operand_isize(masm, MacroAssembler::as_mem_operand(masm, IsolateFieldId::CEntryFP), 0);
        // Compute the handler entry address and jump to it.
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RDI,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::PendingHandlerEntrypoint),
        );
        Assembler::jmp_register(masm as *mut Assembler, RDI, false);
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
        let frame_base = WasmHandleStackOverflowDescriptor::frame_base_register();
        let gap = WasmHandleStackOverflowDescriptor::gap_register();
        let parameter_slots_size = WasmHandleStackOverflowDescriptor::parameter_slots_size_register();
        {
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[5], parameter_slots_size);
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[3], gap);
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[1], RSP);
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[2], frame_base);
            Assembler::subq_ps::<Register, Register>(
                masm as *mut Assembler,
                (*C_ARG_REGS.p())[2],
                (*C_ARG_REGS.p())[1],
            );
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[4], RBP);
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            Assembler::pushq(masm as *mut Assembler, (*C_ARG_REGS.p())[3]);
            MacroAssembler::prepare_call_c_function(masm, 6);
            MacroAssembler::move_external_reference(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_grow_stack(),
                6,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
            Assembler::popq(masm as *mut Assembler, gap);
        }
        let mut call_runtime = Label::new();
        // wasm_grow_stack returns zero if it cannot grow a stack.
        Assembler::testq_register::<Register>(masm as *mut Assembler, RETURN_REGISTER0, RETURN_REGISTER0);
        Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut call_runtime, LabelDistance::Near);
        // Calculate old FP - SP offset to adjust FP accordingly to new SP.
        Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, RBP, RSP);
        Assembler::addq::<Register, Register>(masm as *mut Assembler, RBP, RETURN_REGISTER0);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RSP, RETURN_REGISTER0);
        Assembler::ret(masm as *mut Assembler, 0);
        // If wasm_grow_stack returns zero, interruption or stack overflow
        // should be handled by runtime call.
        {
            Assembler::bind(masm as *mut Assembler, &raw mut call_runtime);
            Assembler::movq::<Register, Operand>(masm as *mut Assembler, WASM_IMPLICIT_ARG_REGISTER, {
                rt::local!(v = Operand::construct(RBP, WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET));
                *v
            });
            MacroAssembler::load_tagged_field(
                masm,
                CONTEXT_REGISTER,
                field_operand(WASM_IMPLICIT_ARG_REGISTER, WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32),
            );
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            MacroAssembler::enter_frame(masm, StackFrame::INTERNAL);
            MacroAssembler::smi_tag(masm, gap);
            Assembler::pushq(masm as *mut Assembler, gap);
            MacroAssembler::call_runtime(masm, FunctionId::WasmStackGuard);
            MacroAssembler::leave_frame(masm, StackFrame::INTERNAL);
            Assembler::ret(masm as *mut Assembler, 0);
        }
    }

    pub unsafe fn WasmReturnFromSegment(masm: *mut MacroAssembler) {
        let mut gp_saves = RegListBase::<Register>::new();
        for r in rt::values_in(GP_RETURN_REGISTERS.p()) {
            RegListBase::<Register>::set(&raw mut gp_saves, r);
        }
        let mut fp_saves = RegListBase::<XMMRegister>::new();
        for r in rt::values_in(FP_RETURN_REGISTERS.p()) {
            RegListBase::<XMMRegister>::set(&raw mut fp_saves, r);
        }
        MacroAssembler::push_all(masm, gp_saves);
        MacroAssembler::push_all_xmm_register(masm, fp_saves, SIMD128_SIZE);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL));
            let saved_size = (gp_saves.count() as i32)
                .wrapping_mul(SYSTEM_POINTER_SIZE)
                .wrapping_add((fp_saves.count() as i32).wrapping_mul(SIMD128_SIZE));
            Assembler::leaq(masm as *mut Assembler, (*C_ARG_REGS.p())[1], {
                rt::local!(v = Operand::construct(RSP, saved_size));
                *v
            });
            MacroAssembler::prepare_call_c_function(masm, 2);
            MacroAssembler::load_address(masm, (*C_ARG_REGS.p())[0], ExternalReference::isolate_address());
            MacroAssembler::call_c_function(
                masm,
                ExternalReference::wasm_shrink_stack(),
                2,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBP, RETURN_REGISTER0);
        MacroAssembler::pop_all_xmm_register(masm, fp_saves, SIMD128_SIZE);
        MacroAssembler::pop_all(masm, gp_saves);
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RSP, RBP);
        Assembler::popq(masm as *mut Assembler, RBP);
        Assembler::ret(masm as *mut Assembler, 0);
    }

    pub unsafe fn DoubleToI(masm: *mut MacroAssembler) {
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
        Assembler::pushq(masm as *mut Assembler, RCX);
        Assembler::pushq(masm as *mut Assembler, scratch1);
        Assembler::pushq(masm as *mut Assembler, save_reg);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, scratch1, *mantissa_operand);
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            masm as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            *mantissa_operand,
        );
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RCX, *exponent_operand);
        Assembler::andl_register::<Immediate>(
            masm as *mut Assembler,
            RCX,
            Immediate::new(HeapNumber::EXPONENT_MASK as i32),
        );
        Assembler::shrl_register(masm as *mut Assembler, RCX, Immediate::new(HeapNumber::EXPONENT_SHIFT));
        Assembler::leal(masm as *mut Assembler, result_reg, {
            rt::local!(v = Operand::construct(RCX, -HeapNumber::EXPONENT_BIAS));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(
            masm as *mut Assembler,
            result_reg,
            Immediate::new(HeapNumber::MANTISSA_BITS),
        );
        Assembler::j(masm as *mut Assembler, Condition::below, &raw mut process_64_bits, LabelDistance::Near);
        // Result is entirely in lower 32-bits of mantissa
        let delta = HeapNumber::EXPONENT_BIAS + Double::PHYSICAL_SIGNIFICAND_SIZE;
        Assembler::subl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(delta));
        Assembler::xorl_register::<Register>(masm as *mut Assembler, result_reg, result_reg);
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(31));
        Assembler::j(masm as *mut Assembler, Condition::above, &raw mut done, LabelDistance::Near);
        Assembler::shll_cl_register(masm as *mut Assembler, scratch1);
        Assembler::jmp(masm as *mut Assembler, &raw mut check_negative, LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut process_64_bits);
        MacroAssembler::cvttsd2siq(masm, result_reg, SCRATCH_DOUBLE_REG);
        Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Near);
        // If the double was negative, negate the integer result.
        Assembler::bind(masm as *mut Assembler, &raw mut check_negative);
        Assembler::movl::<Register, Register>(masm as *mut Assembler, result_reg, scratch1);
        Assembler::negl(masm as *mut Assembler, result_reg);
        Assembler::cmpl::<Operand, Immediate>(masm as *mut Assembler, *exponent_operand, Immediate::new(0));
        Assembler::cmovl(masm as *mut Assembler, Condition::greater, result_reg, scratch1);
        // Restore registers
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::movl::<Operand, Register>(masm as *mut Assembler, return_operand, result_reg);
        Assembler::popq(masm as *mut Assembler, save_reg);
        Assembler::popq(masm as *mut Assembler, scratch1);
        Assembler::popq(masm as *mut Assembler, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
    }

    // TODO(jgruber): Instead of explicitly setting up implicit_args on the stack
    // in CallApiCallback, we could use the calling convention to set up the stack
    // correctly in the first place.
    //
    // TODO(jgruber): I suspect that most of CallApiCallback could be implemented
    // as a C++ trampoline, vastly simplifying the assembly implementation.

    pub unsafe fn CallApiCallbackImpl(masm: *mut MacroAssembler, mode: CallApiCallbackMode) {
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

        let function_callback_info_arg = (*C_ARG_REGS.p())[0];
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

        MacroAssembler::store_root_relative(
            masm,
            IsolateData::topmost_script_having_context_offset(),
            topmost_script_having_context,
        );
        MacroAssembler::pop_return_address_to(masm, scratch);
        MacroAssembler::load_address(masm, SCRATCH_REGISTER, ExternalReference::isolate_address());
        MacroAssembler::push_register(masm, func_templ); // TARGET_INDEX
        MacroAssembler::push_register(masm, CONTEXT_REGISTER); // CONTEXT_INDEX
        MacroAssembler::push_root(masm, RootIndex::UndefinedValue); // RETURN_VALUE_INDEX
        MacroAssembler::push_register(masm, SCRATCH_REGISTER); // ISOLATE_INDEX
        MacroAssembler::push_return_address_from(masm, scratch);
        if matches!(mode, CallApiCallbackMode::Generic) {
            {
                api_function_address = reassign_register::<Register>(&raw mut topmost_script_having_context);
            }
            MacroAssembler::load_external_pointer_field(
                masm,
                api_function_address,
                field_operand(func_templ, offset_of!(FunctionTemplateInfo, callback) as i32),
                TagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
                scratch,
                IsolateRootLocation::InRootRegister,
            );
        }
        MacroAssembler::enter_exit_frame(
            masm,
            ApiCallbackExitFrameConstants::get_extra_slots_count_from(),
            StackFrame::API_CALLBACK_EXIT,
        );
        rt::local!(argc_operand = Operand::construct(RBP, ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET));
        // ARGC_INDEX
        // TODO(ishell): pass JSParameterCount(argc) to simplify things on the
        // caller end.
        Assembler::movq::<Operand, Register>(masm as *mut Assembler, *argc_operand, argc);
        AssemblerBase::record_comment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8::FunctionCallback's argument.".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1242_VALUE.p() }),
        );
        Assembler::leaq(masm as *mut Assembler, function_callback_info_arg, {
            rt::local!(v = Operand::construct(RBP, ApiCallbackExitFrameConstants::FUNCTION_CALLBACK_INFO_OFFSET));
            *v
        });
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
            name_arg = (*C_ARG_REGS.p())[0];
            value_arg = (*C_ARG_REGS.p())[1];
            property_callback_info_arg = (*C_ARG_REGS.p())[2];
        } else {
            // getter(Local<Name>, const PropertyCallbackInfo<void>&);
            name_arg = (*C_ARG_REGS.p())[0];
            property_callback_info_arg = (*C_ARG_REGS.p())[1];
        }
        // |name| is already in the required register.
        let _cmp = cmp_eq_impl_register(name_arg, CallApiGetterDescriptor::name_register());
        rt::check!(_cmp, v8_fatal, c"name_arg == CallApiGetterDescriptor::NameRegister()");
        let _cmp = cmp_eq_impl_register(name_arg, CallApiSetterDescriptor::name_register());
        rt::check!(_cmp, v8_fatal, c"name_arg == CallApiSetterDescriptor::NameRegister()");
        // |callback| is allowed to clash with |value_arg| because the latter
        // will be used only after the former is no longer necessary.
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
        MacroAssembler::pop_return_address_to(masm, scratch);
        MacroAssembler::load_address(masm, SCRATCH_REGISTER, ExternalReference::isolate_address());
        MacroAssembler::push_register(masm, callback); // CALLBACK_INFO_INDEX
        MacroAssembler::push_root(masm, default_value); // RETURN_VALUE_INDEX
        MacroAssembler::push_register(masm, SCRATCH_REGISTER); // ISOLATE_INDEX
        MacroAssembler::push_return_address_from(masm, scratch);
        // Context register must not clash with the registers used so far.
        MacroAssembler::enter_exit_frame(
            masm,
            ApiAccessorExitFrameConstants::get_extra_slots_count_from(),
            StackFrame::API_NAMED_ACCESSOR_EXIT,
        );
        // At this point the context register is allowed to be corrupted, it will
        // be restored by leave_exit_frame.
        if FlagValues::DEBUG_CODE.to_bool() {
            Assembler::movq::<Register, Immediate>(
                masm as *mut Assembler,
                CONTEXT_REGISTER,
                Immediate::new(ZAP_VALUE as i32),
            );
        }
        // PROPERTY_KEY_INDEX
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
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
        Assembler::leaq(masm as *mut Assembler, property_callback_info_arg, {
            rt::local!(v = Operand::construct(RBP, ApiAccessorExitFrameConstants::PROPERTY_CALLBACK_INFO_OFFSET));
            *v
        });
        // name_arg = Local<Name>(&name), which is &args_array[PROPERTY_KEY_INDEX].
        Assembler::movq::<Register, Register>(masm as *mut Assembler, name_arg, property_callback_info_arg);
        if for_setter {
            // value_arg = Local<Value>(&value), which is &args[VALUE_INDEX].
            const { assert!(PropertyCallbackArguments::VALUE_INDEX != 0) };
            Assembler::leaq(masm as *mut Assembler, value_arg, {
                rt::local!(
                    v = Operand::construct(
                        property_callback_info_arg,
                        PropertyCallbackArguments::VALUE_INDEX * SYSTEM_POINTER_SIZE
                    )
                );
                *v
            });
        }
        AssemblerBase::record_comment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Load api_function_address".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_882_VALUE.p() }),
        );
        let api_function_address = callback;
        let no_thunk_arg = NO_REG;
        let thunk_ref: ExternalReference;
        if for_interceptor {
            if for_setter {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_setter_callback();
                }
                MacroAssembler::load_external_pointer_field(
                    masm,
                    api_function_address,
                    field_operand(callback, offset_of!(InterceptorInfo, setter) as i32),
                    TagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                    SCRATCH_REGISTER,
                    IsolateRootLocation::InRootRegister,
                );
            } else {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_getter_callback();
                }
                MacroAssembler::load_external_pointer_field(
                    masm,
                    api_function_address,
                    field_operand(callback, offset_of!(InterceptorInfo, getter) as i32),
                    TagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                    SCRATCH_REGISTER,
                    IsolateRootLocation::InRootRegister,
                );
            }
        } else {
            {
                thunk_ref = ExternalReference::invoke_accessor_getter_callback();
            }
            MacroAssembler::load_external_pointer_field(
                masm,
                api_function_address,
                field_operand(callback, offset_of!(AccessorInfo, getter) as i32),
                TagRange::new(ACCESSOR_INFO_GETTER_TAG),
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
        let use_stack_space_constant: *mut Operand = std::ptr::null_mut::<Operand>();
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
        Assembler::int3(masm as *mut Assembler); // Unused on this architecture.
    }
}

pub unsafe fn generate_deoptimization_entry(masm: *mut MacroAssembler, deopt_kind: DeoptimizeKind) {
    MacroAssembler::exit_sandbox(masm);
    // This builtins transitions out of sandboxed execution mode.
    MacroAssemblerBase::set_sandboxing_mode_for_current_builtin(
        masm as *mut MacroAssemblerBase,
        CodeSandboxingMode::Unsandboxed,
    );
    // Save all xmm (simd / double) registers, they will later be copied to the
    // deoptimizer's FrameDescription.
    MacroAssembler::allocate_stack_space_i32(masm, XMM_REGS_SIZE);
    let config = RegisterConfiguration::default();
    let mut i: i32 = 0;
    while i < RegisterConfiguration::num_allocatable_simd128_registers(config) {
        let code = RegisterConfiguration::get_allocatable_simd128_code(config, i);
        let xmm_reg = RegisterBase::<XMMRegister>::from_code(code as i8);
        let offset = code.wrapping_mul(SIMD128_SIZE);
        Assembler::movdqu(
            masm as *mut Assembler,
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
        Assembler::pushq(masm as *mut Assembler, RegisterBase::<Register>::from_code(i as i8));
    }
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        MacroAssembler::as_mem_operand(masm, IsolateFieldId::CEntryFP),
        RBP,
    );
    // Get the address of the location in the code object
    // and compute the fp-to-sp delta in register arg5.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, (*C_ARG_REGS.p())[2], {
        rt::local!(v = Operand::construct(RSP, CURRENT_OFFSET_TO_RETURN_ADDRESS));
        *v
    });
    // Load the fp-to-sp-delta.
    Assembler::leaq(masm as *mut Assembler, (*C_ARG_REGS.p())[3], {
        rt::local!(v = Operand::construct(RSP, CURRENT_OFFSET_TO_PARENT_SP));
        *v
    });
    Assembler::subq_ps::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[3], RBP);
    Assembler::negq(masm as *mut Assembler, (*C_ARG_REGS.p())[3]);
    // Allocate a new deoptimizer object.
    MacroAssembler::prepare_call_c_function(masm, 5);
    MacroAssembler::move_(masm, RAX, 0);
    let mut context_check = Label::new();
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RDI, {
        rt::local!(v = Operand::construct(RBP, CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET));
        *v
    });
    MacroAssembler::jump_if_smi(masm, RDI, &raw mut context_check, LabelDistance::Far);
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
        *v
    });
    Assembler::bind(masm as *mut Assembler, &raw mut context_check);
    Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[0], RAX);
    MacroAssembler::move_(masm, (*C_ARG_REGS.p())[1], deopt_kind as isize);
    // r8 is C_ARG_REGS[4] on Linux.
    MacroAssembler::load_address(masm, R8, ExternalReference::isolate_address());
    {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        MacroAssembler::call_c_function(
            masm,
            ExternalReference::new_deoptimizer_function(),
            5,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }
    // Preserve deoptimizer object in register rax and get the input
    // frame descriptor pointer.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::input_offset()));
        *v
    });
    // Fill in the input registers.
    let mut i = NUM_REGISTERS as i32 - 1;
    while i >= 0 {
        let offset = i.wrapping_mul(SYSTEM_POINTER_SIZE).wrapping_add(FrameDescription::registers_offset());
        MacroAssembler::pop_quad(masm, {
            rt::local!(v = Operand::construct(RBX, offset));
            *v
        });
        i -= 1;
    }
    // Fill in the xmm (simd / double) input registers.
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    for i in 0..NUM_REGISTERS as i32 {
        let dst_offset = (i * SIMD128_SIZE).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_xmm_register(masm as *mut Assembler, SCRATCH_DOUBLE_REG, {
            rt::local!(v = Operand::construct(RSP, i * SIMD128_SIZE));
            *v
        });
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBX, dst_offset));
                *v
            },
            SCRATCH_DOUBLE_REG,
        );
    }
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(XMM_REGS_SIZE));
    // Mark the stack as not iterable for the CPU profiler which won't be able to
    // walk the stack without the return address.
    Assembler::movb_operand_immediate(
        masm as *mut Assembler,
        MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::StackIsIterable),
        Immediate::new(0),
    );
    // Remove the return address from the stack.
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(PC_ON_STACK_SIZE));
    // Compute a pointer to the unwinding limit in register rcx; that is
    // the first stack slot not part of the input frame.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RCX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_size_offset()));
        *v
    });
    Assembler::addq::<Register, Register>(masm as *mut Assembler, RCX, RSP);
    // Unwind the stack down to - but not including - the unwinding
    // limit and copy the contents of the activation frame to the input
    // frame description.
    Assembler::leaq(masm as *mut Assembler, RDX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_content_offset()));
        *v
    });
    let mut pop_loop_header = Label::new();
    Assembler::jmp(masm as *mut Assembler, &raw mut pop_loop_header, LabelDistance::Far);
    let mut pop_loop = Label::new();
    Assembler::bind(masm as *mut Assembler, &raw mut pop_loop);
    MacroAssembler::pop_operand(masm, {
        rt::local!(v = Operand::construct(RDX, 0));
        *v
    });
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(size_of::<isize>() as i32));
    Assembler::bind(masm as *mut Assembler, &raw mut pop_loop_header);
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RCX, RSP);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut pop_loop, LabelDistance::Far);
    // Compute the output frame in the deoptimizer.
    Assembler::pushq(masm as *mut Assembler, RAX);
    MacroAssembler::prepare_call_c_function(masm, 2);
    Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[0], RAX);
    MacroAssembler::load_address(masm, (*C_ARG_REGS.p())[1], ExternalReference::isolate_address());
    {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        MacroAssembler::call_c_function(
            masm,
            ExternalReference::compute_output_frames_function(),
            2,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }
    Assembler::popq(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RSP, {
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
    Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::output_count_offset()));
        *v
    });
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
        rt::local!(v = Operand::construct(RAX, Deoptimizer::output_offset()));
        *v
    });
    Assembler::leaq(masm as *mut Assembler, RDX, {
        rt::local!(v = Operand::construct_with_index(RAX, RDX, ScaleFactor::times_system_pointer_size, 0));
        *v
    });
    Assembler::jmp(masm as *mut Assembler, &raw mut outer_loop_header, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut outer_push_loop);
    // Inner loop state: rbx = current FrameDescription*, rcx = loop index.
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RBX, {
        rt::local!(v = Operand::construct(RAX, 0));
        *v
    });
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RCX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::frame_size_offset()));
        *v
    });
    Assembler::jmp(masm as *mut Assembler, &raw mut inner_loop_header, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut inner_push_loop);
    Assembler::subq_ps::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(size_of::<isize>() as i32));
    MacroAssembler::push_operand(masm, {
        rt::local!(
            v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_1, FrameDescription::frame_content_offset())
        );
        *v
    });
    Assembler::bind(masm as *mut Assembler, &raw mut inner_loop_header);
    Assembler::testq_register::<Register>(masm as *mut Assembler, RCX, RCX);
    Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut inner_push_loop, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(SYSTEM_POINTER_SIZE));
    Assembler::bind(masm as *mut Assembler, &raw mut outer_loop_header);
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RAX, RDX);
    Assembler::j(masm as *mut Assembler, Condition::below, &raw mut outer_push_loop, LabelDistance::Far);
    // Push pc and continuation from the last output frame.
    MacroAssembler::push_quad(masm, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::pc_offset()));
        *v
    });
    Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
        rt::local!(v = Operand::construct(RBX, FrameDescription::continuation_offset()));
        *v
    });
    // Skip pushing the continuation if it is zero. This is used as a marker for
    // wasm deopts that do not use a builtin call to finish the deopt.
    let mut push_registers = Label::new();
    Assembler::testq_register::<Register>(masm as *mut Assembler, RAX, RAX);
    Assembler::j(masm as *mut Assembler, Condition::zero, &raw mut push_registers, LabelDistance::Far);
    MacroAssembler::push_register(masm, RAX);
    Assembler::bind(masm as *mut Assembler, &raw mut push_registers);
    // Push the registers from the last output frame.
    for i in 0..NUMBER_OF_REGISTERS {
        let r = RegisterBase::<Register>::from_code(i as i8);
        // Do not restore rsp and SCRATCH_REGISTER.
        if r.base.eq(RSP.base) || r.base.eq(SCRATCH_REGISTER.base) {
            continue;
        }
        let offset = (i * SYSTEM_POINTER_SIZE).wrapping_add(FrameDescription::registers_offset());
        MacroAssembler::push_quad(masm, {
            rt::local!(v = Operand::construct(RBX, offset));
            *v
        });
    }
    generate_restore_frame_description_registers(masm, RBX);
    Assembler::movb_operand_immediate(
        masm as *mut Assembler,
        MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::StackIsIterable),
        Immediate::new(1),
    );
    MacroAssembler::enter_sandbox(masm);
    // Return to the continuation point.
    Assembler::ret(masm as *mut Assembler, 0);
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
        generate_deoptimization_entry(masm, DeoptimizeKind::Eager);
    }

    pub unsafe fn DeoptimizationEntry_Lazy(masm: *mut MacroAssembler) {
        generate_deoptimization_entry(masm, DeoptimizeKind::Lazy);
    }

    pub unsafe fn DeoptimizationEntry_LazyAfterFastCall(masm: *mut MacroAssembler) {
        // We get here directly after returning from a call to an API function from
        // generated code. As such, we'll have left sandboxed execution mode for the
        // call but haven't yet entered it again. Do so now.
        MacroAssembler::enter_sandbox(masm);
        // The deoptimizer may have been triggered right after the return of a fast
        // API call. In that case, exception handling and possible stack unwinding
        // did not happen yet.
        // We check here if a there is a pending exception by comparing the
        // exception stored in the isolate with the no-exception sentinel
        // (the_hole_value). If there is an exception, we call PropagateException to
        // trigger stack unwinding.
        let mut no_exception = Label::new();
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            RAX,
            MacroAssembler::as_mem_operand(masm, IsolateFieldId::Exception),
        );
        MacroAssembler::compare_root_register(masm, RAX, RootIndex::TheHoleValue, ComparisonMode::Default);
        Assembler::j(masm as *mut Assembler, Condition::equal, &raw mut no_exception, LabelDistance::Far);
        MacroAssembler::enter_frame(masm, StackFrame::INTERNAL);
        let callee_save_registers = RegListBase::<Register> { regs: 61448, _of: std::marker::PhantomData };
        let callee_save_fp_registers = RegListBase::<XMMRegister>::new();
        MacroAssembler::push_all_xmm_register(masm, callee_save_fp_registers, STACK_SAVED_SAVED_FP_SIZE);
        MacroAssembler::push_all(masm, callee_save_registers);
        MacroAssembler::move_(masm, CONTEXT_REGISTER, Context::NO_CONTEXT as isize);
        // We have to reset IsolateData::fast_c_call_caller_fp(), because otherwise
        // the  stack unwinder thinks that we are still within the fast C call.
        if FlagValues::DEBUG_CODE.to_bool() {
            Assembler::movq::<Register, Operand>(
                masm as *mut Assembler,
                RAX,
                MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::FastCCallCallerFP),
            );
            Assembler::testq_register::<Register>(masm as *mut Assembler, RAX, RAX);
        }
        Assembler::movq::<Operand, Immediate>(
            masm as *mut Assembler,
            MacroAssembler::external_reference_as_operand(masm, IsolateFieldId::FastCCallCallerFP),
            Immediate::new(0),
        );
        MacroAssembler::call_runtime(masm, FunctionId::PropagateException);
        MacroAssembler::pop_all(masm, callee_save_registers);
        MacroAssembler::pop_all_xmm_register(masm, callee_save_fp_registers, STACK_SAVED_SAVED_FP_SIZE);
        MacroAssembler::leave_frame(masm, StackFrame::INTERNAL);
        MacroAssembler::tail_call_builtin(masm, builtin::DeoptimizationEntry_Lazy);
        Assembler::bind(masm as *mut Assembler, &raw mut no_exception);
        // LINT.IfChange(DeoptAfterFastCallSetReturnValue)
        // Deoptimization expects that the return value of the API call is in the
        // return register. As we only allow deoptimization if the return type is
        // void, the return value is always `undefined`.
        // TODO(crbug.com/418936518): Handle the return value in an actual
        // deoptimization continuation.
        MacroAssembler::load_root(masm, RETURN_REGISTER0, RootIndex::UndefinedValue);
        // LINT.ThenChange()
        MacroAssembler::tail_call_builtin(masm, builtin::DeoptimizationEntry_Lazy);
    }

    /// If there is baseline code on the shared function info, converts an
    /// interpreter frame into a baseline frame and continues execution in baseline
    /// code. Otherwise execution continues with bytecode.
    pub unsafe fn InterpreterOnStackReplacement_ToBaseline(masm: *mut MacroAssembler) {
        let mut start = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut start);
        // Get function from the frame.
        let closure = RDI;
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, closure, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        // Get the InstructionStream object from the shared function info.
        let code_obj = RBX;
        let shared_function_info = code_obj;
        MacroAssembler::load_tagged_field(
            masm,
            shared_function_info,
            field_operand(closure, offset_of!(JSFunction, shared_function_info) as i32),
        );
        reset_shared_function_info_age(masm, shared_function_info);
        MacroAssembler::load_trusted_pointer_field(
            masm,
            code_obj,
            field_operand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data) as i32),
            TagRange::new(CODE_TRUSTED_POINTER_TAG),
            SCRATCH_REGISTER,
        );
        // For OSR entry it is safe to assume we always have baseline code.
        if FlagValues::DEBUG_CODE.to_bool() {
            MacroAssembler::is_object_type(masm, code_obj, instance_types::CODE_TYPE, SCRATCH_REGISTER);
        }
        assert_code_is_baseline(masm, code_obj, R11);
        // Load the feedback cell and feedback vector.
        let mut feedback_cell = R8;
        let mut feedback_vector = R11;
        MacroAssembler::load_tagged_field(
            masm,
            feedback_cell,
            field_operand(closure, offset_of!(JSFunction, feedback_cell) as i32),
        );
        MacroAssembler::load_tagged_field(
            masm,
            feedback_vector,
            field_operand(feedback_cell, offset_of!(FeedbackCell, value) as i32),
        );
        let mut install_baseline_code = Label::new();
        // Check if feedback vector is valid. If not, call prepare for baseline to
        // allocate it.
        MacroAssembler::is_object_type(masm, feedback_vector, instance_types::FEEDBACK_VECTOR_TYPE, SCRATCH_REGISTER);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut install_baseline_code, LabelDistance::Far);
        // Save bytecode offset from the stack frame.
        MacroAssembler::smi_untag_unsigned_with_src(masm, INTERPRETER_BYTECODE_OFFSET_REGISTER, {
            rt::local!(v = Operand::construct(RBP, InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP));
            *v
        });
        // Replace bytecode offset with feedback cell.
        const {
            assert!(InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP == BaselineFrameConstants::FEEDBACK_CELL_FROM_FP)
        };
        Assembler::movq::<Operand, Register>(
            masm as *mut Assembler,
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
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP));
                *v
            },
            feedback_vector,
        );
        feedback_vector = NO_REG;
        // Compute baseline pc for bytecode offset.
        let get_baseline_pc = R11;
        MacroAssembler::load_address(
            masm,
            get_baseline_pc,
            ExternalReference::baseline_pc_for_next_executed_bytecode(),
        );
        Assembler::subq_ps::<Register, Immediate>(
            masm as *mut Assembler,
            INTERPRETER_BYTECODE_OFFSET_REGISTER,
            Immediate::new(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG),
        );
        // Get bytecode array from the stack frame.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, INTERPRETER_BYTECODE_ARRAY_REGISTER, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        Assembler::pushq(masm as *mut Assembler, INTERPRETER_ACCUMULATOR_REGISTER);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            MacroAssembler::prepare_call_c_function(masm, 3);
            Assembler::movq::<Register, Register>(masm as *mut Assembler, (*C_ARG_REGS.p())[0], code_obj);
            Assembler::movq::<Register, Register>(
                masm as *mut Assembler,
                (*C_ARG_REGS.p())[1],
                INTERPRETER_BYTECODE_OFFSET_REGISTER,
            );
            Assembler::movq::<Register, Register>(
                masm as *mut Assembler,
                (*C_ARG_REGS.p())[2],
                INTERPRETER_BYTECODE_ARRAY_REGISTER,
            );
            MacroAssembler::call_c_function_register(
                masm,
                get_baseline_pc,
                3,
                SetIsolateDataSlots::Yes,
                std::ptr::null_mut::<Label>(),
                CodeSandboxingMode::Unsandboxed,
            );
        }
        MacroAssembler::load_code_instruction_start(masm, code_obj, code_obj, JS_ENTRYPOINT_TAG);
        Assembler::addq::<Register, Register>(masm as *mut Assembler, code_obj, RETURN_REGISTER0);
        Assembler::popq(masm as *mut Assembler, INTERPRETER_ACCUMULATOR_REGISTER);
        generate_osr_entry(masm, code_obj);
        MacroAssembler::trap(masm); // Unreachable.
        Assembler::bind(masm as *mut Assembler, &raw mut install_baseline_code);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL));
            Assembler::pushq(masm as *mut Assembler, INTERPRETER_ACCUMULATOR_REGISTER);
            MacroAssembler::push_register(masm, closure);
            MacroAssembler::call_runtime_with_num_arguments(masm, FunctionId::InstallBaselineCode, 1);
            Assembler::popq(masm as *mut Assembler, INTERPRETER_ACCUMULATOR_REGISTER);
        }
        // Retry from the start after installing baseline code.
        Assembler::jmp(masm as *mut Assembler, &raw mut start, LabelDistance::Far);
    }

    pub unsafe fn RestartFrameTrampoline(masm: *mut MacroAssembler) {
        generate_call_to_adapt_shadow_stack_for_deopt(masm, true);
        Heap::set_deopt_pc_offset_after_adapt_shadow_stack_i32(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        // Restart the current frame:
        // - Look up current function on the frame.
        // - Leave the frame.
        // - Restart the frame by calling the function.

        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RDI, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RAX, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // If the actual argument count for the previous invocation is smaller than
        // the formal parameter count then use the latter as the actual argument
        // count for the next invocation instead of the former.
        // This approach avoids dropping adapted parameters for simplicity while
        // keeping the caller stack balanced after the call.
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, RCX, {
            rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP));
            *v
        });
        Assembler::movzxwq::<Operand>(
            masm as *mut Assembler,
            RCX,
            field_operand(RCX, offset_of!(BytecodeArray, parameter_size) as i32),
        );
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RAX, RCX);
        Assembler::cmovq(masm as *mut Assembler, Condition::LessThan, RAX, RCX);
        MacroAssembler::leave_frame(masm, StackFrame::INTERPRETED);
        // The arguments are already in the stack, but we might need to adapt them
        // if the function signature changed.
        MacroAssembler::invoke_function(masm, RDI, NO_REG, RAX, InvokeType::Jump, ArgumentAdaptionMode::Adapt);
    }
}
