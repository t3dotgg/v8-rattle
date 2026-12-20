// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/x64/builtins-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    PointerCompressionIsEnabled, TagRange, kAccessorInfoGetterTag, kApiNamedPropertyGetterCallbackTag,
    kApiNamedPropertySetterCallbackTag, kFunctionTemplateInfoCallbackTag, kHeapObjectTag, kNullAddress,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_31f13, reverse_iterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_InstanceType_Label_ptr_Distance;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::bit_field::{
    BitField_bool_0_1_u8, BitField_bool_23_1, BitField_bool_5_1, BitField_bool_5_1_u8, BitField_bool_6_1,
    BitField_u32_0_3_u8,
};
use crate::src::base::iterator::{base_Reversed_T_104_367cd, base_Reversed_T_104_8ff35};
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::double::Double;
use crate::src::builtins::builtins::{
    Builtin, Builtins, Builtins_CallOrConstructMode, Builtins_ForwardWhichFrame,
    Builtins_InterpreterEntryTrampolineMode, Generate, builtins_call_or_construct_mode, builtins_forward_which_frame,
    builtins_interpreter_entry_trampoline_mode,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_5b856, __Cr_source_location___impl_value_beae5,
    __Cr_source_location___impl_value_db8da,
};
use crate::src::builtins::copies::src::base::iterator::Reversed_const_initializer_list_Register;
use crate::src::builtins::copies::src::base::logging::CmpEQImpl_Register_ref_Register_ref;
use crate::src::builtins::copies::src::codegen::x64::macro_assembler_x64::{
    MacroAssembler_DecodeField_BitField_CodeKind_0_4_mask, MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift,
    MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask,
    MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift,
};
use crate::src::builtins::copies::src::codegen::x64::register_x64::ReassignRegister_Register;
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::codegen::assembler::{AssemblerBase, SlotDescriptor};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::external_reference::{ExternalReference, op_eq};
use crate::src::codegen::interface_descriptors::{
    BaselineOutOfLinePrologueDescriptor, CallApiCallbackGenericDescriptor, CallApiCallbackOptimizedDescriptor,
    CallApiGetterDescriptor, CallApiSetterDescriptor, OnStackReplacementDescriptor, RunMicrotasksDescriptor,
    StaticCallInterfaceDescriptor, WasmFXResumeDescriptor, WasmFXResumeThrowDescriptor, WasmFXResumeThrowRefDescriptor,
    WasmFXReturnDescriptor, WasmFXSuspendDescriptor, WasmFXSwitchDescriptor, WasmHandleStackOverflowDescriptor,
    WasmJSToWasmWrapperDescriptor, WriteBarrierDescriptor,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::macro_assembler::{
    AllowExternalCallThatCantCauseGC, FrameScope, NoRootArrayScope, argument_adaption_mode, comparison_mode,
    invoke_type, jump_mode, read_only_check, set_isolate_data_slots, smi_check,
};
use crate::src::codegen::macro_assembler_base::{HardAbortScope, MacroAssemblerBase};
use crate::src::codegen::register::{AddArgumentPaddingSlots, AreAliased_Register_Register_Register};
use crate::src::codegen::register_base::{RegisterBase, kNumRegisters};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_Iterator_, RegListBase_ReverseIterator};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, kStackSavedSavedFPSize,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Immediate, Operand, above, above_equal, below, below_equal, equal, greater, greater_equal, kGreaterThan,
    kLessThan, kUnsignedGreaterThanEqual, less, less_equal, not_equal, not_zero, times_1, times_system_pointer_size,
    times_tagged_size, zero,
};
use crate::src::codegen::x64::macro_assembler_x64::{
    CallApiFunctionAndReturn, ExitFrameStackSlotOperand, FieldMemOperand, FieldOperand, FieldOperand_Register,
    FieldOperand_TaggedRegister, MacroAssembler, StackArgumentsAccessor, macro_assembler_isolate_root_location,
    macro_assembler_push_array_order, stack_limit_kind,
};
use crate::src::codegen::x64::register_x64::{
    Register, TaggedRegister, XMMRegister, kCArgRegs, kContextRegister, kInterpreterAccumulatorRegister,
    kInterpreterBytecodeArrayRegister, kInterpreterBytecodeOffsetRegister, kInterpreterDispatchTableRegister,
    kJSFunctionRegister, kJavaScriptCallArgCountRegister, kJavaScriptCallCodeStartRegister,
    kJavaScriptCallDispatchHandleRegister, kJavaScriptCallExtraArg1Register, kJavaScriptCallNewTargetRegister,
    kJavaScriptCallTargetRegister, kPtrComprCageBaseRegister, kReturnRegister0, kReturnRegister1, kRootRegister,
    kScratchDoubleReg, kScratchRegister, kWasmImplicitArgRegister, kWasmTrapHandlerFaultAddressRegister, no_reg, r10,
    r11, r12, r13, r14, r15, r8, r9, rax, rbp, rbx, rcx, rdi, rdx, rsi, rsp,
};
use crate::src::common::globals::{
    ArgvMode, CallApiCallbackMode, ConvertReceiverMode, DeoptimizeKind, InterpreterPushArgsMode, JSParameterCount,
    argv_mode, call_api_callback_mode, convert_receiver_mode, deoptimize_kind, interpreter_push_args_mode, kByteSize,
    kDoubleSize, kFunctionEntryBytecodeOffset, kJSArgcReceiverSlots, kPCOnStackSize, kSimd128Size, kSystemPointerSize,
    kSystemPointerSizeLog2, kTaggedSize, kZapValue, save_fp_regs_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_description::FrameDescription;
use crate::src::execution::frame_constants::{
    ApiAccessorExitFrameConstants, ApiCallbackExitFrameConstants, BaselineFrameConstants,
    BuiltinContinuationFrameConstants, CommonFrameConstants, ConstructFrameConstants, ExitFrameConstants,
    FastConstructFrameConstants, InterpreterFrameConstants, JSToWasmWrapperFrameConstants, StandardFrameConstants,
    TypedFrameConstants, UnoptimizedFrameConstants, WasmFrameConstants, WasmJspiFrameConstants,
};
use crate::src::execution::frames::{StackFrame, StackFrame_Type};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::execution::x64::frame_constants_x64::{
    EntryFrameConstants, WasmDebugBreakFrameConstants, WasmDebugBreakFrameConstants_kPushedFpRegs_,
    WasmDebugBreakFrameConstants_kPushedGpRegs_, WasmLiftoffSetupFrameConstants,
};
use crate::src::flags::flags::FlagValues;
use crate::src::gen_::intl_wasm::interface_descriptors::{
    FulfillPromiseDescriptor, RejectPromiseDescriptor, WasmThrowRefDescriptor,
};
use crate::src::heap::heap::Heap;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_bb52};
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::code_entrypoint_tag::kJSEntrypointTag;
use crate::src::sandbox::code_sandboxing_mode::code_sandboxing_mode;
use crate::src::sandbox::trusted_pointer_tag::{kCodeTrustedPointerTag, kWasmSuspenderTrustedPointerTag};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::baseline::liftoff_assembler_defs::kLiftoffFrameSetupFunctionReg;
use crate::src::wasm::module_instantiate::{Promise, kNoPromise, kPromise, kStressSwitch};
use crate::src::wasm::stacks::{StackMemory, kStackFpOffset, kStackParentOffset, kStackPcOffset, kStackSpOffset};
use crate::src::wasm::wasm_constants::kOSRTargetOffset;
use crate::src::wasm::wasm_linkage::{kFpParamRegisters, kFpReturnRegisters, kGpParamRegisters, kGpReturnRegisters};
use crate::src::wasm::wasm_objects::{
    OnResume, WasmImportData, WasmResumeData, WasmSuspenderObject, WasmTrustedInstanceData, on_resume,
};
use rt::offset_of;

impl Generate {
    // For interpreter_entry_return_pc_offset. TODO(jkummerow): Drop.

    pub unsafe fn Adaptor(masm: *mut MacroAssembler, formal_parameter_count: i32, address: usize) {
        MacroAssembler::CodeEntry(masm);
        MacroAssembler::LoadAddress(
            masm,
            kJavaScriptCallExtraArg1Register,
            ExternalReference::Create_usize(address, ExternalReference::BUILTIN_CALL),
        );
        MacroAssembler::TailCallBuiltin(masm, Builtins::AdaptorWithBuiltinExitFrame(formal_parameter_count));
    }
}

pub const kReceiverOnStackSize: i32 = kSystemPointerSize;

pub type ArgumentsElementType = i32;
pub mod arguments_element_type {
    /// Push arguments as they are.
    pub const kRaw: i32 = 0;
    /// Dereference arguments before pushing.
    pub const kHandle: i32 = 1;
}

pub unsafe fn Generate_PushArguments(
    masm: *mut MacroAssembler,
    array: Register,
    argc: Register,
    scratch: Register,
    element_type: ArgumentsElementType,
) {
    let counter = scratch;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    Assembler::leaq_Register_Operand(masm as *mut Assembler, counter, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, argc, -kJSArgcReceiverSlots);
        *v_1
    });
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut entry, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    rt::local!(value, Operand);
    Operand::ctor_Register_Register_ScaleFactor_i32(value, array, counter, times_system_pointer_size, 0);
    if element_type == arguments_element_type::kHandle {
        Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, *value);
        {
            rt::local!(t_2, Operand);
            Operand::ctor_Register_i32(t_2, kScratchRegister, 0);
            *value = *t_2;
        }
    }
    MacroAssembler::Push(masm, *value);
    Assembler::bind(masm as *mut Assembler, &raw mut entry);
    Assembler::decq_Register(masm as *mut Assembler, counter);
    Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, &raw mut loop_, Label::kNear);
}

pub unsafe fn Generate_JSBuiltinsConstructStubHelper(masm: *mut MacroAssembler) {
    // ----------- S t a t e -------------
    //  -- rax: number of arguments
    //  -- rdi: constructor function
    //  -- rdx: new target
    //  -- rsi: context
    // -----------------------------------

    let mut stack_overflow = Label::new();
    MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kFar);
    // Enter a construct frame.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::CONSTRUCT, SourceLocation::new()));
        // Preserve the incoming parameters on the stack.
        MacroAssembler::Push_Register(masm, rsi);
        MacroAssembler::Push_Register(masm, rax);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // InvokeFunction.

        // Set up pointer to first argument (skip receiver).
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, CommonFrameConstants::kFixedFrameSizeAboveFp + kSystemPointerSize);
            *v_1
        });
        // Copy arguments to the expression stack.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        Generate_PushArguments(masm, rbx, rax, rcx, arguments_element_type::kRaw);
        // The receiver for the builtin/api call.
        MacroAssembler::PushRoot(masm, root_index::kTdzHoleValue);
        // Call the function.
        // rax: number of arguments (untagged)
        // rdi: constructor function
        // rdx: new target
        MacroAssembler::InvokeFunction(masm, rdi, rdx, rax, invoke_type::kCall, argument_adaption_mode::kAdapt);
        // Restore arguments count from the frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, ConstructFrameConstants::kLengthOffset);
            *v_2
        });
        // Leave construct frame.
    }
    // Remove caller arguments from the stack and return.
    MacroAssembler::DropArguments_Register(masm, rbx, rcx);
    Assembler::ret_(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    {
        let _scope_2 = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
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
pub unsafe fn Generate_CallToAdaptShadowStackForDeopt(masm: *mut MacroAssembler, add_jump: bool) {}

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

        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        // Enter a construct frame.
        MacroAssembler::EnterFrame(masm, StackFrame::CONSTRUCT);
        let mut post_instantiation_deopt_entry = Label::new();
        let mut not_create_implicit_receiver = Label::new();
        // Preserve the incoming parameters on the stack.
        MacroAssembler::Push_Register(masm, rsi);
        MacroAssembler::Push_Register(masm, rax);
        MacroAssembler::Push_Register(masm, rdi);
        MacroAssembler::PushRoot(masm, root_index::kTheHoleValue);
        MacroAssembler::Push_Register(masm, rdx);
        // ----------- S t a t e -------------
        //  --         sp[0*kSystemPointerSize]: new target
        //  --         sp[1*kSystemPointerSize]: padding
        //  -- rdi and sp[2*kSystemPointerSize]: constructor function
        //  --         sp[3*kSystemPointerSize]: argument count
        //  --         sp[4*kSystemPointerSize]: context
        // -----------------------------------

        let shared_function_info = TaggedRegister::new(rbx);
        MacroAssembler::LoadTaggedField_TaggedRegister(
            masm,
            shared_function_info,
            FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        Assembler::movl_Register_Operand(
            masm as *mut Assembler,
            rbx,
            FieldOperand_TaggedRegister(shared_function_info, offset_of!(SharedFunctionInfo, flags_) as i32),
        );
        MacroAssembler::DecodeField::<
            { MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift },
            { MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask },
        >(masm, rbx);
        MacroAssembler::JumpIfIsInRange(
            masm,
            rbx,
            function_kind::kDefaultDerivedConstructor as u32,
            function_kind::kDerivedConstructor as u32,
            &raw mut not_create_implicit_receiver,
            Label::kNear,
        );
        // If not derived class constructor: Allocate the new receiver object.
        MacroAssembler::CallBuiltin(masm, builtin::FastNewObject);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry, Label::kNear);
        // Else: use TdzHoleValue as receiver for constructor call
        Assembler::bind(masm as *mut Assembler, &raw mut not_create_implicit_receiver);
        MacroAssembler::LoadRoot(masm, rax, root_index::kTdzHoleValue);
        // ----------- S t a t e -------------
        //  -- rax                          implicit receiver
        //  -- Slot 4 / sp[0*kSystemPointerSize]  new target
        //  -- Slot 3 / sp[1*kSystemPointerSize]  padding
        //  -- Slot 2 / sp[2*kSystemPointerSize]  constructor function
        //  -- Slot 1 / sp[3*kSystemPointerSize]  number of arguments
        //  -- Slot 0 / sp[4*kSystemPointerSize]  context
        // -----------------------------------
        Assembler::bind(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry);
        // Restore new target.
        MacroAssembler::Pop_Register(masm, rdx);
        // Push the allocated receiver to the stack.
        MacroAssembler::Push_Register(masm, rax);
        // We need two copies because we may have to return the original one
        // and the calling conventions dictate that the called function pops the
        // receiver. The second copy is pushed after the arguments, we saved in r8
        // since rax needs to store the number of arguments before
        // InvokingFunction.
        Assembler::movq_Register_Register(masm as *mut Assembler, r8, rax);
        // Set up pointer to first argument (skip receiver).
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, CommonFrameConstants::kFixedFrameSizeAboveFp + kSystemPointerSize);
            *v_1
        });
        // Restore constructor function and argument count.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rdi, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, ConstructFrameConstants::kConstructorOffset);
            *v_2
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, ConstructFrameConstants::kLengthOffset);
            *v_3
        });
        // Check if we have enough stack space to push all arguments.
        // Argument count in rax.
        let mut stack_overflow = Label::new();
        MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kFar);
        // TODO(victorgomes): When the arguments adaptor is completely removed, we
        // should get the formal parameter count and copy the arguments in its
        // correct position (including any undefined), instead of delaying this to
        // InvokeFunction.

        // Copy arguments to the expression stack.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        Generate_PushArguments(masm, rbx, rax, rcx, arguments_element_type::kRaw);
        // Push implicit receiver.
        MacroAssembler::Push_Register(masm, r8);
        // Call the function.
        MacroAssembler::InvokeFunction(masm, rdi, rdx, rax, invoke_type::kCall, argument_adaption_mode::kAdapt);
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
        let kResultCheckDistance = Label::kNear;
        MacroAssembler::JumpIfNotRoot(
            masm,
            rax,
            root_index::kUndefinedValue,
            &raw mut check_result,
            kResultCheckDistance,
        );
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        Assembler::bind(masm as *mut Assembler, &raw mut use_receiver);
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0 * kSystemPointerSize);
            *v_4
        });
        MacroAssembler::JumpIfRoot(masm, rax, root_index::kTdzHoleValue, &raw mut do_throw, kResultCheckDistance);
        Assembler::bind(masm as *mut Assembler, &raw mut leave_and_return);
        // Restore the arguments count.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rbp, ConstructFrameConstants::kLengthOffset);
            *v_5
        });
        MacroAssembler::LeaveFrame(masm, StackFrame::CONSTRUCT);
        // Remove caller arguments from the stack and return.
        MacroAssembler::DropArguments_Register(masm, rbx, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        Assembler::bind(masm as *mut Assembler, &raw mut check_result);
        MacroAssembler::JumpIfSmi(masm, rax, &raw mut use_receiver, Label::kNear);
        // Check if the type of the result is not an object in the ECMA sense.
        MacroAssembler::JumpIfJSAnyIsNotPrimitive(
            masm,
            rax,
            rcx,
            &raw mut leave_and_return,
            Label::kNear,
            kUnsignedGreaterThanEqual,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut use_receiver, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut do_throw);
        // Restore context from the frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rsi, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rbp, ConstructFrameConstants::kContextOffset);
            *v_6
        });
        MacroAssembler::CallRuntime(masm, Runtime::kThrowConstructorReturnedNonObject);
        // We don't return here.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        // Restore the context from the frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rsi, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rbp, ConstructFrameConstants::kContextOffset);
            *v_7
        });
        MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        // Since the address below is returned into instead of being called directly,
        // special code to get that address on the shadow stack is necessary to avoid
        // a security exception.
        Generate_CallToAdaptShadowStackForDeopt(masm, false);
        // Deoptimizer enters here.
        Heap::SetConstructStubCreateDeoptPCOffset(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut post_instantiation_deopt_entry, Label::kNear);
    }

    pub unsafe fn JSBuiltinsConstructStub(masm: *mut MacroAssembler) { Generate_JSBuiltinsConstructStubHelper(masm); }

    pub unsafe fn ConstructedNonConstructable(masm: *mut MacroAssembler) {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        MacroAssembler::Push_Register(masm, rdi);
        MacroAssembler::CallRuntime(masm, Runtime::kThrowConstructedNonConstructable);
    }
}

/// Called with the native C calling convention. The corresponding function
/// signature is either:
///   using JSEntryFunction = GeneratedCode<Address(
///       Address root_register_value, Address new_target, Address target,
///       Address receiver, intptr_t argc, Address** argv)>;
/// or
///   using JSEntryFunction = GeneratedCode<Address(
///       Address root_register_value, MicrotaskQueue* microtask_queue)>;
pub unsafe fn Generate_JSEntryVariant(masm: *mut MacroAssembler, type_: StackFrame_Type, entry_trampoline: Builtin) {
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
        AssemblerBase::RecordCfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c".cfi_startproc".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        );
        Assembler::pushq_Register(masm as *mut Assembler, rbp);
        Assembler::movq_Register_Register(masm as *mut Assembler, rbp, rsp);
        // The layout of the stack at this point is:
        // [rbp + 8]  : Return address of JSEntry back to C++ (Invoke).
        // [rbp]      : Saved rbp of the caller (Invoke).
        //
        // We lock the CFA to rbp + 16.
        // We tell GDB that the saved rbp is at cfa - 16 (which is [rbp]).
        AssemblerBase::RecordCfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c".cfi_def_cfa rbp, 16".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
        );
        AssemblerBase::RecordCfi(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c".cfi_offset rbp, -16".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
        );
        // Push the stack frame type.
        MacroAssembler::Push_Immediate(masm, Immediate::new(StackFrame::TypeToMarker(type_)));
        // Reserve a slot for the context. It is filled after the root register has
        // been set up.
        MacroAssembler::AllocateStackSpace(masm, kSystemPointerSize);
        // Save callee-saved registers (X64/X32/Win64 calling conventions).
        Assembler::pushq_Register(masm as *mut Assembler, r12);
        Assembler::pushq_Register(masm as *mut Assembler, r13);
        Assembler::pushq_Register(masm as *mut Assembler, r14);
        Assembler::pushq_Register(masm as *mut Assembler, r15);
        Assembler::pushq_Register(masm as *mut Assembler, rbx);
        // Initialize the root register.
        // C calling convention. The first argument is passed in kCArgRegs[0].
        Assembler::movq_Register_Register(masm as *mut Assembler, kRootRegister, (*kCArgRegs.p())[0]);
        // Initialize the pointer cage base register.
        MacroAssembler::LoadRootRelative(masm, kPtrComprCageBaseRegister, IsolateData::cage_base_offset());
    }
    // Save copies of the top frame descriptor on the stack.
    let c_entry_fp_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kCEntryFP);
    const { assert!(EntryFrameConstants::kNextExitFrameFPOffset == -3 * kSystemPointerSize + -5 * kSystemPointerSize) };
    MacroAssembler::Push(masm, c_entry_fp_operand);
    // Clear c_entry_fp, now we've pushed its previous value to the stack.
    // If the c_entry_fp is not already zero and we don't clear it, the
    // StackFrameIteratorForProfiler will assume we are executing C++ and miss
    // the JS frames on top.
    // Do the same for the fast C call fp and pc.
    MacroAssembler::Move(masm, c_entry_fp_operand, 0);
    let fast_c_call_fp_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kFastCCallCallerFP);
    MacroAssembler::Push(masm, fast_c_call_fp_operand);
    MacroAssembler::Move(masm, fast_c_call_fp_operand, 0);
    let fast_c_call_pc_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kFastCCallCallerPC);
    MacroAssembler::Push(masm, fast_c_call_pc_operand);
    MacroAssembler::Move(masm, fast_c_call_pc_operand, 0);
    // Store the context address in the previously-reserved slot.
    let context_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kContext);
    Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, context_operand);
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, Generate_JSEntryVariant_kOffsetToContextSlot);
            *v_1
        },
        kScratchRegister,
    );
    // If this is the outermost JS call, set js_entry_sp value.
    let js_entry_sp_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kJSEntrySP);
    Assembler::movq_Register_Operand(masm as *mut Assembler, rax, js_entry_sp_operand);
    Assembler::testq_Register_Register(masm as *mut Assembler, rax, rax);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut not_outermost_js, Label::kFar);
    MacroAssembler::Push_Immediate(masm, Immediate::new(StackFrame::OUTERMOST_JSENTRY_FRAME as i32));
    Assembler::movq_Register_Register(masm as *mut Assembler, rax, rbp);
    Assembler::movq_Operand_Register(masm as *mut Assembler, js_entry_sp_operand, rax);
    let mut cont = Label::new();
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut cont, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut not_outermost_js);
    MacroAssembler::Push_Immediate(masm, Immediate::new(StackFrame::INNER_JSENTRY_FRAME as i32));
    Assembler::bind(masm as *mut Assembler, &raw mut cont);
    // Jump to a faked try block that does the invoke, with a faked catch
    // block that sets the exception.
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut invoke, Label::kFar);
    MacroAssembler::BindExceptionHandler(masm, &raw mut handler_entry);
    // Exception handlers are always invoked in sandboxed execution mode, but
    // this code runs unsandboxed, so here we need to manually ExitSandbox().
    MacroAssembler::ExitSandbox(masm);
    // Store the current pc as the handler offset. It's used later to create the
    // handler table.
    Builtins::SetJSEntryHandlerOffset(
        Isolate::builtins(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        handler_entry.pos(),
    );
    // Caught exception: Store result (exception) in the exception
    // field in the JSEnv and return a failure sentinel.
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        MacroAssembler::AsMemOperand(masm, isolate_field_id::kException),
        rax,
    );
    MacroAssembler::LoadRoot(masm, rax, root_index::kException);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut exit, Label::kFar);
    // Invoke: Link this frame into the handler chain.
    Assembler::bind(masm as *mut Assembler, &raw mut invoke);
    MacroAssembler::PushStackHandler(masm);
    // Invoke the function by calling through JS entry trampoline builtin and
    // pop the faked function when we return.
    MacroAssembler::CallBuiltin(masm, entry_trampoline);
    // Unlink this frame from the handler chain.
    MacroAssembler::PopStackHandler(masm);
    Assembler::bind(masm as *mut Assembler, &raw mut exit);
    // Check if the current stack frame is marked as the outermost JS frame.
    MacroAssembler::Pop_Register(masm, rbx);
    Assembler::cmpq_Register_Immediate(
        masm as *mut Assembler,
        rbx,
        Immediate::new(StackFrame::OUTERMOST_JSENTRY_FRAME as i32),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut not_outermost_js_2, Label::kFar);
    MacroAssembler::Move(masm, js_entry_sp_operand, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut not_outermost_js_2);
    // Restore the top frame descriptor from the stack.
    MacroAssembler::Pop(masm, MacroAssembler::AsMemOperand(masm, isolate_field_id::kFastCCallCallerPC));
    MacroAssembler::Pop(masm, MacroAssembler::AsMemOperand(masm, isolate_field_id::kFastCCallCallerFP));
    MacroAssembler::Pop(masm, c_entry_fp_operand);
    Assembler::popq_Register(masm as *mut Assembler, rbx);
    Assembler::popq_Register(masm as *mut Assembler, r15);
    Assembler::popq_Register(masm as *mut Assembler, r14);
    Assembler::popq_Register(masm as *mut Assembler, r13);
    Assembler::popq_Register(masm as *mut Assembler, r12);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(2 * kSystemPointerSize)); // remove markers
    // Restore frame pointer and return.
    Assembler::popq_Register(masm as *mut Assembler, rbp);
    Assembler::ret_(masm as *mut Assembler, 0);
    AssemblerBase::RecordCfi(
        masm as *mut AssemblerBase,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c".cfi_endproc".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    );
}

pub const Generate_JSEntryVariant_kOffsetToContextSlot: i32 = -2 * kSystemPointerSize;

impl Generate {
    pub unsafe fn JSEntry(masm: *mut MacroAssembler) {
        Generate_JSEntryVariant(masm, StackFrame::ENTRY, builtin::JSEntryTrampoline);
    }

    pub unsafe fn JSConstructEntry(masm: *mut MacroAssembler) {
        Generate_JSEntryVariant(masm, StackFrame::CONSTRUCT_ENTRY, builtin::JSConstructEntryTrampoline);
    }

    pub unsafe fn JSRunMicrotasksEntry(masm: *mut MacroAssembler) {
        Generate_JSEntryVariant(masm, StackFrame::ENTRY, builtin::RunMicrotasksTrampoline);
    }
}

pub unsafe fn Generate_JSEntryTrampolineHelper(masm: *mut MacroAssembler, is_construct: bool) {
    // Expects six C++ function parameters.
    // - Address root_register_value
    // - Address new_target (tagged Object pointer)
    // - Address function (tagged JSFunction pointer)
    // - Address receiver (tagged Object pointer)
    // - intptr_t argc
    // - Address** argv (pointer to array of tagged Object pointers)
    // (see Handle::Invoke in execution.cc).

    // This builtins transitions into sandboxed execution mode.
    // TODO(350324877): here EnterSandbox doesn't need to preserve all registers.
    MacroAssembler::EnterSandbox(masm);
    MacroAssemblerBase::SetSandboxingModeForCurrentBuiltin(
        masm as *mut MacroAssemblerBase,
        code_sandboxing_mode::kSandboxed,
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

        Assembler::movq_Register_Register(masm as *mut Assembler, rdi, (*kCArgRegs.p())[2]);
        MacroAssembler::Move_Register_Register(masm, rdx, (*kCArgRegs.p())[1]);
        // rdi : function
        // rdx : new_target

        // Clear the context before we push it when entering the internal frame.
        MacroAssembler::Move_Register_isize(masm, rsi, 0);
        // Enter an internal frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        // Setup the context (we need to use the caller context from the isolate).
        let context_operand = MacroAssembler::AsMemOperand(masm, isolate_field_id::kContext);
        Assembler::movq_Register_Operand(masm as *mut Assembler, rsi, context_operand);
        // Push the function onto the stack.
        MacroAssembler::Push_Register(masm, rdi);
        // Load the number of arguments and setup pointer to the arguments.
        Assembler::movq_Register_Register(masm as *mut Assembler, rax, r8);
        Assembler::movq_Register_Register(masm as *mut Assembler, rbx, r9);
        Assembler::movq_Register_Register(masm as *mut Assembler, r9, (*kCArgRegs.p())[3]); // Temporarily saving the receiver.
        // Current stack contents:
        // [rsp + kSystemPointerSize]     : Internal frame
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
        MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kNear);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut enough_stack_space, Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut enough_stack_space);
        // Copy arguments to the stack.
        // Register rbx points to array of pointers to handle locations.
        // Push the values of these handles.
        // rbx: Pointer to start of arguments.
        // rax: Number of arguments.
        Generate_PushArguments(masm, rbx, rax, rcx, arguments_element_type::kHandle);
        // Push the receiver.
        MacroAssembler::Push_Register(masm, r9);
        // Invoke the builtin code.
        let builtin: Builtin =
            if is_construct { builtin::Construct } else { Builtins::Call(convert_receiver_mode::kAny) };
        MacroAssembler::CallBuiltin(masm, builtin);
        // Exit the internal frame. Notice that this also removes the empty
        // context and the function left on the stack by the code
        // invocation.
    }
    // TODO(350324877): here ExitSandbox doesn't need to preserve all registers.
    MacroAssembler::ExitSandbox(masm);
    Assembler::ret_(masm as *mut Assembler, 0);
}

impl Generate {
    pub unsafe fn JSEntryTrampoline(masm: *mut MacroAssembler) { Generate_JSEntryTrampolineHelper(masm, false); }

    pub unsafe fn JSConstructEntryTrampoline(masm: *mut MacroAssembler) {
        Generate_JSEntryTrampolineHelper(masm, true);
    }

    pub unsafe fn RunMicrotasksTrampoline(masm: *mut MacroAssembler) {
        // kCArgRegs[1]: microtask_queue
        Assembler::movq_Register_Register(
            masm as *mut Assembler,
            RunMicrotasksDescriptor::MicrotaskQueueRegister(),
            (*kCArgRegs.p())[1],
        );
        MacroAssembler::TailCallBuiltin(masm, builtin::RunMicrotasks);
    }
}

pub unsafe fn AssertCodeIsBaselineAllowClobber(masm: *mut MacroAssembler, code: Register, scratch: Register) {
    // Verify that the code kind is baseline code via the CodeKind.
    Assembler::movl_Register_Operand(masm as *mut Assembler, scratch, FieldOperand(code, Code::kFlagsOffset as i32));
    MacroAssembler::DecodeField::<
        { MacroAssembler_DecodeField_BitField_CodeKind_0_4_shift },
        { MacroAssembler_DecodeField_BitField_CodeKind_0_4_mask },
    >(masm, scratch);
    Assembler::cmpl_Register_Immediate(masm as *mut Assembler, scratch, Immediate::new(code_kind::BASELINE as i32));
    MacroAssembler::SbxCheck(masm, equal, abort_reason::kExpectedBaselineData);
}

pub unsafe fn AssertCodeIsBaseline(masm: *mut MacroAssembler, code: Register, scratch: Register) {
    AssertCodeIsBaselineAllowClobber(masm, code, scratch);
}

pub unsafe fn GetSharedFunctionInfoBytecodeOrBaseline(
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
    MacroAssembler::LoadTrustedUnknownPointerField(
        masm,
        data,
        FieldOperand(sfi, offset_of!(SharedFunctionInfo, trusted_function_data_) as i32),
        scratch1,
        &initializer_list::<tuple_InstanceType_Label_ptr_Distance> {
            __begin_: &[
                tuple_InstanceType_Label_ptr_Distance::new_InstanceType_05d7(
                    instance_types::INTERPRETER_DATA_TYPE,
                    &raw mut is_interpreter_data,
                    Label::kNear,
                ),
                tuple_InstanceType_Label_ptr_Distance::new_InstanceType_05d7(
                    instance_types::BYTECODE_ARRAY_TYPE,
                    &raw mut is_bytecode_array,
                    Label::kNear,
                ),
                tuple_InstanceType_Label_ptr_Distance::new_InstanceType_05d7(
                    instance_types::CODE_TYPE,
                    &raw mut is_code,
                    Label::kNear,
                ),
            ] as *const [tuple_InstanceType_Label_ptr_Distance; 3]
                as *const tuple_InstanceType_Label_ptr_Distance,
            __size_: 3,
        },
        std::ptr::null_mut::<Label>(),
    );
    // Fallthrough means none of the types matched or the field was invalid.
    // The destination register is zeroed.
    Assembler::jmp_Label_ptr(masm as *mut Assembler, is_unavailable, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut is_code);
    AssertCodeIsBaseline(masm, data, scratch1);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, is_baseline, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut is_interpreter_data);
    MacroAssembler::LoadInterpreterDataBytecodeArray(masm, bytecode, data);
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
        MacroAssembler::StoreTaggedField(
            masm,
            FieldOperand(rdx, offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32),
            rax,
        );
        let object = WriteBarrierDescriptor::ObjectRegister();
        MacroAssembler::Move_Register_Register(masm, object, rdx);
        MacroAssembler::RecordWriteField(
            masm,
            object,
            offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            rax,
            WriteBarrierDescriptor::SlotAddressRegister(),
            save_fp_regs_mode::kIgnore,
            smi_check::kInline,
            read_only_check::kInline,
            SlotDescriptor::ForDirectPointerSlot(),
        );
        // Check that rdx is still valid, RecordWrite might have clobbered it.
        // Load suspended function and context.
        MacroAssembler::LoadTaggedField(masm, rdi, FieldOperand(rdx, offset_of!(JSGeneratorObject, function_) as i32));
        MacroAssembler::LoadTaggedField(masm, rsi, FieldOperand(rdi, offset_of!(JSFunction, context_) as i32));
        // Flood function if we are stepping.
        let mut prepare_step_in_if_stepping = Label::new();
        let mut prepare_step_in_suspended_generator = Label::new();
        let mut stepping_prepared = Label::new();
        let debug_hook = ExternalReference::debug_hook_on_function_call_address(MacroAssemblerBase::isolate(
            masm as *const MacroAssemblerBase,
        ));
        let debug_hook_operand =
            MacroAssembler::ExternalReferenceAsOperand_ExternalReference(masm, debug_hook, kScratchRegister);
        Assembler::cmpb_Immediate(masm as *mut Assembler, debug_hook_operand, Immediate::new(0));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut prepare_step_in_if_stepping, Label::kFar);
        // Flood function if we need to continue stepping in the suspended generator.
        let debug_suspended_generator = ExternalReference::debug_suspended_generator_address(
            MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase),
        );
        let debug_suspended_generator_operand = MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
            masm,
            debug_suspended_generator,
            kScratchRegister,
        );
        Assembler::cmpq_Register_Operand(masm as *mut Assembler, rdx, debug_suspended_generator_operand);
        Assembler::j_Label_ptr(
            masm as *mut Assembler,
            equal,
            &raw mut prepare_step_in_suspended_generator,
            Label::kFar,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut stepping_prepared);
        // ----------- S t a t e -------------
        //  -- rdx    : the JSGeneratorObject to resume
        //  -- rdi    : generator function
        //  -- rsi    : generator context
        // -----------------------------------

        let decompr_scratch1 = r8;
        let argc = kJavaScriptCallArgCountRegister;
        let index = r9;
        let return_address = r11;
        let mut params_array = rbx;
        // Compute actual arguments count value as a formal parameter count without
        // receiver, loaded from the dispatch table entry or shared function info.
        Assembler::movl_Register_Operand(
            masm as *mut Assembler,
            r15,
            FieldOperand(rdi, offset_of!(JSFunction, dispatch_handle_) as i32),
        );
        MacroAssembler::LoadEntrypointAndParameterCountFromJSDispatchTable(masm, rcx, argc, r15);
        let mut stack_overflow = Label::new();
        MacroAssembler::StackOverflowCheck(masm, argc, &raw mut stack_overflow, Label::kFar);
        MacroAssembler::PopReturnAddressTo(masm, return_address);
        // Сopy the function arguments from the generator object's register file.
        let mut push_arguments = Label::new();
        let mut done_loop = Label::new();
        let mut loop_ = Label::new();
        // In case the formal parameter count is kDontAdaptArgumentsSentinel the
        // actual arguments count should be set accordingly.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, argc, Immediate::new(JSParameterCount(0)));
        Assembler::j_Label_ptr(masm as *mut Assembler, kGreaterThan, &raw mut push_arguments, Label::kNear);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, argc, Immediate::new(JSParameterCount(0)));
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done_loop, Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut push_arguments);
        MacroAssembler::LoadTaggedField(
            masm,
            params_array,
            FieldOperand(rdx, offset_of!(JSGeneratorObject, parameters_and_registers_) as i32),
        );
        // Exclude receiver.
        Assembler::leal_Register_Operand(masm as *mut Assembler, index, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, argc, -1);
            *v_1
        });
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::decl_Register(masm as *mut Assembler, index);
        Assembler::j_Label_ptr(masm as *mut Assembler, kLessThan, &raw mut done_loop, Label::kNear);
        MacroAssembler::PushTaggedField(
            masm,
            FieldOperand_Register(params_array, index, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
            decompr_scratch1,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut loop_, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut done_loop);
        // Push the receiver.
        MacroAssembler::PushTaggedField(
            masm,
            FieldOperand(rdx, offset_of!(JSGeneratorObject, receiver_) as i32),
            decompr_scratch1,
        );
        // Underlying function needs to have bytecode available.
        if FlagValues::debug_code.to_bool() {
            let mut is_baseline = Label::new();
            let mut is_unavailable = Label::new();
            let mut ok = Label::new();
            let scratch = ReassignRegister_Register(&raw mut params_array);
            MacroAssembler::LoadTaggedField(
                masm,
                scratch,
                FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
            );
            GetSharedFunctionInfoBytecodeOrBaseline(
                masm,
                scratch,
                scratch,
                kScratchRegister,
                &raw mut is_baseline,
                &raw mut is_unavailable,
            );
            Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut ok, Label::kFar);
            Assembler::bind(masm as *mut Assembler, &raw mut is_unavailable);
            MacroAssembler::Abort(masm, abort_reason::kMissingBytecodeArray);
            Assembler::bind(masm as *mut Assembler, &raw mut is_baseline);
            MacroAssembler::IsObjectType(masm, scratch, instance_types::CODE_TYPE, scratch);
            Assembler::bind(masm as *mut Assembler, &raw mut ok);
        }
        // Resume (Ignition/TurboFan) generator object.
        MacroAssembler::PushReturnAddressFrom(masm, return_address);
        // We abuse new.target both to indicate that this is a resume call and to
        // pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructable.
        // Actual arguments count and code start are already initialized above.
        Assembler::jmp_Register(masm as *mut Assembler, rcx, false);
        Assembler::bind(masm as *mut Assembler, &raw mut prepare_step_in_if_stepping);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            MacroAssembler::Push_Register(masm, rdx);
            MacroAssembler::Push_Register(masm, rdi);
            // Push hole as receiver since we do not use it for stepping.
            MacroAssembler::PushRoot(masm, root_index::kTheHoleValue);
            MacroAssembler::CallRuntime(masm, Runtime::kDebugOnFunctionCall);
            MacroAssembler::Pop_Register(masm, rdx);
            MacroAssembler::LoadTaggedField(
                masm,
                rdi,
                FieldOperand(rdx, offset_of!(JSGeneratorObject, function_) as i32),
            );
        }
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut stepping_prepared, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut prepare_step_in_suspended_generator);
        {
            let _scope_2 = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            MacroAssembler::Push_Register(masm, rdx);
            MacroAssembler::CallRuntime(masm, Runtime::kDebugPrepareStepInSuspendedGenerator);
            MacroAssembler::Pop_Register(masm, rdx);
            MacroAssembler::LoadTaggedField(
                masm,
                rdi,
                FieldOperand(rdx, offset_of!(JSGeneratorObject, function_) as i32),
            );
        }
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut stepping_prepared, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        {
            let _scope_3 = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
            Assembler::int3(masm as *mut Assembler); // This should be unreachable.
        }
    }
}

pub unsafe fn LeaveInterpreterFrame(masm: *mut MacroAssembler, scratch1: Register, scratch2: Register) {
    let params_size = scratch1;
    // Get the size of the formal parameters (in bytes).
    Assembler::movq_Register_Operand(masm as *mut Assembler, params_size, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
        *v_1
    });
    Assembler::movzxwl_Register_Operand(
        masm as *mut Assembler,
        params_size,
        FieldOperand(params_size, offset_of!(BytecodeArray, parameter_size_) as i32),
    );
    let actual_params_size = scratch2;
    // Compute the size of the actual parameters (in bytes).
    Assembler::movq_Register_Operand(masm as *mut Assembler, actual_params_size, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, rbp, StandardFrameConstants::kArgCOffset);
        *v_2
    });
    // If actual is bigger than formal, then we should use it to free up the stack
    // arguments.
    Assembler::cmpq_Register_Register(masm as *mut Assembler, params_size, actual_params_size);
    Assembler::cmovq_Register(masm as *mut Assembler, kLessThan, params_size, actual_params_size);
    // Leave the frame (also dropping the register file).
    Assembler::leave(masm as *mut Assembler);
    // Drop receiver + arguments.
    MacroAssembler::DropArguments_Register(masm, params_size, scratch2);
}

/// Tail-call |function_id| if |actual_state| == |expected_state|
/// Advance the current bytecode offset. This simulates what all bytecode
/// handlers do upon completion of the underlying operation. Will bail out to a
/// label if the bytecode (without prefix) is a return bytecode. Will not advance
/// the bytecode offset if the current bytecode is a JumpLoop, instead just
/// re-executing the JumpLoop to jump to the correct bytecode.
pub unsafe fn AdvanceBytecodeOffsetOrReturn(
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
    Assembler::movq_Register_Register(masm as *mut Assembler, original_bytecode_offset, bytecode_offset);
    MacroAssembler::Move_Register_ExternalReference(
        masm,
        bytecode_size_table,
        ExternalReference::bytecode_size_table_address(),
    );
    // Check if the bytecode is a Wide or ExtraWide prefix bytecode.
    let mut process_bytecode = Label::new();
    let mut extra_wide = Label::new();
    const { assert!(0 == bytecode::kWide as i32) };
    const { assert!(1 == bytecode::kExtraWide as i32) };
    const { assert!(2 == bytecode::kDebugBreakWide as i32) };
    const { assert!(3 == bytecode::kDebugBreakExtraWide as i32) };
    Assembler::cmpb_Register_Immediate(masm as *mut Assembler, bytecode, Immediate::new(3));
    Assembler::j_Label_ptr(masm as *mut Assembler, above, &raw mut process_bytecode, Label::kNear);
    // The code to load the next bytecode is common to both wide and extra wide.
    // We can hoist them up here. incl has to happen before testb since it
    // modifies the ZF flag.
    Assembler::incl_Register(masm as *mut Assembler, bytecode_offset);
    Assembler::testb_Register_Immediate(masm as *mut Assembler, bytecode, Immediate::new(1));
    Assembler::movzxbq_Register_Operand(masm as *mut Assembler, bytecode, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_1, bytecode_array, bytecode_offset, times_1, 0);
        *v_1
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut extra_wide, Label::kNear);
    // Update table to the wide scaled table.
    Assembler::addq_Register_Immediate(
        masm as *mut Assembler,
        bytecode_size_table,
        Immediate::new(kByteSize * Bytecodes::kBytecodeCount),
    );
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut process_bytecode, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut extra_wide);
    // Update table to the extra wide scaled table.
    Assembler::addq_Register_Immediate(
        masm as *mut Assembler,
        bytecode_size_table,
        Immediate::new(2 * kByteSize * Bytecodes::kBytecodeCount),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut process_bytecode);
    Assembler::cmpb_Register_Immediate(masm as *mut Assembler, bytecode, Immediate::new(bytecode::kReturn as i32));
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, if_return, Label::kFar);
    Assembler::cmpb_Register_Immediate(
        masm as *mut Assembler,
        bytecode,
        Immediate::new(bytecode::kSuspendGenerator as i32),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, if_return, Label::kFar);
    // If this is a JumpLoop, re-execute it to perform the jump to the beginning
    // of the loop.
    let mut end = Label::new();
    let mut not_jump_loop = Label::new();
    Assembler::cmpb_Register_Immediate(masm as *mut Assembler, bytecode, Immediate::new(bytecode::kJumpLoop as i32));
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut not_jump_loop, Label::kNear);
    // We need to restore the original bytecode_offset since we might have
    // increased it to skip the wide / extra-wide prefix bytecode.
    Assembler::movq_Register_Register(masm as *mut Assembler, bytecode_offset, original_bytecode_offset);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut end, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut not_jump_loop);
    // Otherwise, load the size of the current bytecode and advance the offset.
    Assembler::movzxbl_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_2, bytecode_size_table, bytecode, times_1, 0);
        *v_2
    });
    Assembler::addl_Register_Register(masm as *mut Assembler, bytecode_offset, kScratchRegister);
    Assembler::bind(masm as *mut Assembler, &raw mut end);
}

pub unsafe fn ResetSharedFunctionInfoAge(masm: *mut MacroAssembler, sfi: Register) {
    Assembler::movw_Immediate(
        masm as *mut Assembler,
        FieldOperand(sfi, offset_of!(SharedFunctionInfo, age_) as i32),
        Immediate::new(0),
    );
}

pub unsafe fn ResetJSFunctionAge(masm: *mut MacroAssembler, js_function: Register) {
    let shared_function_info = kScratchRegister;
    MacroAssembler::LoadTaggedField(
        masm,
        shared_function_info,
        FieldOperand(js_function, offset_of!(JSFunction, shared_function_info_) as i32),
    );
    ResetSharedFunctionInfoAge(masm, shared_function_info);
}

pub unsafe fn ResetFeedbackVectorOsrUrgency(masm: *mut MacroAssembler, feedback_vector: Register, scratch: Register) {
    Assembler::movb_Register_Operand(
        masm as *mut Assembler,
        scratch,
        FieldOperand(feedback_vector, offset_of!(FeedbackVector, osr_state_) as i32),
    );
    Assembler::andb(masm as *mut Assembler, scratch, Immediate::new(!(BitField_u32_0_3_u8::base_kMask_94db8 as i32)));
    Assembler::movb(
        masm as *mut Assembler,
        FieldOperand(feedback_vector, offset_of!(FeedbackVector, osr_state_) as i32),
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
    pub unsafe fn InterpreterEntryTrampoline_InterpreterEntryTrampolineMode(
        masm: *mut MacroAssembler,
        mode: Builtins_InterpreterEntryTrampolineMode,
    ) {
        let closure = rdi;
        MacroAssembler::AssertInSandboxedExecutionMode(masm);
        // Get the bytecode array from the function object and load it into
        // kInterpreterBytecodeArrayRegister.
        let shared_function_info = r11;
        MacroAssembler::LoadTaggedField(
            masm,
            shared_function_info,
            FieldOperand(closure, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        ResetSharedFunctionInfoAge(masm, shared_function_info);
        // The bytecode array could have been flushed from the shared function info,
        // if so, call into CompileLazy.
        let mut is_baseline = Label::new();
        let mut compile_lazy = Label::new();
        GetSharedFunctionInfoBytecodeOrBaseline(
            masm,
            shared_function_info,
            kInterpreterBytecodeArrayRegister,
            kScratchRegister,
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
        let dispatch_handle = kJavaScriptCallDispatchHandleRegister;
        MacroAssembler::LoadParameterCountFromJSDispatchTable(masm, r8, dispatch_handle);
        Assembler::cmpw_Register_Operand(
            masm as *mut Assembler,
            r8,
            FieldOperand(kInterpreterBytecodeArrayRegister, offset_of!(BytecodeArray, parameter_size_) as i32),
        );
        MacroAssembler::SbxCheck(masm, equal, abort_reason::kJSSignatureMismatch);
        let mut push_stack_frame = Label::new();
        let feedback_cell = r8;
        MacroAssembler::LoadFeedbackCell(masm, feedback_cell, closure);
        let feedback_vector = rbx;
        MacroAssembler::LoadFeedbackVectorFromCell(
            masm,
            feedback_vector,
            feedback_cell,
            rcx,
            &raw mut push_stack_frame,
            Label::kNear,
        );
        ResetFeedbackVectorOsrUrgency(masm, feedback_vector, kScratchRegister);
        // Increment invocation count for the function.
        Assembler::incl_Operand(
            masm as *mut Assembler,
            FieldOperand(feedback_vector, offset_of!(FeedbackVector, invocation_count_) as i32),
        );
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done below).

        // Note: By omitting the above code in jitless mode we also disable:
        // - kFlagsLogNextExecution: only used for logging/profiling; and
        // - kInvocationCountOffset: only used for tiering heuristics and code
        //   coverage.
        Assembler::bind(masm as *mut Assembler, &raw mut push_stack_frame);
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        Assembler::pushq_Register(masm as *mut Assembler, rbp); // Caller's frame pointer.
        Assembler::movq_Register_Register(masm as *mut Assembler, rbp, rsp);
        MacroAssembler::Push_Register(masm, kContextRegister); // Callee's context.
        MacroAssembler::Push_Register(masm, kJavaScriptCallTargetRegister); // Callee's JS function.
        MacroAssembler::Push_Register(masm, kJavaScriptCallArgCountRegister); // Actual argument count.
        // Load initial bytecode offset.
        MacroAssembler::Move_Register_isize(
            masm,
            kInterpreterBytecodeOffsetRegister,
            (BytecodeArray::kHeaderSize - kHeapObjectTag) as isize,
        );
        // Push bytecode array and Smi tagged bytecode offset.
        MacroAssembler::Push_Register(masm, kInterpreterBytecodeArrayRegister);
        MacroAssembler::SmiTag_Register(masm, rcx, kInterpreterBytecodeOffsetRegister);
        MacroAssembler::Push_Register(masm, rcx);
        // Push feedback vector.
        MacroAssembler::Push_Register(masm, feedback_vector);
        // Allocate the local and temporary register file on the stack.
        let mut stack_overflow = Label::new();
        // Load frame size from the BytecodeArray object.
        Assembler::movl_Register_Operand(
            masm as *mut Assembler,
            rcx,
            FieldOperand(kInterpreterBytecodeArrayRegister, offset_of!(BytecodeArray, frame_size_) as i32),
        );
        Assembler::movzxwl_Register_Operand(
            masm as *mut Assembler,
            r11,
            FieldOperand(kInterpreterBytecodeArrayRegister, offset_of!(BytecodeArray, max_arguments_) as i32),
        );
        Assembler::leaq_Register_Operand(masm as *mut Assembler, r11, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rcx, r11, times_system_pointer_size, 0);
            *v_1
        });
        // Do a stack check to ensure we don't go over the limit.
        Assembler::movq_Register_Register(masm as *mut Assembler, rax, rsp);
        Assembler::subq_Register_Register(masm as *mut Assembler, rax, r11);
        Assembler::cmpq_Register_Operand(
            masm as *mut Assembler,
            rax,
            MacroAssembler::StackLimitAsOperand(masm, stack_limit_kind::kRealStackLimit),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut stack_overflow, Label::kFar);
        // If ok, push undefined as the initial value for all register file entries.
        let mut loop_header = Label::new();
        let mut loop_check = Label::new();
        MacroAssembler::LoadRoot(masm, kInterpreterAccumulatorRegister, root_index::kUndefinedValue);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut loop_check, Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut loop_header);
        // TODO(rmcilroy): Consider doing more than one push per loop iteration.
        MacroAssembler::Push_Register(masm, kInterpreterAccumulatorRegister);
        // Continue loop if not done.
        Assembler::bind(masm as *mut Assembler, &raw mut loop_check);
        Assembler::subq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(kSystemPointerSize));
        Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, &raw mut loop_header, Label::kNear);
        // If the bytecode array has a valid incoming new target or generator object
        // register, initialize it with incoming value which was passed in rdx.
        let mut no_incoming_new_target_or_generator_register = Label::new();
        Assembler::movsxlq(
            masm as *mut Assembler,
            rcx,
            FieldOperand(
                kInterpreterBytecodeArrayRegister,
                offset_of!(BytecodeArray, incoming_new_target_or_generator_register_) as i32,
            ),
        );
        Assembler::testl_Register_Register(masm as *mut Assembler, rcx, rcx);
        Assembler::j_Label_ptr(
            masm as *mut Assembler,
            zero,
            &raw mut no_incoming_new_target_or_generator_register,
            Label::kNear,
        );
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rbp, rcx, times_system_pointer_size, 0);
                *v_2
            },
            rdx,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut no_incoming_new_target_or_generator_register);
        // Reduce interrupt budget.
        let mut budget_interrupt = Label::new();
        let mut after_budget_check = Label::new();
        MacroAssembler::SmiUntagField(
            masm,
            r11,
            FieldOperand(kInterpreterBytecodeArrayRegister, offset_of!(BytecodeArray, length_) as i32),
        );
        Assembler::subl_Operand_Register(
            masm as *mut Assembler,
            FieldOperand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget_) as i32),
            r11,
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, less, &raw mut budget_interrupt, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut after_budget_check);
        // Perform interrupt stack check.
        // TODO(solanes): Merge with the real stack limit check above.
        let mut stack_check_interrupt = Label::new();
        let mut after_stack_check_interrupt = Label::new();
        Assembler::cmpq_Register_Operand(
            masm as *mut Assembler,
            rsp,
            MacroAssembler::StackLimitAsOperand(masm, stack_limit_kind::kInterruptStackLimit),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut stack_check_interrupt, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut after_stack_check_interrupt);
        // The accumulator is already loaded with undefined.

        // Load the dispatch table into a register and dispatch to the bytecode
        // handler at the current bytecode offset.
        let mut do_dispatch = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut do_dispatch);
        MacroAssembler::Move_Register_ExternalReference(
            masm,
            kInterpreterDispatchTableRegister,
            ExternalReference::interpreter_dispatch_table_address(MacroAssemblerBase::isolate(
                masm as *const MacroAssemblerBase,
            )),
        );
        Assembler::movzxbq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_3,
                kInterpreterBytecodeArrayRegister,
                kInterpreterBytecodeOffsetRegister,
                times_1,
                0,
            );
            *v_3
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, kJavaScriptCallCodeStartRegister, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_4,
                kInterpreterDispatchTableRegister,
                kScratchRegister,
                times_system_pointer_size,
                0,
            );
            *v_4
        });
        // X64 has this location as the interpreter_entry_return_offset for CET
        // shadow stack rather than after `call`. InterpreterEnterBytecode will
        // jump to this location and call kJavaScriptCallCodeStartRegister, which
        // will form the valid shadow stack.
        AssemblerBase::RecordComment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"--- InterpreterEntryPC point ---".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db8da.p() }),
        );
        if mode == builtins_interpreter_entry_trampoline_mode::kDefault {
            Heap::SetInterpreterEntryReturnPCOffset(
                Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
                AssemblerBase::pc_offset(masm as *const AssemblerBase),
            );
        } else {
            // Both versions must be the same up to this point otherwise the builtins
            // will not be interchangable.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Heap::interpreter_entry_return_pc_offset(Isolate::heap(MacroAssemblerBase::isolate(
                    masm as *const MacroAssemblerBase,
                )))
                .value(),
                AssemblerBase::pc_offset(masm as *const AssemblerBase),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"masm->isolate()->heap()->interpreter_entry_return_pc_offset().value() == masm->pc_offset()"
            );
        }
        Assembler::call_Register(masm as *mut Assembler, kJavaScriptCallCodeStartRegister);
        // Any returns to the entry trampoline are either due to the return bytecode
        // or the interpreter tail calling a builtin and then a dispatch.

        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_5
        });
        MacroAssembler::SmiUntagUnsigned_Operand(masm, kInterpreterBytecodeOffsetRegister, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
            *v_6
        });
        // Either return, or advance to the next bytecode and dispatch.
        let mut do_return = Label::new();
        Assembler::movzxbq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_7,
                kInterpreterBytecodeArrayRegister,
                kInterpreterBytecodeOffsetRegister,
                times_1,
                0,
            );
            *v_7
        });
        AdvanceBytecodeOffsetOrReturn(
            masm,
            kInterpreterBytecodeArrayRegister,
            kInterpreterBytecodeOffsetRegister,
            rbx,
            rcx,
            r8,
            &raw mut do_return,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut do_dispatch, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut do_return);
        // The return value is in rax.
        LeaveInterpreterFrame(masm, rbx, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut budget_interrupt);
        MacroAssembler::Push(masm, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rbp, StandardFrameConstants::kFunctionOffset);
            *v_8
        });
        MacroAssembler::CallRuntime_i32(masm, Runtime::kBytecodeBudgetInterrupt_Ignition, 1);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
            rt::local!(v_9, Operand);
            Operand::ctor_Register_i32(v_9, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_9
        });
        MacroAssembler::Move_Register_isize(
            masm,
            kInterpreterBytecodeOffsetRegister,
            (BytecodeArray::kHeaderSize - kHeapObjectTag) as isize,
        );
        MacroAssembler::LoadRoot(masm, kInterpreterAccumulatorRegister, root_index::kUndefinedValue);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut after_budget_check, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_check_interrupt);
        // Modify the bytecode offset in the stack to be kFunctionEntryBytecodeOffset
        // for the call to the StackGuard.
        MacroAssembler::Move_Tagged_Smi(
            masm,
            {
                rt::local!(v_10, Operand);
                Operand::ctor_Register_i32(v_10, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
                *v_10
            },
            Smi::FromInt(BytecodeArray::kHeaderSize - kHeapObjectTag + kFunctionEntryBytecodeOffset),
        );
        MacroAssembler::CallRuntime(masm, Runtime::kStackGuard);
        // After the call, restore the bytecode array, bytecode offset and accumulator
        // registers again. Also, restore the bytecode offset in the stack to its
        // previous value.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
            rt::local!(v_11, Operand);
            Operand::ctor_Register_i32(v_11, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_11
        });
        MacroAssembler::Move_Register_isize(
            masm,
            kInterpreterBytecodeOffsetRegister,
            (BytecodeArray::kHeaderSize - kHeapObjectTag) as isize,
        );
        MacroAssembler::LoadRoot(masm, kInterpreterAccumulatorRegister, root_index::kUndefinedValue);
        MacroAssembler::SmiTag_Register(masm, rcx, kInterpreterBytecodeOffsetRegister);
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_12, Operand);
                Operand::ctor_Register_i32(v_12, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
                *v_12
            },
            rcx,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut after_stack_check_interrupt, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut compile_lazy);
        MacroAssembler::TailCallBuiltin(masm, builtin::CompileLazy);
        Assembler::int3(masm as *mut Assembler); // Should not return.
        Assembler::bind(masm as *mut Assembler, &raw mut is_baseline);
        MacroAssembler::GenerateTailCallToReturnedCode(masm, Runtime::kInstallBaselineCode, jump_mode::kJump);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
        Assembler::int3(masm as *mut Assembler); // Should not return.
    }
}

pub unsafe fn GenerateInterpreterPushArgs(
    masm: *mut MacroAssembler,
    num_args: Register,
    start_address: Register,
    scratch: Register,
) {
    // Find the argument with lowest address.
    Assembler::movq_Register_Register(masm as *mut Assembler, scratch, num_args);
    Assembler::negq_Register(masm as *mut Assembler, scratch);
    Assembler::leaq_Register_Operand(masm as *mut Assembler, start_address, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            v_1,
            start_address,
            scratch,
            times_system_pointer_size,
            kSystemPointerSize,
        );
        *v_1
    });
    // Push the arguments.
    MacroAssembler::PushArray(masm, start_address, num_args, scratch, macro_assembler_push_array_order::kReverse);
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
        if mode == interpreter_push_args_mode::kWithFinalSpread {
            // The spread argument should not be pushed.
            Assembler::decl_Register(masm as *mut Assembler, rax);
        }
        Assembler::movl_Register_Register(masm as *mut Assembler, rcx, rax);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            Assembler::decl_Register(masm as *mut Assembler, rcx); // Exclude receiver.
        }
        // Add a stack check before pushing arguments.
        MacroAssembler::StackOverflowCheck(masm, rcx, &raw mut stack_overflow, Label::kFar);
        // Pop return address to allow tail-call after pushing arguments.
        MacroAssembler::PopReturnAddressTo(masm, kScratchRegister);
        // rbx and rdx will be modified.
        GenerateInterpreterPushArgs(masm, rcx, rbx, rdx);
        // Push "undefined" as the receiver arg if we need to.
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            MacroAssembler::PushRoot(masm, root_index::kUndefinedValue);
        }
        if mode == interpreter_push_args_mode::kWithFinalSpread {
            // Pass the spread in the register rbx.
            // rbx already points to the penultime argument, the spread
            // is below that.
            Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbx, -kSystemPointerSize);
                *v_1
            });
        }
        // Call the target.
        MacroAssembler::PushReturnAddressFrom(masm, kScratchRegister); // Re-push return address.
        if mode == interpreter_push_args_mode::kWithFinalSpread {
            MacroAssembler::TailCallBuiltin(masm, builtin::CallWithSpread);
        } else {
            MacroAssembler::TailCallBuiltin(masm, Builtins::Call(receiver_mode));
        }
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::TailCallRuntime(masm, Runtime::kThrowStackOverflow);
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
        MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kFar);
        // Pop return address to allow tail-call after pushing arguments.
        MacroAssembler::PopReturnAddressTo(masm, kScratchRegister);
        if mode == interpreter_push_args_mode::kWithFinalSpread {
            // The spread argument should not be pushed.
            Assembler::decl_Register(masm as *mut Assembler, rax);
        }
        // rcx and r8 will be modified.
        let argc_without_receiver = r11;
        Assembler::leaq_Register_Operand(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rax, -kJSArgcReceiverSlots);
            *v_1
        });
        GenerateInterpreterPushArgs(masm, argc_without_receiver, rcx, r8);
        // Push slot for the receiver to be constructed.
        MacroAssembler::Push_Immediate(masm, Immediate::new(0));
        if mode == interpreter_push_args_mode::kWithFinalSpread {
            // Pass the spread in the register rbx.
            Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rcx, -kSystemPointerSize);
                *v_2
            });
            // Push return address in preparation for the tail-call.
            MacroAssembler::PushReturnAddressFrom(masm, kScratchRegister);
        } else {
            MacroAssembler::PushReturnAddressFrom(masm, kScratchRegister);
        }
        if mode == interpreter_push_args_mode::kArrayFunction {
            // Tail call to the array construct stub (still in the caller
            // context at this point).
            // Jump to the constructor function (rax, rbx, rdx passed on).
            MacroAssembler::TailCallBuiltin(masm, builtin::ArrayConstructorImpl);
        } else if mode == interpreter_push_args_mode::kWithFinalSpread {
            // Call the constructor (rax, rdx, rdi passed on).
            MacroAssembler::TailCallBuiltin(masm, builtin::ConstructWithSpread);
        } else {
            // Call the constructor (rax, rdx, rdi passed on).
            MacroAssembler::TailCallBuiltin(masm, builtin::Construct);
        }
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::TailCallRuntime(masm, Runtime::kThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
    }

    pub unsafe fn ConstructForwardAllArgsImpl(masm: *mut MacroAssembler, which_frame: Builtins_ForwardWhichFrame) {
        // ----------- S t a t e -------------
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        // -----------------------------------
        let mut stack_overflow = Label::new();
        // Load the frame pointer into rcx.
        match which_frame {
            builtins_forward_which_frame::kCurrentFrame => {
                Assembler::movq_Register_Register(masm as *mut Assembler, rcx, rbp);
            }
            builtins_forward_which_frame::kParentFrame => {
                Assembler::movq_Register_Operand(masm as *mut Assembler, rcx, {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rbp, CommonFrameConstants::kCallerFPOffset);
                    *v_1
                });
            }
            _ => {}
        }
        // Load the argument count into rax.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rcx, StandardFrameConstants::kArgCOffset);
            *v_2
        });
        // Add a stack check before copying arguments.
        MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kFar);
        // Pop return address to allow tail-call after forwarding arguments.
        MacroAssembler::PopReturnAddressTo(masm, kScratchRegister);
        // Point rcx to the base of the argument list to forward, excluding the
        // receiver.
        Assembler::addq_Register_Immediate(
            masm as *mut Assembler,
            rcx,
            Immediate::new((CommonFrameConstants::kFixedSlotCountAboveFp + 1) * kSystemPointerSize),
        );
        // Copy the arguments on the stack. r8 is a scratch register.
        let argc_without_receiver = r11;
        Assembler::leaq_Register_Operand(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rax, -kJSArgcReceiverSlots);
            *v_3
        });
        MacroAssembler::PushArray(masm, rcx, argc_without_receiver, r8, macro_assembler_push_array_order::kNormal);
        // Push slot for the receiver to be constructed.
        MacroAssembler::Push_Immediate(masm, Immediate::new(0));
        MacroAssembler::PushReturnAddressFrom(masm, kScratchRegister);
        // Call the constructor (rax, rdx, rdi passed on).
        MacroAssembler::TailCallBuiltin(masm, builtin::Construct);
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::TailCallRuntime(masm, Runtime::kThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
    }
}

pub unsafe fn NewImplicitReceiver(masm: *mut MacroAssembler) {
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
    //  -- FramePointer
    // -----------------------------------
    let implicit_receiver = rcx;
    // Save live registers.
    MacroAssembler::SmiTag(masm, rax);
    MacroAssembler::Push_Register(masm, rax); // Number of arguments
    MacroAssembler::Push_Register(masm, rdx); // NewTarget
    MacroAssembler::Push_Register(masm, rdi); // Target
    MacroAssembler::CallBuiltin(masm, builtin::FastNewObject);
    // Save result.
    Assembler::movq_Register_Register(masm as *mut Assembler, implicit_receiver, rax);
    // Restore live registers.
    MacroAssembler::Pop_Register(masm, rdi);
    MacroAssembler::Pop_Register(masm, rdx);
    MacroAssembler::Pop_Register(masm, rax);
    MacroAssembler::SmiUntagUnsigned(masm, rax);
    // Patch implicit receiver (in arguments)
    // first argument
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0);
            *v_1
        },
        implicit_receiver,
    );
    // Patch second implicit (in construct frame)
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, FastConstructFrameConstants::kImplicitReceiverOffset);
            *v_2
        },
        implicit_receiver,
    );
    // Restore context.
    Assembler::movq_Register_Operand(masm as *mut Assembler, rsi, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rbp, FastConstructFrameConstants::kContextOffset);
        *v_3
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
        MacroAssembler::LoadMap(masm, kScratchRegister, rdi);
        Assembler::testb_Immediate(
            masm as *mut Assembler,
            FieldOperand(kScratchRegister, offset_of!(Map, bit_field_) as i32),
            Immediate::new(BitField_bool_5_1_u8::base_kMask_a00a7 as i32),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut non_constructor, Label::kFar);
        // Add a stack check before pushing arguments.
        let mut stack_overflow = Label::new();
        MacroAssembler::StackOverflowCheck(masm, rax, &raw mut stack_overflow, Label::kFar);
        // Enter a construct frame.
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        MacroAssembler::EnterFrame(masm, StackFrame::FAST_CONSTRUCT);
        MacroAssembler::Push_Register(masm, rsi);
        // Implicit receiver stored in the construct frame.
        MacroAssembler::PushRoot(masm, root_index::kTdzHoleValue);
        // Push arguments + implicit receiver.
        let argc_without_receiver = r11;
        Assembler::leaq_Register_Operand(masm as *mut Assembler, argc_without_receiver, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rax, -kJSArgcReceiverSlots);
            *v_1
        });
        GenerateInterpreterPushArgs(masm, argc_without_receiver, rcx, r12);
        // Implicit receiver as part of the arguments (patched later if needed).
        MacroAssembler::PushRoot(masm, root_index::kTdzHoleValue);
        // Check if it is a builtin call.
        let mut builtin_call = Label::new();
        let shared_function_info = TaggedRegister::new(kScratchRegister);
        MacroAssembler::LoadTaggedField_TaggedRegister(
            masm,
            shared_function_info,
            FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            FieldOperand_TaggedRegister(shared_function_info, offset_of!(SharedFunctionInfo, flags_) as i32),
            Immediate::new(BitField_bool_23_1::base_kMask_d28f5 as i32),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut builtin_call, Label::kFar);
        // Check if we need to create an implicit receiver.
        let mut not_create_implicit_receiver = Label::new();
        Assembler::movl_Register_Operand(
            masm as *mut Assembler,
            kScratchRegister,
            FieldOperand_TaggedRegister(shared_function_info, offset_of!(SharedFunctionInfo, flags_) as i32),
        );
        MacroAssembler::DecodeField::<
            { MacroAssembler_DecodeField_BitField_FunctionKind_0_5_shift },
            { MacroAssembler_DecodeField_BitField_FunctionKind_0_5_mask },
        >(masm, kScratchRegister);
        MacroAssembler::JumpIfIsInRange(
            masm,
            kScratchRegister,
            function_kind::kDefaultDerivedConstructor as u32,
            function_kind::kDerivedConstructor as u32,
            &raw mut not_create_implicit_receiver,
            Label::kNear,
        );
        NewImplicitReceiver(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut not_create_implicit_receiver);
        // Call the function.
        MacroAssembler::InvokeFunction(masm, rdi, rdx, rax, invoke_type::kCall, argument_adaption_mode::kAdapt);
        // ----------- S t a t e -------------
        //  -- rax     constructor result
        //
        //  Stack:
        //  -- Implicit Receiver
        //  -- Context
        //  -- FastConstructMarker
        //  -- FramePointer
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
        MacroAssembler::JumpIfNotRoot(masm, rax, root_index::kUndefinedValue, &raw mut check_result, Label::kNear);
        // Throw away the result of the constructor invocation and use the
        // on-stack receiver as the result.
        Assembler::bind(masm as *mut Assembler, &raw mut use_receiver);
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, FastConstructFrameConstants::kImplicitReceiverOffset);
            *v_2
        });
        MacroAssembler::JumpIfRoot(masm, rax, root_index::kTdzHoleValue, &raw mut do_throw, Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut leave_and_return);
        MacroAssembler::LeaveFrame(masm, StackFrame::FAST_CONSTRUCT);
        Assembler::ret_(masm as *mut Assembler, 0);
        // If the result is a smi, it is *not* an object in the ECMA sense.
        Assembler::bind(masm as *mut Assembler, &raw mut check_result);
        MacroAssembler::JumpIfSmi(masm, rax, &raw mut use_receiver, Label::kNear);
        // Check if the type of the result is not an object in the ECMA sense.
        MacroAssembler::JumpIfJSAnyIsNotPrimitive(
            masm,
            rax,
            rcx,
            &raw mut leave_and_return,
            Label::kNear,
            kUnsignedGreaterThanEqual,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut use_receiver, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut do_throw);
        Assembler::movq_Register_Operand(masm as *mut Assembler, rsi, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, ConstructFrameConstants::kContextOffset);
            *v_3
        });
        MacroAssembler::CallRuntime(masm, Runtime::kThrowConstructorReturnedNonObject);
        // We don't return here.
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut builtin_call);
        // TODO(victorgomes): Check the possibility to turn this into a tailcall.
        MacroAssembler::InvokeFunction(masm, rdi, rdx, rax, invoke_type::kCall, argument_adaption_mode::kAdapt);
        MacroAssembler::LeaveFrame(masm, StackFrame::FAST_CONSTRUCT);
        Assembler::ret_(masm as *mut Assembler, 0);
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        Assembler::bind(masm as *mut Assembler, &raw mut non_constructor);
        MacroAssembler::TailCallBuiltin(masm, builtin::ConstructedNonConstructable);
        // Throw stack overflow exception.
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::TailCallRuntime(masm, Runtime::kThrowStackOverflow);
        // This should be unreachable.
        Assembler::int3(masm as *mut Assembler);
        Generate_CallToAdaptShadowStackForDeopt(masm, false);
        // Store offset of return address for deoptimizer.
        Heap::SetConstructStubInvokeDeoptPCOffset(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut deopt_entry, Label::kFar);
    }
}

pub unsafe fn Generate_InterpreterEnterBytecode(masm: *mut MacroAssembler) {
    MacroAssembler::AssertInSandboxedExecutionMode(masm);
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
    Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
        *v_1
    });
    let shared_function_info = rbx;
    MacroAssembler::LoadTaggedField(
        masm,
        shared_function_info,
        FieldOperand(rbx, offset_of!(JSFunction, shared_function_info_) as i32),
    );
    let mut is_interpreter_data = Label::new();
    MacroAssembler::LoadTrustedUnknownPointerField(
        masm,
        rbx,
        FieldOperand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data_) as i32),
        kScratchRegister,
        &initializer_list::<tuple_InstanceType_Label_ptr_Distance> {
            __begin_: &[tuple_InstanceType_Label_ptr_Distance::new_InstanceType_05d7(
                instance_types::INTERPRETER_DATA_TYPE,
                &raw mut is_interpreter_data,
                Label::kNear,
            )] as *const [tuple_InstanceType_Label_ptr_Distance; 1]
                as *const tuple_InstanceType_Label_ptr_Distance,
            __size_: 1,
        },
        std::ptr::null_mut::<Label>(),
    );
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut builtin_trampoline, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut is_interpreter_data);
    MacroAssembler::LoadInterpreterDataInterpreterTrampoline(masm, rbx, rbx);
    MacroAssembler::LoadCodeInstructionStart(masm, rbx, rbx, kJSEntrypointTag);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut trampoline_loaded, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut builtin_trampoline);
    // TODO(jgruber): Replace this by a lookup in the builtin entry table.
    Assembler::movq_Register_Operand(
        masm as *mut Assembler,
        rbx,
        MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
            masm,
            ExternalReference::address_of_interpreter_entry_trampoline_instruction_start(MacroAssemblerBase::isolate(
                masm as *const MacroAssemblerBase,
            )),
            kScratchRegister,
        ),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut trampoline_loaded);
    Assembler::addq_Register_Immediate(
        masm as *mut Assembler,
        rbx,
        Immediate::new(interpreter_entry_return_pc_offset.value()),
    );
    Assembler::movq_Register_Register(masm as *mut Assembler, kScratchRegister, rbx);
    // Initialize dispatch table register.
    MacroAssembler::Move_Register_ExternalReference(
        masm,
        kInterpreterDispatchTableRegister,
        ExternalReference::interpreter_dispatch_table_address(MacroAssemblerBase::isolate(
            masm as *const MacroAssemblerBase,
        )),
    );
    // Get the bytecode array pointer from the frame.
    Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
        *v_2
    });
    if FlagValues::debug_code.to_bool() {
        // Check function data field is actually a BytecodeArray object.
        MacroAssembler::IsObjectType(
            masm,
            kInterpreterBytecodeArrayRegister,
            instance_types::BYTECODE_ARRAY_TYPE,
            kScratchRegister,
        );
    }
    // Get the target bytecode offset from the frame.
    MacroAssembler::SmiUntagUnsigned_Operand(masm, kInterpreterBytecodeOffsetRegister, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
        *v_3
    });
    if FlagValues::debug_code.to_bool() {
        let mut okay = Label::new();
        Assembler::cmpq_Register_Immediate(
            masm as *mut Assembler,
            kInterpreterBytecodeOffsetRegister,
            Immediate::new(BytecodeArray::kHeaderSize - kHeapObjectTag),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, &raw mut okay, Label::kNear);
        Assembler::int3(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut okay);
    }
    // Dispatch to the target bytecode.
    Assembler::movzxbq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_4, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            v_4,
            kInterpreterBytecodeArrayRegister,
            kInterpreterBytecodeOffsetRegister,
            times_1,
            0,
        );
        *v_4
    });
    Assembler::movq_Register_Operand(masm as *mut Assembler, kJavaScriptCallCodeStartRegister, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            v_5,
            kInterpreterDispatchTableRegister,
            kScratchRegister,
            times_system_pointer_size,
            0,
        );
        *v_5
    });
    // Jump to the interpreter entry, and call kJavaScriptCallCodeStartRegister.
    Assembler::jmp_Register(masm as *mut Assembler, rbx, /* notrack= */ true);
}

impl Generate {
    pub unsafe fn InterpreterEnterAtNextBytecode(masm: *mut MacroAssembler) {
        Generate_CallToAdaptShadowStackForDeopt(masm, true);
        Heap::SetDeoptPCOffsetAfterAdaptShadowStack(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        // Get bytecode array and bytecode offset from the stack frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_1
        });
        MacroAssembler::SmiUntagUnsigned_Operand(masm, kInterpreterBytecodeOffsetRegister, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
            *v_2
        });
        let mut enter_bytecode = Label::new();
        let mut function_entry_bytecode = Label::new();
        Assembler::cmpq_Register_Immediate(
            masm as *mut Assembler,
            kInterpreterBytecodeOffsetRegister,
            Immediate::new(BytecodeArray::kHeaderSize - kHeapObjectTag + kFunctionEntryBytecodeOffset),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut function_entry_bytecode, Label::kFar);
        // Load the current bytecode.
        Assembler::movzxbq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_3,
                kInterpreterBytecodeArrayRegister,
                kInterpreterBytecodeOffsetRegister,
                times_1,
                0,
            );
            *v_3
        });
        // Advance to the next bytecode.
        let mut if_return = Label::new();
        AdvanceBytecodeOffsetOrReturn(
            masm,
            kInterpreterBytecodeArrayRegister,
            kInterpreterBytecodeOffsetRegister,
            rbx,
            rcx,
            r8,
            &raw mut if_return,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut enter_bytecode);
        // Convert new bytecode offset to a Smi and save in the stackframe.
        MacroAssembler::SmiTag(masm, kInterpreterBytecodeOffsetRegister);
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
                *v_4
            },
            kInterpreterBytecodeOffsetRegister,
        );
        Generate_InterpreterEnterBytecode(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut function_entry_bytecode);
        // If the code deoptimizes during the implicit function entry stack interrupt
        // check, it will have a bailout ID of kFunctionEntryBytecodeOffset, which is
        // not a valid bytecode offset. Detect this case and advance to the first
        // actual bytecode.
        MacroAssembler::Move_Register_isize(
            masm,
            kInterpreterBytecodeOffsetRegister,
            (BytecodeArray::kHeaderSize - kHeapObjectTag) as isize,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut enter_bytecode, Label::kFar);
        // We should never take the if_return path.
        Assembler::bind(masm as *mut Assembler, &raw mut if_return);
        MacroAssembler::Abort(masm, abort_reason::kInvalidBytecodeAdvance);
    }

    pub unsafe fn InterpreterEnterAtBytecode(masm: *mut MacroAssembler) {
        Generate_CallToAdaptShadowStackForDeopt(masm, true);
        Heap::SetDeoptPCOffsetAfterAdaptShadowStack(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        Generate_InterpreterEnterBytecode(masm);
    }

    pub unsafe fn BaselineOutOfLinePrologue(masm: *mut MacroAssembler) {
        let feedback_cell = r8;
        let feedback_vector = r9;
        let return_address = r11;
        let descriptor = Builtins::CallInterfaceDescriptorFor(builtin::BaselineOutOfLinePrologue);
        let closure = descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kClosure);
        // Load the feedback cell and vector from the closure.
        MacroAssembler::LoadTaggedField(
            masm,
            feedback_cell,
            FieldOperand(closure, offset_of!(JSFunction, feedback_cell_) as i32),
        );
        MacroAssembler::LoadTaggedField(
            masm,
            feedback_vector,
            FieldOperand(feedback_cell, offset_of!(FeedbackCell, value_) as i32),
        );
        ResetFeedbackVectorOsrUrgency(masm, feedback_vector, kScratchRegister);
        // Increment invocation count for the function.
        Assembler::incl_Operand(
            masm as *mut Assembler,
            FieldOperand(feedback_vector, offset_of!(FeedbackVector, invocation_count_) as i32),
        );
        // Save the return address, so that we can push it to the end of the newly
        // set-up frame once we're done setting it up.
        MacroAssembler::PopReturnAddressTo(masm, return_address);
        let _frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        MacroAssembler::EnterFrame(masm, StackFrame::BASELINE);
        // Callee's
        // context.
        MacroAssembler::Push_Register(
            masm,
            descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kCalleeContext),
        );
        let callee_js_function = descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kClosure);
        ResetJSFunctionAge(masm, callee_js_function);
        MacroAssembler::Push_Register(masm, callee_js_function); // Callee's JS function.
        MacroAssembler::Push_Register(
            masm,
            descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kJavaScriptCallArgCount),
        ); // Actual argument count.
        // We'll use the bytecode for both code age/OSR resetting, and pushing
        // onto the frame, so load it into a register.
        let bytecode_array =
            descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kInterpreterBytecodeArray);
        MacroAssembler::Push_Register(masm, bytecode_array);
        MacroAssembler::Push_Register(masm, feedback_cell);
        MacroAssembler::Push_Register(masm, feedback_vector);
        let new_target = descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kJavaScriptCallNewTarget);
        let mut call_stack_guard = Label::new();
        let frame_size = descriptor.GetRegisterParameter(BaselineOutOfLinePrologueDescriptor::kStackFrameSize);
        // Stack check. This folds the checks for both the interrupt stack limit
        // check and the real stack limit into one by just checking for the
        // interrupt limit. The interrupt limit is either equal to the real stack
        // limit or tighter. By ensuring we have space until that limit after
        // building the frame we can quickly precheck both at once.
        //
        // TODO(v8:11429): Backport this folded check to the
        // InterpreterEntryTrampoline.
        MacroAssembler::Move_Register_Register(masm, kScratchRegister, rsp);
        Assembler::subq_Register_Register(masm as *mut Assembler, kScratchRegister, frame_size);
        Assembler::cmpq_Register_Operand(
            masm as *mut Assembler,
            kScratchRegister,
            MacroAssembler::StackLimitAsOperand(masm, stack_limit_kind::kInterruptStackLimit),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut call_stack_guard, Label::kFar);
        // Push the return address back onto the stack for return.
        MacroAssembler::PushReturnAddressFrom(masm, return_address);
        // Return to caller pushed pc, without any frame teardown.
        MacroAssembler::LoadRoot(masm, kInterpreterAccumulatorRegister, root_index::kUndefinedValue);
        MacroAssembler::Ret(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut call_stack_guard);
        {
            // Push the baseline code return address now, as if it had been pushed by
            // the call to this builtin.
            MacroAssembler::PushReturnAddressFrom(masm, return_address);
            let _inner_frame_scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            // Save incoming new target or generator
            MacroAssembler::Push_Register(masm, new_target);
            MacroAssembler::PushDispatchHandle(masm, kJavaScriptCallDispatchHandleRegister, rcx);
            MacroAssembler::SmiTag(masm, frame_size);
            MacroAssembler::Push_Register(masm, frame_size);
            MacroAssembler::CallRuntime_i32(masm, Runtime::kStackGuardWithGap, 1);
            MacroAssembler::PopDispatchHandle(masm, kJavaScriptCallDispatchHandleRegister, rcx);
            MacroAssembler::Pop_Register(masm, new_target);
        }
        // Return to caller pushed pc, without any frame teardown.
        MacroAssembler::LoadRoot(masm, kInterpreterAccumulatorRegister, root_index::kUndefinedValue);
        MacroAssembler::Ret(masm);
    }

    pub unsafe fn BaselineOutOfLinePrologueDeopt(masm: *mut MacroAssembler) {
        // We're here because we got deopted during BaselineOutOfLinePrologue's stack
        // check. Undo all its frame creation and call into the interpreter instead.

        // Drop feedback vector.
        MacroAssembler::Pop_Register(masm, kScratchRegister);
        // Drop bytecode offset (was the feedback vector but got replaced during
        // deopt).
        MacroAssembler::Pop_Register(masm, kScratchRegister);
        // Drop bytecode array
        MacroAssembler::Pop_Register(masm, kScratchRegister);
        // argc.
        MacroAssembler::Pop_Register(masm, kJavaScriptCallArgCountRegister);
        // Closure.
        MacroAssembler::Pop_Register(masm, kJavaScriptCallTargetRegister);
        // Context.
        MacroAssembler::Pop_Register(masm, kContextRegister);
        // Drop frame pointer
        MacroAssembler::LeaveFrame(masm, StackFrame::BASELINE);
        // Enter the interpreter.
        MacroAssembler::TailCallBuiltin(masm, builtin::InterpreterEntryTrampoline);
    }
}

pub unsafe fn Generate_ContinueToBuiltinHelper(masm: *mut MacroAssembler, javascript_builtin: bool, with_result: bool) {
    Generate_CallToAdaptShadowStackForDeopt(masm, true);
    Heap::SetDeoptPCOffsetAfterAdaptShadowStack(
        Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        AssemblerBase::pc_offset(masm as *const AssemblerBase),
    );
    let config = RegisterConfiguration::Default_();
    let allocatable_register_count = RegisterConfiguration::num_allocatable_general_registers(config);
    if with_result {
        if javascript_builtin {
            // kScratchRegister is not included in the allocateable registers.
            Assembler::movq_Register_Register(masm as *mut Assembler, kScratchRegister, rax);
        } else {
            // Overwrite the hole inserted by the deoptimizer with the return value
            // from the LAZY deopt point.
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(
                        v_1,
                        rsp,
                        RegisterConfiguration::num_allocatable_general_registers(config)
                            .wrapping_mul(kSystemPointerSize)
                            .wrapping_add(BuiltinContinuationFrameConstants::kFixedFrameSize),
                    );
                    *v_1
                },
                rax,
            );
        }
    }
    let mut i = allocatable_register_count.wrapping_sub(1);
    while i >= 0 {
        let code = RegisterConfiguration::GetAllocatableGeneralCode(config, i);
        Assembler::popq_Register(
            masm as *mut Assembler,
            RegisterBase::<Register>::internal_from_code_i8_468cf(code as i8),
        );
        if javascript_builtin && code == kJavaScriptCallArgCountRegister.base.code() as i32 {
            MacroAssembler::SmiUntagUnsigned(masm, RegisterBase::<Register>::internal_from_code_i8_468cf(code as i8));
        }
        i = i.wrapping_sub(1);
    }
    if with_result && javascript_builtin {
        // Overwrite the hole inserted by the deoptimizer with the return value from
        // the LAZY deopt point. rax contains the arguments count, the return value
        // from LAZY is always the last argument.
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(
                    v_2,
                    rsp,
                    rax,
                    times_system_pointer_size,
                    BuiltinContinuationFrameConstants::kFixedFrameSize - kJSArgcReceiverSlots * kSystemPointerSize,
                );
                *v_2
            },
            kScratchRegister,
        );
    }
    Assembler::movq_Register_Operand(masm as *mut Assembler, rbp, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rsp, BuiltinContinuationFrameConstants::kFixedFrameSizeFromFp);
        *v_3
    });
    let offsetToPC = BuiltinContinuationFrameConstants::kFixedFrameSizeFromFp - kSystemPointerSize;
    Assembler::popq(masm as *mut Assembler, {
        rt::local!(v_4, Operand);
        Operand::ctor_Register_i32(v_4, rsp, offsetToPC);
        *v_4
    });
    MacroAssembler::Drop_(masm, offsetToPC / kSystemPointerSize);
    // Replace the builtin index Smi on the stack with the instruction start
    // address of the builtin from the builtins table, and then jump to this
    // address
    Assembler::popq_Register(masm as *mut Assembler, kScratchRegister);
    Assembler::movq_Register_Operand(
        masm as *mut Assembler,
        kScratchRegister,
        MacroAssembler::EntryFromBuiltinIndexAsOperand(masm, kScratchRegister),
    );
    Assembler::jmp_Register(masm as *mut Assembler, kScratchRegister, false);
}

impl Generate {
    pub unsafe fn ContinueToCodeStubBuiltin(masm: *mut MacroAssembler) {
        Generate_ContinueToBuiltinHelper(masm, false, false);
    }

    pub unsafe fn ContinueToCodeStubBuiltinWithResult(masm: *mut MacroAssembler) {
        Generate_ContinueToBuiltinHelper(masm, false, true);
    }

    pub unsafe fn ContinueToJavaScriptBuiltin(masm: *mut MacroAssembler) {
        Generate_ContinueToBuiltinHelper(masm, true, false);
    }

    pub unsafe fn ContinueToJavaScriptBuiltinWithResult(masm: *mut MacroAssembler) {
        Generate_ContinueToBuiltinHelper(masm, true, true);
    }

    pub unsafe fn NotifyDeoptimized(masm: *mut MacroAssembler) {
        // Enter an internal frame.
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            MacroAssembler::CallRuntime(masm, Runtime::kNotifyDeoptimized);
            // Tear down internal frame.
        }
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, kPCOnStackSize);
            *v_1
        });
        Assembler::ret_(masm as *mut Assembler, AddArgumentPaddingSlots(1).wrapping_mul(kSystemPointerSize)); // Remove rax and padding.
    }
}

pub unsafe fn GenerateCall(
    masm: *mut MacroAssembler,
    argc: Register,
    target: Register,
    mode: ConvertReceiverMode,
    mut error_string_root: __Cr_optional_15d95<u16>,
) {
    let mut map = rcx;
    let instance_type = rdx;
    let mut non_callable = Label::new();
    let mut class_constructor = Label::new();
    MacroAssembler::JumpIfSmi(masm, target, &raw mut non_callable, Label::kFar);
    MacroAssembler::LoadMap(masm, map, target);
    MacroAssembler::CmpInstanceTypeRange(
        masm,
        map,
        instance_type,
        instance_types::FIRST_CALLABLE_JS_FUNCTION_TYPE,
        instance_types::LAST_CALLABLE_JS_FUNCTION_TYPE,
    );
    MacroAssembler::TailCallBuiltin_Condition(masm, Builtins::CallFunction(mode), below_equal);
    Assembler::cmpw_Register_Immediate(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32),
    );
    MacroAssembler::TailCallBuiltin_Condition(masm, builtin::CallBoundFunction, equal);
    // Check if target has a [[Call]] internal method.
    let flags = rcx;
    Assembler::movzxbl_Register_Operand(
        masm as *mut Assembler,
        flags,
        FieldOperand(map, offset_of!(Map, bit_field_) as i32),
    );
    map = no_reg;
    Assembler::testl_Register_Immediate(
        masm as *mut Assembler,
        flags,
        Immediate::new(BitField_bool_0_1_u8::base_kMask_b9260 as i32),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut non_callable, Label::kNear);
    // Check if target is a proxy and call CallProxy external builtin
    Assembler::cmpw_Register_Immediate(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_PROXY_TYPE as i32),
    );
    MacroAssembler::TailCallBuiltin_Condition(masm, builtin::CallProxy, equal);
    // Check if target is a wrapped function and call CallWrappedFunction external
    // builtin
    Assembler::cmpw_Register_Immediate(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_WRAPPED_FUNCTION_TYPE as i32),
    );
    MacroAssembler::TailCallBuiltin_Condition(masm, builtin::CallWrappedFunction, equal);
    // ES6 section 9.2.1 [[Call]] ( thisArgument, argumentsList)
    // Check that the function is not a "classConstructor".
    Assembler::cmpw_Register_Immediate(
        masm as *mut Assembler,
        instance_type,
        Immediate::new(instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut class_constructor, Label::kFar);
    // 2. Call to something else, which might have a [[Call]] internal method (if
    // not we raise an exception).
    // Overwrite the original receiver with the (original) target.
    let args = StackArgumentsAccessor::new(rax);
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        StackArgumentsAccessor::GetReceiverOperand(&raw const args),
        target,
    );
    // Let the "call_as_function_delegate" take care of the rest.
    MacroAssembler::LoadNativeContextSlot(masm, target, Context::CALL_AS_FUNCTION_DELEGATE_INDEX as i32);
    MacroAssembler::TailCallBuiltin(masm, Builtins::CallFunction(convert_receiver_mode::kNotNullOrUndefined));
    // 3. Call to something that is not callable.
    Assembler::bind(masm as *mut Assembler, &raw mut non_callable);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        if !error_string_root.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // Use the simpler error for Generate_Call
            MacroAssembler::Push_Register(masm, target);
            MacroAssembler::CallRuntime(masm, Runtime::kThrowCalledNonCallable);
        } else {
            // Use the more specific error for Function.prototype.call/apply
            MacroAssembler::LoadRoot(
                masm,
                rdx,
                *__Cr_optional_15d95::<u16>::__Cr_value_f7c19(&raw mut error_string_root),
            );
            MacroAssembler::Push_Register(masm, target);
            MacroAssembler::Push_Register(masm, rdx);
            MacroAssembler::CallRuntime(masm, Runtime::kThrowTargetNonFunction);
            MacroAssembler::Trap(masm);
        }
    }
    // 4. The function is a "classConstructor", need to raise an exception.
    Assembler::bind(masm as *mut Assembler, &raw mut class_constructor);
    {
        let _frame = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        MacroAssembler::Push_Register(masm, target);
        MacroAssembler::CallRuntime(masm, Runtime::kThrowConstructorNonCallableError);
        MacroAssembler::Trap(masm);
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
        let args = StackArgumentsAccessor::new(rax);
        MacroAssembler::LoadRoot(masm, rdx, root_index::kUndefinedValue);
        Assembler::movq_Register_Register(masm as *mut Assembler, rbx, rdx);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdi,
            StackArgumentsAccessor::op_index(&raw const args, 0),
        );
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(0)));
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut no_this_arg, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdx,
            StackArgumentsAccessor::op_index(&raw const args, 1),
        );
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(1)));
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut no_arg_array, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rbx,
            StackArgumentsAccessor::op_index(&raw const args, 2),
        );
        Assembler::bind(masm as *mut Assembler, &raw mut no_arg_array);
        Assembler::bind(masm as *mut Assembler, &raw mut no_this_arg);
        MacroAssembler::DropArgumentsAndPushNewReceiver_Register(masm, rax, rdx, rcx);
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
        MacroAssembler::JumpIfRoot(masm, rbx, root_index::kNullValue, &raw mut no_arguments, Label::kNear);
        MacroAssembler::JumpIfRoot(masm, rbx, root_index::kUndefinedValue, &raw mut no_arguments, Label::kNear);
        // 4a. Apply the receiver to the given argArray.
        MacroAssembler::TailCallBuiltin(masm, builtin::CallWithArrayLike);
        // 4b. The argArray is either null or undefined, so we tail call without any
        // arguments to the receiver. Since we did not create a frame for
        // Function.prototype.apply() yet, we use a normal Call builtin here.
        Assembler::bind(masm as *mut Assembler, &raw mut no_arguments);
        MacroAssembler::Move_Register_isize(masm, rax, JSParameterCount(0) as isize);
        let target = rdi;
        GenerateCall(
            masm,
            rax,
            target,
            convert_receiver_mode::kAny,
            __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kFunction_prototype_apply_string),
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
        let args = StackArgumentsAccessor::new(rax);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdi,
            StackArgumentsAccessor::GetReceiverOperand(&raw const args),
        );
        // 2. Save the return address and drop the callable.
        MacroAssembler::PopReturnAddressTo(masm, rbx);
        MacroAssembler::Pop_Register(masm, kScratchRegister);
        // 3. Make sure we have at least one argument.
        let mut done = Label::new();
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(0)));
        Assembler::j_Label_ptr(masm as *mut Assembler, greater, &raw mut done, Label::kNear);
        MacroAssembler::PushRoot(masm, root_index::kUndefinedValue);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // 4. Push back the return address one slot down on the stack (overwriting the
        // original callable), making the original first argument the new receiver.
        MacroAssembler::PushReturnAddressFrom(masm, rbx);
        Assembler::decq_Register(masm as *mut Assembler, rax); // One fewer argument (first argument is new receiver).
        // 5. Call the callable.
        // Since we did not create a frame for Function.prototype.call() yet,
        // we use a normal Call builtin here.

        let target = rdi;
        GenerateCall(
            masm,
            rax,
            target,
            convert_receiver_mode::kAny,
            __Cr_optional_15d95::<u16>::__Cr_new_T_389_124fd(root_index::kFunction_prototype_call_string),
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
        let args = StackArgumentsAccessor::new(rax);
        MacroAssembler::LoadRoot(masm, rdi, root_index::kUndefinedValue);
        Assembler::movq_Register_Register(masm as *mut Assembler, rdx, rdi);
        Assembler::movq_Register_Register(masm as *mut Assembler, rbx, rdi);
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(1)));
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdi,
            StackArgumentsAccessor::op_index(&raw const args, 1),
        ); // target
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdx,
            StackArgumentsAccessor::op_index(&raw const args, 2),
        ); // thisArgument
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(3)));
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rbx,
            StackArgumentsAccessor::op_index(&raw const args, 3),
        ); // argumentsList
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MacroAssembler::DropArgumentsAndPushNewReceiver_Register(masm, rax, rdx, rcx);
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
        MacroAssembler::TailCallBuiltin(masm, builtin::CallWithArrayLike);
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
        let args = StackArgumentsAccessor::new(rax);
        MacroAssembler::LoadRoot(masm, rdi, root_index::kUndefinedValue);
        Assembler::movq_Register_Register(masm as *mut Assembler, rdx, rdi);
        Assembler::movq_Register_Register(masm as *mut Assembler, rbx, rdi);
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(1)));
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdi,
            StackArgumentsAccessor::op_index(&raw const args, 1),
        ); // target
        Assembler::movq_Register_Register(masm as *mut Assembler, rdx, rdi); // new.target defaults to target
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rbx,
            StackArgumentsAccessor::op_index(&raw const args, 2),
        ); // argumentsList
        Assembler::cmpq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(JSParameterCount(3)));
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut done, Label::kNear);
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdx,
            StackArgumentsAccessor::op_index(&raw const args, 3),
        ); // new.target
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MacroAssembler::DropArgumentsAndPushNewReceiver(
            masm,
            rax,
            MacroAssembler::RootAsOperand(masm, root_index::kUndefinedValue),
            rcx,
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
        MacroAssembler::TailCallBuiltin(masm, builtin::ConstructWithArrayLike);
    }
}

/// Allocate new stack space for |count| arguments and shift all existing
/// arguments already on the stack. |pointer_to_new_space_out| points to the
/// first free slot on the stack to copy additional arguments to and
/// |argc_in_out| is updated to include |count|.
pub unsafe fn Generate_AllocateSpaceAndShiftExistingArguments(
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
    let new_space = kScratchRegister;
    Assembler::movq_Register_Register(masm as *mut Assembler, old_rsp, rsp);
    Assembler::leaq_Register_Operand(masm as *mut Assembler, new_space, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_ScaleFactor_i32(v_1, count, times_system_pointer_size, 0);
        *v_1
    });
    MacroAssembler::AllocateStackSpace_Register(masm, new_space);
    let copy_count = argc_in_out;
    let current = scratch2;
    let value = kScratchRegister;
    let mut loop_ = Label::new();
    let mut entry = Label::new();
    MacroAssembler::Move_Register_isize(masm, current, 0);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut entry, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    Assembler::movq_Register_Operand(masm as *mut Assembler, value, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_2, old_rsp, current, times_system_pointer_size, 0);
        *v_2
    });
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rsp, current, times_system_pointer_size, 0);
            *v_3
        },
        value,
    );
    Assembler::incq_Register(masm as *mut Assembler, current);
    Assembler::bind(masm as *mut Assembler, &raw mut entry);
    Assembler::cmpq_Register_Register(masm as *mut Assembler, current, copy_count);
    Assembler::j_Label_ptr(masm as *mut Assembler, less_equal, &raw mut loop_, Label::kNear);
    // Point to the next free slot above the shifted arguments (copy_count + 1
    // slot for the return address).
    Assembler::leaq_Register_Operand(masm as *mut Assembler, pointer_to_new_space_out, {
        rt::local!(v_4, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            v_4,
            rsp,
            copy_count,
            times_system_pointer_size,
            kSystemPointerSize,
        );
        *v_4
    });
    // We use addl instead of addq here because we can omit REX.W, saving 1 byte.
    // We are especially constrained here because we are close to reaching the
    // limit for a near jump to the stackoverflow label, so every byte counts.
    Assembler::addl_Register_Register(masm as *mut Assembler, argc_in_out, count); // Update total number of arguments.
}

impl Generate {
    /// static
    /// TODO(v8:11615): Observe Code::kMaxArguments in CallOrConstructVarargs
    pub unsafe fn CallOrConstructVarargs(masm: *mut MacroAssembler, target_builtin: Builtin) {
        // ----------- S t a t e -------------
        //  -- rdi    : target
        //  -- rax    : number of parameters on the stack
        //  -- rbx    : arguments list (a FixedArray)
        //  -- rcx    : len (number of elements to push from args)
        //  -- rdx    : new.target (for [[Construct]])
        //  -- rsp[0] : return address
        // -----------------------------------

        if FlagValues::debug_code.to_bool() {
            // Allow rbx to be a FixedArray, or a FixedDoubleArray if rcx == 0.
            let mut ok = Label::new();
            let mut fail = Label::new();
            let map = r9;
            MacroAssembler::LoadMap(masm, map, rbx);
            MacroAssembler::CmpInstanceType(masm, map, instance_types::FIXED_ARRAY_TYPE);
            Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut ok, Label::kFar);
            MacroAssembler::CmpInstanceType(masm, map, instance_types::FIXED_DOUBLE_ARRAY_TYPE);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut fail, Label::kFar);
            MacroAssembler::Cmp(masm, rcx, 0);
            Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut ok, Label::kFar);
            // Fall through.
            Assembler::bind(masm as *mut Assembler, &raw mut fail);
            MacroAssembler::Abort(masm, abort_reason::kOperandIsNotAFixedArray);
            Assembler::bind(masm as *mut Assembler, &raw mut ok);
        }
        let mut stack_overflow = Label::new();
        MacroAssembler::StackOverflowCheck(masm, rcx, &raw mut stack_overflow, Label::kNear);
        // Push additional arguments onto the stack.
        // Move the arguments already in the stack,
        // including the receiver and the return address.
        // rcx: Number of arguments to make room for.
        // rax: Number of arguments already on the stack.
        // r8: Points to first free slot on the stack after arguments were shifted.
        Generate_AllocateSpaceAndShiftExistingArguments(masm, rcx, rax, r8, r9, r12);
        // Copy the additional arguments onto the stack.
        let value = r12;
        let src = rbx;
        let dest = r8;
        let num = rcx;
        let current = r9;
        MacroAssembler::Move_Register_isize(masm, current, 0);
        let mut done = Label::new();
        let mut push = Label::new();
        let mut loop_ = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::cmpl_Register_Register(masm as *mut Assembler, current, num);
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut done, Label::kNear);
        // Turn the hole into undefined as we go.
        MacroAssembler::LoadTaggedField(
            masm,
            value,
            FieldOperand_Register(src, current, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
        );
        MacroAssembler::CompareRoot_Register(masm, value, root_index::kTheHoleValue, comparison_mode::kDefault);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut push, Label::kNear);
        MacroAssembler::LoadRoot(masm, value, root_index::kUndefinedValue);
        Assembler::bind(masm as *mut Assembler, &raw mut push);
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, dest, current, times_system_pointer_size, 0);
                *v_1
            },
            value,
        );
        Assembler::incl_Register(masm as *mut Assembler, current);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut loop_, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Tail-call to the actual Call or Construct builtin.
        MacroAssembler::TailCallBuiltin(masm, target_builtin);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        // Rewrite the stack frame to capture target, arguments list and length
        // Pop return address
        MacroAssembler::Pop_Register(masm, kScratchRegister);
        // - receiver already on the stack.
        const { assert!(SuperSpreadArgs::kReceiverOffsetFromEnd == 4) };
        // - target
        const { assert!(SuperSpreadArgs::kTargetOffsetFromEnd == 3) };
        MacroAssembler::Push_Register(masm, rdi);
        // - arguments list
        const { assert!(SuperSpreadArgs::kArglistOffsetFromEnd == 2) };
        MacroAssembler::Push_Register(masm, rbx);
        // - len of arguments list
        const { assert!(SuperSpreadArgs::kArglistLengthOffsetFromEnd == 1) };
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Push_Register(masm, rcx);
        // - return address
        MacroAssembler::Push_Register(masm, kScratchRegister);
        // - adjust arg count
        Assembler::addq_Register_Immediate(
            masm as *mut Assembler,
            rax,
            Immediate::new(SuperSpreadArgs::kNumExtraArgs - 1),
        );
        MacroAssembler::TailCallRuntime(masm, Runtime::kVarargStackOverflow);
    }

    pub unsafe fn CallOrConstructForwardVarargs(
        masm: *mut MacroAssembler,
        mode: Builtins_CallOrConstructMode,
        target_builtin: Builtin,
    ) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (for [[Construct]] calls)
        //  -- rdi : the target to call (can be any Object)
        //  -- rcx : start index (to support rest parameters)
        // -----------------------------------

        // Check if new.target has a [[Construct]] internal method.
        if mode == builtins_call_or_construct_mode::kConstruct {
            let mut new_target_constructor = Label::new();
            let mut new_target_not_constructor = Label::new();
            MacroAssembler::JumpIfSmi(masm, rdx, &raw mut new_target_not_constructor, Label::kNear);
            MacroAssembler::LoadMap(masm, rbx, rdx);
            Assembler::testb_Immediate(
                masm as *mut Assembler,
                FieldOperand(rbx, offset_of!(Map, bit_field_) as i32),
                Immediate::new(BitField_bool_5_1_u8::base_kMask_a00a7 as i32),
            );
            Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut new_target_constructor, Label::kNear);
            Assembler::bind(masm as *mut Assembler, &raw mut new_target_not_constructor);
            {
                let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
                MacroAssembler::EnterFrame(masm, StackFrame::INTERNAL);
                MacroAssembler::Push_Register(masm, rdx);
                MacroAssembler::CallRuntime(masm, Runtime::kThrowNotConstructor);
            }
            Assembler::bind(masm as *mut Assembler, &raw mut new_target_constructor);
        }
        let mut stack_done = Label::new();
        let mut stack_overflow = Label::new();
        Assembler::movq_Register_Operand(masm as *mut Assembler, r8, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kArgCOffset);
            *v_1
        });
        Assembler::decq_Register(masm as *mut Assembler, r8); // Exclude receiver.
        Assembler::subl_Register_Register(masm as *mut Assembler, r8, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, less_equal, &raw mut stack_done, Label::kFar);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments already in the stack
        //  -- rbp : point to the caller stack frame
        //  -- rcx : start index (to support rest parameters)
        //  -- rdx : the new target (for [[Construct]] calls)
        //  -- rdi : the target to call (can be any Object)
        //  -- r8  : number of arguments to copy, i.e. arguments count - start index
        // -----------------------------------

        // Check for stack overflow.
        MacroAssembler::StackOverflowCheck(masm, r8, &raw mut stack_overflow, Label::kNear);
        // Forward the arguments from the caller frame.
        // Move the arguments already in the stack,
        // including the receiver and the return address.
        // r8: Number of arguments to make room for.
        // rax: Number of arguments already on the stack.
        // r9: Points to first free slot on the stack after arguments were shifted.
        Generate_AllocateSpaceAndShiftExistingArguments(masm, r8, rax, r9, r12, r15);
        // Point to the first argument to copy (skipping receiver).
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rcx, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_ScaleFactor_i32(
                v_2,
                rcx,
                times_system_pointer_size,
                CommonFrameConstants::kFixedFrameSizeAboveFp + kSystemPointerSize,
            );
            *v_2
        });
        Assembler::addq_Register_Register(masm as *mut Assembler, rcx, rbp);
        // Copy the additional caller arguments onto the stack.
        // TODO(victorgomes): Consider using forward order as potentially more cache
        // friendly.
        let src = rcx;
        let dest = r9;
        let num = r8;
        let mut loop_ = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut loop_);
        Assembler::decq_Register(masm as *mut Assembler, num);
        Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, src, num, times_system_pointer_size, 0);
            *v_3
        });
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_4, dest, num, times_system_pointer_size, 0);
                *v_4
            },
            kScratchRegister,
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut loop_, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_done);
        // Tail-call to the actual Call or Construct builtin.
        MacroAssembler::TailCallBuiltin(masm, target_builtin);
        Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
        MacroAssembler::TailCallRuntime(masm, Runtime::kThrowStackOverflow);
    }

    pub unsafe fn CallFunction(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the function to call (checked to be a JSFunction)
        // -----------------------------------

        let args = StackArgumentsAccessor::new(rax);
        MacroAssembler::LoadTaggedField(
            masm,
            rdx,
            FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        // -----------------------------------

        // Enter the context of the function; ToObject has to run in the function
        // context, and we also need to take the global proxy from the function
        // context in case of conversion.
        MacroAssembler::LoadTaggedField(masm, rsi, FieldOperand(rdi, offset_of!(JSFunction, context_) as i32));
        // We need to convert the receiver for non-native sloppy mode functions.
        let mut done_convert = Label::new();
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            FieldOperand(rdx, offset_of!(SharedFunctionInfo, flags_) as i32),
            Immediate::new((BitField_bool_5_1::base_kMask_1b288 | BitField_bool_6_1::base_kMask_f0941) as i32),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut done_convert, Label::kFar);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        //  -- rsi : the function context.
        // -----------------------------------

        if mode == convert_receiver_mode::kNullOrUndefined {
            // Patch receiver to global proxy.
            MacroAssembler::LoadGlobalProxy(masm, rcx);
        } else {
            let mut convert_to_object = Label::new();
            let mut convert_receiver = Label::new();
            Assembler::movq_Register_Operand(
                masm as *mut Assembler,
                rcx,
                StackArgumentsAccessor::GetReceiverOperand(&raw const args),
            );
            MacroAssembler::JumpIfSmi(masm, rcx, &raw mut convert_to_object, Label::kNear);
            MacroAssembler::JumpIfJSAnyIsNotPrimitive(
                masm,
                rcx,
                rbx,
                &raw mut done_convert,
                Label::kNear,
                kUnsignedGreaterThanEqual,
            );
            if mode != convert_receiver_mode::kNotNullOrUndefined {
                let mut convert_global_proxy = Label::new();
                MacroAssembler::JumpIfRoot(
                    masm,
                    rcx,
                    root_index::kUndefinedValue,
                    &raw mut convert_global_proxy,
                    Label::kNear,
                );
                MacroAssembler::JumpIfNotRoot(
                    masm,
                    rcx,
                    root_index::kNullValue,
                    &raw mut convert_to_object,
                    Label::kNear,
                );
                Assembler::bind(masm as *mut Assembler, &raw mut convert_global_proxy);
                // Patch receiver to global proxy.
                MacroAssembler::LoadGlobalProxy(masm, rcx);
                Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut convert_receiver, Label::kFar);
            }
            Assembler::bind(masm as *mut Assembler, &raw mut convert_to_object);
            {
                // Convert receiver using ToObject.
                // TODO(bmeurer): Inline the allocation here to avoid building the frame
                // in the fast case? (fall back to AllocateInNewSpace?)
                let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
                MacroAssembler::SmiTag(masm, rax);
                MacroAssembler::Push_Register(masm, rax);
                MacroAssembler::Push_Register(masm, rdi);
                Assembler::movq_Register_Register(masm as *mut Assembler, rax, rcx);
                MacroAssembler::Push_Register(masm, rsi);
                MacroAssembler::CallBuiltin(masm, builtin::ToObject);
                MacroAssembler::Pop_Register(masm, rsi);
                Assembler::movq_Register_Register(masm as *mut Assembler, rcx, rax);
                MacroAssembler::Pop_Register(masm, rdi);
                MacroAssembler::Pop_Register(masm, rax);
                MacroAssembler::SmiUntagUnsigned(masm, rax);
            }
            MacroAssembler::LoadTaggedField(
                masm,
                rdx,
                FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
            );
            Assembler::bind(masm as *mut Assembler, &raw mut convert_receiver);
        }
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            StackArgumentsAccessor::GetReceiverOperand(&raw const args),
            rcx,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut done_convert);
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the shared function info.
        //  -- rdi : the function to call (checked to be a JSFunction)
        //  -- rsi : the function context.
        // -----------------------------------

        MacroAssembler::InvokeFunctionCode(masm, rdi, no_reg, rax, invoke_type::kJump, argument_adaption_mode::kAdapt);
    }
}

pub unsafe fn Generate_PushBoundArguments(masm: *mut MacroAssembler) {
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    // -----------------------------------

    // Load [[BoundArguments]] into rcx and length of that into rbx.
    let mut no_bound_arguments = Label::new();
    MacroAssembler::LoadTaggedField(masm, rcx, FieldOperand(rdi, offset_of!(JSBoundFunction, bound_arguments_) as i32));
    Assembler::movl_Register_Operand(
        masm as *mut Assembler,
        rbx,
        FieldOperand(rcx, offset_of!(FixedArray, base.base.length_) as i32),
    );
    Assembler::testl_Register_Register(masm as *mut Assembler, rbx, rbx);
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut no_bound_arguments, Label::kFar);
    // ----------- S t a t e -------------
    //  -- rax : the number of arguments
    //  -- rdx : new.target (only in case of [[Construct]])
    //  -- rdi : target (checked to be a JSBoundFunction)
    //  -- rcx : the [[BoundArguments]] (implemented as FixedArray)
    //  -- rbx : the number of [[BoundArguments]] (checked to be non-zero)
    // -----------------------------------

    // Check the stack for overflow.
    let mut stack_overflow = Label::new();
    MacroAssembler::StackOverflowCheck(masm, rbx, &raw mut stack_overflow, Label::kNear);
    let mut done = Label::new();
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        MacroAssembler::EnterFrame(masm, StackFrame::INTERNAL);
        MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut done);
    // Save Return Address and Receiver into registers.
    MacroAssembler::Pop_Register(masm, r8);
    MacroAssembler::Pop_Register(masm, r10);
    // Push [[BoundArguments]] to the stack.
    let mut loop_ = Label::new();
    Assembler::addq_Register_Register(masm as *mut Assembler, rax, rbx); // Adjust effective number of arguments.
    Assembler::bind(masm as *mut Assembler, &raw mut loop_);
    // Instead of doing decl(rbx) here subtract kTaggedSize from the header
    // offset in order to be able to move decl(rbx) right before the loop
    // condition. This is necessary in order to avoid flags corruption by
    // pointer decompression code.
    MacroAssembler::LoadTaggedField(
        masm,
        r12,
        FieldOperand_Register(
            rcx,
            rbx,
            times_tagged_size,
            FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kTaggedSize),
        ),
    );
    MacroAssembler::Push_Register(masm, r12);
    Assembler::decl_Register(masm as *mut Assembler, rbx);
    Assembler::j_Label_ptr(masm as *mut Assembler, greater, &raw mut loop_, Label::kFar);
    // Recover Receiver and Return Address.
    MacroAssembler::Push_Register(masm, r10);
    MacroAssembler::Push_Register(masm, r8);
    Assembler::bind(masm as *mut Assembler, &raw mut no_bound_arguments);
}

impl Generate {
    pub unsafe fn CallBoundFunctionImpl(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the function to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Patch the receiver to [[BoundThis]].
        let args = StackArgumentsAccessor::new(rax);
        MacroAssembler::LoadTaggedField(masm, rbx, FieldOperand(rdi, offset_of!(JSBoundFunction, bound_this_) as i32));
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            StackArgumentsAccessor::GetReceiverOperand(&raw const args),
            rbx,
        );
        // Push the [[BoundArguments]] onto the stack.
        Generate_PushBoundArguments(masm);
        // Call the [[BoundTargetFunction]] via the Call builtin.
        MacroAssembler::LoadTaggedField(
            masm,
            rdi,
            FieldOperand(rdi, offset_of!(JSBoundFunction, bound_target_function_) as i32),
        );
        MacroAssembler::TailCallBuiltin(masm, Builtins::Call(convert_receiver_mode::kAny));
    }

    pub unsafe fn Call(masm: *mut MacroAssembler, mode: ConvertReceiverMode) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdi : the target to call (can be any Object)
        // -----------------------------------
        let target = rdi;
        GenerateCall(masm, rax, target, mode, __Cr_optional_15d95::<u16>::__Cr_new_nullopt_t_10467(nullopt));
    }

    pub unsafe fn ConstructFunction(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSFunction)
        // -----------------------------------
        // Calling convention for function specific ConstructStubs require
        // rbx to contain either an AllocationSite or undefined.
        MacroAssembler::LoadRoot(masm, rbx, root_index::kUndefinedValue);
        // Jump to JSBuiltinsConstructStub or JSConstructStubGeneric.
        let shared_function_info = TaggedRegister::new(rcx);
        MacroAssembler::LoadTaggedField_TaggedRegister(
            masm,
            shared_function_info,
            FieldOperand(rdi, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            FieldOperand_TaggedRegister(shared_function_info, offset_of!(SharedFunctionInfo, flags_) as i32),
            Immediate::new(BitField_bool_23_1::base_kMask_d28f5 as i32),
        );
        MacroAssembler::TailCallBuiltin_Condition(masm, builtin::JSBuiltinsConstructStub, not_zero);
        MacroAssembler::TailCallBuiltin(masm, builtin::JSConstructStubGeneric);
    }

    pub unsafe fn ConstructBoundFunction(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (checked to be a constructor)
        //  -- rdi : the constructor to call (checked to be a JSBoundFunction)
        // -----------------------------------
        // Push the [[BoundArguments]] onto the stack.
        Generate_PushBoundArguments(masm);
        // Patch new.target to [[BoundTargetFunction]] if new.target equals target.
        let mut done = Label::new();
        Assembler::cmpq_Register_Register(masm as *mut Assembler, rdi, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut done, Label::kNear);
        MacroAssembler::LoadTaggedField(
            masm,
            rdx,
            FieldOperand(rdi, offset_of!(JSBoundFunction, bound_target_function_) as i32),
        );
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Construct the [[BoundTargetFunction]] via the Construct builtin.
        MacroAssembler::LoadTaggedField(
            masm,
            rdi,
            FieldOperand(rdi, offset_of!(JSBoundFunction, bound_target_function_) as i32),
        );
        MacroAssembler::TailCallBuiltin(masm, builtin::Construct);
    }

    pub unsafe fn Construct(masm: *mut MacroAssembler) {
        // ----------- S t a t e -------------
        //  -- rax : the number of arguments
        //  -- rdx : the new target (either the same as the constructor or
        //           the JSFunction on which new was invoked initially)
        //  -- rdi : the constructor to call (can be any Object)
        // -----------------------------------
        let argc = rax;
        let target = rdi;
        let map = rcx;
        let instance_type = r8;
        let args = StackArgumentsAccessor::new(argc);
        // Check if target is a Smi.
        let mut non_constructor = Label::new();
        MacroAssembler::JumpIfSmi(masm, target, &raw mut non_constructor, Label::kFar);
        // Check if target has a [[Construct]] internal method.
        MacroAssembler::LoadMap(masm, map, target);
        Assembler::testb_Immediate(
            masm as *mut Assembler,
            FieldOperand(map, offset_of!(Map, bit_field_) as i32),
            Immediate::new(BitField_bool_5_1_u8::base_kMask_a00a7 as i32),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut non_constructor, Label::kFar);
        // Dispatch based on instance type.
        MacroAssembler::CmpInstanceTypeRange(
            masm,
            map,
            instance_type,
            instance_types::FIRST_JS_FUNCTION_TYPE,
            instance_types::LAST_JS_FUNCTION_TYPE,
        );
        MacroAssembler::TailCallBuiltin_Condition(masm, builtin::ConstructFunction, below_equal);
        // Only dispatch to bound functions after checking whether they are
        // constructors.
        Assembler::cmpw_Register_Immediate(
            masm as *mut Assembler,
            instance_type,
            Immediate::new(instance_types::JS_BOUND_FUNCTION_TYPE as i32),
        );
        MacroAssembler::TailCallBuiltin_Condition(masm, builtin::ConstructBoundFunction, equal);
        // Only dispatch to proxies after checking whether they are constructors.
        Assembler::cmpw_Register_Immediate(
            masm as *mut Assembler,
            instance_type,
            Immediate::new(instance_types::JS_PROXY_TYPE as i32),
        );
        MacroAssembler::TailCallBuiltin_Condition(masm, builtin::ConstructProxy, equal);
        // Called Construct on an exotic Object with a [[Construct]] internal method.
        // Overwrite the original receiver with the (original) target.
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            StackArgumentsAccessor::GetReceiverOperand(&raw const args),
            target,
        );
        // Let the "call_as_constructor_delegate" take care of the rest.
        MacroAssembler::LoadNativeContextSlot(masm, target, Context::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX as i32);
        MacroAssembler::TailCallBuiltin(masm, Builtins::CallFunction(convert_receiver_mode::kAny));
        // Called Construct on an Object that doesn't have a [[Construct]] internal
        // method.
        Assembler::bind(masm as *mut Assembler, &raw mut non_constructor);
        MacroAssembler::TailCallBuiltin(masm, builtin::ConstructedNonConstructable);
    }
}

pub unsafe fn Generate_OSREntry(masm: *mut MacroAssembler, entry_address: Register) {
    // Drop the return address on the stack and jump to the OSR entry
    // point of the function.
    MacroAssembler::Drop_(masm, 1);
    // TODO(sroettger): Use the notrack prefix since not all OSR entries emit an
    // endbr instruction yet.
    Assembler::jmp_Register(masm as *mut Assembler, entry_address, /* notrack= */ true);
}

pub type OsrSourceTier = i32;
pub mod osr_source_tier {
    pub const kInterpreter: i32 = 0;
    pub const kBaseline: i32 = 1;
    pub const kMaglev: i32 = 2;
}

pub unsafe fn OnStackReplacement(
    masm: *mut MacroAssembler,
    source: OsrSourceTier,
    maybe_target_code: Register,
    expected_param_count: Register,
) {
    let mut jump_to_optimized_code = Label::new();
    // If maybe_target_code is not null, no need to call into runtime.
    Assembler::testq_Register_Register(masm as *mut Assembler, maybe_target_code, maybe_target_code);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut jump_to_optimized_code, Label::kNear);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        // Preserve arguments
        MacroAssembler::Push_Register(masm, expected_param_count);
        MacroAssembler::CallRuntime(masm, Runtime::kCompileOptimizedOSR);
        MacroAssembler::Pop_Register(masm, expected_param_count);
    }
    // If the code object is null, just return to the caller.
    Assembler::testq_Register_Register(masm as *mut Assembler, rax, rax);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut jump_to_optimized_code, Label::kNear);
    Assembler::ret_(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut jump_to_optimized_code);
    if source == osr_source_tier::kMaglev {
        // Maglev doesn't enter OSR'd code itself, since OSR depends on the
        // unoptimized (~= Ignition) stack frame layout. Instead, return to Maglev
        // code and let it deoptimize.
        Assembler::ret_(masm as *mut Assembler, 0);
        return;
    }
    let scratch = rcx;
    rt::check!(
        !AreAliased_Register_Register_Register(maybe_target_code, expected_param_count, scratch),
        V8_Fatal,
        c"!AreAliased(maybe_target_code, expected_param_count, scratch)"
    );
    // OSR entry tracing.
    let mut next = Label::new();
    Assembler::cmpb_Immediate(
        masm as *mut Assembler,
        MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
            masm,
            ExternalReference::address_of_log_or_trace_osr(),
            kScratchRegister,
        ),
        Immediate::new(0),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut next, Label::kNear);
    {
        let _scope_2 = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
        // Preserve arguments
        MacroAssembler::Push_Register(masm, maybe_target_code);
        MacroAssembler::Push_Register(masm, expected_param_count);
        MacroAssembler::CallRuntime_i32(masm, Runtime::kLogOrTraceOptimizedOSREntry, 0);
        MacroAssembler::Pop_Register(masm, expected_param_count);
        MacroAssembler::Pop_Register(masm, maybe_target_code);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut next);
    // The code may have been marked for deoptimization since the caller loaded
    // it, e.g. by a GC during the budget interrupt. Return to the caller in that
    // case. There are no further runtime calls between here and OSR entry.
    let mut not_marked = Label::new();
    MacroAssembler::TestCodeIsMarkedForDeoptimization(masm, maybe_target_code);
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut not_marked, Label::kNear);
    Assembler::ret_(masm as *mut Assembler, 0);
    Assembler::bind(masm as *mut Assembler, &raw mut not_marked);
    if source == osr_source_tier::kInterpreter {
        // Drop the handler frame that is be sitting on top of the actual
        // JavaScript frame.
        Assembler::leave(masm as *mut Assembler);
    }
    // Check we are actually jumping to an OSR code object. This among other
    // things ensures that the object contains deoptimization data below.
    Assembler::movl_Register_Operand(
        masm as *mut Assembler,
        scratch,
        FieldOperand(maybe_target_code, Code::kOsrOffsetOffset as i32),
    );
    Assembler::cmpl_Register_Immediate(
        masm as *mut Assembler,
        scratch,
        Immediate::new(BytecodeOffset::None_().ToInt()),
    );
    MacroAssembler::SbxCheck(masm, not_equal, abort_reason::kExpectedOsrCode);
    // Check the target has a matching parameter count. This ensures that the OSR
    // code will correctly tear down our frame when leaving.
    Assembler::movzxwq_Register_Operand(
        masm as *mut Assembler,
        scratch,
        FieldOperand(maybe_target_code, Code::kParameterCountOffset as i32),
    );
    MacroAssembler::SmiUntag(masm, expected_param_count);
    Assembler::cmpq_Register_Register(masm as *mut Assembler, scratch, expected_param_count);
    MacroAssembler::SbxCheck(masm, equal, abort_reason::kOsrUnexpectedStackSize);
    MacroAssembler::LoadProtectedPointerField(
        masm,
        scratch,
        FieldOperand(maybe_target_code, Code::kDeoptimizationDataOrInterpreterDataOffset as i32),
    );
    // Load the OSR entrypoint offset from the deoptimization data.
    MacroAssembler::SmiUntagField(
        masm,
        scratch,
        FieldOperand(
            scratch,
            TaggedArrayBase_bb52::internal_OffsetOfElementAt_i32_086c1(DeoptimizationData::kOsrPcOffsetIndex),
        ),
    );
    MacroAssembler::LoadCodeInstructionStart(masm, maybe_target_code, maybe_target_code, kJSEntrypointTag);
    // Compute the target address = code_entry + osr_offset
    Assembler::addq_Register_Register(masm as *mut Assembler, maybe_target_code, scratch);
    Generate_OSREntry(masm, maybe_target_code);
}

impl Generate {
    pub unsafe fn InterpreterOnStackReplacement(masm: *mut MacroAssembler) {
        const { assert!(OnStackReplacementDescriptor::kParameterCount == 2) };
        OnStackReplacement(
            masm,
            osr_source_tier::kInterpreter,
            OnStackReplacementDescriptor::MaybeTargetCodeRegister(),
            OnStackReplacementDescriptor::ExpectedParameterCountRegister(),
        );
    }

    pub unsafe fn BaselineOnStackReplacement(masm: *mut MacroAssembler) {
        const { assert!(OnStackReplacementDescriptor::kParameterCount == 2) };
        Assembler::movq_Register_Operand(masm as *mut Assembler, kContextRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kContextOffset);
            *v_1
        });
        OnStackReplacement(
            masm,
            osr_source_tier::kBaseline,
            OnStackReplacementDescriptor::MaybeTargetCodeRegister(),
            OnStackReplacementDescriptor::ExpectedParameterCountRegister(),
        );
    }

    pub unsafe fn MaglevFunctionEntryStackCheck(masm: *mut MacroAssembler, save_new_target: bool) {
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            if save_new_target {
                PointerCompressionIsEnabled();
                MacroAssembler::Push_Register(masm, kJavaScriptCallNewTargetRegister);
            }
            MacroAssembler::Push_Register(masm, rax);
            MacroAssembler::CallRuntime_i32(masm, Runtime::kStackGuardWithGap, 1);
            if save_new_target {
                MacroAssembler::Pop_Register(masm, kJavaScriptCallNewTargetRegister);
            }
        }
        MacroAssembler::Ret(masm);
    }
}

pub unsafe fn Generate_RestoreFrameDescriptionRegisters(masm: *mut MacroAssembler, frame_description: Register) {
    // Set the xmm (simd / double) registers.
    let config = RegisterConfiguration::Default_();
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    let mut i: i32 = 0;
    while i < RegisterConfiguration::num_allocatable_simd128_registers(config) {
        let code = RegisterConfiguration::GetAllocatableSimd128Code(config, i);
        let xmm_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(code as i8);
        let src_offset = code.wrapping_mul(kSimd128Size).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm_reg, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, frame_description, src_offset);
            *v_1
        });
        i = i.wrapping_add(1);
    }
    // Restore the non-xmm registers from the stack.
    let mut i = kNumRegisters as i32 - 1;
    while i >= 0 {
        'next: {
            let r = RegisterBase::<Register>::internal_from_code_i8_468cf(i as i8);
            // Do not restore rsp and kScratchRegister.
            if r.base.op_eq(rsp.base) || r.base.op_eq(kScratchRegister.base) {
                break 'next;
            }
            Assembler::popq_Register(masm as *mut Assembler, r);
        }
        i = i.wrapping_sub(1);
    }
}

/// Returns the offset beyond the last saved FP register.
pub unsafe fn SaveWasmParams(masm: *mut MacroAssembler) -> i32 {
    // Save all parameter registers (see wasm-linkage.h). They might be
    // overwritten in the subsequent runtime call. We don't have any callee-saved
    // registers in wasm, so no need to store anything else.
    const {
        assert!(
            (WasmLiftoffSetupFrameConstants::kNumberOfSavedGpParamRegs + 1) as usize == rt::len(kGpParamRegisters.p()),
            "frame size mismatch"
        )
    };
    for reg in rt::values_in(kGpParamRegisters.p()) {
        MacroAssembler::Push_Register(masm, reg);
    }
    MacroAssembler::AllocateStackSpace(masm, (kSimd128Size as usize * rt::len(kFpParamRegisters.p())) as i32);
    let mut offset: i32 = 0;
    for reg in rt::values_in(kFpParamRegisters.p()) {
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, offset);
                *v_1
            },
            reg,
        );
        offset = offset.wrapping_add(kSimd128Size);
    }
    offset
}

/// Consumes the offset beyond the last saved FP register (as returned by
/// {SaveWasmParams}).
pub unsafe fn RestoreWasmParams(masm: *mut MacroAssembler, mut offset: i32) {
    let range_1 = base_Reversed_T_104_367cd::<XMMRegister>(kFpParamRegisters.p());
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_31f13::<XMMRegister>(begin_1, end_1) {
        let reg = *begin_1.__Cr_op_deref_const_6831b();
        offset = offset.wrapping_sub(kSimd128Size);
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, reg, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, offset);
            *v_1
        });
        reverse_iterator::<*const XMMRegister>::__Cr_op_inc_f7f1b(&raw mut begin_1);
    }
    Assembler::addq_Register_Immediate(
        masm as *mut Assembler,
        rsp,
        Immediate::new((kSimd128Size as usize * rt::len(kFpParamRegisters.p())) as i32),
    );
    let range_2 = base_Reversed_T_104_367cd::<Register>(kGpParamRegisters.p());
    let mut begin_2 = range_2.base_begin_const_9c209();
    let end_2 = range_2.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_31f13::<Register>(begin_2, end_2) {
        let reg = *begin_2.__Cr_op_deref_const_6831b();
        MacroAssembler::Pop_Register(masm, reg);
        reverse_iterator::<*const Register>::__Cr_op_inc_f7f1b(&raw mut begin_2);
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
        let func_index = kLiftoffFrameSetupFunctionReg;
        let vector = r15;
        let calling_pc = rdi;
        MacroAssembler::Pop_Register(masm, calling_pc);
        MacroAssembler::Push_Register(masm, rbp);
        MacroAssembler::Move_Register_Register(masm, rbp, rsp);
        MacroAssembler::Push_Immediate(masm, Immediate::new(StackFrame::TypeToMarker(StackFrame::WASM)));
        MacroAssembler::LoadTaggedField(
            masm,
            vector,
            FieldOperand(kWasmImplicitArgRegister, WasmTrustedInstanceData::kFeedbackVectorsOffset as i32),
        );
        MacroAssembler::LoadTaggedField(
            masm,
            vector,
            FieldOperand_Register(vector, func_index, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
        );
        let mut allocate_vector = Label::new();
        let mut done = Label::new();
        MacroAssembler::JumpIfSmi(masm, vector, &raw mut allocate_vector, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        // Increment the total invocation count of the function.
        MacroAssembler::SmiAddConstant(
            masm,
            FieldOperand(vector, FixedArray::OffsetOfDataStart_FixedArray()),
            Smi::FromInt(1),
        );
        MacroAssembler::Push_Register(masm, kWasmImplicitArgRegister);
        MacroAssembler::Push_Register(masm, vector);
        MacroAssembler::Push_Register(masm, calling_pc);
        Assembler::ret_(masm as *mut Assembler, 0);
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
        Assembler::movq_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, TypedFrameConstants::kFrameTypeOffset);
                *v_1
            },
            Immediate::new(StackFrame::TypeToMarker(StackFrame::WASM_LIFTOFF_SETUP)),
        );
        MacroAssemblerBase::set_has_frame(masm as *mut MacroAssemblerBase, true);
        MacroAssembler::Push_Register(masm, calling_pc);
        let offset = SaveWasmParams(masm);
        // Arguments to the runtime function: instance data, func_index.
        MacroAssembler::Push_Register(masm, kWasmImplicitArgRegister);
        MacroAssembler::SmiTag(masm, func_index);
        MacroAssembler::Push_Register(masm, func_index);
        // Allocate a stack slot where the runtime function can spill a pointer
        // to the NativeModule.
        MacroAssembler::Push_Register(masm, rsp);
        MacroAssembler::Move_Register_Tagged_Smi(masm, kContextRegister, Smi::zero());
        MacroAssembler::CallRuntime_i32(masm, Runtime::kWasmAllocateFeedbackVector, 3);
        Assembler::movq_Register_Register(masm as *mut Assembler, vector, kReturnRegister0);
        RestoreWasmParams(masm, offset);
        MacroAssembler::Pop_Register(masm, calling_pc);
        // Restore correct frame type.
        Assembler::movq_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rbp, TypedFrameConstants::kFrameTypeOffset);
                *v_2
            },
            Immediate::new(StackFrame::TypeToMarker(StackFrame::WASM)),
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
    }

    pub unsafe fn WasmCompileLazy(masm: *mut MacroAssembler) {
        // The function index was pushed to the stack by the caller as int32.
        MacroAssembler::Pop_Register(masm, r15);
        // Convert to Smi for the runtime call.
        MacroAssembler::SmiTag(masm, r15);
        {
            let _hard_abort = rt::scoped(HardAbortScope::new(masm as *mut MacroAssemblerBase)); // Avoid calls to Abort.
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            // Save all parameters and restore them before jumping to the generated code
            // later. The spilled parameters are *not* visited by GC, but the
            // `WasmCompileLazy` runtime function does not trigger GC except for
            // exceptions (and then we unwind before using the spilled values).
            let offset = SaveWasmParams(masm);
            // Push arguments for the runtime function.
            MacroAssembler::Push_Register(masm, kWasmImplicitArgRegister);
            MacroAssembler::Push_Register(masm, r15);
            // Initialize the JavaScript context with 0. CEntry will use it to
            // set the current context on the isolate.
            MacroAssembler::Move_Register_Tagged_Smi(masm, kContextRegister, Smi::zero());
            MacroAssembler::CallRuntime_i32(masm, Runtime::kWasmCompileLazy, 2);
            // The runtime function returns the jump table slot offset as a Smi. Use
            // that to compute the jump target in r15.
            MacroAssembler::SmiUntagUnsigned(masm, kReturnRegister0);
            Assembler::movq_Register_Register(masm as *mut Assembler, r15, kReturnRegister0);
            RestoreWasmParams(masm, offset);
            // After the instance data register has been restored, we can add the jump
            // table start to the jump table offset already stored in r15.
            Assembler::addq_Register_Operand(
                masm as *mut Assembler,
                r15,
                FieldMemOperand(kWasmImplicitArgRegister, WasmTrustedInstanceData::kJumpTableStartOffset as i32),
            );
        }
        // Finally, jump to the jump table slot for the function.
        Assembler::jmp_Register(masm as *mut Assembler, r15, false);
    }
}

pub type DebugBreakKind = i32;
pub mod debug_break_kind {
    /// Breakpoint or stepping (WasmDebugBreak).
    pub const kBreak: i32 = 0;
    /// Trap in debug code or trap handler (WasmTrapHandlerThrowTrap).
    pub const kTrap: i32 = 1;
}

pub unsafe fn Generate_WasmDebugBreakOrTrap(masm: *mut MacroAssembler, kind: DebugBreakKind) {
    let _hard_abort = rt::scoped(HardAbortScope::new(masm as *mut MacroAssemblerBase)); // Avoid calls to Abort.
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::WASM_DEBUG_BREAK, SourceLocation::new()));
        // Save all parameter registers. They might hold live values, we restore
        // them after the runtime call (for kBreak), or allow DevTools to inspect
        // them at trap sites (for kTrap).
        // Note: For non-debug execution, saving registers and creating a
        // WASM_DEBUG_BREAK frame for trap handler traps might be redundant, but
        // traps are cold exceptional paths so this negligible overhead is fine to
        // keep the landing pad and trap handling unified.
        let range_1 = base_Reversed_T_104_8ff35::<Register>(WasmDebugBreakFrameConstants::kPushedGpRegs);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while RegListBase_ReverseIterator::<Register>::op_ne(&raw mut begin_1, end_1) {
            let reg = RegListBase_ReverseIterator::<Register>::internal_op_deref_fca94(&raw mut begin_1);
            MacroAssembler::Push_Register(masm, reg);
            RegListBase_ReverseIterator::<Register>::internal_op_inc_9768e(&raw mut begin_1);
        }
        let kFpStackSize = kSimd128Size * WasmDebugBreakFrameConstants::kNumPushedFpRegisters;
        MacroAssembler::AllocateStackSpace(masm, kFpStackSize);
        let mut offset = kFpStackSize;
        let range_2 = base_Reversed_T_104_8ff35::<XMMRegister>(WasmDebugBreakFrameConstants::kPushedFpRegs);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while RegListBase_ReverseIterator::<XMMRegister>::op_ne(&raw mut begin_2, end_2) {
            let reg = RegListBase_ReverseIterator::<XMMRegister>::internal_op_deref_7db8f(&raw mut begin_2);
            offset = offset.wrapping_sub(kSimd128Size);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, offset);
                    *v_1
                },
                reg,
            );
            RegListBase_ReverseIterator::<XMMRegister>::internal_op_inc_36825(&raw mut begin_2);
        }
        // Load instance data.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, 0);
            *v_2
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, kWasmImplicitArgRegister, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, kScratchRegister, WasmFrameConstants::kWasmInstanceDataOffset);
            *v_3
        });
        MacroAssembler::LoadTaggedField(
            masm,
            kContextRegister,
            FieldOperand(kWasmImplicitArgRegister, WasmTrustedInstanceData::kNativeContextOffset as i32),
        );
        if kind == debug_break_kind::kTrap {
            // Reason was pushed before the frame.
            // [rbp+0]=saved rbp, [rbp+8]=return address, [rbp+16]=reason.
            Assembler::pushq(masm as *mut Assembler, {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rbp, 2 * kSystemPointerSize);
                *v_4
            });
            MacroAssembler::CallRuntime_i32(masm, Runtime::kThrowWasmError, 1);
            Assembler::int3(masm as *mut Assembler);
        } else {
            MacroAssembler::CallRuntime_i32(masm, Runtime::kWasmDebugBreak, 0);
            // Restore registers.
            let mut begin_3 = (*WasmDebugBreakFrameConstants_kPushedFpRegs_.p()).begin();
            let end_3 = (*WasmDebugBreakFrameConstants_kPushedFpRegs_.p()).end();
            while RegListBase_Iterator_::<XMMRegister>::op_ne(&raw mut begin_3, end_3) {
                let reg = RegListBase_Iterator_::<XMMRegister>::internal_op_deref_8522d(&raw mut begin_3);
                Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, reg, {
                    rt::local!(v_5, Operand);
                    Operand::ctor_Register_i32(v_5, rsp, offset);
                    *v_5
                });
                offset = offset.wrapping_add(kSimd128Size);
                RegListBase_Iterator_::<XMMRegister>::internal_op_inc_31aaf(&raw mut begin_3);
            }
            Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kFpStackSize));
            let mut begin_4 = (*WasmDebugBreakFrameConstants_kPushedGpRegs_.p()).begin();
            let end_4 = (*WasmDebugBreakFrameConstants_kPushedGpRegs_.p()).end();
            while RegListBase_Iterator_::<Register>::op_ne(&raw mut begin_4, end_4) {
                let reg = RegListBase_Iterator_::<Register>::internal_op_deref_024c1(&raw mut begin_4);
                MacroAssembler::Pop_Register(masm, reg);
                RegListBase_Iterator_::<Register>::internal_op_inc_39d95(&raw mut begin_4);
            }
        }
    }
    if kind == debug_break_kind::kBreak {
        Assembler::ret_(masm as *mut Assembler, 0);
    }
}

impl Generate {
    pub unsafe fn WasmDebugBreak(masm: *mut MacroAssembler) {
        Generate_WasmDebugBreakOrTrap(masm, debug_break_kind::kBreak);
    }

    pub unsafe fn WasmTrapHandlerThrowTrap(masm: *mut MacroAssembler) {
        Generate_WasmDebugBreakOrTrap(masm, debug_break_kind::kTrap);
    }
}

pub unsafe fn LoadJumpBuffer(masm: *mut MacroAssembler, stack: Register, load_pc: bool) {
    Assembler::movq_Register_Operand(masm as *mut Assembler, rsp, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, stack, kStackSpOffset);
        *v_1
    });
    Assembler::movq_Register_Operand(masm as *mut Assembler, rbp, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, stack, kStackFpOffset);
        *v_2
    });
    if load_pc {
        Assembler::jmp(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, stack, kStackPcOffset);
                *v_3
            },
            false,
        );
    }
    // The stack limit is set separately under the ExecutionAccess lock.
}

pub unsafe fn LoadTargetJumpBuffer(masm: *mut MacroAssembler, target_stack: Register) {
    rt::local!(GCScanSlotPlace, Operand);
    Operand::ctor_Register_i32(GCScanSlotPlace, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
    MacroAssembler::Move(masm, *GCScanSlotPlace, 0);
    // Switch stack!
    LoadJumpBuffer(masm, target_stack, false);
}

/// Updates the stack limit and central stack info, and validates the switch.
pub unsafe fn SwitchStacks(
    masm: *mut MacroAssembler,
    fn_: ExternalReference,
    target_stack: Register,
    saved_pc: *mut Label,
    maybe_suspender: Register,
    keep: initializer_list<Register>,
) {
    for reg in rt::values(keep.begin(), keep.end()) {
        MacroAssembler::Push_Register(masm, reg);
    }
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], target_stack);
        let is_return = op_eq(fn_, ExternalReference::wasm_return_jspi_stack())
            || op_eq(fn_, ExternalReference::wasm_return_wasmfx_stack());
        let num_args: i32 = if is_return {
            2
        } else if maybe_suspender.base.is_valid() {
            6
        } else {
            5
        };
        MacroAssembler::PrepareCallCFunction(masm, num_args);
        if maybe_suspender.base.is_valid() {
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[5], maybe_suspender);
        }
        if !is_return {
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[2], rsp);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[3], rbp);
            Assembler::leaq_Register_Operand(masm as *mut Assembler, (*kCArgRegs.p())[4], Operand::new(saved_pc, 0));
        }
        MacroAssembler::Move_Register_ExternalReference(
            masm,
            (*kCArgRegs.p())[0],
            ExternalReference::isolate_address(),
        );
        MacroAssembler::CallCFunction(masm, fn_, num_args, set_isolate_data_slots::kYes, std::ptr::null_mut::<Label>());
    }
    let range_2 = Reversed_const_initializer_list_Register(keep);
    let mut begin_2 = range_2.base_begin_const_9c209();
    let end_2 = range_2.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_31f13::<Register>(begin_2, end_2) {
        let reg = *begin_2.__Cr_op_deref_const_6831b();
        MacroAssembler::Pop_Register(masm, reg);
        reverse_iterator::<*const Register>::__Cr_op_inc_f7f1b(&raw mut begin_2);
    }
}

pub unsafe fn ReloadParentStack(
    masm: *mut MacroAssembler,
    promise: Register,
    return_value: Register,
    context: Register,
    tmp1: Register,
    tmp2: Register,
) {
    let active_stack = tmp1;
    MacroAssembler::LoadRootRelative(masm, active_stack, IsolateData::active_stack_offset());
    let parent = tmp2;
    MacroAssembler::Move_Register_Operand(masm, parent, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, active_stack, kStackParentOffset);
        *v_1
    });
    // Switch stack!
    SwitchStacks(
        masm,
        ExternalReference::wasm_return_jspi_stack(),
        parent,
        std::ptr::null_mut::<Label>(),
        no_reg,
        initializer_list::<Register> {
            __begin_: &[promise, return_value, context, parent] as *const [Register; 4] as *const Register,
            __size_: 4,
        },
    );
    Assembler::movq_Register_Operand(masm as *mut Assembler, tmp1, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, parent, kStackPcOffset);
        *v_2
    });
    LoadJumpBuffer(masm, parent, false);
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, WasmJspiFrameConstants::kParentReturnAddressOffset);
            *v_3
        },
        tmp1,
    );
}

/// Loads the context field of the WasmTrustedInstanceData or WasmImportData
/// depending on the data's type, and places the result in the input register.
pub unsafe fn GetContextFromImplicitArg(masm: *mut MacroAssembler, data: Register) {
    MacroAssembler::LoadTaggedField(masm, kScratchRegister, FieldOperand(data, offset_of!(HeapObject, map_) as i32));
    MacroAssembler::CmpInstanceType(masm, kScratchRegister, instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE);
    let mut instance = Label::new();
    let mut end = Label::new();
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut instance, Label::kFar);
    MacroAssembler::LoadTaggedField(masm, data, FieldOperand(data, offset_of!(WasmImportData, native_context_) as i32));
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut end, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut instance);
    MacroAssembler::LoadTaggedField(
        masm,
        data,
        FieldOperand(data, WasmTrustedInstanceData::kNativeContextOffset as i32),
    );
    Assembler::bind(masm as *mut Assembler, &raw mut end);
}

pub unsafe fn RestoreParentSuspender(masm: *mut MacroAssembler, tmp1: Register) {
    let suspender = tmp1;
    MacroAssembler::LoadRootRelative(masm, suspender, IsolateData::active_suspender_offset());
    MacroAssembler::LoadProtectedPointerField(
        masm,
        suspender,
        FieldOperand(suspender, offset_of!(WasmSuspenderObject, parent_) as i32),
    );
    MacroAssembler::StoreRootRelative(masm, IsolateData::active_suspender_offset(), suspender);
}

pub unsafe fn ResetWasmJspiFrameStackSlots(masm: *mut MacroAssembler) {
    MacroAssembler::Move_Register_Tagged_Smi(masm, kScratchRegister, Smi::zero());
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
            *v_1
        },
        kScratchRegister,
    );
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, WasmJspiFrameConstants::kResultArrayOffset);
            *v_2
        },
        kScratchRegister,
    );
}

pub unsafe fn SwitchToAllocatedStack(
    masm: *mut MacroAssembler,
    wasm_instance: Register,
    wrapper_buffer: Register,
    original_fp: Register,
    new_wrapper_buffer: Register,
    scratch: Register,
    suspend: *mut Label,
) {
    ResetWasmJspiFrameStackSlots(masm);
    let stack = new_wrapper_buffer;
    MacroAssembler::LoadRootRelative(masm, stack, IsolateData::active_suspender_offset());
    Assembler::movq_Register_Operand(
        masm as *mut Assembler,
        stack,
        FieldOperand(stack, offset_of!(WasmSuspenderObject, stack_) as i32),
    );
    SwitchStacks(
        masm,
        ExternalReference::wasm_start_stack(),
        stack,
        suspend,
        no_reg,
        initializer_list::<Register> {
            __begin_: &[kWasmImplicitArgRegister, wrapper_buffer] as *const [Register; 2] as *const Register,
            __size_: 2,
        },
    );
    let target_stack = scratch;
    MacroAssembler::LoadRootRelative(masm, target_stack, IsolateData::active_stack_offset());
    // Save the old stack's rbp in r9, and use it to access the parameters in
    // the parent frame.
    Assembler::movq_Register_Register(masm as *mut Assembler, original_fp, rbp);
    LoadTargetJumpBuffer(masm, target_stack);
    // Return address slot. The builtin itself returns by switching to the parent
    // jump buffer and does not actually use this slot, but it is read by the
    // profiler.
    MacroAssembler::Push_Immediate(masm, Immediate::new(kNullAddress as i32));
    // Push the loaded rbp. We know it is null, because there is no frame yet,
    // so we could also push 0 directly. In any case we need to push it, because
    // this marks the base of the stack segment for the stack frame iterator.
    MacroAssembler::EnterFrame(masm, StackFrame::WASM_JSPI);
    let stack_space =
        WasmJspiFrameConstants::kNumSpillSlots * kSystemPointerSize + JSToWasmWrapperFrameConstants::kWrapperBufferSize;
    MacroAssembler::AllocateStackSpace(masm, stack_space);
    Assembler::movq_Register_Register(masm as *mut Assembler, new_wrapper_buffer, rsp);
    // Copy data needed for return handling from old wrapper buffer to new one.
    // kWrapperBufferRefReturnCount will be copied too, because 8 bytes are copied
    // at the same time.
    const {
        assert!(
            JSToWasmWrapperFrameConstants::kWrapperBufferRefReturnCount
                == JSToWasmWrapperFrameConstants::kWrapperBufferReturnCount + 4
        )
    };
    Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(
            v_1,
            wrapper_buffer,
            JSToWasmWrapperFrameConstants::kWrapperBufferReturnCount as i32,
        );
        *v_1
    });
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(
                v_2,
                new_wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferReturnCount as i32,
            );
            *v_2
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(
            v_3,
            wrapper_buffer,
            JSToWasmWrapperFrameConstants::kWrapperBufferSigRepresentationArray as i32,
        );
        *v_3
    });
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(
                v_4,
                new_wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferSigRepresentationArray as i32,
            );
            *v_4
        },
        kScratchRegister,
    );
}

pub unsafe fn SwitchBackAndReturnPromise(
    masm: *mut MacroAssembler,
    tmp1: Register,
    tmp2: Register,
    mode: Promise,
    return_promise: *mut Label,
) {
    // The return value of the wasm function becomes the parameter of the
    // FulfillPromise builtin, and the promise is the return value of this
    // wrapper.
    if SwitchBackAndReturnPromise_desc_guard.begin() {
        *SwitchBackAndReturnPromise_desc.start() = FulfillPromiseDescriptor::new();
        SwitchBackAndReturnPromise_desc_guard.end();
    }
    let promise = StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
    let return_value =
        StaticCallInterfaceDescriptor::<FulfillPromiseDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
    if mode == kPromise {
        Assembler::movq_Register_Register(masm as *mut Assembler, return_value, kReturnRegister0);
        MacroAssembler::LoadRootRelative(masm, promise, IsolateData::active_suspender_offset());
        MacroAssembler::LoadTaggedField(
            masm,
            promise,
            FieldOperand(promise, offset_of!(WasmSuspenderObject, promise_) as i32),
        );
    }
    Assembler::movq_Register_Operand(masm as *mut Assembler, kContextRegister, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
        *v_1
    });
    GetContextFromImplicitArg(masm, kContextRegister);
    ReloadParentStack(masm, promise, return_value, kContextRegister, tmp1, tmp2);
    RestoreParentSuspender(masm, tmp1);
    if mode == kPromise {
        MacroAssembler::Move(
            masm,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
                *v_2
            },
            1,
        );
        MacroAssembler::Push_Register(masm, promise);
        MacroAssembler::CallBuiltin(masm, builtin::FulfillPromise);
        MacroAssembler::Pop_Register(masm, promise);
    }
    Assembler::bind(masm as *mut Assembler, return_promise);
    // The initial wrapper and a resume callback have different argument cleanup.
    Assembler::jmp(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, WasmJspiFrameConstants::kParentReturnAddressOffset);
            *v_3
        },
        false,
    );
}

/// The return value of the wasm function becomes the parameter of the
/// FulfillPromise builtin, and the promise is the return value of this
/// wrapper.
pub static SwitchBackAndReturnPromise_desc: rt::Late<FulfillPromiseDescriptor> = rt::Late::zeroed();

pub static SwitchBackAndReturnPromise_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GenerateExceptionHandlingLandingPad(masm: *mut MacroAssembler, return_promise: *mut Label) {
    let catch_handler = AssemblerBase::pc_offset(masm as *const AssemblerBase);
    Assembler::endbr64(masm as *mut Assembler);
    // Restore rsp to free the reserved stack slots for the sections.
    Assembler::leaq_Register_Operand(masm as *mut Assembler, rsp, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, WasmJspiFrameConstants::kLastSpillOffset);
        *v_1
    });
    // The exception becomes the parameter of the RejectPromise builtin, and the
    // promise is the return value of this wrapper.
    if GenerateExceptionHandlingLandingPad_desc_guard.begin() {
        *GenerateExceptionHandlingLandingPad_desc.start() = RejectPromiseDescriptor::new();
        GenerateExceptionHandlingLandingPad_desc_guard.end();
    }
    let promise = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
    let reason = StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
    let debug_event =
        StaticCallInterfaceDescriptor::<RejectPromiseDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
    Assembler::movq_Register_Register(masm as *mut Assembler, reason, kReturnRegister0);
    MacroAssembler::LoadRootRelative(masm, promise, IsolateData::active_suspender_offset());
    MacroAssembler::LoadTaggedField(
        masm,
        promise,
        FieldOperand(promise, offset_of!(WasmSuspenderObject, promise_) as i32),
    );
    Assembler::movq_Register_Operand(masm as *mut Assembler, kContextRegister, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
        *v_2
    });
    GetContextFromImplicitArg(masm, kContextRegister);
    ReloadParentStack(masm, promise, reason, kContextRegister, r8, rdi);
    RestoreParentSuspender(masm, r8);
    MacroAssembler::Move(
        masm,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
            *v_3
        },
        1,
    );
    MacroAssembler::Push_Register(masm, promise);
    MacroAssembler::LoadRoot(masm, debug_event, root_index::kTrueValue);
    MacroAssembler::CallBuiltin(masm, builtin::RejectPromise);
    MacroAssembler::Pop_Register(masm, promise);
    // Run the rest of the wrapper normally (switch to the old stack,
    // deconstruct the frame, ...).
    Assembler::jmp_Label_ptr(masm as *mut Assembler, return_promise, Label::kFar);
    Builtins::SetJSPIPromptHandlerOffset(
        Isolate::builtins(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
        catch_handler,
    );
}

/// The exception becomes the parameter of the RejectPromise builtin, and the
/// promise is the return value of this wrapper.
pub static GenerateExceptionHandlingLandingPad_desc: rt::Late<RejectPromiseDescriptor> = rt::Late::zeroed();

pub static GenerateExceptionHandlingLandingPad_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn JSToWasmWrapperHelper(masm: *mut MacroAssembler, mode: Promise) {
    let stack_switch = mode == kPromise || mode == kStressSwitch;
    let mut stack_overflow = Label::new();
    // The first GP parameter holds the trusted instance data or the import data.
    // This is handled specially.
    let stack_params_offset = ((rt::len(kGpParamRegisters.p()) - 1) * kSystemPointerSize as usize
        + rt::len(kFpParamRegisters.p()) * kDoubleSize as usize) as i32;
    MacroAssembler::EnterFrame(masm, if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    MacroAssembler::AllocateStackSpace(masm, WasmJspiFrameConstants::kNumSpillSlots * kSystemPointerSize);
    // Load the implicit argument (instance data or import data) from the frame.
    Assembler::movq_Register_Operand(masm as *mut Assembler, kWasmImplicitArgRegister, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, JSToWasmWrapperFrameConstants::kImplicitArgOffset);
        *v_1
    });
    let mut wrapper_buffer = WasmJSToWasmWrapperDescriptor::WrapperBufferRegister();
    let original_fp: Register = if stack_switch { r9 } else { rbp };
    let new_wrapper_buffer: Register = if stack_switch { rbx } else { wrapper_buffer };
    let mut suspend = Label::new();
    if stack_switch {
        SwitchToAllocatedStack(
            masm,
            kWasmImplicitArgRegister,
            wrapper_buffer,
            original_fp,
            new_wrapper_buffer,
            rax,
            &raw mut suspend,
        );
    }
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, JSToWasmWrapperFrameConstants::kWrapperBufferOffset);
            *v_2
        },
        new_wrapper_buffer,
    );
    if stack_switch {
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
                *v_3
            },
            kWasmImplicitArgRegister,
        );
        let result_array = kScratchRegister;
        Assembler::movq_Register_Operand(masm as *mut Assembler, result_array, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, original_fp, JSToWasmWrapperFrameConstants::kResultArrayParamOffset);
            *v_4
        });
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, rbp, WasmJspiFrameConstants::kResultArrayOffset);
                *v_5
            },
            result_array,
        );
        MacroAssembler::Move(
            masm,
            {
                rt::local!(v_6, Operand);
                Operand::ctor_Register_i32(v_6, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
                *v_6
            },
            0,
        );
    }
    // Calculate the stack space required for return values.
    let result_size = rax;
    Assembler::movq_Register_Operand(masm as *mut Assembler, result_size, {
        rt::local!(v_7, Operand);
        Operand::ctor_Register_i32(
            v_7,
            wrapper_buffer,
            JSToWasmWrapperFrameConstants::kWrapperBufferStackReturnBufferSize as i32,
        );
        *v_7
    });
    Assembler::shlq_Register(masm as *mut Assembler, result_size, Immediate::new(kSystemPointerSizeLog2));
    // params_start should not alias with any parameter registers.
    let params_start = r11;
    Assembler::movq_Register_Operand(masm as *mut Assembler, params_start, {
        rt::local!(v_8, Operand);
        Operand::ctor_Register_i32(v_8, wrapper_buffer, JSToWasmWrapperFrameConstants::kWrapperBufferParamStart as i32);
        *v_8
    });
    let params_end = rcx;
    Assembler::movq_Register_Operand(masm as *mut Assembler, params_end, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, wrapper_buffer, JSToWasmWrapperFrameConstants::kWrapperBufferParamEnd as i32);
        *v_9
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
    let total_space = rdx;
    Assembler::movq_Register_Register(masm as *mut Assembler, total_space, params_end);
    Assembler::subq_Register_Register(masm as *mut Assembler, total_space, params_start);
    Assembler::subq_Register_Immediate(masm as *mut Assembler, total_space, Immediate::new(stack_params_offset));
    Assembler::addq_Register_Register(masm as *mut Assembler, total_space, result_size);
    // Compare rsp - total_space with the real stack limit.
    // Note: rsp - total_space will not underflow because rsp is a valid stack
    // pointer (far above 0) and total_space is bounded by Wasm limits (~tens of
    // KiB). Thus, the unsigned comparison (below) against the real stack limit
    // is safe.
    let hypothetical_rsp = kScratchRegister;
    Assembler::movq_Register_Register(masm as *mut Assembler, hypothetical_rsp, rsp);
    Assembler::subq_Register_Register(masm as *mut Assembler, hypothetical_rsp, total_space);
    Assembler::cmpq_Register_Operand(
        masm as *mut Assembler,
        hypothetical_rsp,
        MacroAssembler::StackLimitAsOperand(masm, stack_limit_kind::kRealStackLimit),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut stack_overflow, Label::kFar);
    // Allocate stack space for return values.
    Assembler::subq_Register_Register(masm as *mut Assembler, rsp, result_size);
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(
                v_10,
                new_wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferStackReturnBufferStart as i32,
            );
            *v_10
        },
        rsp,
    );
    let call_target = rdi;
    MacroAssembler::LoadWasmCodePointer(masm, call_target, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(
            v_11,
            wrapper_buffer,
            JSToWasmWrapperFrameConstants::kWrapperBufferCallTarget as i32,
        );
        *v_11
    });
    // Push stack parameters on the stack.
    let last_stack_param = rbx;
    Assembler::leaq_Register_Operand(masm as *mut Assembler, last_stack_param, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, params_start, stack_params_offset);
        *v_12
    });
    let mut loop_start = Label::new();
    Assembler::bind(masm as *mut Assembler, &raw mut loop_start);
    let mut finish_stack_params = Label::new();
    Assembler::cmpq_Register_Register(masm as *mut Assembler, last_stack_param, params_end);
    Assembler::j_Label_ptr(masm as *mut Assembler, above_equal, &raw mut finish_stack_params, Label::kFar);
    // Push parameter
    Assembler::subq_Register_Immediate(masm as *mut Assembler, params_end, Immediate::new(kSystemPointerSize));
    Assembler::pushq(masm as *mut Assembler, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, params_end, 0);
        *v_13
    });
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut loop_start, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut finish_stack_params);
    let mut next_offset: i32 = 0;
    let mut i: usize = 1;
    while i < rt::len(kGpParamRegisters.p()) {
        // Check that {params_start} does not overlap with any of the parameter
        // registers, so that we don't overwrite it by accident with the loads
        // below.
        Assembler::movq_Register_Operand(masm as *mut Assembler, *(kGpParamRegisters.p() as *const Register).add(i), {
            rt::local!(v_14, Operand);
            Operand::ctor_Register_i32(v_14, params_start, next_offset);
            *v_14
        });
        next_offset = next_offset.wrapping_add(kSystemPointerSize);
        i = i.wrapping_add(1);
    }
    let mut i: usize = 0;
    while i < rt::len(kFpParamRegisters.p()) {
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            masm as *mut SharedMacroAssemblerBase,
            *(kFpParamRegisters.p() as *const XMMRegister).add(i),
            {
                rt::local!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, params_start, next_offset);
                *v_15
            },
        );
        next_offset = next_offset.wrapping_add(kDoubleSize);
        i = i.wrapping_add(1);
    }
    // We do the call without a signature check here, since the wrapper loaded the
    // signature from the same trusted object as the call target to set up the
    // stack layout. We could add a signature hash and pass it through to verify
    // it here, but an attacker that could corrupt the signature could also
    // corrupt that signature hash (which is outside of the sandbox).
    MacroAssembler::CallWasmCodePointerNoSignatureCheck(masm, call_target);
    wrapper_buffer = rcx;
    Assembler::movq_Register_Operand(masm as *mut Assembler, wrapper_buffer, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_i32(v_16, rbp, JSToWasmWrapperFrameConstants::kWrapperBufferOffset);
        *v_16
    });
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_17, Operand);
            Operand::ctor_Register_i32(
                v_17,
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferFPReturnRegister1 as i32,
            );
            *v_17
        },
        (*kFpReturnRegisters.p())[0],
    );
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_18, Operand);
            Operand::ctor_Register_i32(
                v_18,
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferFPReturnRegister2 as i32,
            );
            *v_18
        },
        (*kFpReturnRegisters.p())[1],
    );
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_19, Operand);
            Operand::ctor_Register_i32(
                v_19,
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferGPReturnRegister1 as i32,
            );
            *v_19
        },
        (*kGpReturnRegisters.p())[0],
    );
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_20, Operand);
            Operand::ctor_Register_i32(
                v_20,
                wrapper_buffer,
                JSToWasmWrapperFrameConstants::kWrapperBufferGPReturnRegister2 as i32,
            );
            *v_20
        },
        (*kGpReturnRegisters.p())[1],
    );
    // Call the return value builtin with
    // rax: wasm instance.
    // rbx: the result JSArray for multi-return.
    // rcx: pointer to the byte buffer which contains all parameters.
    if stack_switch {
        Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_21, Operand);
            Operand::ctor_Register_i32(v_21, rbp, WasmJspiFrameConstants::kResultArrayOffset);
            *v_21
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_22, Operand);
            Operand::ctor_Register_i32(v_22, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
            *v_22
        });
    } else {
        Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_23, Operand);
            Operand::ctor_Register_i32(v_23, rbp, JSToWasmWrapperFrameConstants::kResultArrayParamOffset);
            *v_23
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_24, Operand);
            Operand::ctor_Register_i32(v_24, rbp, JSToWasmWrapperFrameConstants::kImplicitArgOffset);
            *v_24
        });
    }
    GetContextFromImplicitArg(masm, rax);
    MacroAssembler::CallBuiltin(masm, builtin::JSToWasmHandleReturns);
    let mut return_promise = Label::new();
    if stack_switch {
        SwitchBackAndReturnPromise(masm, r8, rdi, mode, &raw mut return_promise);
        MacroAssembler::Trap(masm); // Unreachable.
    }
    Assembler::bind(masm as *mut Assembler, &raw mut suspend);
    Assembler::endbr64(masm as *mut Assembler);
    MacroAssembler::LeaveFrame(masm, if stack_switch { StackFrame::WASM_JSPI } else { StackFrame::JS_TO_WASM });
    Assembler::ret_(masm as *mut Assembler, 0);
    // Catch handler for the stack-switching wrapper: reject the promise with the
    // thrown exception.
    if mode == kPromise {
        GenerateExceptionHandlingLandingPad(masm, &raw mut return_promise);
    }
    // OOL code for handling stack overflow.
    Assembler::bind(masm as *mut Assembler, &raw mut stack_overflow);
    if stack_switch {
        Assembler::movq_Register_Operand(masm as *mut Assembler, kContextRegister, {
            rt::local!(v_25, Operand);
            Operand::ctor_Register_i32(v_25, rbp, WasmJspiFrameConstants::kImplicitArgOffset);
            *v_25
        });
    } else {
        Assembler::movq_Register_Operand(masm as *mut Assembler, kContextRegister, {
            rt::local!(v_26, Operand);
            Operand::ctor_Register_i32(v_26, rbp, JSToWasmWrapperFrameConstants::kImplicitArgOffset);
            *v_26
        });
    }
    GetContextFromImplicitArg(masm, kContextRegister);
    MacroAssembler::AlignStackPointer(masm);
    MacroAssembler::CallRuntime(masm, Runtime::kThrowStackOverflow);
    MacroAssembler::Trap(masm);
}

impl Generate {
    pub unsafe fn JSToWasmWrapperAsm(masm: *mut MacroAssembler) { JSToWasmWrapperHelper(masm, kNoPromise); }

    pub unsafe fn WasmReturnPromiseOnSuspendAsm(masm: *mut MacroAssembler) { JSToWasmWrapperHelper(masm, kPromise); }

    pub unsafe fn JSToWasmStressSwitchStacksAsm(masm: *mut MacroAssembler) {
        JSToWasmWrapperHelper(masm, kStressSwitch);
    }

    pub unsafe fn WasmToJsWrapperAsm(masm: *mut MacroAssembler) {
        // Pop the return address into a scratch register and push it later again. The
        // return address has to be on top of the stack after all registers have been
        // pushed, so that the return instruction can find it.
        Assembler::popq_Register(masm as *mut Assembler, kScratchRegister);
        let required_stack_space = (rt::len(kFpParamRegisters.p()) * kDoubleSize as usize) as i32;
        Assembler::subq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(required_stack_space));
        let mut i: i32 = 0;
        while i < rt::len(kFpParamRegisters.p()) as i32 {
            SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
                masm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, i.wrapping_mul(kDoubleSize));
                    *v_1
                },
                *(kFpParamRegisters.p() as *const XMMRegister).offset(i as isize),
            );
            i = i.wrapping_add(1);
        }
        // Push the GP registers in reverse order so that they are on the stack like
        // in an array, with the first item being at the lowest address.
        let mut i: usize = rt::len(kGpParamRegisters.p()) - 1;
        while i > 0 {
            Assembler::pushq_Register(masm as *mut Assembler, *(kGpParamRegisters.p() as *const Register).add(i));
            i = i.wrapping_sub(1);
        }
        // Signature slot.
        Assembler::pushq_Register(masm as *mut Assembler, rax);
        // Push the return address again.
        Assembler::pushq_Register(masm as *mut Assembler, kScratchRegister);
        MacroAssembler::TailCallBuiltin(masm, builtin::WasmToJsWrapperCSA);
    }

    pub unsafe fn WasmTrapHandlerLandingPad(masm: *mut MacroAssembler) {
        // Push MessageTemplate::kNone as trap reason for WasmTrapHandlerThrowTrap;
        // the runtime will determine the actual trap reason from the trapping
        // instruction.
        MacroAssembler::Push_Tagged_Smi(masm, Smi::FromInt(message_template::kNone));
        Assembler::addq_Register_Immediate(
            masm as *mut Assembler,
            kWasmTrapHandlerFaultAddressRegister,
            Immediate::new(WasmFrameConstants::kTrappingInstructionReturnAddressOffset),
        );
        Assembler::pushq_Register(masm as *mut Assembler, kWasmTrapHandlerFaultAddressRegister);
        MacroAssembler::TailCallBuiltin(masm, builtin::WasmTrapHandlerThrowTrap);
    }

    pub unsafe fn WasmSuspend(masm: *mut MacroAssembler) {
        // Set up the stackframe.
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_JSPI);
        let suspender = rax;
        MacroAssembler::AllocateStackSpace(masm, WasmJspiFrameConstants::kNumSpillSlots * kSystemPointerSize);
        // Set a sentinel value for the spill slots visited by the GC.
        ResetWasmJspiFrameStackSlots(masm);
        let mut resume = Label::new();
        let mut parent = rdx;
        MacroAssembler::LoadProtectedPointerField(
            masm,
            parent,
            FieldOperand(suspender, offset_of!(WasmSuspenderObject, parent_) as i32),
        );
        let target_stack = rcx;
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            target_stack,
            FieldOperand(parent, offset_of!(WasmSuspenderObject, stack_) as i32),
        );
        // Switch stacks.
        SwitchStacks(
            masm,
            ExternalReference::wasm_suspend_stack(),
            target_stack,
            &raw mut resume,
            no_reg,
            initializer_list::<Register> {
                __begin_: &[target_stack, suspender, parent] as *const [Register; 3] as *const Register,
                __size_: 3,
            },
        );
        MacroAssembler::StoreRootRelative(masm, IsolateData::active_suspender_offset(), parent);
        {
            parent = no_reg;
        }
        MacroAssembler::LoadTaggedField(
            masm,
            kReturnRegister0,
            FieldOperand(suspender, offset_of!(WasmSuspenderObject, promise_) as i32),
        );
        rt::local!(GCScanSlotPlace, Operand);
        Operand::ctor_Register_i32(GCScanSlotPlace, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
        MacroAssembler::Move(masm, *GCScanSlotPlace, 0);
        LoadJumpBuffer(masm, target_stack, true);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_JSPI);
        Assembler::ret_(masm as *mut Assembler, 0);
    }
}

// Resume the suspender stored in the closure. We generate two variants of this
// builtin: the onFulfilled variant resumes execution at the saved PC and
// forwards the value, the onRejected variant throws the value.

pub unsafe fn Generate_WasmResumeHelper(masm: *mut MacroAssembler, on_resume: OnResume) {
    Assembler::cmpq_Register_Immediate(
        masm as *mut Assembler,
        kJavaScriptCallArgCountRegister,
        Immediate::new(JSParameterCount(1)),
    );
    MacroAssembler::Check(masm, equal, abort_reason::kJSSignatureMismatch);
    MacroAssembler::EnterFrame(masm, StackFrame::WASM_JSPI);
    let mut closure = kJSFunctionRegister; // rdi
    MacroAssembler::AllocateStackSpace(masm, WasmJspiFrameConstants::kNumSpillSlots * kSystemPointerSize);
    // Set a sentinel value for the spill slots visited by the GC.
    ResetWasmJspiFrameStackSlots(masm);
    // -------------------------------------------
    // Load suspender from closure.
    // -------------------------------------------
    let mut sfi = closure;
    MacroAssembler::LoadTaggedField(
        masm,
        sfi,
        FieldMemOperand(closure, offset_of!(JSFunction, shared_function_info_) as i32),
    );
    let resume_data = sfi;
    MacroAssembler::LoadTaggedField(
        masm,
        resume_data,
        FieldOperand(sfi, offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32),
    );
    // Already move the suspender in the correct argument register for the C call.
    let mut suspender = (*kCArgRegs.p())[2];
    MacroAssembler::LoadTrustedPointerField(
        masm,
        suspender,
        FieldOperand(resume_data, offset_of!(WasmResumeData, trusted_suspender_) as i32),
        TagRange::new(kWasmSuspenderTrustedPointerTag),
        kScratchRegister,
    );
    closure = no_reg;
    sfi = no_reg;
    // -------------------------------------------
    // Save current state.
    // -------------------------------------------
    let mut suspend = Label::new();
    let active_stack = r9;
    MacroAssembler::LoadRootRelative(masm, active_stack, IsolateData::active_stack_offset());
    // -------------------------------------------
    // Call the C function.
    // -------------------------------------------
    let target_stack = rbx;
    Assembler::movq_Register_Operand(
        masm as *mut Assembler,
        target_stack,
        FieldOperand(suspender, offset_of!(WasmSuspenderObject, stack_) as i32),
    );
    SwitchStacks(
        masm,
        ExternalReference::wasm_resume_jspi_stack(),
        target_stack,
        &raw mut suspend,
        suspender,
        initializer_list::<Register> {
            __begin_: &[target_stack] as *const [Register; 1] as *const Register,
            __size_: 1,
        },
    );
    suspender = no_reg;
    // -------------------------------------------
    // Load state from target jmpbuf (longjmp).
    // -------------------------------------------
    // Move resolved value to return register.
    Assembler::movq_Register_Operand(masm as *mut Assembler, kReturnRegister0, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, 3 * kSystemPointerSize);
        *v_1
    });
    MacroAssembler::Move(
        masm,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, WasmJspiFrameConstants::kGCScanSlotCountOffset);
            *v_2
        },
        0,
    );
    if on_resume == on_resume::kThrow {
        // Switch to the target stack without restoring the PC.
        LoadJumpBuffer(masm, target_stack, false);
        // Pop this frame now. The unwinder expects that the first WASM_JSPI
        // frame is the outermost one.
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_JSPI);
        // Forward the onRejected value to kThrow.
        Assembler::pushq_Register(masm as *mut Assembler, kReturnRegister0);
        MacroAssembler::Move_Register_Tagged_Smi(masm, kContextRegister, Smi::zero());
        MacroAssembler::CallRuntime(masm, Runtime::kThrow);
    } else {
        // Resume the stack normally.
        LoadJumpBuffer(masm, target_stack, true);
    }
    MacroAssembler::Trap(masm);
    Assembler::bind(masm as *mut Assembler, &raw mut suspend);
    Assembler::endbr64(masm as *mut Assembler);
    MacroAssembler::LoadRoot(masm, kReturnRegister0, root_index::kUndefinedValue);
    MacroAssembler::LeaveFrame(masm, StackFrame::WASM_JSPI);
    // Pop receiver + parameter.
    Assembler::ret_(masm as *mut Assembler, 2 * kSystemPointerSize);
}

impl Generate {
    pub unsafe fn WasmResume(masm: *mut MacroAssembler) { Generate_WasmResumeHelper(masm, on_resume::kContinue); }

    pub unsafe fn WasmReject(masm: *mut MacroAssembler) { Generate_WasmResumeHelper(masm, on_resume::kThrow); }

    pub unsafe fn WasmFXResume(masm: *mut MacroAssembler) {
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(0);
        let arg_buffer =
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(1);
        let mut return_ = Label::new();
        SwitchStacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            no_reg,
            initializer_list::<Register> {
                __begin_: &[target_stack, arg_buffer] as *const [Register; 2] as *const Register,
                __size_: 2,
            },
        );
        LoadJumpBuffer(masm, target_stack, true);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        Assembler::movq_Register_Register(
            masm as *mut Assembler,
            kReturnRegister0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::internal_GetRegisterParameter_i32_8b868(0),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret_(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXResumeThrow(masm: *mut MacroAssembler) {
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::internal_GetRegisterParameter_i32_38d06(0);
        let tag =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::internal_GetRegisterParameter_i32_38d06(1);
        let array =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::internal_GetRegisterParameter_i32_38d06(2);
        let trusted_instance_data =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowDescriptor>::internal_GetRegisterParameter_i32_38d06(3);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the arguments of the runtime call pushed on the
        // stack.
        Assembler::cmpq_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, target_stack, kStackFpOffset);
                *v_1
            },
            Immediate::new(kNullAddress as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut retire_and_throw, Label::kFar);
        let mut return_ = Label::new();
        SwitchStacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            no_reg,
            initializer_list::<Register> {
                __begin_: &[target_stack, tag, array, trusted_instance_data] as *const [Register; 4] as *const Register,
                __size_: 4,
            },
        );
        // Switch to the target stack without restoring the PC.
        LoadJumpBuffer(masm, target_stack, false);
        Assembler::pushq_Register(masm as *mut Assembler, tag);
        Assembler::pushq_Register(masm as *mut Assembler, array);
        Assembler::pushq_Register(masm as *mut Assembler, trusted_instance_data);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut throw_, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut retire_and_throw);
        Assembler::pushq_Register(masm as *mut Assembler, tag);
        Assembler::pushq_Register(masm as *mut Assembler, array);
        Assembler::pushq_Register(masm as *mut Assembler, trusted_instance_data);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::PrepareCallCFunction(masm, 2);
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], target_stack);
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_retire_stack(),
                2,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::bind(masm as *mut Assembler, &raw mut throw_);
        // Throw the exception.
        MacroAssembler::Move_Register_Tagged_Smi(masm, kContextRegister, Smi::zero());
        MacroAssembler::CallRuntime(masm, Runtime::kWasmThrow);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        MacroAssembler::Move_Register_Register(
            masm,
            kReturnRegister0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::internal_GetRegisterParameter_i32_8b868(0),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret_(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXResumeThrowRef(masm: *mut MacroAssembler) {
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_STACK_EXIT);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::internal_GetRegisterParameter_i32_2056b(0);
        let exnref =
            StaticCallInterfaceDescriptor::<WasmFXResumeThrowRefDescriptor>::internal_GetRegisterParameter_i32_2056b(1);
        // If the target stack is in a suspended state, switch to it and throw the
        // exception from there.
        // If the stack has not been started yet, switching to it is invalid as it
        // does not have a stack entry frame. Instead, retire it and throw the
        // exception from the current stack.
        // Both blocks exit with the exnref pushed on the stack.
        Assembler::cmpq_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, target_stack, kStackFpOffset);
                *v_1
            },
            Immediate::new(kNullAddress as i32),
        );
        let mut throw_ = Label::new();
        let mut retire_and_throw = Label::new();
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut retire_and_throw, Label::kFar);
        let mut return_ = Label::new();
        SwitchStacks(
            masm,
            ExternalReference::wasm_resume_wasmfx_stack(),
            target_stack,
            &raw mut return_,
            no_reg,
            initializer_list::<Register> {
                __begin_: &[target_stack, exnref] as *const [Register; 2] as *const Register,
                __size_: 2,
            },
        );
        // Switch to the target stack without restoring the PC.
        LoadJumpBuffer(masm, target_stack, false);
        Assembler::pushq_Register(masm as *mut Assembler, exnref);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut throw_, Label::kFar);
        Assembler::bind(masm as *mut Assembler, &raw mut retire_and_throw);
        Assembler::pushq_Register(masm as *mut Assembler, exnref);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::PrepareCallCFunction(masm, 2);
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], target_stack);
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_retire_stack(),
                2,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::bind(masm as *mut Assembler, &raw mut throw_);
        // Throw the exnref. The builtin expects to be called from a wasm frame, so
        // leave this frame first and tail call WasmThrowRef.
        MacroAssembler::Pop_Register(
            masm,
            StaticCallInterfaceDescriptor::<WasmThrowRefDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::TailCallBuiltin(masm, builtin::WasmThrowRef);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut return_);
        Assembler::endbr64(masm as *mut Assembler);
        // Return the arg buffer.
        MacroAssembler::Move_Register_Register(
            masm,
            kReturnRegister0,
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::internal_GetRegisterParameter_i32_8b868(0),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret_(masm as *mut Assembler, 0);
    }

    pub unsafe fn WasmFXSuspend(masm: *mut MacroAssembler) {
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::internal_GetRegisterParameter_i32_6e040(0);
        let mut cont =
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::internal_GetRegisterParameter_i32_6e040(1);
        let arg_buffer =
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::internal_GetRegisterParameter_i32_6e040(2);
        rt::local!(sig, Operand);
        Operand::ctor_Register_i32(sig, rbp, 2 * kSystemPointerSize);
        let mut resume = Label::new();
        MacroAssembler::Push_Register(masm, arg_buffer);
        MacroAssembler::Push_Register(masm, cont);
        MacroAssembler::Push_Register(masm, kContextRegister);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::PrepareCallCFunction(masm, 8);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[4], tag);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[5], cont);
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, 0);
                    *v_1
                },
                arg_buffer,
            );
            MacroAssembler::Move_Register_Operand(masm, kScratchRegister, *sig);
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rsp, kSystemPointerSize);
                    *v_2
                },
                kScratchRegister,
            );
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], rsp);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[2], rbp);
            Assembler::leaq_Register_Operand(
                masm as *mut Assembler,
                (*kCArgRegs.p())[3],
                Operand::new(&raw mut resume, 0),
            );
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_suspend_wasmfx_stack(),
                8,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
        }
        let target_stack = rbx;
        MacroAssembler::Move_Register_Register(masm, target_stack, kReturnRegister0);
        MacroAssembler::Pop_Register(masm, kContextRegister);
        cont = kReturnRegister0;
        MacroAssembler::Pop_Register(masm, cont);
        MacroAssembler::Pop_Register(masm, arg_buffer);
        let mut ok = Label::new();
        // Do not use {JumpIf} for the null check as it emits a {cmpl}.
        Assembler::testq_Register_Register(masm as *mut Assembler, target_stack, target_stack);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut ok, Label::kFar);
        // No handler found.
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::TailCallBuiltin(masm, builtin::ThrowWasmTrapSuspend);
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
        LoadJumpBuffer(masm, target_stack, true);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::Move_Register_Register(
            masm,
            kReturnRegister0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(1),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret_(
            masm as *mut Assembler,
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::internal_GetStackParameterCount_514c5()
                .wrapping_mul(kSystemPointerSize),
        );
    }

    pub unsafe fn WasmFXSwitch(masm: *mut MacroAssembler) {
        MacroAssembler::EnterFrame(masm, StackFrame::WASM_STACK_EXIT);
        let tag = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::internal_GetRegisterParameter_i32_1a233(0);
        let cont = StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::internal_GetRegisterParameter_i32_1a233(1);
        let target_stack_reg =
            StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::internal_GetRegisterParameter_i32_1a233(2);
        let arg_buffer_reg =
            StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::internal_GetRegisterParameter_i32_1a233(3);
        rt::local!(sig_op, Operand);
        Operand::ctor_Register_i32(sig_op, rbp, 2 * kSystemPointerSize);
        let mut resume = Label::new();
        MacroAssembler::Push_Register(masm, kContextRegister);
        MacroAssembler::Push(masm, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, target_stack_reg, StackMemory::arg_buffer_offset() as i32);
            *v_1
        });
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::PrepareCallCFunction(masm, 9);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[4], tag);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[5], cont);
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rsp, 0);
                    *v_2
                },
                target_stack_reg,
            );
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_3, Operand);
                    Operand::ctor_Register_i32(v_3, rsp, kSystemPointerSize);
                    *v_3
                },
                arg_buffer_reg,
            );
            Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, *sig_op);
            Assembler::movq_Operand_Register(
                masm as *mut Assembler,
                {
                    rt::local!(v_4, Operand);
                    Operand::ctor_Register_i32(v_4, rsp, 2 * kSystemPointerSize);
                    *v_4
                },
                kScratchRegister,
            );
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], rsp);
            MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[2], rbp);
            Assembler::leaq_Register_Operand(
                masm as *mut Assembler,
                (*kCArgRegs.p())[3],
                Operand::new(&raw mut resume, 0),
            );
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_switch_wasmfx_stack(),
                9,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
        }
        let mut ok = Label::new();
        // Standard JumpIf macro does a 32bit compare, not 64bit.
        Assembler::testq_Register_Register(masm as *mut Assembler, kReturnRegister0, kReturnRegister0);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut ok, Label::kFar);
        // No handler found.
        MacroAssembler::Drop_(masm, 1); // Drop the pushed arg buffer.
        MacroAssembler::Pop_Register(masm, kContextRegister); // Retrieve saved context.
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        MacroAssembler::TailCallBuiltin(masm, builtin::ThrowWasmTrapSuspend);
        Assembler::bind(masm as *mut Assembler, &raw mut ok);
        let target_stack =
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(0);
        MacroAssembler::Move_Register_Register(masm, target_stack, kReturnRegister0);
        let arg_buffer =
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(1);
        MacroAssembler::Pop_Register(masm, arg_buffer); // Retrieve pushed arg buffer.
        MacroAssembler::Pop_Register(masm, kScratchRegister); // Discard saved context.
        LoadJumpBuffer(masm, target_stack, true);
        MacroAssembler::Trap(masm);
        Assembler::bind(masm as *mut Assembler, &raw mut resume);
        Assembler::endbr64(masm as *mut Assembler);
        MacroAssembler::Move_Register_Register(
            masm,
            kReturnRegister0,
            StaticCallInterfaceDescriptor::<WasmFXResumeDescriptor>::internal_GetRegisterParameter_i32_07fad(1),
        );
        MacroAssembler::LeaveFrame(masm, StackFrame::WASM_STACK_EXIT);
        Assembler::ret_(
            masm as *mut Assembler,
            StaticCallInterfaceDescriptor::<WasmFXSwitchDescriptor>::internal_GetStackParameterCount_69ecd()
                .wrapping_mul(kSystemPointerSize),
        );
    }

    pub unsafe fn WasmFXReturn(masm: *mut MacroAssembler) {
        let arg_buffer =
            StaticCallInterfaceDescriptor::<WasmFXReturnDescriptor>::internal_GetRegisterParameter_i32_8b868(0);
        let active_stack = rbx;
        MacroAssembler::LoadRootRelative(masm, active_stack, IsolateData::active_stack_offset());
        let parent = rcx;
        MacroAssembler::Move_Register_Operand(masm, parent, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, active_stack, kStackParentOffset);
            *v_1
        });
        SwitchStacks(
            masm,
            ExternalReference::wasm_return_wasmfx_stack(),
            parent,
            std::ptr::null_mut::<Label>(),
            no_reg,
            initializer_list::<Register> {
                __begin_: &[parent, arg_buffer] as *const [Register; 2] as *const Register,
                __size_: 2,
            },
        );
        LoadJumpBuffer(masm, parent, true);
        MacroAssembler::Trap(masm);
    }

    pub unsafe fn WasmOnStackReplace(masm: *mut MacroAssembler) {
        rt::local!(OSRTargetSlot, Operand);
        Operand::ctor_Register_i32(OSRTargetSlot, rbp, -kOSRTargetOffset);
        Assembler::movq_Register_Operand(masm as *mut Assembler, kScratchRegister, *OSRTargetSlot);
        MacroAssembler::Move(masm, *OSRTargetSlot, 0);
        Assembler::jmp_Register(masm as *mut Assembler, kScratchRegister, false);
    }
}

pub const kOldSPRegister: Register = r12;

pub unsafe fn SwitchToTheCentralStackIfNeeded(masm: *mut MacroAssembler, r12_stack_slot_index: i32) {
    // Store r12 value on the stack to restore on exit from the builtin.
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        ExitFrameStackSlotOperand(r12_stack_slot_index.wrapping_mul(kSystemPointerSize)),
        r12,
    );
    // kOldSPRegister used as a switch flag, if it is zero - no switch performed
    // if it is not zero, it contains old sp value.
    MacroAssembler::Move_Register_isize(masm, kOldSPRegister, 0);
    // Using arg1-2 regs as temporary registers, because they will be rewritten
    // before exiting to native code anyway.
    let mut do_not_need_to_switch = Label::new();
    Assembler::cmpb_Immediate(
        masm as *mut Assembler,
        MacroAssembler::AsMemOperand(masm, isolate_field_id::kIsOnCentralStackFlag),
        Immediate::new(0),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut do_not_need_to_switch, Label::kFar);
    // Perform switching to the central stack.

    Assembler::movq_Register_Register(masm as *mut Assembler, kOldSPRegister, rsp);
    let central_stack_sp = (*kCArgRegs.p())[1];
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        Assembler::pushq_Register(masm as *mut Assembler, SwitchToTheCentralStackIfNeeded_argc_input);
        MacroAssembler::Move_Register_ExternalReference(
            masm,
            (*kCArgRegs.p())[0],
            ExternalReference::isolate_address(),
        );
        MacroAssembler::Move_Register_Register(masm, (*kCArgRegs.p())[1], kOldSPRegister);
        MacroAssembler::PrepareCallCFunction(masm, 2);
        MacroAssembler::CallCFunction(
            masm,
            ExternalReference::wasm_switch_to_the_central_stack(),
            2,
            set_isolate_data_slots::kNo,
            std::ptr::null_mut::<Label>(),
        );
        Assembler::movq_Register_Register(masm as *mut Assembler, central_stack_sp, kReturnRegister0);
        Assembler::popq_Register(masm as *mut Assembler, SwitchToTheCentralStackIfNeeded_argc_input);
    }
    Assembler::subq_Register_Immediate(
        masm as *mut Assembler,
        central_stack_sp,
        Immediate::new(SwitchToTheCentralStackIfNeeded_kReturnAddressSlotOffset),
    );
    Assembler::movq_Register_Register(masm as *mut Assembler, rsp, central_stack_sp);
    // rsp should be aligned by 16 bytes,
    // but it is not guaranteed for stored SP.
    MacroAssembler::AlignStackPointer(masm);
    // Update the sp saved in the frame.
    // It will be used to calculate the callee pc during GC.
    // The pc is going to be on the new stack segment, so rewrite it here.
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, ExitFrameConstants::kSPOffset);
            *v_1
        },
        rsp,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut do_not_need_to_switch);
}

pub const SwitchToTheCentralStackIfNeeded_argc_input: Register = rax;

pub const SwitchToTheCentralStackIfNeeded_kReturnAddressSlotOffset: i32 = 1 * kSystemPointerSize;

pub unsafe fn SwitchFromTheCentralStackIfNeeded(masm: *mut MacroAssembler, r12_stack_slot_index: i32) {
    let mut no_stack_change = Label::new();
    MacroAssembler::Cmpq(masm, kOldSPRegister, 0);
    Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut no_stack_change, Label::kFar);
    Assembler::movq_Register_Register(masm as *mut Assembler, rsp, kOldSPRegister);
    {
        let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
        Assembler::pushq_Register(masm as *mut Assembler, kReturnRegister0);
        Assembler::pushq_Register(masm as *mut Assembler, kReturnRegister1);
        MacroAssembler::Move_Register_ExternalReference(
            masm,
            (*kCArgRegs.p())[0],
            ExternalReference::isolate_address(),
        );
        MacroAssembler::PrepareCallCFunction(masm, 1);
        MacroAssembler::CallCFunction(
            masm,
            ExternalReference::wasm_switch_from_the_central_stack(),
            1,
            set_isolate_data_slots::kNo,
            std::ptr::null_mut::<Label>(),
        );
        Assembler::popq_Register(masm as *mut Assembler, kReturnRegister1);
        Assembler::popq_Register(masm as *mut Assembler, kReturnRegister0);
    }
    Assembler::bind(masm as *mut Assembler, &raw mut no_stack_change);
    // Restore previous value of r12.
    Assembler::movq_Register_Operand(
        masm as *mut Assembler,
        r12,
        ExitFrameStackSlotOperand(r12_stack_slot_index.wrapping_mul(kSystemPointerSize)),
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
        rt::check!(result_size == 1 || result_size == 2, V8_Fatal, c"result_size == 1 || result_size == 2");
        // TODO(422994386): At the moment, all C++ code expects to run unsandboxed.
        // In the future, we should be able to also run C++ builtins and runtime
        // functions in sandboxed execution mode. At that point, we'll either need a
        // dedicated CEntry variants for switching out of sandboxed execution mode or
        // we'll need to perform the mode switch at the start of the CPP function.
        // The latter is only possible if we do not want/need to eventually require
        // going through dedicated trampoline builtins for switching the sandboxing
        // mode, so that needs to be taken into account.
        MacroAssembler::ExitSandbox(masm);
        // This builtins transitions out of sandboxed execution mode.
        MacroAssemblerBase::SetSandboxingModeForCurrentBuiltin(
            masm as *mut MacroAssemblerBase,
            code_sandboxing_mode::kUnsandboxed,
        );
        // rax: number of arguments including receiver
        // rbx: pointer to C function  (C callee-saved)
        // rbp: frame pointer of calling JS frame (restored after C call)
        // rsp: stack pointer  (restored after C call)
        // rsi: current context (restored)
        //
        // If argv_mode == ArgvMode::kRegister:
        // r15: pointer to the first argument

        let kSwitchToTheCentralStackSlots: i32 = if switch_to_central_stack { 1 } else { 0 };
        // Simple results are returned in rax, and a struct of two pointers are
        // returned in rax+rdx.
        let kReservedStackSlots = kSwitchToTheCentralStackSlots;
        let _cmp = CmpLEImpl_i32_i32(result_size, Builtins_Generate_CEntry_kMaxRegisterResultSize);
        rt::check!(_cmp, V8_Fatal, c"result_size <= kMaxRegisterResultSize");
        let kR12SpillSlot = kReservedStackSlots.wrapping_sub(1);
        MacroAssembler::EnterExitFrame(
            masm,
            kReservedStackSlots,
            if builtin_exit_frame { StackFrame::BUILTIN_EXIT } else { StackFrame::EXIT },
        );
        // For --prof, see TickSample::kIncludeCEntryFrame.
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kCFunction),
            rbx,
        );
        // Set up argv in a callee-saved register. It is reused below so it must be
        // retained across the C call. In case of ArgvMode::kRegister, r15 has
        // already been set by the caller.
        if argv_mode == argv_mode::kStack {
            let offset = CommonFrameConstants::kFixedFrameSizeAboveFp - kReceiverOnStackSize;
            Assembler::leaq_Register_Operand(masm as *mut Assembler, Builtins_Generate_CEntry_kArgvRegister, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rbp, rax, times_system_pointer_size, offset);
                *v_1
            });
        }
        // rbx: pointer to builtin function  (C callee-saved).
        // rbp: frame pointer of exit frame  (restored after C call).
        // rsp: stack pointer (restored after C call).
        // rax: number of arguments including receiver
        // r15: argv pointer (C callee-saved).

        if switch_to_central_stack {
            SwitchToTheCentralStackIfNeeded(masm, kR12SpillSlot);
        }
        // Check stack alignment.
        if FlagValues::debug_code.to_bool() {
            MacroAssembler::CheckStackAlignment(masm);
        }
        // Call C function. The arguments object will be created by stubs declared by
        // DECLARE_RUNTIME_FUNCTION().
        if result_size <= Builtins_Generate_CEntry_kMaxRegisterResultSize {
            // Pass a pointer to the Arguments object as the first argument.
            // Return result in single register (rax), or a register pair (rax, rdx).
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[0], rax); // argc.
            Assembler::movq_Register_Register(
                masm as *mut Assembler,
                (*kCArgRegs.p())[1],
                Builtins_Generate_CEntry_kArgvRegister,
            ); // argv.
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[2],
                ExternalReference::isolate_address(),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler::call_Register(masm as *mut Assembler, rbx);
        // Result is in rax or rdx:rax - do not destroy these registers!

        // Check result for exception sentinel.
        let mut exception_returned = Label::new();
        // The returned value may be a trusted object, living outside of the main
        // pointer compression cage, so we need to use full pointer comparison here.
        MacroAssembler::CompareRoot_Register(masm, rax, root_index::kException, comparison_mode::kFullPointer);
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut exception_returned, Label::kFar);
        if switch_to_central_stack {
            SwitchFromTheCentralStackIfNeeded(masm, kR12SpillSlot);
        }
        // Check that there is no exception, otherwise we
        // should have returned the exception sentinel.
        if FlagValues::debug_code.to_bool() {
            let mut okay = Label::new();
            MacroAssembler::LoadRoot(masm, kScratchRegister, root_index::kTheHoleValue);
            Assembler::cmp_tagged_Register_Operand(
                masm as *mut Assembler,
                kScratchRegister,
                MacroAssembler::AsMemOperand(masm, isolate_field_id::kException),
            );
            Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut okay, Label::kNear);
            Assembler::int3(masm as *mut Assembler);
            Assembler::bind(masm as *mut Assembler, &raw mut okay);
        }
        MacroAssembler::LeaveExitFrame(masm);
        if argv_mode == argv_mode::kStack {
            // Drop arguments and the receiver from the caller stack.
            MacroAssembler::PopReturnAddressTo(masm, rcx);
            Assembler::leaq_Register_Operand(masm as *mut Assembler, rsp, {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, Builtins_Generate_CEntry_kArgvRegister, kReceiverOnStackSize);
                *v_2
            });
            MacroAssembler::PushReturnAddressFrom(masm, rcx);
        }
        MacroAssembler::EnterSandbox(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        // Handling of exception.
        Assembler::bind(masm as *mut Assembler, &raw mut exception_returned);
        // Ask the runtime for help to determine the handler. This will set rax to
        // contain the current exception, don't clobber it.
        let find_handler = ExternalReference::Create(Runtime::kUnwindAndFindExceptionHandler);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::Move_Register_isize(masm, (*kCArgRegs.p())[0], 0); // argc.
            MacroAssembler::Move_Register_isize(masm, (*kCArgRegs.p())[1], 0); // argv.
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[2],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::PrepareCallCFunction(masm, 3);
            MacroAssembler::CallCFunction(
                masm,
                find_handler,
                3,
                set_isolate_data_slots::kNo,
                std::ptr::null_mut::<Label>(),
            );
        }
        MacroAssembler::EnterSandbox(masm);
        // Retrieve the handler context, SP and FP.
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rsi,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kPendingHandlerContext),
        );
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rsp,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kPendingHandlerSP),
        );
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rbp,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kPendingHandlerFP),
        );
        // If the handler is a JS frame, restore the context to the frame. Note that
        // the context will be set to (rsi == 0) for non-JS frames.
        let mut skip = Label::new();
        Assembler::testq_Register_Register(masm as *mut Assembler, rsi, rsi);
        Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut skip, Label::kNear);
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rbp, StandardFrameConstants::kContextOffset);
                *v_3
            },
            rsi,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut skip);
        // Clear c_entry_fp, like we do in `LeaveExitFrame`.
        MacroAssembler::Move(masm, MacroAssembler::AsMemOperand(masm, isolate_field_id::kCEntryFP), 0);
        // Compute the handler entry address and jump to it.
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rdi,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kPendingHandlerEntrypoint),
        );
        Assembler::jmp_Register(masm as *mut Assembler, rdi, false);
    }
}

/// Simple results are returned in rax, and a struct of two pointers are
/// returned in rax+rdx.
pub const Builtins_Generate_CEntry_kMaxRegisterResultSize: i32 = 2;

/// Set up argv in a callee-saved register. It is reused below so it must be
/// retained across the C call. In case of ArgvMode::kRegister, r15 has
/// already been set by the caller.
pub const Builtins_Generate_CEntry_kArgvRegister: Register = r15;

impl Generate {
    pub unsafe fn WasmHandleStackOverflow(masm: *mut MacroAssembler) {
        let frame_base = WasmHandleStackOverflowDescriptor::FrameBaseRegister();
        let gap = WasmHandleStackOverflowDescriptor::GapRegister();
        let parameter_slots_size = WasmHandleStackOverflowDescriptor::ParameterSlotsSizeRegister();
        {
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[5], parameter_slots_size);
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[3], gap);
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[1], rsp);
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[2], frame_base);
            Assembler::subq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[2], (*kCArgRegs.p())[1]);
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[4], rbp);
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            Assembler::pushq_Register(masm as *mut Assembler, (*kCArgRegs.p())[3]);
            MacroAssembler::PrepareCallCFunction(masm, 6);
            MacroAssembler::Move_Register_ExternalReference(
                masm,
                (*kCArgRegs.p())[0],
                ExternalReference::isolate_address(),
            );
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_grow_stack(),
                6,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
            Assembler::popq_Register(masm as *mut Assembler, gap);
        }
        let mut call_runtime = Label::new();
        // wasm_grow_stack returns zero if it cannot grow a stack.
        Assembler::testq_Register_Register(masm as *mut Assembler, kReturnRegister0, kReturnRegister0);
        Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut call_runtime, Label::kNear);
        // Calculate old FP - SP offset to adjust FP accordingly to new SP.
        Assembler::subq_Register_Register(masm as *mut Assembler, rbp, rsp);
        Assembler::addq_Register_Register(masm as *mut Assembler, rbp, kReturnRegister0);
        Assembler::movq_Register_Register(masm as *mut Assembler, rsp, kReturnRegister0);
        Assembler::ret_(masm as *mut Assembler, 0);
        // If wasm_grow_stack returns zero, interruption or stack overflow
        // should be handled by runtime call.
        {
            Assembler::bind(masm as *mut Assembler, &raw mut call_runtime);
            Assembler::movq_Register_Operand(masm as *mut Assembler, kWasmImplicitArgRegister, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, WasmFrameConstants::kWasmInstanceDataOffset);
                *v_1
            });
            MacroAssembler::LoadTaggedField(
                masm,
                kContextRegister,
                FieldOperand(kWasmImplicitArgRegister, WasmTrustedInstanceData::kNativeContextOffset as i32),
            );
            let _scope_2 = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            MacroAssembler::EnterFrame(masm, StackFrame::INTERNAL);
            MacroAssembler::SmiTag(masm, gap);
            Assembler::pushq_Register(masm as *mut Assembler, gap);
            MacroAssembler::CallRuntime(masm, Runtime::kWasmStackGuard);
            MacroAssembler::LeaveFrame(masm, StackFrame::INTERNAL);
            Assembler::ret_(masm as *mut Assembler, 0);
        }
    }

    pub unsafe fn WasmReturnFromSegment(masm: *mut MacroAssembler) {
        let mut gp_saves = RegListBase::<Register>::new();
        for r in rt::values_in(kGpReturnRegisters.p()) {
            RegListBase::<Register>::set(&raw mut gp_saves, r);
        }
        let mut fp_saves = RegListBase::<XMMRegister>::new();
        for r in rt::values_in(kFpReturnRegisters.p()) {
            RegListBase::<XMMRegister>::set_XMMRegister(&raw mut fp_saves, r);
        }
        MacroAssembler::PushAll(masm, gp_saves);
        MacroAssembler::PushAll_RegListBase_XMMRegister(masm, fp_saves, kSimd128Size);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::MANUAL, SourceLocation::new()));
            let saved_size = (gp_saves.Count() as i32)
                .wrapping_mul(kSystemPointerSize)
                .wrapping_add((fp_saves.Count() as i32).wrapping_mul(kSimd128Size));
            Assembler::leaq_Register_Operand(masm as *mut Assembler, (*kCArgRegs.p())[1], {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, saved_size);
                *v_1
            });
            MacroAssembler::PrepareCallCFunction(masm, 2);
            MacroAssembler::LoadAddress(masm, (*kCArgRegs.p())[0], ExternalReference::isolate_address());
            MacroAssembler::CallCFunction(
                masm,
                ExternalReference::wasm_shrink_stack(),
                2,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
            );
        }
        Assembler::movq_Register_Register(masm as *mut Assembler, rbp, kReturnRegister0);
        MacroAssembler::PopAll_RegListBase_XMMRegister(masm, fp_saves, kSimd128Size);
        MacroAssembler::PopAll(masm, gp_saves);
        Assembler::movq_Register_Register(masm as *mut Assembler, rsp, rbp);
        Assembler::popq_Register(masm as *mut Assembler, rbp);
        Assembler::ret_(masm as *mut Assembler, 0);
    }

    pub unsafe fn DoubleToI(masm: *mut MacroAssembler) {
        let mut check_negative = Label::new();
        let mut process_64_bits = Label::new();
        let mut done = Label::new();
        // Account for return address and saved regs.
        let kArgumentOffset: i32 = 4 * kSystemPointerSize;
        rt::local!(mantissa_operand, Operand);
        Operand::ctor_Register_i32(mantissa_operand, rsp, kArgumentOffset);
        rt::local!(exponent_operand, Operand);
        Operand::ctor_Register_i32(exponent_operand, rsp, kArgumentOffset.wrapping_add(kDoubleSize / 2));
        // The result is returned on the stack.
        let return_operand = *mantissa_operand;
        let scratch1 = rbx;
        // Since we must use rcx for shifts below, use some other register (rax)
        // to calculate the result if ecx is the requested return register.
        let result_reg = rax;
        // Save ecx if it isn't the return register and therefore volatile, or if it
        // is the return register, then save the temp register we use in its stead
        // for the result.
        let save_reg = rax;
        Assembler::pushq_Register(masm as *mut Assembler, rcx);
        Assembler::pushq_Register(masm as *mut Assembler, scratch1);
        Assembler::pushq_Register(masm as *mut Assembler, save_reg);
        Assembler::movl_Register_Operand(masm as *mut Assembler, scratch1, *mantissa_operand);
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            masm as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            *mantissa_operand,
        );
        Assembler::movl_Register_Operand(masm as *mut Assembler, rcx, *exponent_operand);
        Assembler::andl_Register_Immediate(
            masm as *mut Assembler,
            rcx,
            Immediate::new(HeapNumber::kExponentMask as i32),
        );
        Assembler::shrl_Register(masm as *mut Assembler, rcx, Immediate::new(HeapNumber::kExponentShift));
        Assembler::leal_Register_Operand(masm as *mut Assembler, result_reg, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rcx, -HeapNumber::kExponentBias);
            *v_1
        });
        Assembler::cmpl_Register_Immediate(
            masm as *mut Assembler,
            result_reg,
            Immediate::new(HeapNumber::kMantissaBits),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut process_64_bits, Label::kNear);
        // Result is entirely in lower 32-bits of mantissa
        let delta = HeapNumber::kExponentBias + Double::kPhysicalSignificandSize;
        Assembler::subl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(delta));
        Assembler::xorl_Register_Register(masm as *mut Assembler, result_reg, result_reg);
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(31));
        Assembler::j_Label_ptr(masm as *mut Assembler, above, &raw mut done, Label::kNear);
        Assembler::shll_cl_Register(masm as *mut Assembler, scratch1);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut check_negative, Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut process_64_bits);
        MacroAssembler::Cvttsd2siq_XMMRegister(masm, result_reg, kScratchDoubleReg);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kNear);
        // If the double was negative, negate the integer result.
        Assembler::bind(masm as *mut Assembler, &raw mut check_negative);
        Assembler::movl_Register_Register(masm as *mut Assembler, result_reg, scratch1);
        Assembler::negl_Register(masm as *mut Assembler, result_reg);
        Assembler::cmpl_Operand_Immediate(masm as *mut Assembler, *exponent_operand, Immediate::new(0));
        Assembler::cmovl_Register(masm as *mut Assembler, greater, result_reg, scratch1);
        // Restore registers
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::movl_Operand_Register(masm as *mut Assembler, return_operand, result_reg);
        Assembler::popq_Register(masm as *mut Assembler, save_reg);
        Assembler::popq_Register(masm as *mut Assembler, scratch1);
        Assembler::popq_Register(masm as *mut Assembler, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
    }

    // TODO(jgruber): Instead of explicitly setting up implicit_args_ on the stack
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

        let function_callback_info_arg = (*kCArgRegs.p())[0];
        let mut api_function_address = no_reg;
        let mut argc = no_reg;
        let mut func_templ = no_reg;
        let mut topmost_script_having_context = no_reg;
        let scratch = rax;
        let mut scratch2 = no_reg;
        match mode {
            call_api_callback_mode::kGeneric => {
                scratch2 = r9;
                argc = CallApiCallbackGenericDescriptor::ActualArgumentsCountRegister();
                topmost_script_having_context = CallApiCallbackGenericDescriptor::TopmostScriptHavingContextRegister();
                func_templ = CallApiCallbackGenericDescriptor::FunctionTemplateInfoRegister();
            }
            call_api_callback_mode::kOptimizedNoProfiling | call_api_callback_mode::kOptimized => {
                // Caller context is always equal to current context because we don't
                // inline Api calls cross-context.
                topmost_script_having_context = kContextRegister;
                api_function_address = CallApiCallbackOptimizedDescriptor::ApiFunctionAddressRegister();
                argc = CallApiCallbackOptimizedDescriptor::ActualArgumentsCountRegister();
                func_templ = CallApiCallbackOptimizedDescriptor::FunctionTemplateInfoRegister();
            }
            _ => {}
        }
        // Set up v8::FunctionCallbackInfo's Api arguments on the stack as follows:
        //
        //  Current state            |  Target state
        // --------------------------+--------------------------------------------
        //                           |  ...    JS arguments
        //                           |  sp[5]: receiver        <- kReceiverIndex
        //                           |  sp[4]: target          <- kTargetIndex
        //                           |  sp[3]: context         <- kContextIndex
        //  ...    JS arguments      |  sp[2]: undefined       <- kReturnValueIndex
        //  sp[1]: receiver          |  sp[1]: isolate         <- kIsolateIndex
        //  sp[0]: return address    |  sp[0]: return address
        //

        MacroAssembler::StoreRootRelative(
            masm,
            IsolateData::topmost_script_having_context_offset(),
            topmost_script_having_context,
        );
        MacroAssembler::PopReturnAddressTo(masm, scratch);
        MacroAssembler::LoadAddress(masm, kScratchRegister, ExternalReference::isolate_address());
        MacroAssembler::Push_Register(masm, func_templ); // kTargetIndex
        MacroAssembler::Push_Register(masm, kContextRegister); // kContextIndex
        MacroAssembler::PushRoot(masm, root_index::kUndefinedValue); // kReturnValueIndex
        MacroAssembler::Push_Register(masm, kScratchRegister); // kIsolateIndex
        MacroAssembler::PushReturnAddressFrom(masm, scratch);
        if mode == call_api_callback_mode::kGeneric {
            {
                api_function_address = ReassignRegister_Register(&raw mut topmost_script_having_context);
            }
            MacroAssembler::LoadExternalPointerField(
                masm,
                api_function_address,
                FieldOperand(func_templ, offset_of!(FunctionTemplateInfo, callback_) as i32),
                TagRange::new(kFunctionTemplateInfoCallbackTag),
                scratch,
                macro_assembler_isolate_root_location::kInRootRegister,
            );
        }
        MacroAssembler::EnterExitFrame(
            masm,
            ApiCallbackExitFrameConstants::getExtraSlotsCountFrom_ExitFrameConstants(),
            StackFrame::API_CALLBACK_EXIT,
        );
        rt::local!(argc_operand, Operand);
        Operand::ctor_Register_i32(argc_operand, rbp, ApiCallbackExitFrameConstants::kFCIArgcOffset);
        // kArgcIndex
        // TODO(ishell): pass JSParameterCount(argc) to simplify things on the
        // caller end.
        Assembler::movq_Operand_Register(masm as *mut Assembler, *argc_operand, argc);
        AssemblerBase::RecordComment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8::FunctionCallback's argument.".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_beae5.p() }),
        );
        Assembler::leaq_Register_Operand(masm as *mut Assembler, function_callback_info_arg, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, ApiCallbackExitFrameConstants::kFunctionCallbackInfoOffset);
            *v_1
        });
        let thunk_ref = ExternalReference::invoke_function_callback(mode);
        let no_thunk_arg = no_reg;
        rt::local!(return_value_operand, Operand);
        Operand::ctor_Register_i32(return_value_operand, rbp, ApiCallbackExitFrameConstants::kReturnValueOffset);
        let kSlotsToDropOnReturn =
            ApiCallbackExitFrameConstants::kFunctionCallbackInfoApiArgsLength + kJSArgcReceiverSlots;
        let with_profiling = mode != call_api_callback_mode::kOptimizedNoProfiling;
        let handle_interceptor_result = false;
        CallApiFunctionAndReturn(
            masm,
            with_profiling,
            api_function_address,
            thunk_ref,
            no_thunk_arg,
            kSlotsToDropOnReturn,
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

        let mut value_arg = no_reg;
        let mut callback = CallApiGetterDescriptor::CallbackRegister();
        let scratch = rax;
        // All variants pass callback in the same register.
        let _cmp = CmpEQImpl_Register_ref_Register_ref(callback, CallApiSetterDescriptor::CallbackRegister());
        rt::check!(_cmp, V8_Fatal, c"callback == CallApiSetterDescriptor::CallbackRegister()");
        let name_arg: Register;
        let property_callback_info_arg: Register;
        if for_setter {
            // Setter(Local<Name>, Local<Value>, const PropertyCallbackInfo<void>&);
            name_arg = (*kCArgRegs.p())[0];
            value_arg = (*kCArgRegs.p())[1];
            property_callback_info_arg = (*kCArgRegs.p())[2];
        } else {
            // Getter(Local<Name>, const PropertyCallbackInfo<void>&);
            name_arg = (*kCArgRegs.p())[0];
            property_callback_info_arg = (*kCArgRegs.p())[1];
        }
        // |name| is already in the required register.
        let _cmp = CmpEQImpl_Register_ref_Register_ref(name_arg, CallApiGetterDescriptor::NameRegister());
        rt::check!(_cmp, V8_Fatal, c"name_arg == CallApiGetterDescriptor::NameRegister()");
        let _cmp = CmpEQImpl_Register_ref_Register_ref(name_arg, CallApiSetterDescriptor::NameRegister());
        rt::check!(_cmp, V8_Fatal, c"name_arg == CallApiSetterDescriptor::NameRegister()");
        // |callback| is allowed to clash with |value_arg| because the latter
        // will be used only after the former is no longer necessary.
        // Set up v8::PropertyCallbackInfo's arguments on the stack as follows:
        //
        //  Current state            |  Target state
        // --------------------------+--------------------------------------------
        //                           |  ...
        //                           |  sp[6]: value (setter)  <- kValueIndex
        //                           |  sp[5]: throw? (setter) <- kShouldThrow..Index
        //  ...                      |  sp[4]: holder          <- kHolderIndex
        //  sp[3]: value (setter)    |  sp[3]: callback info   <- kCallbackInfoIndex
        //  sp[2]: throw? (setter)   |  sp[2]: undefined       <- kReturnValueIndex
        //  sp[1]: holder            |  sp[1]: isolate         <- kIsolateIndex
        //  sp[0]: return address    |  sp[0]: return address
        //

        let default_value: RootIndex = if for_setter { root_index::kTrueValue } else { root_index::kUndefinedValue };
        MacroAssembler::PopReturnAddressTo(masm, scratch);
        MacroAssembler::LoadAddress(masm, kScratchRegister, ExternalReference::isolate_address());
        MacroAssembler::Push_Register(masm, callback); // kCallbackInfoIndex
        MacroAssembler::PushRoot(masm, default_value); // kReturnValueIndex
        MacroAssembler::Push_Register(masm, kScratchRegister); // kIsolateIndex
        MacroAssembler::PushReturnAddressFrom(masm, scratch);
        // Context register must not clash with the registers used so far.
        MacroAssembler::EnterExitFrame(
            masm,
            ApiAccessorExitFrameConstants::getExtraSlotsCountFrom_ExitFrameConstants(),
            StackFrame::API_NAMED_ACCESSOR_EXIT,
        );
        // At this point the context register is allowed to be corrupted, it will
        // be restored by LeaveExitFrame.
        if FlagValues::debug_code.to_bool() {
            Assembler::movq_Register_Immediate(
                masm as *mut Assembler,
                kContextRegister,
                Immediate::new(kZapValue as i32),
            );
        }
        // kPropertyKeyIndex
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, ApiAccessorExitFrameConstants::kPropertyKeyOffset);
                *v_1
            },
            name_arg,
        );
        // The context register (rsi) might overlap with property_callback_info_arg
        // but the context value has been saved in EnterExitFrame and thus it could
        // be used to pass arguments.
        // property_callback_info_arg = v8::PropertyCallbackInfo&
        Assembler::leaq_Register_Operand(masm as *mut Assembler, property_callback_info_arg, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, ApiAccessorExitFrameConstants::kPropertyCallbackInfoOffset);
            *v_2
        });
        // name_arg = Local<Name>(&name), which is &args_array[kPropertyKeyIndex].
        Assembler::movq_Register_Register(masm as *mut Assembler, name_arg, property_callback_info_arg);
        if for_setter {
            // value_arg = Local<Value>(&value), which is &args_[kValueIndex].
            const { assert!(PropertyCallbackArguments::kValueIndex != 0) };
            Assembler::leaq_Register_Operand(masm as *mut Assembler, value_arg, {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(
                    v_3,
                    property_callback_info_arg,
                    PropertyCallbackArguments::kValueIndex * kSystemPointerSize,
                );
                *v_3
            });
        }
        AssemblerBase::RecordComment(
            masm as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Load api_function_address".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b856.p() }),
        );
        let api_function_address = callback;
        let no_thunk_arg = no_reg;
        let thunk_ref: ExternalReference;
        if for_interceptor {
            if for_setter {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_setter_callback();
                }
                MacroAssembler::LoadExternalPointerField(
                    masm,
                    api_function_address,
                    FieldOperand(callback, offset_of!(InterceptorInfo, setter_) as i32),
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                    kScratchRegister,
                    macro_assembler_isolate_root_location::kInRootRegister,
                );
            } else {
                {
                    thunk_ref = ExternalReference::invoke_named_interceptor_getter_callback();
                }
                MacroAssembler::LoadExternalPointerField(
                    masm,
                    api_function_address,
                    FieldOperand(callback, offset_of!(InterceptorInfo, getter_) as i32),
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                    kScratchRegister,
                    macro_assembler_isolate_root_location::kInRootRegister,
                );
            }
        } else {
            {
                thunk_ref = ExternalReference::invoke_accessor_getter_callback();
            }
            MacroAssembler::LoadExternalPointerField(
                masm,
                api_function_address,
                FieldOperand(callback, offset_of!(AccessorInfo, getter_) as i32),
                TagRange::new(kAccessorInfoGetterTag),
                kScratchRegister,
                macro_assembler_isolate_root_location::kInRootRegister,
            );
        }
        callback = no_reg;
        rt::local!(return_value_operand, Operand);
        Operand::ctor_Register_i32(return_value_operand, rbp, ApiAccessorExitFrameConstants::kReturnValueOffset);
        let kSlotsToDropOnReturn: i32 = if for_setter {
            ApiAccessorExitFrameConstants::kPropertyCallbackInfoSetterApiArgsLength
        } else {
            ApiAccessorExitFrameConstants::kPropertyCallbackInfoGetterApiArgsLength
        };
        let kUseStackSpaceConstant: *mut Operand = std::ptr::null_mut::<Operand>();
        let with_profiling = true;
        let handle_interceptor_result = for_interceptor;
        CallApiFunctionAndReturn(
            masm,
            with_profiling,
            api_function_address,
            thunk_ref,
            no_thunk_arg,
            kSlotsToDropOnReturn,
            kUseStackSpaceConstant,
            *return_value_operand,
            handle_interceptor_result,
        );
    }

    pub unsafe fn DirectCEntry(masm: *mut MacroAssembler) {
        Assembler::int3(masm as *mut Assembler); // Unused on this architecture.
    }
}

pub unsafe fn Generate_DeoptimizationEntry(masm: *mut MacroAssembler, deopt_kind: DeoptimizeKind) {
    MacroAssembler::ExitSandbox(masm);
    // This builtins transitions out of sandboxed execution mode.
    MacroAssemblerBase::SetSandboxingModeForCurrentBuiltin(
        masm as *mut MacroAssemblerBase,
        code_sandboxing_mode::kUnsandboxed,
    );
    // Save all xmm (simd / double) registers, they will later be copied to the
    // deoptimizer's FrameDescription.
    MacroAssembler::AllocateStackSpace(masm, Generate_DeoptimizationEntry_kXmmRegsSize);
    let config = RegisterConfiguration::Default_();
    let mut i: i32 = 0;
    while i < RegisterConfiguration::num_allocatable_simd128_registers(config) {
        let code = RegisterConfiguration::GetAllocatableSimd128Code(config, i);
        let xmm_reg = RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(code as i8);
        let offset = code.wrapping_mul(kSimd128Size);
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, offset);
                *v_1
            },
            xmm_reg,
        );
        i = i.wrapping_add(1);
    }
    // Save all general purpose registers, they will later be copied to the
    // deoptimizer's FrameDescription.
    for i in 0..Generate_DeoptimizationEntry_kNumberOfRegisters {
        Assembler::pushq_Register(
            masm as *mut Assembler,
            RegisterBase::<Register>::internal_from_code_i8_468cf(i as i8),
        );
    }
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        MacroAssembler::AsMemOperand(masm, isolate_field_id::kCEntryFP),
        rbp,
    );
    // Get the address of the location in the code object
    // and compute the fp-to-sp delta in register arg5.
    Assembler::movq_Register_Operand(masm as *mut Assembler, (*kCArgRegs.p())[2], {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, rsp, Generate_DeoptimizationEntry_kCurrentOffsetToReturnAddress);
        *v_2
    });
    // Load the fp-to-sp-delta.
    Assembler::leaq_Register_Operand(masm as *mut Assembler, (*kCArgRegs.p())[3], {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rsp, Generate_DeoptimizationEntry_kCurrentOffsetToParentSP);
        *v_3
    });
    Assembler::subq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[3], rbp);
    Assembler::negq_Register(masm as *mut Assembler, (*kCArgRegs.p())[3]);
    // Allocate a new deoptimizer object.
    MacroAssembler::PrepareCallCFunction(masm, 5);
    MacroAssembler::Move_Register_isize(masm, rax, 0);
    let mut context_check = Label::new();
    Assembler::movq_Register_Operand(masm as *mut Assembler, rdi, {
        rt::local!(v_4, Operand);
        Operand::ctor_Register_i32(v_4, rbp, CommonFrameConstants::kContextOrFrameTypeOffset);
        *v_4
    });
    MacroAssembler::JumpIfSmi(masm, rdi, &raw mut context_check, Label::kFar);
    Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rbp, StandardFrameConstants::kFunctionOffset);
        *v_5
    });
    Assembler::bind(masm as *mut Assembler, &raw mut context_check);
    Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[0], rax);
    MacroAssembler::Move_Register_isize(masm, (*kCArgRegs.p())[1], deopt_kind as isize);
    // r8 is kCArgRegs[4] on Linux.
    MacroAssembler::LoadAddress(masm, r8, ExternalReference::isolate_address());
    {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        MacroAssembler::CallCFunction(
            masm,
            ExternalReference::new_deoptimizer_function(),
            5,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }
    // Preserve deoptimizer object in register rax and get the input
    // frame descriptor pointer.
    Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
        rt::local!(v_6, Operand);
        Operand::ctor_Register_i32(v_6, rax, Deoptimizer::input_offset());
        *v_6
    });
    // Fill in the input registers.
    let mut i = kNumRegisters as i32 - 1;
    while i >= 0 {
        let offset = i.wrapping_mul(kSystemPointerSize).wrapping_add(FrameDescription::registers_offset());
        MacroAssembler::PopQuad(masm, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rbx, offset);
            *v_7
        });
        i = i.wrapping_sub(1);
    }
    // Fill in the xmm (simd / double) input registers.
    let simd128_regs_offset = FrameDescription::simd128_registers_offset();
    for i in 0..kNumRegisters as i32 {
        let dst_offset = i.wrapping_mul(kSimd128Size).wrapping_add(simd128_regs_offset);
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, kScratchDoubleReg, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, i.wrapping_mul(kSimd128Size));
            *v_8
        });
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_9, Operand);
                Operand::ctor_Register_i32(v_9, rbx, dst_offset);
                *v_9
            },
            kScratchDoubleReg,
        );
    }
    Assembler::addq_Register_Immediate(
        masm as *mut Assembler,
        rsp,
        Immediate::new(Generate_DeoptimizationEntry_kXmmRegsSize),
    );
    // Mark the stack as not iterable for the CPU profiler which won't be able to
    // walk the stack without the return address.
    Assembler::movb_Immediate(
        masm as *mut Assembler,
        MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kStackIsIterable),
        Immediate::new(0),
    );
    // Remove the return address from the stack.
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kPCOnStackSize));
    // Compute a pointer to the unwinding limit in register rcx; that is
    // the first stack slot not part of the input frame.
    Assembler::movq_Register_Operand(masm as *mut Assembler, rcx, {
        rt::local!(v_10, Operand);
        Operand::ctor_Register_i32(v_10, rbx, FrameDescription::frame_size_offset());
        *v_10
    });
    Assembler::addq_Register_Register(masm as *mut Assembler, rcx, rsp);
    // Unwind the stack down to - but not including - the unwinding
    // limit and copy the contents of the activation frame to the input
    // frame description.
    Assembler::leaq_Register_Operand(masm as *mut Assembler, rdx, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(v_11, rbx, FrameDescription::frame_content_offset());
        *v_11
    });
    let mut pop_loop_header = Label::new();
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut pop_loop_header, Label::kFar);
    let mut pop_loop = Label::new();
    Assembler::bind(masm as *mut Assembler, &raw mut pop_loop);
    MacroAssembler::Pop(masm, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, rdx, 0);
        *v_12
    });
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(size_of::<isize>() as i32));
    Assembler::bind(masm as *mut Assembler, &raw mut pop_loop_header);
    Assembler::cmpq_Register_Register(masm as *mut Assembler, rcx, rsp);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut pop_loop, Label::kFar);
    // Compute the output frame in the deoptimizer.
    Assembler::pushq_Register(masm as *mut Assembler, rax);
    MacroAssembler::PrepareCallCFunction(masm, 2);
    Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[0], rax);
    MacroAssembler::LoadAddress(masm, (*kCArgRegs.p())[1], ExternalReference::isolate_address());
    {
        let _scope_2 = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm));
        MacroAssembler::CallCFunction(
            masm,
            ExternalReference::compute_output_frames_function(),
            2,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }
    Assembler::popq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Operand(masm as *mut Assembler, rsp, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, rax, Deoptimizer::caller_frame_top_offset());
        *v_13
    });
    // Replace the current (input) frame with the output frames.
    let mut outer_push_loop = Label::new();
    let mut inner_push_loop = Label::new();
    let mut outer_loop_header = Label::new();
    let mut inner_loop_header = Label::new();
    // Outer loop state: rax = current FrameDescription**, rdx = one past the
    // last FrameDescription**.
    Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
        rt::local!(v_14, Operand);
        Operand::ctor_Register_i32(v_14, rax, Deoptimizer::output_count_offset());
        *v_14
    });
    Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
        rt::local!(v_15, Operand);
        Operand::ctor_Register_i32(v_15, rax, Deoptimizer::output_offset());
        *v_15
    });
    Assembler::leaq_Register_Operand(masm as *mut Assembler, rdx, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_16, rax, rdx, times_system_pointer_size, 0);
        *v_16
    });
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut outer_loop_header, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut outer_push_loop);
    // Inner loop state: rbx = current FrameDescription*, rcx = loop index.
    Assembler::movq_Register_Operand(masm as *mut Assembler, rbx, {
        rt::local!(v_17, Operand);
        Operand::ctor_Register_i32(v_17, rax, 0);
        *v_17
    });
    Assembler::movq_Register_Operand(masm as *mut Assembler, rcx, {
        rt::local!(v_18, Operand);
        Operand::ctor_Register_i32(v_18, rbx, FrameDescription::frame_size_offset());
        *v_18
    });
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut inner_loop_header, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut inner_push_loop);
    Assembler::subq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(size_of::<isize>() as i32));
    MacroAssembler::Push(masm, {
        rt::local!(v_19, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            v_19,
            rbx,
            rcx,
            times_1,
            FrameDescription::frame_content_offset(),
        );
        *v_19
    });
    Assembler::bind(masm as *mut Assembler, &raw mut inner_loop_header);
    Assembler::testq_Register_Register(masm as *mut Assembler, rcx, rcx);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut inner_push_loop, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(kSystemPointerSize));
    Assembler::bind(masm as *mut Assembler, &raw mut outer_loop_header);
    Assembler::cmpq_Register_Register(masm as *mut Assembler, rax, rdx);
    Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut outer_push_loop, Label::kFar);
    // Push pc and continuation from the last output frame.
    MacroAssembler::PushQuad(masm, {
        rt::local!(v_20, Operand);
        Operand::ctor_Register_i32(v_20, rbx, FrameDescription::pc_offset());
        *v_20
    });
    Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
        rt::local!(v_21, Operand);
        Operand::ctor_Register_i32(v_21, rbx, FrameDescription::continuation_offset());
        *v_21
    });
    // Skip pushing the continuation if it is zero. This is used as a marker for
    // wasm deopts that do not use a builtin call to finish the deopt.
    let mut push_registers = Label::new();
    Assembler::testq_Register_Register(masm as *mut Assembler, rax, rax);
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut push_registers, Label::kFar);
    MacroAssembler::Push_Register(masm, rax);
    Assembler::bind(masm as *mut Assembler, &raw mut push_registers);
    // Push the registers from the last output frame.
    for i in 0..Generate_DeoptimizationEntry_kNumberOfRegisters {
        let r = RegisterBase::<Register>::internal_from_code_i8_468cf(i as i8);
        // Do not restore rsp and kScratchRegister.
        if r.base.op_eq(rsp.base) || r.base.op_eq(kScratchRegister.base) {
            continue;
        }
        let offset = i.wrapping_mul(kSystemPointerSize).wrapping_add(FrameDescription::registers_offset());
        MacroAssembler::PushQuad(masm, {
            rt::local!(v_22, Operand);
            Operand::ctor_Register_i32(v_22, rbx, offset);
            *v_22
        });
    }
    Generate_RestoreFrameDescriptionRegisters(masm, rbx);
    Assembler::movb_Immediate(
        masm as *mut Assembler,
        MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kStackIsIterable),
        Immediate::new(1),
    );
    MacroAssembler::EnterSandbox(masm);
    // Return to the continuation point.
    Assembler::ret_(masm as *mut Assembler, 0);
}

/// Save all xmm (simd / double) registers, they will later be copied to the
/// deoptimizer's FrameDescription.
pub const Generate_DeoptimizationEntry_kXmmRegsSize: i32 = kSimd128Size * kNumRegisters as i32;

/// Save all general purpose registers, they will later be copied to the
/// deoptimizer's FrameDescription.
pub const Generate_DeoptimizationEntry_kNumberOfRegisters: i32 = kNumRegisters as i32;

pub const Generate_DeoptimizationEntry_kCurrentOffsetToReturnAddress: i32 =
    kNumRegisters as i32 * kSystemPointerSize + kSimd128Size * kNumRegisters as i32;

pub const Generate_DeoptimizationEntry_kCurrentOffsetToParentSP: i32 =
    kNumRegisters as i32 * kSystemPointerSize + kSimd128Size * kNumRegisters as i32 + kPCOnStackSize;

impl Generate {
    pub unsafe fn DeoptimizationEntry_Eager(masm: *mut MacroAssembler) {
        Generate_DeoptimizationEntry(masm, deoptimize_kind::kEager);
    }

    pub unsafe fn DeoptimizationEntry_Lazy(masm: *mut MacroAssembler) {
        Generate_DeoptimizationEntry(masm, deoptimize_kind::kLazy);
    }

    pub unsafe fn DeoptimizationEntry_LazyAfterFastCall(masm: *mut MacroAssembler) {
        // We get here directly after returning from a call to an API function from
        // generated code. As such, we'll have left sandboxed execution mode for the
        // call but haven't yet entered it again. Do so now.
        MacroAssembler::EnterSandbox(masm);
        // The deoptimizer may have been triggered right after the return of a fast
        // API call. In that case, exception handling and possible stack unwinding
        // did not happen yet.
        // We check here if a there is a pending exception by comparing the
        // exception stored in the isolate with the no-exception sentinel
        // (the_hole_value). If there is an exception, we call PropagateException to
        // trigger stack unwinding.
        let mut no_exception = Label::new();
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            rax,
            MacroAssembler::AsMemOperand(masm, isolate_field_id::kException),
        );
        MacroAssembler::CompareRoot_Register(masm, rax, root_index::kTheHoleValue, comparison_mode::kDefault);
        Assembler::j_Label_ptr(masm as *mut Assembler, equal, &raw mut no_exception, Label::kFar);
        MacroAssembler::EnterFrame(masm, StackFrame::INTERNAL);
        let kCalleeSaveRegisters = RegListBase::<Register> { regs_: 61448, _of: std::marker::PhantomData };
        let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
        MacroAssembler::PushAll_RegListBase_XMMRegister(masm, kCalleeSaveFPRegisters, kStackSavedSavedFPSize);
        MacroAssembler::PushAll(masm, kCalleeSaveRegisters);
        MacroAssembler::Move_Register_isize(masm, kContextRegister, Context::kNoContext as isize);
        // We have to reset IsolateData::fast_c_call_caller_fp(), because otherwise
        // the  stack unwinder thinks that we are still within the fast C call.
        if FlagValues::debug_code.to_bool() {
            Assembler::movq_Register_Operand(
                masm as *mut Assembler,
                rax,
                MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kFastCCallCallerFP),
            );
            Assembler::testq_Register_Register(masm as *mut Assembler, rax, rax);
        }
        Assembler::movq_Operand_Immediate(
            masm as *mut Assembler,
            MacroAssembler::ExternalReferenceAsOperand(masm, isolate_field_id::kFastCCallCallerFP),
            Immediate::new(0),
        );
        MacroAssembler::CallRuntime(masm, Runtime::kPropagateException);
        MacroAssembler::PopAll(masm, kCalleeSaveRegisters);
        MacroAssembler::PopAll_RegListBase_XMMRegister(masm, kCalleeSaveFPRegisters, kStackSavedSavedFPSize);
        MacroAssembler::LeaveFrame(masm, StackFrame::INTERNAL);
        MacroAssembler::TailCallBuiltin(masm, builtin::DeoptimizationEntry_Lazy);
        Assembler::bind(masm as *mut Assembler, &raw mut no_exception);
        // LINT.IfChange(DeoptAfterFastCallSetReturnValue)
        // Deoptimization expects that the return value of the API call is in the
        // return register. As we only allow deoptimization if the return type is
        // void, the return value is always `undefined`.
        // TODO(crbug.com/418936518): Handle the return value in an actual
        // deoptimization continuation.
        MacroAssembler::LoadRoot(masm, kReturnRegister0, root_index::kUndefinedValue);
        // LINT.ThenChange()
        MacroAssembler::TailCallBuiltin(masm, builtin::DeoptimizationEntry_Lazy);
    }

    /// If there is baseline code on the shared function info, converts an
    /// interpreter frame into a baseline frame and continues execution in baseline
    /// code. Otherwise execution continues with bytecode.
    pub unsafe fn InterpreterOnStackReplacement_ToBaseline(masm: *mut MacroAssembler) {
        let mut start = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut start);
        // Get function from the frame.
        let closure = rdi;
        Assembler::movq_Register_Operand(masm as *mut Assembler, closure, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
            *v_1
        });
        // Get the InstructionStream object from the shared function info.
        let code_obj = rbx;
        let shared_function_info = code_obj;
        MacroAssembler::LoadTaggedField(
            masm,
            shared_function_info,
            FieldOperand(closure, offset_of!(JSFunction, shared_function_info_) as i32),
        );
        ResetSharedFunctionInfoAge(masm, shared_function_info);
        MacroAssembler::LoadTrustedPointerField(
            masm,
            code_obj,
            FieldOperand(shared_function_info, offset_of!(SharedFunctionInfo, trusted_function_data_) as i32),
            TagRange::new(kCodeTrustedPointerTag),
            kScratchRegister,
        );
        // For OSR entry it is safe to assume we always have baseline code.
        if FlagValues::debug_code.to_bool() {
            MacroAssembler::IsObjectType(masm, code_obj, instance_types::CODE_TYPE, kScratchRegister);
        }
        AssertCodeIsBaseline(masm, code_obj, r11);
        // Load the feedback cell and feedback vector.
        let mut feedback_cell = r8;
        let mut feedback_vector = r11;
        MacroAssembler::LoadTaggedField(
            masm,
            feedback_cell,
            FieldOperand(closure, offset_of!(JSFunction, feedback_cell_) as i32),
        );
        MacroAssembler::LoadTaggedField(
            masm,
            feedback_vector,
            FieldOperand(feedback_cell, offset_of!(FeedbackCell, value_) as i32),
        );
        let mut install_baseline_code = Label::new();
        // Check if feedback vector is valid. If not, call prepare for baseline to
        // allocate it.
        MacroAssembler::IsObjectType(masm, feedback_vector, instance_types::FEEDBACK_VECTOR_TYPE, kScratchRegister);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut install_baseline_code, Label::kFar);
        // Save bytecode offset from the stack frame.
        MacroAssembler::SmiUntagUnsigned_Operand(masm, kInterpreterBytecodeOffsetRegister, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, InterpreterFrameConstants::kBytecodeOffsetFromFp);
            *v_2
        });
        // Replace bytecode offset with feedback cell.
        const { assert!(InterpreterFrameConstants::kBytecodeOffsetFromFp == BaselineFrameConstants::kFeedbackCellFromFp) };
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rbp, BaselineFrameConstants::kFeedbackCellFromFp);
                *v_3
            },
            feedback_cell,
        );
        feedback_cell = no_reg;
        // Update feedback vector cache.
        const {
            assert!(
                UnoptimizedFrameConstants::kFeedbackVectorFromFp == UnoptimizedFrameConstants::kFeedbackVectorFromFp
            )
        };
        Assembler::movq_Operand_Register(
            masm as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rbp, UnoptimizedFrameConstants::kFeedbackVectorFromFp);
                *v_4
            },
            feedback_vector,
        );
        feedback_vector = no_reg;
        // Compute baseline pc for bytecode offset.
        let get_baseline_pc = r11;
        MacroAssembler::LoadAddress(masm, get_baseline_pc, ExternalReference::baseline_pc_for_next_executed_bytecode());
        Assembler::subq_Register_Immediate(
            masm as *mut Assembler,
            kInterpreterBytecodeOffsetRegister,
            Immediate::new(BytecodeArray::kHeaderSize - kHeapObjectTag),
        );
        // Get bytecode array from the stack frame.
        Assembler::movq_Register_Operand(masm as *mut Assembler, kInterpreterBytecodeArrayRegister, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_5
        });
        Assembler::pushq_Register(masm as *mut Assembler, kInterpreterAccumulatorRegister);
        {
            let _scope = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            MacroAssembler::PrepareCallCFunction(masm, 3);
            Assembler::movq_Register_Register(masm as *mut Assembler, (*kCArgRegs.p())[0], code_obj);
            Assembler::movq_Register_Register(
                masm as *mut Assembler,
                (*kCArgRegs.p())[1],
                kInterpreterBytecodeOffsetRegister,
            );
            Assembler::movq_Register_Register(
                masm as *mut Assembler,
                (*kCArgRegs.p())[2],
                kInterpreterBytecodeArrayRegister,
            );
            MacroAssembler::CallCFunction_Register(
                masm,
                get_baseline_pc,
                3,
                set_isolate_data_slots::kYes,
                std::ptr::null_mut::<Label>(),
                code_sandboxing_mode::kUnsandboxed,
            );
        }
        MacroAssembler::LoadCodeInstructionStart(masm, code_obj, code_obj, kJSEntrypointTag);
        Assembler::addq_Register_Register(masm as *mut Assembler, code_obj, kReturnRegister0);
        Assembler::popq_Register(masm as *mut Assembler, kInterpreterAccumulatorRegister);
        Generate_OSREntry(masm, code_obj);
        MacroAssembler::Trap(masm); // Unreachable.
        Assembler::bind(masm as *mut Assembler, &raw mut install_baseline_code);
        {
            let _scope_2 = rt::scoped(FrameScope::new(masm, StackFrame::INTERNAL, SourceLocation::new()));
            Assembler::pushq_Register(masm as *mut Assembler, kInterpreterAccumulatorRegister);
            MacroAssembler::Push_Register(masm, closure);
            MacroAssembler::CallRuntime_i32(masm, Runtime::kInstallBaselineCode, 1);
            Assembler::popq_Register(masm as *mut Assembler, kInterpreterAccumulatorRegister);
        }
        // Retry from the start after installing baseline code.
        Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut start, Label::kFar);
    }

    pub unsafe fn RestartFrameTrampoline(masm: *mut MacroAssembler) {
        Generate_CallToAdaptShadowStackForDeopt(masm, true);
        Heap::SetDeoptPCOffsetAfterAdaptShadowStack(
            Isolate::heap(MacroAssemblerBase::isolate(masm as *const MacroAssemblerBase)),
            AssemblerBase::pc_offset(masm as *const AssemblerBase),
        );
        // Restart the current frame:
        // - Look up current function on the frame.
        // - Leave the frame.
        // - Restart the frame by calling the function.

        Assembler::movq_Register_Operand(masm as *mut Assembler, rdi, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
            *v_1
        });
        Assembler::movq_Register_Operand(masm as *mut Assembler, rax, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, StandardFrameConstants::kArgCOffset);
            *v_2
        });
        // If the actual argument count for the previous invocation is smaller than
        // the formal parameter count then use the latter as the actual argument
        // count for the next invocation instead of the former.
        // This approach avoids dropping adapted parameters for simplicity while
        // keeping the caller stack balanced after the call.
        Assembler::movq_Register_Operand(masm as *mut Assembler, rcx, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, UnoptimizedFrameConstants::kBytecodeArrayFromFp);
            *v_3
        });
        Assembler::movzxwq_Register_Operand(
            masm as *mut Assembler,
            rcx,
            FieldOperand(rcx, offset_of!(BytecodeArray, parameter_size_) as i32),
        );
        Assembler::cmpq_Register_Register(masm as *mut Assembler, rax, rcx);
        Assembler::cmovq_Register(masm as *mut Assembler, kLessThan, rax, rcx);
        MacroAssembler::LeaveFrame(masm, StackFrame::INTERPRETED);
        // The arguments are already in the stack, but we might need to adapt them
        // if the function signature changed.
        MacroAssembler::InvokeFunction(masm, rdi, no_reg, rax, invoke_type::kJump, argument_adaption_mode::kAdapt);
    }
}
