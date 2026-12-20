// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator.cc, src/compiler/backend/code-generator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_callbacks::JitCodeEvent;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::sort::sort_3a20;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_OsrHelper};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{vector_InlinedFunctionHolder, vector_SourcePositionInfo};
use crate::lib::deque::{__Cr_deque_ed089, __Cr_op_eq_T_T_4611b, __deque_iterator_933d};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_0a3dd, __Cr_source_location___impl_value_13e23,
    __Cr_source_location___impl_value_262c4, __Cr_source_location___impl_value_a8985, source_location,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::bit_field::{
    BitField_bool_25_1, BitField_i32_23_2, BitField_i32_25_7, FlagsConditionField, FlagsModeField, LaneSizeField,
    base_kShift_28f21, base_kShift_65137, base_kShift_ac8b2, base_kShift_c9e3a,
};
use crate::src::base::build_config::kReturnAddressStackSlotCount;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_870b5,
    base_CmpEQImpl_T_T_424_eb435, base_CmpEQImpl_T_i32_455_d27ad, kUnimplementedCodeMessage,
};
use crate::src::base::small_vector::{SmallVector_Handle_Map_8, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_d3509};
use crate::src::base::vector::{
    VectorOf_UniqueArray_WasmDeoptEntry_ref, base_VectorOf_T_256_63da7, base_VectorOf_T_256_de741, base_Vector_02473,
    base_Vector_d161b,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::OptimizedCompilationJob;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation, machine_semantic};
use crate::src::codegen::macro_assembler::FrameScope;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::optimized_compilation_info::{
    OptimizedCompilationInfo, OptimizedCompilationInfo_InlinedFunctionHolder,
};
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilder_Safepoint};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::source_position::{
    InliningPosition, SourcePosition, op_eq, op_shl, op_shl_vector_SourcePositionInfo_ref,
};
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, MoveCycleState};
use crate::src::common::globals::{
    SaveFPRegsMode, StubCallMode, deoptimize_kind, kDeoptimizeKindCount, kStackLimitSlackForDeoptimizationInBytes,
    kSystemPointerSize, stub_call_mode,
};
use crate::src::compiler::backend::code_generator_impl::{
    DeoptimizationExit, InstructionOperandConverter, OutOfLineCode, OutOfLineCode_VTABLE, OutOfLineCode_vtable,
};
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolver_Assembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, DeoptimizationEntry, FrameStateDescriptor, ImmediateOperand, Instruction,
    InstructionBlock, InstructionOperand, InstructionSequence, Instruction_GapPosition, JSToWasmFrameStateDescriptor,
    LocationOperand, MoveOperands, ReferenceMap, RpoNumber, StateValueDescriptor, StateValueList,
    StateValueList_iterator, kBranchEndOffsetOfFalseBlock, kBranchEndOffsetOfTrueBlock,
    kConditionalBranchEndOffsetOfCondition, kConditionalTrapEndOffsetOfCondition,
};
use crate::src::compiler::backend::instruction_codes::{
    FlagsCondition, NegateFlagsCondition, kArchNop, kFlags_branch, kFlags_conditional_branch, kFlags_conditional_trap,
    kFlags_deoptimize, kFlags_none, kFlags_select, kFlags_set, kFlags_trap,
};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::frame_states::{OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::osr::OsrHelper;
use crate::src::deoptimizer::deoptimize_reason::AlwaysPreserveDeoptReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_translation_builder::FrameTranslationBuilder;
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindUsesDeoptimizationData, code_kind};
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationLiteral, DeoptimizationLiteralArray};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ProtectedFixedArray, TaggedArrayBase_a8fc, kDefaultMode};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True};
use crate::src::objects::pod_array::{PodArrayBase, TrustedPodArray};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoWrapper};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Smi, Tagged_Union_Smi_TrustedObject, Tagged_d2ec};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex};
use crate::src::wasm::wasm_deopt_data::{WasmDeoptDataProcessor, WasmDeoptEntry};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_JumpTable {
    pub label_: Label,
    pub next_: *mut CodeGenerator_JumpTable,
    pub targets_: base_Vector_02473<*mut Label>,
}

impl CodeGenerator_JumpTable {
    #[inline]
    pub unsafe fn new(next: *mut Self, targets: base_Vector_02473<*mut Label>) -> Self {
        Self { label_: Label::new(), next_: next, targets_: targets }
    }

    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label_ }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn targets(this: *const Self) -> *const base_Vector_02473<*mut Label> { &raw const (*this).targets_ }
}

impl CodeGenerator {
    pub unsafe fn ctor(
        this: *mut Self,
        codegen_zone: *mut Zone,
        frame: *mut Frame,
        linkage: *mut Linkage,
        instructions: *mut InstructionSequence,
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        osr_helper: __Cr_optional_15d95<OsrHelper>,
        start_source_position: i32,
        jump_opt: *mut JumpOptimizationInfo,
        options: *const AssemblerOptions,
        builtin: Builtin,
        max_unoptimized_frame_height: usize,
        max_pushed_argument_count: usize,
        debug_name: *const i8,
    ) {
        *(this as *mut GapResolver_Assembler) = GapResolver_Assembler::new();
        (*this).base.vptr = &raw const CodeGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone_ = codegen_zone;
        (*this).isolate_ = isolate;
        (*this).frame_access_state_ = std::ptr::null_mut::<FrameAccessState>();
        (*this).linkage_ = linkage;
        (*this).instructions_ = instructions;
        UnwindingInfoWriter::ctor(&raw mut (*this).unwinding_info_writer_, codegen_zone);
        (*this).info_ = info;
        (*this).labels_ = Zone::AllocateArray::<Label>(
            codegen_zone,
            InstructionSequence::InstructionBlockCount(instructions) as usize,
        );
        (*this).return_label_ = Label::new();
        (*this).current_block_ = RpoNumber::Invalid();
        (*this).start_source_position_ = SourcePosition::new(start_source_position, SourcePosition::kNotInlined);
        (*this).current_source_position_ = SourcePosition::Unknown();
        MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_79d6d(
            &raw mut (*this).masm_,
            isolate,
            variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_190ad(codegen_zone),
            *options,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            unique_ptr_AssemblerBuffer::new_157(),
        );
        (*this).resolver_ = GapResolver::new(this as *mut GapResolver_Assembler);
        SafepointTableBuilder::ctor(&raw mut (*this).safepoints_, codegen_zone);
        (*this).handlers_ = ZoneVector::<CodeGenerator_HandlerInfo>::new(codegen_zone);
        (*this).next_deoptimization_id_ = 0;
        (*this).deopt_exit_start_offset_ = 0;
        (*this).eager_deopt_count_ = 0;
        (*this).lazy_deopt_count_ = 0;
        (*this).deoptimization_exits_ = ZoneDeque::<*mut DeoptimizationExit>::new_Zone_ptr(codegen_zone);
        (*this).protected_deoptimization_literals_ = ZoneDeque::<Handle<TrustedObject>>::new_Zone_ptr(codegen_zone);
        (*this).deoptimization_literals_ = ZoneDeque::<DeoptimizationLiteral>::new_Zone_ptr(codegen_zone);
        (*this).inlined_function_count_ = 0;
        (*this).translations_ = FrameTranslationBuilder::new(codegen_zone);
        (*this).handler_table_offset_ = 0;
        rt::construct_array(
            &raw mut (*this).jump_deoptimization_entry_labels_ as *mut Label,
            rt::len(&raw const (*this).jump_deoptimization_entry_labels_),
            |e_1| *e_1 = Label::new(),
        );
        (*this).max_unoptimized_frame_height_ = max_unoptimized_frame_height;
        (*this).max_pushed_argument_count_ = max_pushed_argument_count;
        (*this).parameter_count_ = 0;
        (*this).caller_registers_saved_ = false;
        (*this).jump_tables_ = std::ptr::null_mut::<CodeGenerator_JumpTable>();
        (*this).ools_ = std::ptr::null_mut::<OutOfLineCode>();
        (*this).osr_helper_ = osr_helper;
        (*this).osr_pc_offset_ = -1;
        SourcePositionTableBuilder::ctor(
            &raw mut (*this).source_position_table_builder_,
            codegen_zone,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        (*this).trapping_instructions_ = ZoneVector::<TrappingInstructionData>::new(codegen_zone);
        (*this).effect_handlers_ = ZoneVector::<CodeGenerator_EffectHandlerInfo>::new(codegen_zone);
        (*this).result_ = Self::kSuccess;
        (*this).block_starts_ = ZoneVector::<i32>::new(codegen_zone);
        (*this).offsets_info_ = TurbolizerCodeOffsetsInfo::new();
        (*this).instr_starts_ = ZoneVector::<TurbolizerInstructionStartInfo>::new(codegen_zone);
        (*this).move_cycle_ = MoveCycleState::new();
        (*this).code_ = MaybeHandle::<Code>::new();
        SmallVector_Handle_Map_8::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).retained_maps_);
        (*this).debug_name_ = debug_name;
        let mut i: i32 = 0;
        while i < InstructionSequence::InstructionBlockCount(instructions) {
            rt::new_at((*this).labels_.offset(i as isize), Label::new());
            i = i.wrapping_add(1);
        }
        Self::CreateFrameAccessState(this, frame);
        let _cmp = CmpEQImpl_bool_bool(
            OptimizedCompilationInfo::is_osr(info),
            __optional_storage_base_OsrHelper::__Cr_has_value_const_8f61d(
                &raw const (*this).osr_helper_.base.base.base.base.base,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"info->is_osr() == osr_helper_.has_value()");
        AssemblerBase::set_jump_optimization_info(&raw mut (*this).masm_.base.base.base.base.base, jump_opt);
        let code_kind = OptimizedCompilationInfo::code_kind(info);
        if code_kind == code_kind::WASM_FUNCTION
            || code_kind == code_kind::WASM_TO_CAPI_FUNCTION
            || code_kind == code_kind::WASM_TO_JS_FUNCTION
            || code_kind == code_kind::JS_TO_WASM_FUNCTION
        {
            MacroAssemblerBase::set_abort_hard(&raw mut (*this).masm_.base.base.base, true);
        }
        MacroAssemblerBase::set_builtin(&raw mut (*this).masm_.base.base.base, builtin);
    }

    pub unsafe fn RecordTrappingInstruction(this: *mut Self, instr_offset: u32) {
        ZoneVector::<TrappingInstructionData>::internal_push_back_T_ed28d(
            &raw mut (*this).trapping_instructions_,
            &mut TrappingInstructionData { instr_offset },
        );
    }

    /// Create the FrameAccessState object. The Frame is immutable from here on.
    pub unsafe fn CreateFrameAccessState(this: *mut Self, frame: *mut Frame) {
        Self::FinishFrame(this, frame);
        (*this).frame_access_state_ =
            Zone::internal_New_T_102_41a51::<FrameAccessState>(Self::zone(this), FrameAccessState::new(frame));
    }

    /// Returns true if an offset should be applied to the given stack check. There
    /// are two reasons that this could happen:
    /// 1. The optimized frame is smaller than the corresponding deoptimized frames
    ///    and an offset must be applied in order to be able to deopt safely.
    /// 2. The current function pushes a large number of arguments to the stack.
    ///    These are not accounted for by the initial frame setup.
    pub unsafe fn ShouldApplyOffsetToStackCheck(this: *mut Self, instr: *mut Instruction, offset: *mut u32) -> bool {
        let kind = LaneSizeField::base_decode_u32_b9b77::<{ LaneSizeField::base_kMask_efc94 }, { base_kShift_ac8b2 }>(
            Instruction::opcode(instr),
        );
        if kind != stack_check_kind::kJSFunctionEntry && kind != stack_check_kind::kWasm {
            return false;
        }
        *offset = Self::GetStackCheckOffset(this);
        let stack_check_offset = *offset;
        stack_check_offset > kStackLimitSlackForDeoptimizationInBytes as u32
    }

    pub unsafe fn GetStackCheckOffset(this: *mut Self) -> u32 {
        if !FrameAccessState::has_frame(Self::frame_access_state(this)) {
            return 0;
        }
        let incoming_parameter_count =
            CallDescriptor::ParameterSlotCount(Linkage::GetIncomingDescriptor((*this).linkage_));
        let optimized_frame_height = (incoming_parameter_count as i32)
            .wrapping_mul(kSystemPointerSize)
            .wrapping_add(Frame::GetTotalFrameSlotCount(Self::frame(this)).wrapping_mul(kSystemPointerSize));
        let signed_max_unoptimized_frame_height = (*this).max_unoptimized_frame_height_ as i32;
        // The offset is either the delta between the optimized frames and the
        // unoptimized frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes =
            (*this).max_pushed_argument_count_.wrapping_mul(kSystemPointerSize as usize) as u32;
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    pub unsafe fn AssembleDeoptimizerCall(
        this: *mut Self,
        exit: *mut DeoptimizationExit,
    ) -> CodeGenerator_CodeGenResult {
        let deoptimization_id = DeoptimizationExit::deoptimization_id(exit);
        if deoptimization_id > Deoptimizer::kMaxNumberOfEntries {
            return Self::kTooManyDeoptimizationBailouts;
        }
        let deopt_kind = DeoptimizationExit::kind(exit);
        let deoptimization_reason = DeoptimizationExit::reason(exit);
        let jump_deoptimization_entry_label =
            (&raw mut (*this).jump_deoptimization_entry_labels_ as *mut Label).offset(deopt_kind as isize);
        if deopt_kind == deoptimize_kind::kLazy || deopt_kind == deoptimize_kind::kLazyAfterFastCall {
            (*this).lazy_deopt_count_ = (*this).lazy_deopt_count_.wrapping_add(1);
            MacroAssembler::BindExceptionHandler(Self::masm(this), DeoptimizationExit::label(exit));
        } else {
            (*this).eager_deopt_count_ = (*this).eager_deopt_count_.wrapping_add(1);
            Assembler::bind(Self::masm(this) as *mut Assembler, DeoptimizationExit::label(exit));
        }
        let target = Deoptimizer::GetDeoptimizationEntry(deopt_kind);
        MacroAssembler::CallForDeoptimization(
            Self::masm(this),
            target,
            deoptimization_id,
            DeoptimizationExit::label(exit),
            deopt_kind,
            DeoptimizationExit::continue_label(exit),
            jump_deoptimization_entry_label,
        );
        // RecordDeoptReason has to be right after the call so that the deopt is
        // associated with the correct pc.
        if OptimizedCompilationInfo::source_positions(Self::info(this))
            || AlwaysPreserveDeoptReason(deoptimization_reason)
        {
            Assembler::RecordDeoptReason(
                Self::masm(this) as *mut Assembler,
                deoptimization_reason,
                DeoptimizationExit::node_id(exit),
                DeoptimizationExit::pos(exit),
                deoptimization_id,
            );
        }
        DeoptimizationExit::set_emitted(exit);
        Self::kSuccess
    }

    pub unsafe fn MaybeEmitOutOfLineConstantPool(this: *mut Self) {}

    /// Generate native code. After calling AssembleCode, call FinalizeCode to
    /// produce the actual code object. If an error occurs during either phase,
    /// FinalizeCode returns an empty MaybeHandle.
    /// Does not need to run on main thread.
    pub unsafe fn AssembleCode(this: *mut Self) {
        let info = Self::info(this);
        let call_descriptor = Linkage::GetIncomingDescriptor(Self::linkage(this));
        // Compute incoming parameter count for code using JS linkage. This will
        // ultimately set the parameter count on the resulting Code object.
        if CallDescriptor::IsJSFunctionCall(call_descriptor) {
            (*this).parameter_count_ = CallDescriptor::ParameterSlotCount(call_descriptor) as u16;
            if Builtins::IsBuiltinId_Builtin(OptimizedCompilationInfo::builtin(info)) {
                let _cmp = base_CmpEQImpl_T_i32_455_d27ad(
                    (*this).parameter_count_,
                    Builtins::GetStackParameterCount(OptimizedCompilationInfo::builtin(info)),
                );
                rt::check!(_cmp, V8_Fatal, c"parameter_count_ == Builtins::GetStackParameterCount(info->builtin())");
            } else if OptimizedCompilationInfo::has_bytecode_array(info) {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    (*this).parameter_count_,
                    BytecodeArray::parameter_count(
                        OptimizedCompilationInfo::bytecode_array(info).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"parameter_count_ == info->bytecode_array()->parameter_count()");
            }
        }
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done in AssemblePrologue).
        let _frame_scope = rt::scoped(FrameScope::new(Self::masm(this), StackFrame::MANUAL, SourceLocation::new()));
        if OptimizedCompilationInfo::source_positions(info) {
            Self::AssembleSourcePosition(this, Self::start_source_position(this));
        }
        (*this).offsets_info_.code_start_register_check =
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        MacroAssembler::CodeEntry(Self::masm(this));
        // Check that {kJavaScriptCallCodeStartRegister} has been set correctly.
        if FlagValues::debug_code.to_bool() && OptimizedCompilationInfo::called_with_code_start_register(info) {
            AssemblerBase::RecordComment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Prologue: check code start register --".as_ptr(),
                    __size_: 41,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_262c4.p() }),
            );
            Self::AssembleCodeStartRegisterCheck(this);
        }
        // Check that {kJavaScriptCallDispatchHandleRegister} has been set correctly.
        if FlagValues::debug_code.to_bool() && CallDescriptor::IsJSFunctionCall(call_descriptor) {
            AssemblerBase::RecordComment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Prologue: check dispatch handle register --".as_ptr(),
                    __size_: 46,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a8985.p() }),
            );
            Self::AssembleDispatchHandleRegisterCheck(this);
        }
        (*this).offsets_info_.deopt_check = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // We want to bailout only from JS functions, which are the only ones
        // that are optimized.
        if OptimizedCompilationInfo::IsOptimizing(info) {
            AssemblerBase::RecordComment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Prologue: check for deoptimization --".as_ptr(),
                    __size_: 40,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0a3dd.p() }),
            );
            if FlagValues::debug_code.to_bool() {
                Self::AssertNotDeoptimized(this);
            }
        }
        // Define deoptimization literals for all inlined functions.
        let range_1 = OptimizedCompilationInfo::inlined_functions(info);
        for inlined in
            rt::each(vector_InlinedFunctionHolder::begin(range_1).__i_, vector_InlinedFunctionHolder::end(range_1).__i_)
        {
            if !(*inlined).shared_info.equals(OptimizedCompilationInfo::shared_info(info)) {
                let index = Self::DefineDeoptimizationLiteral(
                    this,
                    DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                        (*inlined).shared_info,
                    )),
                );
                OptimizedCompilationInfo_InlinedFunctionHolder::RegisterInlinedFunctionId(inlined, index as usize);
            }
        }
        (*this).inlined_function_count_ =
            __Cr_deque_ed089::<DeoptimizationLiteral>::size(&raw const (*this).deoptimization_literals_.base);
        UnwindingInfoWriter::SetNumberOfInstructionBlocks(
            &raw mut (*this).unwinding_info_writer_,
            InstructionSequence::InstructionBlockCount(Self::instructions(this)),
        );
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            ZoneVector::<i32>::assign(
                &raw mut (*this).block_starts_,
                ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(Self::instructions(
                    this,
                ))),
                &-1,
            );
            ZoneVector::<TurbolizerInstructionStartInfo>::assign(
                &raw mut (*this).instr_starts_,
                ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::instructions(this))),
                &TurbolizerInstructionStartInfo {
                    gap_pc_offset: -1,
                    arch_instr_pc_offset: -1,
                    condition_pc_offset: -1,
                },
            );
        }
        // Assemble instructions in assembly order.
        (*this).offsets_info_.blocks_start = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        let range_2 = InstructionSequence::ao_blocks(Self::instructions(this));
        for at_2 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_2),
            ZoneVector::<*mut InstructionBlock>::end_const(range_2),
        ) {
            let block = *at_2 as *const InstructionBlock;
            // Align loop headers on vendor recommended boundaries.
            if InstructionBlock::ShouldAlignLoopHeader(block) {
                Assembler::LoopHeaderAlign(Self::masm(this) as *mut Assembler);
            } else if InstructionBlock::ShouldAlignSwitchTarget(block) {
                Assembler::SwitchTargetAlign(Self::masm(this) as *mut Assembler);
            } else {
                InstructionBlock::ShouldAlignBranchTarget(block);
            }
            if OptimizedCompilationInfo::trace_turbo_json(info) {
                *ZoneVector::<i32>::op_index(
                    &raw mut (*this).block_starts_,
                    InstructionBlock::rpo_number(block).ToInt() as usize,
                ) = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
            }
            // Bind a label for a block.
            (*this).current_block_ = InstructionBlock::rpo_number(block);
            UnwindingInfoWriter::BeginInstructionBlock(
                &raw mut (*this).unwinding_info_writer_,
                AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                block,
            );
            if FlagValues::code_comments.to_bool() && !InstructionBlock::omitted_by_jump_threading(block) {
                rt::local!(buffer, ostringstream);
                ostringstream::ctor(buffer);
                let _buffer = rt::guard(buffer);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c"-- B".as_ptr()),
                        InstructionBlock::rpo_number(block).ToInt(),
                    ),
                    c" start".as_ptr(),
                );
                if InstructionBlock::IsDeferred(block) {
                    op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (deferred)".as_ptr());
                }
                if !InstructionBlock::needs_frame(block) {
                    op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (no frame)".as_ptr());
                }
                if InstructionBlock::must_construct_frame(block) {
                    op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (construct frame)".as_ptr());
                }
                if InstructionBlock::must_deconstruct_frame(block) {
                    op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (deconstruct frame)".as_ptr());
                }
                if InstructionBlock::IsLoopHeader(block) {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (loop up to ".as_ptr()),
                            InstructionBlock::loop_end(block).ToInt(),
                        ),
                        c")".as_ptr(),
                    );
                }
                if InstructionBlock::loop_header(block).IsValid() {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" (in loop ".as_ptr()),
                            InstructionBlock::loop_header(block).ToInt(),
                        ),
                        c")".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" --".as_ptr());
                {
                    rt::temp!(t_1, string);
                    AssemblerBase::RecordComment(
                        Self::masm(this) as *mut AssemblerBase,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string::__Cr_c_str_const_e0295(
                            {
                                ostringstream::str__const(t_1.p(), buffer);
                                t_1.live()
                            },
                        )),
                        SourceLocation::new(),
                    );
                }
            }
            FrameAccessState::MarkHasFrame(Self::frame_access_state(this), InstructionBlock::needs_frame(block));
            Assembler::bind(Self::masm(this) as *mut Assembler, Self::GetLabel(this, (*this).current_block_));
            if InstructionBlock::must_construct_frame(block) {
                Self::AssembleConstructFrame(this);
                // We need to setup the root register after we assemble the prologue, to
                // avoid clobbering callee saved registers in case of C linkage and
                // using the roots.
                // TODO(mtrofin): investigate how we can avoid doing this repeatedly.
                if CallDescriptor::InitializeRootRegister(call_descriptor) {
                    MacroAssembler::InitializeRootRegister(Self::masm(this));
                }
            }
            (*this).result_ = Self::AssembleBlock(this, block);
            if (*this).result_ != Self::kSuccess {
                return;
            }
            UnwindingInfoWriter::EndInstructionBlock(&raw mut (*this).unwinding_info_writer_, block);
        }
        // Assemble all out-of-line code.
        (*this).offsets_info_.out_of_line_code = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        if !(*this).ools_.is_null() {
            AssemblerBase::RecordComment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"-- Out of line code --".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13e23.p() }),
            );
            let mut ool = (*this).ools_;
            while !ool.is_null() {
                Assembler::bind(Self::masm(this) as *mut Assembler, OutOfLineCode::entry(ool));
                ((**(ool as *const *const OutOfLineCode_vtable)).Generate)(ool);
                if (*OutOfLineCode::exit(ool)).is_bound() {
                    Assembler::jmp_Label_ptr(Self::masm(this) as *mut Assembler, OutOfLineCode::exit(ool), Label::kFar);
                }
                ool = OutOfLineCode::next(ool);
            }
        }
        // This nop operation is needed to ensure that the trampoline is not
        // confused with the pc of the call before deoptimization.
        // The test regress/regress-259 is an example of where we need it.
        Assembler::nop(Self::masm(this) as *mut Assembler);
        // For some targets, we must make sure that constant and veneer pools are
        // emitted before emitting the deoptimization exits.
        Self::PrepareForDeoptimizationExits(this, &raw mut (*this).deoptimization_exits_);
        (*this).deopt_exit_start_offset_ = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // Assemble deoptimization exits.
        (*this).offsets_info_.deoptimization_exits = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        let mut last_updated: i32 = 0;
        // We sort the deoptimization exits here so that the lazy ones will be visited
        // last. We need this as lazy deopts might need additional instructions.
        let cmp = CodeGenerator_AssembleCode_Lambda { _empty: 0 };
        sort_3a20(
            __Cr_deque_ed089::<*mut DeoptimizationExit>::begin::<64>(&raw mut (*this).deoptimization_exits_.base),
            __Cr_deque_ed089::<*mut DeoptimizationExit>::end::<64>(&raw mut (*this).deoptimization_exits_.base),
            cmp,
        );
        let mut begin_3 =
            __Cr_deque_ed089::<*mut DeoptimizationExit>::begin::<64>(&raw mut (*this).deoptimization_exits_.base);
        let end_3 = __Cr_deque_ed089::<*mut DeoptimizationExit>::end::<64>(&raw mut (*this).deoptimization_exits_.base);
        while !__Cr_op_eq_T_T_4611b::<*mut DeoptimizationExit>(begin_3, end_3) {
            'next: {
                let exit = *begin_3.op_deref();
                if DeoptimizationExit::emitted(exit) {
                    break 'next;
                }
                let v_2 = (*this).next_deoptimization_id_;
                (*this).next_deoptimization_id_ = v_2.wrapping_add(1);
                DeoptimizationExit::set_deoptimization_id(exit, v_2);
                (*this).result_ = Self::AssembleDeoptimizerCall(this, exit);
                if (*this).result_ != Self::kSuccess {
                    return;
                }
                // UpdateDeoptimizationInfo expects lazy deopts to be visited in pc_offset
                // order, which is always the case since they are added to
                // deoptimization_exits_ in that order, and the optional sort operation
                // above preserves that order.
                if DeoptimizationExit::kind(exit) == deoptimize_kind::kLazy
                    || DeoptimizationExit::kind(exit) == deoptimize_kind::kLazyAfterFastCall
                {
                    let trampoline_pc = (*DeoptimizationExit::label(exit)).pos();
                    last_updated = SafepointTableBuilder::UpdateDeoptimizationInfo(
                        Self::safepoints(this),
                        DeoptimizationExit::pc_offset(exit),
                        trampoline_pc,
                        last_updated,
                        DeoptimizationExit::deoptimization_id(exit),
                    );
                }
            }
            __deque_iterator_933d::__Cr_op_inc_f0405::<64>(&raw mut begin_3);
        }
        (*this).offsets_info_.pools = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // TODO(jgruber): Move all inlined metadata generation into a new,
        // architecture-independent version of FinishCode. Currently, this includes
        // the safepoint table, handler table, constant pool, and code comments, in
        // that order.
        Self::FinishCode(this);
        (*this).offsets_info_.jump_tables = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // Emit the jump tables.
        if !(*this).jump_tables_.is_null() {
            Assembler::Align(Self::masm(this) as *mut Assembler, kSystemPointerSize);
            let mut table = (*this).jump_tables_;
            while !table.is_null() {
                Assembler::bind(Self::masm(this) as *mut Assembler, CodeGenerator_JumpTable::label(table));
                Self::AssembleJumpTable(this, *CodeGenerator_JumpTable::targets(table));
                table = CodeGenerator_JumpTable::next(table);
            }
        }
        // The PerfJitLogger logs code up until here, excluding the safepoint
        // table. Resolve the unwinding info now so it is aware of the same code
        // size as reported by perf.
        UnwindingInfoWriter::Finish(
            &raw mut (*this).unwinding_info_writer_,
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
        );
        // Final alignment before starting on the metadata section.
        Assembler::Align(Self::masm(this) as *mut Assembler, InstructionStream::kMetadataAlignment);
        SafepointTableBuilder::Emit(
            Self::safepoints(this),
            Self::masm(this) as *mut Assembler,
            Frame::GetTotalFrameSlotCount(Self::frame(this)),
        );
        // Emit the exception handler table.
        if !ZoneVector::<CodeGenerator_HandlerInfo>::empty(&raw const (*this).handlers_) {
            (*this).handler_table_offset_ = HandlerTable::EmitReturnTableStart(Self::masm(this) as *mut Assembler);
            let mut i: usize = 0;
            while i < ZoneVector::<CodeGenerator_HandlerInfo>::size(&raw const (*this).handlers_) {
                let pos: i32 = if !(*ZoneVector::<CodeGenerator_HandlerInfo>::op_index(&raw mut (*this).handlers_, i))
                    .handler
                    .is_null()
                {
                    (*(*ZoneVector::<CodeGenerator_HandlerInfo>::op_index(&raw mut (*this).handlers_, i)).handler).pos()
                } else {
                    HandlerTable::kLazyDeopt
                };
                HandlerTable::EmitReturnEntry(
                    Self::masm(this) as *mut Assembler,
                    (*ZoneVector::<CodeGenerator_HandlerInfo>::op_index(&raw mut (*this).handlers_, i)).pc_offset,
                    pos,
                );
                i = i.wrapping_add(1);
            }
        }
        Assembler::FinalizeJumpOptimizationInfo(Self::masm(this) as *mut Assembler);
        (*this).result_ = Self::kSuccess;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_AssembleCode_Lambda {
    pub _empty: u8,
}

impl CodeGenerator_AssembleCode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const DeoptimizationExit, b: *const DeoptimizationExit) -> bool {
        // The deoptimization exits are sorted so that lazy deopt exits appear after
        // eager deopts.
        let a_kind_val: i32 = if DeoptimizationExit::kind(a) == deoptimize_kind::kEager { 0 } else { 1 };
        let b_kind_val: i32 = if DeoptimizationExit::kind(b) == deoptimize_kind::kEager { 0 } else { 1 };
        if a_kind_val != b_kind_val {
            return a_kind_val < b_kind_val;
        }
        DeoptimizationExit::pc_offset(a) < DeoptimizationExit::pc_offset(b)
    }
}

impl CodeGenerator {
    pub unsafe fn AssembleArchJump(this: *mut Self, target: RpoNumber) {
        if !Self::IsNextInAssemblyOrder(this, target) {
            Self::AssembleArchJumpRegardlessOfAssemblyOrder(this, target);
        }
    }

    pub unsafe fn GetSourcePositionTable(ret: *mut UniqueArray<u8, *mut u8>, this: *mut Self) {
        SourcePositionTableBuilder::ToSourcePositionTableVector(ret, &raw mut (*this).source_position_table_builder_);
    }

    pub unsafe fn GetTrappingInstructionsData(ret: *mut UniqueArray<u8, *mut u8>, this: *mut Self) {
        base_UniqueCopyOf_T_189_d3509::<u8>(
            ret,
            base_Vector_02473::<u8>::cast_TrappingInstructionData(
                base_VectorOf_T_256_de741::<TrappingInstructionData>(&raw mut (*this).trapping_instructions_),
            ),
        );
    }

    pub unsafe fn PrepareCodeOnBackground(this: *mut Self, local_isolate: *mut LocalIsolate) {
        rt::local!(handle_scope, LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(handle_scope, local_isolate);
        let _handle_scope = rt::guard(handle_scope);
        let mut code = Handle::<Code>::new();
        if Self::BuildCodeObject(this, local_isolate).internal_ToHandle_T_const_64_1503d(&raw mut code) {
            (*this).code_ = MaybeHandle::<Code>::new_T_39::<Code>(
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<Code>(LocalIsolate::heap(local_isolate), code),
            );
            {
                rt::temp!(t_1, SmallVector_Handle_Map_8);
                OptimizedCompilationJob::CollectRetainedMaps(
                    t_1.p(),
                    DirectHandle::<Code>::internal_new_T_674_f08ef(code),
                    OptimizedCompilationInfo::DetachCanonicalHandles((*this).info_),
                );
                SmallVector_Handle_Map_8::base_op_assign_T_50da1::<{ base_kInlineSize_ff5f3 }>(
                    &raw mut (*this).retained_maps_,
                    t_1.live(),
                );
            }
        }
    }

    pub unsafe fn BuildCodeObject(this: *mut Self, local_isolate: *mut LocalIsolate) -> MaybeHandle<Code> {
        if (*this).result_ != Self::kSuccess {
            let this_1 = Self::masm(this) as *mut AssemblerBase;
            AssemblerBase::AbortedCodeGeneration(this_1);
            return MaybeHandle::<Code>::new();
        }
        // Allocate the source position table.
        let source_positions = SourcePositionTableBuilder::ToSourcePositionTable_LocalIsolate(
            &raw mut (*this).source_position_table_builder_,
            local_isolate,
        );
        // Allocate and install the code.
        let mut desc = CodeDesc::new();
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
            Self::masm(this) as *mut Assembler,
            local_isolate,
            &raw mut desc,
            Self::safepoints(this) as *mut SafepointTableBuilderBase,
            (*this).handler_table_offset_,
        );
        if !UnwindingInfoWriter::eh_frame_writer(&raw mut (*this).unwinding_info_writer_).is_null() {
            EhFrameWriter::GetEhFrame(
                UnwindingInfoWriter::eh_frame_writer(&raw mut (*this).unwinding_info_writer_),
                &raw mut desc,
            );
        }
        rt::local!(builder, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor_LocalIsolate_ptr(
            builder,
            local_isolate,
            &raw const desc,
            OptimizedCompilationInfo::code_kind(Self::info(this)),
        );
        Factory_CodeBuilder::set_osr_offset(
            Factory_CodeBuilder::set_profiler_data(
                Factory_CodeBuilder::set_stack_slots(
                    Factory_CodeBuilder::set_is_turbofanned(Factory_CodeBuilder::set_source_position_table(
                        Factory_CodeBuilder::set_parameter_count(
                            Factory_CodeBuilder::set_inlined_bytecode_size(
                                Factory_CodeBuilder::set_builtin(
                                    builder,
                                    OptimizedCompilationInfo::builtin(Self::info(this)),
                                ),
                                OptimizedCompilationInfo::inlined_bytecode_size(Self::info(this)),
                            ),
                            (*this).parameter_count_,
                        ),
                        source_positions,
                    )),
                    Frame::GetTotalFrameSlotCount(Self::frame(this)),
                ),
                OptimizedCompilationInfo::profiler_data(Self::info(this)),
            ),
            OptimizedCompilationInfo::osr_offset(Self::info(this)),
        );
        if OptimizedCompilationInfo::function_context_specializing(Self::info(this)) {
            Factory_CodeBuilder::set_is_context_specialized(builder);
        }
        if CodeKindUsesDeoptimizationData(OptimizedCompilationInfo::code_kind(Self::info(this))) {
            Factory_CodeBuilder::set_deoptimization_data(
                builder,
                Self::GenerateDeoptimizationData(this, local_isolate),
            );
        }
        let maybe_code = Factory_CodeBuilder::TryBuild(builder);
        let mut code = Handle::<Code>::new();
        if !maybe_code.internal_ToHandle_T_const_64_1503d(&raw mut code) {
            let this_2 = Self::masm(this) as *mut AssemblerBase;
            AssemblerBase::AbortedCodeGeneration(this_2);
            return MaybeHandle::<Code>::new();
        }
        MaybeHandle::<Code>::new_T_39::<Code>(code)
    }

    pub unsafe fn FinalizeCode(this: *mut Self) -> MaybeHandle<Code> {
        let mut code = Handle::<Code>::new();
        if (*this).code_.internal_ToHandle_T_const_64_1503d(&raw mut code) {
            code = internal_handle_T_Isolate_ptr_72_3c72b::<Code>(
                code.internal_op_deref_const_a21ff(),
                Self::isolate(this),
            );
        } else if !Self::BuildCodeObject(this, Isolate::main_thread_local_isolate(Self::isolate(this)))
            .internal_ToHandle_T_const_64_1503d(&raw mut code)
        {
            return MaybeHandle::<Code>::new();
        }
        if Code::has_source_position_table(code.internal_op_arrow_const_e867b().op_arrow()) {
            let logger = Isolate::v8_file_logger(Self::isolate(this));
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::CodeLinePosInfoRecordEvent(
                    logger,
                    Code::instruction_start(code.internal_op_arrow_const_e867b().op_arrow()),
                    Code::source_position_table(code.internal_op_arrow_const_e867b().op_arrow()),
                    JitCodeEvent::JIT_CODE,
                );
            }
        }
        MaybeHandle::<Code>::new_T_39::<Code>(code)
    }

    /// Checks if {block} will appear directly after {current_block_} when
    /// assembling code, in which case, a fall-through can be used.
    pub unsafe fn IsNextInAssemblyOrder(this: *const Self, block: RpoNumber) -> bool {
        InstructionBlock::ao_number(InstructionSequence::InstructionBlockAt(
            Self::instructions(this),
            (*this).current_block_,
        ))
        .IsNext(InstructionBlock::ao_number(InstructionSequence::InstructionBlockAt(Self::instructions(this), block)))
    }

    /// Record a safepoint with the given pointer map. When pc_offset is 0, then
    /// the current pc is used to define the safepoint. Otherwise the provided
    /// pc_offset is used.
    pub unsafe fn RecordSafepoint(this: *mut Self, references: *mut ReferenceMap, pc_offset: i32) {
        rt::local!(safepoint, SafepointTableBuilder_Safepoint);
        SafepointTableBuilder::DefineSafepoint(
            safepoint,
            Self::safepoints(this),
            Self::masm(this) as *mut Assembler,
            pc_offset,
        );
        let _safepoint = rt::guard(safepoint);
        SafepointTableBuilder_Safepoint::DefineTaggedStackSlots(safepoint, Frame::tagged_slots(Self::frame(this)));
        let frame_header_offset = Frame::GetFixedSlotCount(Self::frame(this));
        let range_1 = ReferenceMap::reference_operands(references);
        for operand in rt::each(
            ZoneVector::<InstructionOperand>::begin_const(range_1),
            ZoneVector::<InstructionOperand>::end_const(range_1),
        ) {
            if InstructionOperand::IsStackSlot(operand) {
                let index = LocationOperand::cast_InstructionOperand_ref(operand).index();
                // We might index values in the fixed part of the frame (i.e. the
                // closure pointer or the context pointer); these are not spill slots
                // and therefore don't work with the SafepointTable currently, but
                // we also don't need to worry about them, since the GC has special
                // knowledge about those fields anyway.
                if index < frame_header_offset {
                    continue;
                }
                SafepointTableBuilder_Safepoint::DefineTaggedStackSlot(safepoint, index);
            }
        }
    }

    /// In special cases (such as stack checks before initializing the frame),
    /// tagged slots are not yet initialized and hence not safe to visit, so any
    /// safepoints should not include them.
    pub unsafe fn RecordSafepointWithoutTaggedSlots(this: *mut Self) {
        {
            rt::temp!(t_1, SafepointTableBuilder_Safepoint);
            SafepointTableBuilder::DefineSafepoint(
                t_1.p(),
                Self::safepoints(this),
                Self::masm(this) as *mut Assembler,
                0,
            );
            t_1.live();
        }
    }

    /// Check if a heap object can be materialized by loading from a heap root,
    /// which is cheaper on some platforms than materializing the actual heap
    /// object constant.
    pub unsafe fn IsMaterializableFromRoot(
        this: *mut Self,
        object: Handle<HeapObject>,
        index_return: *mut RootIndex,
    ) -> bool {
        if !Self::isolate(this).is_null() {
            return RootsTable::IsRootHandle_HeapObject(
                Isolate::roots_table(Self::isolate(this)),
                object,
                index_return,
            ) && RootsTable::IsImmortalImmovable(*index_return);
        }
        false
    }

    /// Assemble instructions for the specified block.
    pub unsafe fn AssembleBlock(this: *mut Self, block: *const InstructionBlock) -> CodeGenerator_CodeGenResult {
        if InstructionBlock::IsHandler(block) {
            MacroAssembler::ExceptionHandler(Self::masm(this));
        }
        let mut i = InstructionBlock::code_start(block);
        while i < InstructionBlock::code_end(block) {
            let result = Self::AssembleInstruction(this, i, block);
            if result != Self::kSuccess {
                return result;
            }
            i = i.wrapping_add(1);
        }
        Self::kSuccess
    }

    pub unsafe fn IsValidPush(source: InstructionOperand, push_type: Flags<u32, u32>) -> bool {
        if source.IsImmediate() && base_op_and_T_T_26ac5(push_type, Self::kImmediatePush).to_u32() != 0 {
            return true;
        }
        if InstructionOperand::IsRegister(&raw const source)
            && base_op_and_T_T_26ac5(push_type, Self::kRegisterPush).to_u32() != 0
        {
            return true;
        }
        if InstructionOperand::IsStackSlot(&raw const source)
            && base_op_and_T_T_26ac5(push_type, Self::kStackSlotPush).to_u32() != 0
        {
            return true;
        }
        false
    }

    /// Generate a list of moves from an instruction that are candidates to be
    /// turned into push instructions on platforms that support them. In general,
    /// the list of push candidates are moves to a set of contiguous destination
    /// InstructionOperand locations on the stack that don't clobber values that
    /// are needed to resolve the gap or use values generated by the gap,
    /// i.e. moves that can be hoisted together before the actual gap and assembled
    /// together.
    pub unsafe fn GetPushCompatibleMoves(
        instr: *mut Instruction,
        push_type: Flags<u32, u32>,
        pushes: *mut ZoneVector<*mut MoveOperands>,
    ) {
        ZoneVector::<*mut MoveOperands>::internal_clear_b4641(pushes);
        let mut i = Instruction::FIRST_GAP_POSITION as i32;
        while i <= Instruction::LAST_GAP_POSITION as i32 {
            let inner_pos = i as Instruction_GapPosition;
            let parallel_move = Instruction::GetParallelMove(instr, inner_pos);
            if !parallel_move.is_null() {
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(parallel_move as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(parallel_move as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    let source = *MoveOperands::source(move_);
                    let destination = *MoveOperands::destination(move_);
                    // If there are any moves from slots that will be overridden by pushes,
                    // then the full gap resolver must be used since optimization with
                    // pushes don't participate in the parallel move and might clobber
                    // values needed for the gap resolve.
                    if InstructionOperand::IsAnyStackSlot(&raw const source)
                        && LocationOperand::cast_InstructionOperand_ref(&raw const source).index()
                            >= CodeGenerator_GetPushCompatibleMoves_first_push_compatible_index
                    {
                        ZoneVector::<*mut MoveOperands>::internal_clear_b4641(pushes);
                        return;
                    }
                    // TODO(danno): Right now, only consider moves from the FIRST gap for
                    // pushes. Theoretically, we could extract pushes for both gaps (there
                    // are cases where this happens), but the logic for that would also have
                    // to check to make sure that non-memory inputs to the pushes from the
                    // LAST gap don't get clobbered in the FIRST gap.
                    if i == Instruction::FIRST_GAP_POSITION as i32 {
                        if InstructionOperand::IsStackSlot(&raw const destination)
                            && LocationOperand::cast_InstructionOperand_ref(&raw const destination).index()
                                >= CodeGenerator_GetPushCompatibleMoves_first_push_compatible_index
                        {
                            let index = LocationOperand::cast_InstructionOperand_ref(&raw const destination).index();
                            if Self::IsValidPush(source, push_type) {
                                if index >= ZoneVector::<*mut MoveOperands>::size(pushes) as i32 {
                                    ZoneVector::<*mut MoveOperands>::internal_resize_usize_c82b9(
                                        pushes,
                                        index.wrapping_add(1) as usize,
                                    );
                                }
                                *ZoneVector::<*mut MoveOperands>::op_index(pushes, index as usize) = move_;
                            }
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // For now, only support a set of continuous pushes at the end of the list.
        let push_count_upper_bound = ZoneVector::<*mut MoveOperands>::size(pushes);
        let mut push_begin = push_count_upper_bound;
        let range_2 = base_Reversed_T_104_4e1c9::<*mut MoveOperands>(pushes);
        let mut begin_2 = range_2.base_begin_const_9c209();
        let end_2 = range_2.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut MoveOperands>(begin_2, end_2) {
            let move_ = *begin_2.__Cr_op_deref_const_71233();
            if move_.is_null() {
                break;
            }
            push_begin = push_begin.wrapping_sub(1);
            reverse_iterator::<*mut *mut MoveOperands>::__Cr_op_inc_a5871(&raw mut begin_2);
        }
        let push_count = ZoneVector::<*mut MoveOperands>::size(pushes).wrapping_sub(push_begin);
        __Cr_copy_T_T_T_128_8e2cf::<*mut MoveOperands>(
            ZoneVector::<*mut MoveOperands>::begin(pushes).add(push_begin),
            ZoneVector::<*mut MoveOperands>::begin(pushes).add(push_begin).add(push_count),
            ZoneVector::<*mut MoveOperands>::begin(pushes),
        );
        ZoneVector::<*mut MoveOperands>::internal_resize_usize_c82b9(pushes, push_count);
    }
}

pub const CodeGenerator_GetPushCompatibleMoves_first_push_compatible_index: i32 = kReturnAddressStackSlotCount;

impl CodeGenerator_MoveType {
    // Detect what type of move or swap needs to be performed. Note that these
    // functions do not take into account the representation (Tagged, FP,
    // ...etc).

    pub unsafe fn InferMove(
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) -> CodeGenerator_MoveType_Type {
        if (*source).IsConstant() {
            if InstructionOperand::IsAnyRegister(destination) {
                return Self::kConstantToRegister;
            } else {
                return Self::kConstantToStack;
            }
        }
        if InstructionOperand::IsAnyRegister(source) {
            if InstructionOperand::IsAnyRegister(destination) {
                Self::kRegisterToRegister
            } else {
                Self::kRegisterToStack
            }
        } else if InstructionOperand::IsAnyRegister(destination) {
            Self::kStackToRegister
        } else {
            Self::kStackToStack
        }
    }

    pub unsafe fn InferSwap(
        source: *mut InstructionOperand,
        destination: *mut InstructionOperand,
    ) -> CodeGenerator_MoveType_Type {
        if InstructionOperand::IsAnyRegister(source) {
            if InstructionOperand::IsAnyRegister(destination) {
                Self::kRegisterToRegister
            } else {
                Self::kRegisterToStack
            }
        } else {
            Self::kStackToStack
        }
    }
}

impl CodeGenerator {
    /// Compute branch info from given instruction. Returns a valid rpo number
    /// if the branch is redundant, the returned rpo number point to the target
    /// basic block.
    pub unsafe fn ComputeBranchInfo(
        this: *mut Self,
        branch: *mut BranchInfo,
        mut condition: FlagsCondition,
        instr: *mut Instruction,
    ) -> RpoNumber {
        // Assemble a branch after this instruction.
        let mut i = InstructionOperandConverter::new(this, instr);
        let mut true_rpo = InstructionOperandConverter::InputRpo(
            &raw mut i,
            Instruction::InputCount(instr).wrapping_sub(kBranchEndOffsetOfTrueBlock),
        );
        let mut false_rpo = InstructionOperandConverter::InputRpo(
            &raw mut i,
            Instruction::InputCount(instr).wrapping_sub(kBranchEndOffsetOfFalseBlock),
        );
        if true_rpo.op_eq(false_rpo) {
            return true_rpo;
        }
        if Self::IsNextInAssemblyOrder(this, true_rpo)
            || InstructionBlock::IsLoopHeaderInAssemblyOrder(InstructionSequence::InstructionBlockAt(
                Self::instructions(this),
                false_rpo,
            ))
        {
            // true block is next, can fall through if condition negated.
            // false block is loop header, can save one jump if condition negated.
            __Cr_swap_T_T_41_4e003::<RpoNumber>(&raw mut true_rpo, &raw mut false_rpo);
            condition = NegateFlagsCondition(condition);
        }
        (*branch).condition = condition;
        (*branch).true_label = Self::GetLabel(this, true_rpo);
        (*branch).false_label = Self::GetLabel(this, false_rpo);
        (*branch).hinted = BitField_bool_25_1::base_decode_u32_37bc9::<{ BitField_bool_25_1::base_kMask_c768b }>(
            Instruction::opcode(instr),
        );
        (*branch).fallthru = Self::IsNextInAssemblyOrder(this, false_rpo);
        RpoNumber::Invalid()
    }

    /// Assemble code for the specified instruction.
    pub unsafe fn AssembleInstruction(
        this: *mut Self,
        instruction_index: i32,
        block: *const InstructionBlock,
    ) -> CodeGenerator_CodeGenResult {
        let instr = InstructionSequence::InstructionAt(Self::instructions(this), instruction_index);
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::op_index(
                &raw mut (*this).instr_starts_,
                instruction_index as usize,
            ))
            .gap_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        let mut first_unused_stack_slot: i32 = 0;
        let mode = FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
            Instruction::opcode(instr),
        );
        if mode != kFlags_trap {
            Self::AssembleSourcePosition_Instruction_ptr(this, instr);
        }
        let adjust_stack = Self::GetSlotAboveSPBeforeTailCall(this, instr, &raw mut first_unused_stack_slot);
        if adjust_stack {
            Self::AssembleTailCallBeforeGap(this, instr, first_unused_stack_slot);
        }
        if Instruction::opcode(instr) == kArchNop
            && ZoneVector::<RpoNumber>::empty(InstructionBlock::successors_const(block))
            && InstructionBlock::code_end(block).wrapping_sub(InstructionBlock::code_start(block)) == 1
        {
            // When the frame-less dummy end block in Turbofan contains a Phi node,
            // don't attempt to access spill slots.
            // TODO(dmercadier): When the switch to Turboshaft is complete, this
            // will no longer be required.
        } else {
            Self::AssembleGaps(this, instr);
        }
        if adjust_stack {
            Self::AssembleTailCallAfterGap(this, instr, first_unused_stack_slot);
        }
        if Instruction::IsJump(instr) && InstructionBlock::must_deconstruct_frame(block) {
            Self::AssembleDeconstructFrame(this);
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::op_index(
                &raw mut (*this).instr_starts_,
                instruction_index as usize,
            ))
            .arch_instr_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        // Assemble architecture-specific code for the instruction.
        let result = Self::AssembleArchInstruction(this, instr);
        if result != Self::kSuccess {
            return result;
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::op_index(
                &raw mut (*this).instr_starts_,
                instruction_index as usize,
            ))
            .condition_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        let mut condition = FlagsConditionField::base_decode_u32_b9b77::<
            { FlagsConditionField::base_kMask_365af },
            { base_kShift_28f21 },
        >(Instruction::opcode(instr));
        match mode {
            kFlags_branch | kFlags_conditional_branch => {
                if mode == kFlags_conditional_branch {
                    let i = InstructionOperandConverter::new(this, instr);
                    condition = i
                        .ToConstant(Instruction::InputAt(
                            instr,
                            Instruction::InputCount(instr).wrapping_sub(kConditionalBranchEndOffsetOfCondition),
                        ))
                        .ToInt64() as FlagsCondition;
                }
                let mut branch = rt::room!(BranchInfo);
                let target = Self::ComputeBranchInfo(this, &raw mut branch, condition, instr);
                if target.IsValid() {
                    // redundant branch.
                    if !Self::IsNextInAssemblyOrder(this, target) {
                        Self::AssembleArchJump(this, target);
                    }
                    return Self::kSuccess;
                }
                if mode == kFlags_branch {
                    // Assemble architecture-specific branch.
                    Self::AssembleArchBranch(this, instr, &raw mut branch);
                } else {
                    Self::AssembleArchConditionalBranch(this, instr, &raw mut branch);
                }
            }
            kFlags_deoptimize => {
                // Assemble a conditional eager deoptimization after this instruction.
                let frame_state_offset = BitField_i32_25_7::base_decode_u32_94e85::<
                    { BitField_i32_25_7::base_kMask_6683e },
                    { base_kShift_65137 },
                >(Instruction::opcode(instr)) as usize;
                let immediate_args_count = BitField_i32_23_2::base_decode_u32_94e85::<
                    { BitField_i32_23_2::base_kMask_a34b8 },
                    { base_kShift_ac8b2 },
                >(Instruction::opcode(instr)) as usize;
                let exit = Self::AddDeoptimizationExit(this, instr, frame_state_offset, immediate_args_count);
                let mut branch = rt::room!(BranchInfo);
                branch.condition = condition;
                branch.true_label = DeoptimizationExit::label(exit);
                branch.false_label = DeoptimizationExit::continue_label(exit);
                branch.hinted = true;
                branch.fallthru = true;
                Self::AssembleArchDeoptBranch(this, instr, &raw mut branch);
                Assembler::bind(Self::masm(this) as *mut Assembler, DeoptimizationExit::continue_label(exit));
            }
            kFlags_set => {
                // Assemble a boolean materialization after this instruction.
                Self::AssembleArchBoolean(this, instr, condition);
            }
            kFlags_select => {
                Self::AssembleArchSelect(this, instr, condition);
            }
            kFlags_trap => {
                Self::AssembleArchTrap(this, instr, condition);
            }
            kFlags_conditional_trap => {
                let i = InstructionOperandConverter::new(this, instr);
                condition = i
                    .ToConstant(Instruction::InputAt(
                        instr,
                        Instruction::InputCount(instr).wrapping_sub(kConditionalTrapEndOffsetOfCondition),
                    ))
                    .ToInt64() as FlagsCondition;
                Self::AssembleArchConditionalTrap(this, instr, condition);
            }
            kFlags_none => {}
            _ => {}
        }
        Self::kSuccess
    }

    pub unsafe fn AssembleSourcePosition_Instruction_ptr(this: *mut Self, instr: *mut Instruction) {
        let mut source_position = SourcePosition::Unknown();
        if Instruction::IsNop(instr) && Instruction::AreMovesRedundant(instr) {
            return;
        }
        if !InstructionSequence::GetSourcePosition(Self::instructions(this), instr, &raw mut source_position) {
            return;
        }
        Self::AssembleSourcePosition(this, source_position);
    }

    pub unsafe fn AssembleSourcePosition(this: *mut Self, source_position: SourcePosition) {
        if op_eq(source_position, (*this).current_source_position_) {
            return;
        }
        (*this).current_source_position_ = source_position;
        if !source_position.IsKnown() {
            return;
        }
        SourcePositionTableBuilder::AddPosition(
            &raw mut (*this).source_position_table_builder_,
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase) as usize,
            source_position,
            false,
            true,
        );
        if FlagValues::code_comments.to_bool() {
            let info = Self::info(this);
            if !OptimizedCompilationInfo::IsOptimizing(info) {
                if !OptimizedCompilationInfo::IsWasm(info) {
                    return;
                }
            }
            rt::local!(buffer, ostringstream);
            ostringstream::ctor(buffer);
            let _buffer = rt::guard(buffer);
            op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c"-- ".as_ptr());
            // Turbolizer only needs the source position, as it can reconstruct
            // the inlining stack from other information.
            if OptimizedCompilationInfo::trace_turbo_json(info)
                || MacroAssemblerBase::isolate(Self::masm(this) as *const MacroAssemblerBase).is_null()
                || Isolate::concurrent_recompilation_enabled(MacroAssemblerBase::isolate(
                    Self::masm(this) as *const MacroAssemblerBase
                ))
            {
                op_shl(buffer as *mut ostream, &raw const source_position);
            } else {
                {
                    rt::temp!(t_1, vector_SourcePositionInfo);
                    SourcePosition::InliningStack_OptimizedCompilationInfo_ptr(
                        t_1.p(),
                        &raw const source_position,
                        MacroAssemblerBase::isolate(Self::masm(this) as *const MacroAssemblerBase),
                        info,
                    );
                    op_shl_vector_SourcePositionInfo_ref(buffer as *mut ostream, t_1.live());
                }
            }
            op_shl_char_traits_i8_i8_ptr(buffer as *mut ostream, c" --".as_ptr());
            {
                rt::temp!(t_2, string);
                AssemblerBase::RecordComment(
                    Self::masm(this) as *mut AssemblerBase,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string::__Cr_c_str_const_e0295({
                        ostringstream::str__const(t_2.p(), buffer);
                        t_2.live()
                    })),
                    SourceLocation::new(),
                );
            }
        }
    }

    /// Returns true if a instruction is a tail call that needs to adjust the stack
    /// pointer before execution. The stack slot index to the empty slot above the
    /// adjusted stack pointer is returned in |slot|.
    pub unsafe fn GetSlotAboveSPBeforeTailCall(this: *mut Self, instr: *mut Instruction, slot: *mut i32) -> bool {
        if Instruction::IsTailCall(instr) {
            let mut g = InstructionOperandConverter::new(this, instr);
            *slot = InstructionOperandConverter::InputInt32(&raw mut g, Instruction::InputCount(instr).wrapping_sub(1));
            return true;
        }
        false
    }

    /// Determines how to call helper stubs depending on the code kind.
    pub unsafe fn DetermineStubCallMode(this: *const Self) -> StubCallMode {
        let code_kind = OptimizedCompilationInfo::code_kind(Self::info(this));
        if code_kind == code_kind::WASM_FUNCTION {
            return stub_call_mode::kCallWasmRuntimeStub;
        }
        if code_kind == code_kind::WASM_TO_CAPI_FUNCTION || code_kind == code_kind::WASM_TO_JS_FUNCTION {
            return stub_call_mode::kCallBuiltinPointer;
        }
        stub_call_mode::kCallCodeObject
    }

    pub unsafe fn AssembleGaps(this: *mut Self, instr: *mut Instruction) {
        let mut i = Instruction::FIRST_GAP_POSITION as i32;
        while i <= Instruction::LAST_GAP_POSITION as i32 {
            let inner_pos = i as Instruction_GapPosition;
            let move_ = Instruction::GetParallelMove(instr, inner_pos);
            if !move_.is_null() {
                GapResolver::Resolve(Self::resolver(this), move_);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn CreateInliningPositions(
    info: *mut OptimizedCompilationInfo,
    local_isolate: *mut LocalIsolate,
) -> DirectHandle<TrustedPodArray<InliningPosition>> {
    let inlined_functions = OptimizedCompilationInfo::inlined_functions(info) as *const vector_InlinedFunctionHolder;
    let inlined_functions_len = vector_InlinedFunctionHolder::size(inlined_functions) as u32;
    let inl_positions = TrustedPodArray::<InliningPosition>::New_LocalIsolate_ptr(local_isolate, inlined_functions_len);
    for i in 0..inlined_functions_len {
        PodArrayBase::<InliningPosition, TrustedByteArray>::internal_set_u32_T_4b9f5(
            inl_positions.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
            i,
            &raw const (*vector_InlinedFunctionHolder::op_index_const(inlined_functions, i as usize)).position,
        );
    }
    inl_positions
}

impl CodeGenerator {
    pub unsafe fn GenerateDeoptimizationData(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
    ) -> Handle<DeoptimizationData> {
        let info = Self::info(this);
        let deopt_count =
            __Cr_deque_ed089::<*mut DeoptimizationExit>::size(&raw const (*this).deoptimization_exits_.base) as i32;
        if deopt_count == 0 && !OptimizedCompilationInfo::is_osr(info) {
            return DeoptimizationData::Empty_LocalIsolate_ptr(local_isolate);
        }
        let data = DeoptimizationData::New_LocalIsolate_ptr(local_isolate, deopt_count);
        let translation_array = FrameTranslationBuilder::ToFrameTranslation(
            &raw mut (*this).translations_,
            LocalIsolate::factory(local_isolate),
        );
        DeoptimizationData::SetFrameTranslation(
            data.internal_op_arrow_const_e867b().op_arrow(),
            translation_array.internal_op_deref_const_6bcd5(),
        );
        DeoptimizationData::SetInlinedFunctionCount(
            data.internal_op_arrow_const_e867b().op_arrow(),
            Smi::FromInt((*this).inlined_function_count_ as i32),
        );
        DeoptimizationData::SetOptimizationId(
            data.internal_op_arrow_const_e867b().op_arrow(),
            Smi::FromInt(OptimizedCompilationInfo::optimization_id(info)),
        );
        DeoptimizationData::SetDeoptExitStart(
            data.internal_op_arrow_const_e867b().op_arrow(),
            Smi::FromInt((*this).deopt_exit_start_offset_),
        );
        DeoptimizationData::SetEagerDeoptCount(
            data.internal_op_arrow_const_e867b().op_arrow(),
            Smi::FromInt((*this).eager_deopt_count_),
        );
        DeoptimizationData::SetLazyDeoptCount(
            data.internal_op_arrow_const_e867b().op_arrow(),
            Smi::FromInt((*this).lazy_deopt_count_),
        );
        if OptimizedCompilationInfo::has_shared_info(info) {
            let sfi_wrapper = FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoWrapper_DirectHandle_SharedFunctionInfo_070a9(LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(OptimizedCompilationInfo::shared_info(info)));
            DeoptimizationData::SetWrappedSharedFunctionInfo(
                data.internal_op_arrow_const_e867b().op_arrow(),
                Tagged_d2ec::internal_new_T_674_97d97::<SharedFunctionInfoWrapper>(
                    sfi_wrapper.internal_op_deref_const_6bcd5(),
                ),
            );
        } else {
            DeoptimizationData::SetWrappedSharedFunctionInfo(
                data.internal_op_arrow_const_e867b().op_arrow(),
                Tagged_d2ec::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
            );
        }
        let protected_deopt_literals_len =
            __Cr_deque_ed089::<Handle<TrustedObject>>::size(&raw const (*this).protected_deoptimization_literals_.base)
                as u32;
        let protected_literals = DirectHandle::<ProtectedFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewProtectedFixedArray_u32_6cf9f(
                LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
                protected_deopt_literals_len,
            ),
        );
        for i in 0..protected_deopt_literals_len {
            let object = *__Cr_deque_ed089::<Handle<TrustedObject>>::op_index::<64>(
                &raw mut (*this).protected_deoptimization_literals_.base,
                i as usize,
            );
            rt::check!(!object.base.is_null(), V8_Fatal, c"!object.is_null()");
            TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
                protected_literals.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_a8fc,
                i,
                Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<TrustedObject>(
                    object.internal_op_deref_const_a21ff(),
                ),
                kDefaultMode,
            );
        }
        DeoptimizationData::SetProtectedLiteralArray(
            data.internal_op_arrow_const_e867b().op_arrow(),
            protected_literals.internal_op_deref_const_6bcd5(),
        );
        let deopt_literals_len =
            __Cr_deque_ed089::<DeoptimizationLiteral>::size(&raw const (*this).deoptimization_literals_.base) as u32;
        let literals = FactoryBase::<LocalFactory>::internal_NewDeoptimizationLiteralArray_u32_363a0(
            LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
            deopt_literals_len,
        );
        for i in 0..deopt_literals_len {
            let object = DeoptimizationLiteral::Reify_LocalIsolate(
                __Cr_deque_ed089::<DeoptimizationLiteral>::op_index::<32>(
                    &raw mut (*this).deoptimization_literals_.base,
                    i as usize,
                ),
                local_isolate,
            );
            rt::check!(!object.is_null(), V8_Fatal, c"!object.is_null()");
            DeoptimizationLiteralArray::set(
                literals.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i as i32,
                object.internal_op_deref_const_1a7e3(),
            );
        }
        DeoptimizationData::SetLiteralArray(
            data.internal_op_arrow_const_e867b().op_arrow(),
            literals.internal_op_deref_const_6bcd5(),
        );
        let inl_pos = CreateInliningPositions(info, local_isolate);
        DeoptimizationData::SetInliningPositions(
            data.internal_op_arrow_const_e867b().op_arrow(),
            inl_pos.internal_op_deref_const_6bcd5(),
        );
        if OptimizedCompilationInfo::is_osr(info) {
            DeoptimizationData::SetOsrBytecodeOffset(
                data.internal_op_arrow_const_e867b().op_arrow(),
                Smi::FromInt(OptimizedCompilationInfo::osr_offset((*this).info_).ToInt()),
            );
            DeoptimizationData::SetOsrPcOffset(
                data.internal_op_arrow_const_e867b().op_arrow(),
                Smi::FromInt((*this).osr_pc_offset_),
            );
        } else {
            let osr_offset = BytecodeOffset::None_();
            DeoptimizationData::SetOsrBytecodeOffset(
                data.internal_op_arrow_const_e867b().op_arrow(),
                Smi::FromInt(osr_offset.ToInt()),
            );
            DeoptimizationData::SetOsrPcOffset(data.internal_op_arrow_const_e867b().op_arrow(), Smi::FromInt(-1));
        }
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *__Cr_deque_ed089::<*mut DeoptimizationExit>::op_index::<64>(
                &raw mut (*this).deoptimization_exits_.base,
                i as usize,
            );
            rt::check!(!deoptimization_exit.is_null(), V8_Fatal, c"(deoptimization_exit) != nullptr");
            DeoptimizationData::SetBytecodeOffset(
                data.internal_op_arrow_const_e867b().op_arrow(),
                i,
                DeoptimizationExit::bailout_id(deoptimization_exit),
            );
            DeoptimizationData::SetTranslationIndex(
                data.internal_op_arrow_const_e867b().op_arrow(),
                i,
                Smi::FromInt(DeoptimizationExit::translation_id(deoptimization_exit)),
            );
            DeoptimizationData::SetPc(
                data.internal_op_arrow_const_e867b().op_arrow(),
                i,
                Smi::FromInt(DeoptimizationExit::pc_offset(deoptimization_exit)),
            );
        }
        data
    }

    pub unsafe fn GenerateWasmDeoptimizationData(ret: *mut UniqueArray<u8, *mut u8>, this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_870b5((*this).result_, Self::kSuccess);
        rt::check!(_cmp, V8_Fatal, c"result_ == kSuccess");
        let deopt_count =
            __Cr_deque_ed089::<*mut DeoptimizationExit>::size(&raw const (*this).deoptimization_exits_.base) as i32;
        if deopt_count == 0 {
            *ret = UniqueArray::<u8, *mut u8>::base_new_491a7();
            return;
        }
        // Lazy deopts are not supported in wasm.
        // Wasm doesn't use the JS inlining handling via deopt info.
        let mut deopt_entries = rt::room!(UniqueArray<WasmDeoptEntry, *mut WasmDeoptEntry>);
        UniqueArray::<WasmDeoptEntry, *mut WasmDeoptEntry>::base_New_usize_e6ee6(
            &raw mut deopt_entries,
            deopt_count as usize,
        );
        let _deopt_entries = rt::guard(&raw mut deopt_entries);
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *__Cr_deque_ed089::<*mut DeoptimizationExit>::op_index::<64>(
                &raw mut (*this).deoptimization_exits_.base,
                i as usize,
            ) as *const DeoptimizationExit;
            rt::check!(!deoptimization_exit.is_null(), V8_Fatal, c"(deoptimization_exit) != nullptr");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, DeoptimizationExit::deoptimization_id(deoptimization_exit));
            rt::check!(_cmp, V8_Fatal, c"i == deoptimization_exit->deoptimization_id()");
            *UniqueArray::<WasmDeoptEntry, *mut WasmDeoptEntry>::base_op_index_usize_const_9276d(
                &raw const deopt_entries,
                i as usize,
            ) = WasmDeoptEntry {
                bytecode_offset: DeoptimizationExit::bailout_id(deoptimization_exit),
                translation_index: DeoptimizationExit::translation_id(deoptimization_exit),
            };
        }
        let frame_translations = FrameTranslationBuilder::ToFrameTranslationWasm(&raw mut (*this).translations_);
        WasmDeoptDataProcessor::Serialize(
            ret,
            (*this).deopt_exit_start_offset_,
            (*this).eager_deopt_count_,
            frame_translations,
            VectorOf_UniqueArray_WasmDeoptEntry_ref(&raw mut deopt_entries),
            &raw const (*this).deoptimization_literals_,
        );
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn GenerateWasmEffectHandlers(ret: *mut UniqueArray<u8, *mut u8>, this: *mut Self) {
        let mut size: usize = 0;
        for i in 0..ZoneVector::<CodeGenerator_EffectHandlerInfo>::size(&raw const (*this).effect_handlers_) {
            size = size.wrapping_add(LEBHelper::sizeof_u32v(
                (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                    .pc_offset as usize,
            ));
            size = size.wrapping_add(LEBHelper::sizeof_u32v(
                (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                    .tag_and_kind
                    .raw_value() as usize,
            ));
            if !(*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                .tag_and_kind
                .is_switch()
            {
                size = size.wrapping_add(LEBHelper::sizeof_u32v(
                    (*(*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                        .handler)
                        .pos() as usize,
                ));
                size = size.wrapping_add(LEBHelper::sizeof_u32v(
                    (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                        .sig
                        .base
                        .index as usize,
                ));
            }
        }
        UniqueArray::<u8, *mut u8>::base_New_usize_ecb4d(ret, size);
        let _bytes = rt::guard(ret);
        let mut ptr = UniqueArray::<u8, *mut u8>::data(ret);
        let mut i: usize = 0;
        while i < ZoneVector::<CodeGenerator_EffectHandlerInfo>::size(&raw const (*this).effect_handlers_) {
            LEBHelper::write_u32v(
                &raw mut ptr,
                (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                    .pc_offset as u32,
            );
            LEBHelper::write_u32v(
                &raw mut ptr,
                (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                    .tag_and_kind
                    .raw_value(),
            );
            if !(*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                .tag_and_kind
                .is_switch()
            {
                LEBHelper::write_u32v(
                    &raw mut ptr,
                    (*(*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                        .handler)
                        .pos() as u32,
                );
                LEBHelper::write_u32v(
                    &raw mut ptr,
                    (*ZoneVector::<CodeGenerator_EffectHandlerInfo>::op_index(&raw mut (*this).effect_handlers_, i))
                        .sig
                        .base
                        .index,
                );
            }
            i = i.wrapping_add(1);
        }
        core::mem::forget(_bytes);
    }

    /// Adds a jump table that is emitted after the actual code.  Returns label
    /// pointing to the beginning of the table.  {targets} is assumed to be static
    /// or zone allocated.
    pub unsafe fn AddJumpTable(this: *mut Self, targets: base_Vector_02473<*mut Label>) -> *mut Label {
        (*this).jump_tables_ = Zone::internal_New_T_102_41a51::<CodeGenerator_JumpTable>(
            Self::zone(this),
            CodeGenerator_JumpTable::new((*this).jump_tables_, targets),
        );
        CodeGenerator_JumpTable::label((*this).jump_tables_)
    }

    // ===========================================================================
    // ================== Deoptimization table construction. =====================
    // ===========================================================================

    pub unsafe fn RecordCallPosition(this: *mut Self, instr: *mut Instruction) {
        let needs_frame_state = Instruction::HasCallDescriptorFlag(instr, CallDescriptor::kNeedsFrameState);
        Self::RecordSafepoint(this, Instruction::reference_map(instr), 0);
        let i = InstructionOperandConverter::new(this, instr);
        let mut index = (Instruction::InputCount(instr) as i32).wrapping_sub(1);
        if Instruction::HasCallDescriptorFlag(instr, CallDescriptor::kHasEffectHandler) {
            let num_handlers = i.ToConstant(Instruction::InputAt(instr, index as usize)).ToInt32();
            // Start from the first handler, order matters.
            let mut handler_idx = index.wrapping_sub(3i32.wrapping_mul(num_handlers));
            while handler_idx < index {
                let mut tag_index: EffectHandlerTagIndex = {
                    let mut v_1 = rt::room!(EffectHandlerTagIndex);
                    *v_1.tag_and_kind() = i
                        .ToConstant(Instruction::InputAt(instr, handler_idx.wrapping_add(2) as usize))
                        .ToInt32() as u32;
                    v_1
                };
                if !tag_index.is_switch() {
                    let mut sig = CanonicalTypeIndex {
                        base: TypeIndex {
                            index: i
                                .ToConstant(Instruction::InputAt(instr, handler_idx.wrapping_add(1) as usize))
                                .ToInt32() as u32,
                        },
                    };
                    let handler_rpo = i.ToConstant(Instruction::InputAt(instr, handler_idx as usize)).ToRpoNumber();
                    ZoneVector::<CodeGenerator_EffectHandlerInfo>::emplace_back_f4a4(
                        &raw mut (*this).effect_handlers_,
                        &raw mut tag_index,
                        &mut Self::GetLabel(this, handler_rpo),
                        &mut AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                        &raw mut sig,
                    );
                } else {
                    ZoneVector::<CodeGenerator_EffectHandlerInfo>::emplace_back_eab1(
                        &raw mut (*this).effect_handlers_,
                        &raw mut tag_index,
                        &mut std::ptr::null_mut::<rt::c_void>(),
                        &mut AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                        &mut CanonicalTypeIndex::Invalid(),
                    );
                }
                handler_idx = handler_idx.wrapping_add(3);
            }
            index = index.wrapping_sub(3i32.wrapping_mul(num_handlers)).wrapping_sub(1);
        }
        if Instruction::HasCallDescriptorFlag(instr, CallDescriptor::kHasExceptionHandler) {
            let handler_input = i.ToConstant(Instruction::InputAt(instr, index as usize));
            index = index.wrapping_sub(1);
            if handler_input.type_() == Constant::kRpoNumber {
                let handler_rpo = handler_input.ToRpoNumber();
                ZoneVector::<CodeGenerator_HandlerInfo>::internal_push_back_T_ed28d(
                    &raw mut (*this).handlers_,
                    &mut CodeGenerator_HandlerInfo {
                        handler: Self::GetLabel(this, handler_rpo),
                        pc_offset: AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
                    },
                );
            } else {
                // We should lazy deopt on throw.
                ZoneVector::<CodeGenerator_HandlerInfo>::internal_push_back_T_ed28d(
                    &raw mut (*this).handlers_,
                    &mut CodeGenerator_HandlerInfo {
                        handler: std::ptr::null_mut::<Label>(),
                        pc_offset: AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
                    },
                );
            }
        }
        if needs_frame_state {
            Self::RecordDeoptInfo(
                this,
                instr,
                AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
            );
        }
    }

    pub unsafe fn RecordDeoptInfo(this: *mut Self, instr: *mut Instruction, pc_offset: i32) {
        // If the frame state is present, it starts at argument 1 - after
        // the code address.
        let frame_state_offset: usize = 1;
        let descriptor = DeoptimizationEntry::descriptor(Self::GetDeoptimizationEntry(this, instr, frame_state_offset));
        Self::BuildTranslation(
            this,
            instr,
            pc_offset,
            frame_state_offset,
            0,
            FrameStateDescriptor::state_combine(descriptor),
        );
    }

    pub unsafe fn DefineProtectedDeoptimizationLiteral(this: *mut Self, object: Handle<TrustedObject>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize)
            < __Cr_deque_ed089::<Handle<TrustedObject>>::size(
                &raw const (*this).protected_deoptimization_literals_.base,
            )
        {
            if (*__Cr_deque_ed089::<Handle<TrustedObject>>::op_index::<64>(
                &raw mut (*this).protected_deoptimization_literals_.base,
                i as usize,
            ))
            .equals(object)
            {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        __Cr_deque_ed089::<Handle<TrustedObject>>::__Cr_push_back_T_5aedd::<64>(
            &raw mut (*this).protected_deoptimization_literals_.base,
            &raw const object,
        );
        i as i32
    }

    pub unsafe fn DefineDeoptimizationLiteral(this: *mut Self, literal: DeoptimizationLiteral) -> i32 {
        literal.Validate();
        let mut i: u32 = 0;
        while (i as usize)
            < __Cr_deque_ed089::<DeoptimizationLiteral>::size(&raw const (*this).deoptimization_literals_.base)
        {
            (*__Cr_deque_ed089::<DeoptimizationLiteral>::op_index::<32>(
                &raw mut (*this).deoptimization_literals_.base,
                i as usize,
            ))
            .Validate();
            if DeoptimizationLiteral::op_eq(
                __Cr_deque_ed089::<DeoptimizationLiteral>::op_index::<32>(
                    &raw mut (*this).deoptimization_literals_.base,
                    i as usize,
                ),
                &raw const literal,
            ) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        __Cr_deque_ed089::<DeoptimizationLiteral>::__Cr_push_back_T_5aedd::<32>(
            &raw mut (*this).deoptimization_literals_.base,
            &raw const literal,
        );
        i as i32
    }

    pub unsafe fn HasProtectedDeoptimizationLiteral(this: *const Self, object: Handle<TrustedObject>) -> bool {
        let mut i: u32 = 0;
        while (i as usize)
            < __Cr_deque_ed089::<Handle<TrustedObject>>::size(
                &raw const (*this).protected_deoptimization_literals_.base,
            )
        {
            if (*__Cr_deque_ed089::<Handle<TrustedObject>>::op_index_const(
                &raw const (*this).protected_deoptimization_literals_.base,
                i as usize,
            ))
            .equals(object)
            {
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    pub unsafe fn GetDeoptimizationEntry(
        this: *mut Self,
        instr: *mut Instruction,
        frame_state_offset: usize,
    ) -> *const DeoptimizationEntry {
        let mut i = InstructionOperandConverter::new(this, instr);
        let state_id = InstructionOperandConverter::InputInt32(&raw mut i, frame_state_offset);
        InstructionSequence::GetDeoptimizationEntry(Self::instructions(this), state_id)
    }

    pub unsafe fn TranslateStateValueDescriptor(
        this: *mut Self,
        desc: *mut StateValueDescriptor,
        nested: *mut StateValueList,
        iter: *mut InstructionOperandIterator,
    ) {
        if (*desc).IsNestedObject() {
            FrameTranslationBuilder::BeginCapturedObject(
                &raw mut (*this).translations_,
                StateValueList::size(nested) as i32,
            );
            let mut begin_1 = StateValueList::begin(nested);
            let end_1 = StateValueList::end(nested);
            while begin_1.op_ne(end_1) {
                let field = StateValueList_iterator::op_deref(&raw mut begin_1);
                Self::TranslateStateValueDescriptor(this, field.desc, field.nested, iter);
                StateValueList_iterator::op_inc(&raw mut begin_1);
            }
        } else if (*desc).IsArgumentsElements() {
            FrameTranslationBuilder::ArgumentsElements(&raw mut (*this).translations_, (*desc).arguments_type());
        } else if (*desc).IsArgumentsLength() {
            FrameTranslationBuilder::ArgumentsLength(&raw mut (*this).translations_);
        } else if (*desc).IsRestLength() {
            FrameTranslationBuilder::RestLength(&raw mut (*this).translations_);
        } else if (*desc).IsDuplicate() {
            FrameTranslationBuilder::DuplicateObject(&raw mut (*this).translations_, (*desc).id() as i32);
        } else if (*desc).IsPlain() {
            let op = InstructionOperandIterator::Advance(iter);
            Self::AddTranslationForOperand(this, (*iter).instruction(), op, (*desc).type_());
        } else if (*desc).IsStringConcat() {
            FrameTranslationBuilder::StringConcat(&raw mut (*this).translations_);
            let mut begin_2 = StateValueList::begin(nested);
            let end_2 = StateValueList::end(nested);
            while begin_2.op_ne(end_2) {
                let field = StateValueList_iterator::op_deref(&raw mut begin_2);
                Self::TranslateStateValueDescriptor(this, field.desc, field.nested, iter);
                StateValueList_iterator::op_inc(&raw mut begin_2);
            }
        } else {
            FrameTranslationBuilder::StoreOptimizedOut(&raw mut (*this).translations_);
        }
    }

    pub unsafe fn TranslateFrameStateDescriptorOperands(
        this: *mut Self,
        desc: *mut FrameStateDescriptor,
        iter: *mut InstructionOperandIterator,
    ) {
        let mut index: usize = 0;
        let values = FrameStateDescriptor::GetStateValueDescriptors(desc);
        let mut it = StateValueList::begin(values);
        while it.op_ne(StateValueList::end(values)) {
            Self::TranslateStateValueDescriptor(
                this,
                StateValueList_iterator::op_deref(&raw mut it).desc,
                StateValueList_iterator::op_deref(&raw mut it).nested,
                iter,
            );
            StateValueList_iterator::op_inc(&raw mut it);
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn BuildTranslationForFrameStateDescriptor(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        iter: *mut InstructionOperandIterator,
        state_combine: OutputFrameStateCombine,
    ) {
        // Outer-most state must be added to translation first.
        if !FrameStateDescriptor::outer_state(descriptor).is_null() {
            Self::BuildTranslationForFrameStateDescriptor(
                this,
                FrameStateDescriptor::outer_state(descriptor),
                iter,
                state_combine,
            );
        }
        let mut shared_info = Handle::<SharedFunctionInfo>::new();
        if !FrameStateDescriptor::shared_info(descriptor).internal_ToHandle_T_const_64_1503d(&raw mut shared_info) {
            if !OptimizedCompilationInfo::has_shared_info(Self::info(this))
                && FrameStateDescriptor::type_(descriptor) != frame_state_type::kLiftoffFunction
            {
                // Stub with no SharedFunctionInfo.
                return;
            }
            shared_info = OptimizedCompilationInfo::shared_info(Self::info(this));
        }
        let bailout_id = FrameStateDescriptor::bailout_id(descriptor);
        let shared_info_id: i32 = if shared_info.base.is_null() {
            Self::DefineDeoptimizationLiteral(this, DeoptimizationLiteral::new_usize(0))
        } else {
            Self::DefineDeoptimizationLiteral(
                this,
                DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                    shared_info,
                )),
            )
        };
        rt::check!(
            !shared_info.base.is_null() || (*v8_flags.p()).wasm_deopt.to_bool(),
            V8_Fatal,
            c"shared_info.is_null() implies v8_flags.wasm_deopt"
        );
        let height = FrameStateDescriptor::GetHeight(descriptor) as u32;
        match FrameStateDescriptor::type_(descriptor) {
            frame_state_type::kUnoptimizedFunction => {
                let bytecode_array_id = Self::DefineProtectedDeoptimizationLiteral(
                    this,
                    Handle::<TrustedObject>::new_T_172::<BytecodeArray>(
                        FrameStateDescriptor::bytecode_array(descriptor).ToHandleChecked(),
                    ),
                );
                let mut return_offset: i32 = 0;
                let mut return_count: i32 = 0;
                if !state_combine.IsOutputIgnored() {
                    return_offset = state_combine.GetOffsetToPokeAt() as i32;
                    return_count = Instruction::OutputCount((*iter).instruction()) as i32;
                }
                FrameTranslationBuilder::BeginInterpretedFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    bytecode_array_id,
                    height,
                    return_offset,
                    return_count,
                );
            }
            frame_state_type::kInlinedExtraArguments => {
                FrameTranslationBuilder::BeginInlinedExtraArguments(
                    &raw mut (*this).translations_,
                    shared_info_id,
                    height,
                    BytecodeArray::parameter_count(
                        FrameStateDescriptor::bytecode_array(descriptor)
                            .ToHandleChecked()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                    ) as u32,
                );
            }
            frame_state_type::kConstructCreateStub => {
                FrameTranslationBuilder::BeginConstructCreateStubFrame(
                    &raw mut (*this).translations_,
                    shared_info_id,
                    height,
                );
            }
            frame_state_type::kConstructInvokeStub => {
                FrameTranslationBuilder::BeginConstructInvokeStubFrame(&raw mut (*this).translations_, shared_info_id);
            }
            frame_state_type::kBuiltinContinuation => {
                FrameTranslationBuilder::BeginBuiltinContinuationFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            frame_state_type::kWasmInlinedIntoJS => {
                FrameTranslationBuilder::BeginWasmInlinedIntoJSFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            frame_state_type::kJSToWasmBuiltinContinuation => {
                let js_to_wasm_descriptor = descriptor as *const JSToWasmFrameStateDescriptor;
                FrameTranslationBuilder::BeginJSToWasmBuiltinContinuationFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    height,
                    JSToWasmFrameStateDescriptor::return_kind(js_to_wasm_descriptor),
                );
            }
            frame_state_type::kLiftoffFunction => {
                FrameTranslationBuilder::BeginLiftoffFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    height,
                    FrameStateDescriptor::GetWasmFunctionIndex(descriptor),
                );
            }
            frame_state_type::kJavaScriptBuiltinContinuation => {
                FrameTranslationBuilder::BeginJavaScriptBuiltinContinuationFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
                FrameTranslationBuilder::BeginJavaScriptBuiltinContinuationWithCatchFrame(
                    &raw mut (*this).translations_,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            _ => {}
        }
        Self::TranslateFrameStateDescriptorOperands(this, descriptor, iter);
    }

    pub unsafe fn BuildTranslation(
        this: *mut Self,
        instr: *mut Instruction,
        pc_offset: i32,
        mut frame_state_offset: usize,
        immediate_args_count: usize,
        state_combine: OutputFrameStateCombine,
    ) -> *mut DeoptimizationExit {
        let entry = Self::GetDeoptimizationEntry(this, instr, frame_state_offset);
        let descriptor = DeoptimizationEntry::descriptor(entry);
        frame_state_offset = frame_state_offset.wrapping_add(1);
        let translation_index = FrameTranslationBuilder::BeginTranslation(
            &raw mut (*this).translations_,
            FrameStateDescriptor::GetFrameCount(descriptor) as i32,
            FrameStateDescriptor::GetJSFrameCount(descriptor) as i32,
            (*DeoptimizationEntry::feedback(entry)).IsValid(),
        );
        if (*DeoptimizationEntry::feedback(entry)).IsValid() {
            let literal = DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<FeedbackVector>(
                (*DeoptimizationEntry::feedback(entry)).vector,
            ));
            let literal_id = Self::DefineDeoptimizationLiteral(this, literal);
            FrameTranslationBuilder::AddUpdateFeedback(
                &raw mut (*this).translations_,
                literal_id,
                (*DeoptimizationEntry::feedback(entry)).slot.ToInt(),
            );
        }
        let mut iter = InstructionOperandIterator::new(instr, frame_state_offset);
        Self::BuildTranslationForFrameStateDescriptor(this, descriptor, &raw mut iter, state_combine);
        // DEBUG
        let exit = Zone::internal_New_T_102_41a51::<DeoptimizationExit>(
            Self::zone(this),
            DeoptimizationExit::new(
                (*this).current_source_position_,
                FrameStateDescriptor::bailout_id(descriptor),
                translation_index,
                pc_offset,
                DeoptimizationEntry::kind(entry),
                DeoptimizationEntry::reason(entry),
                0,
            ),
        );
        if immediate_args_count != 0 {
            let immediate_args = Zone::internal_New_T_102_41a51::<ZoneVector<*mut ImmediateOperand>>(
                Self::zone(this),
                ZoneVector::<*mut ImmediateOperand>::new(Self::zone(this)),
            );
            let mut imm_iter = InstructionOperandIterator::new(
                instr,
                frame_state_offset.wrapping_sub(immediate_args_count).wrapping_sub(1),
            );
            for _ in 0..immediate_args_count {
                ZoneVector::<*mut ImmediateOperand>::internal_emplace_back_T_323_2f45f(
                    immediate_args,
                    &mut ImmediateOperand::compiler_cast_InstructionOperand_ptr_f8844(
                        InstructionOperandIterator::Advance(&raw mut imm_iter),
                    ),
                );
            }
            DeoptimizationExit::set_immediate_args(exit, immediate_args);
        }
        __Cr_deque_ed089::<*mut DeoptimizationExit>::__Cr_push_back_T_5aedd::<64>(
            &raw mut (*this).deoptimization_exits_.base,
            &raw const exit,
        );
        exit
    }

    pub unsafe fn AddTranslationForOperand(
        this: *mut Self,
        instr: *mut Instruction,
        op: *mut InstructionOperand,
        type_: MachineType,
    ) {
        if InstructionOperand::IsStackSlot(op) {
            if type_.representation() == machine_representation::kBit {
                FrameTranslationBuilder::StoreBoolStackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else if type_.op_eq(MachineType::Int8())
                || type_.op_eq(MachineType::Int16())
                || type_.op_eq(MachineType::Int32())
            {
                FrameTranslationBuilder::StoreInt32StackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else if type_.op_eq(MachineType::Uint8())
                || type_.op_eq(MachineType::Uint16())
                || type_.op_eq(MachineType::Uint32())
            {
                FrameTranslationBuilder::StoreUint32StackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else if type_.op_eq(MachineType::Int64()) {
                FrameTranslationBuilder::StoreInt64StackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else if type_.op_eq(MachineType::SignedBigInt64()) {
                FrameTranslationBuilder::StoreSignedBigInt64StackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                FrameTranslationBuilder::StoreUnsignedBigInt64StackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            } else {
                rt::check!(machine_representation::kTagged == type_.representation() || machine_representation::kCompressed == type_.representation(), V8_Fatal, c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                FrameTranslationBuilder::StoreStackSlot(
                    &raw mut (*this).translations_,
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                );
            }
        } else if InstructionOperand::IsFPStackSlot(op) {
            match type_.representation() {
                machine_representation::kFloat32 => {
                    FrameTranslationBuilder::StoreFloatStackSlot(
                        &raw mut (*this).translations_,
                        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                    );
                }
                machine_representation::kFloat64 => {
                    if type_.semantic() == machine_semantic::kHoleyFloat64 {
                        FrameTranslationBuilder::StoreHoleyDoubleStackSlot(
                            &raw mut (*this).translations_,
                            (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                        );
                    } else {
                        FrameTranslationBuilder::StoreDoubleStackSlot(
                            &raw mut (*this).translations_,
                            (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                        );
                    }
                }
                machine_representation::kSimd128 => {
                    FrameTranslationBuilder::StoreSimd128StackSlot(
                        &raw mut (*this).translations_,
                        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).index(),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else if InstructionOperand::IsRegister(op) {
            let mut converter = InstructionOperandConverter::new(this, instr);
            if type_.representation() == machine_representation::kBit {
                FrameTranslationBuilder::StoreBoolRegister(&raw mut (*this).translations_, converter.ToRegister(op));
            } else if type_.op_eq(MachineType::Int8())
                || type_.op_eq(MachineType::Int16())
                || type_.op_eq(MachineType::Int32())
            {
                FrameTranslationBuilder::StoreInt32Register(&raw mut (*this).translations_, converter.ToRegister(op));
            } else if type_.op_eq(MachineType::Uint8())
                || type_.op_eq(MachineType::Uint16())
                || type_.op_eq(MachineType::Uint32())
            {
                FrameTranslationBuilder::StoreUint32Register(&raw mut (*this).translations_, converter.ToRegister(op));
            } else if type_.op_eq(MachineType::Int64()) {
                FrameTranslationBuilder::StoreInt64Register(&raw mut (*this).translations_, converter.ToRegister(op));
            } else if type_.op_eq(MachineType::SignedBigInt64()) {
                FrameTranslationBuilder::StoreSignedBigInt64Register(
                    &raw mut (*this).translations_,
                    converter.ToRegister(op),
                );
            } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                FrameTranslationBuilder::StoreUnsignedBigInt64Register(
                    &raw mut (*this).translations_,
                    converter.ToRegister(op),
                );
            } else {
                rt::check!(machine_representation::kTagged == type_.representation() || machine_representation::kCompressed == type_.representation(), V8_Fatal, c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                FrameTranslationBuilder::StoreRegister(&raw mut (*this).translations_, converter.ToRegister(op));
            }
        } else if InstructionOperand::IsFPRegister(op) {
            let mut converter = InstructionOperandConverter::new(this, instr);
            match type_.representation() {
                machine_representation::kFloat32 => {
                    FrameTranslationBuilder::StoreFloatRegister(
                        &raw mut (*this).translations_,
                        InstructionOperandConverter::ToFloatRegister(&raw mut converter, op),
                    );
                }
                machine_representation::kFloat64 => {
                    if type_.semantic() == machine_semantic::kHoleyFloat64 {
                        FrameTranslationBuilder::StoreHoleyDoubleRegister(
                            &raw mut (*this).translations_,
                            InstructionOperandConverter::ToDoubleRegister(&raw mut converter, op),
                        );
                    } else {
                        FrameTranslationBuilder::StoreDoubleRegister(
                            &raw mut (*this).translations_,
                            InstructionOperandConverter::ToDoubleRegister(&raw mut converter, op),
                        );
                    }
                }
                machine_representation::kSimd128 => {
                    FrameTranslationBuilder::StoreSimd128Register(
                        &raw mut (*this).translations_,
                        InstructionOperandConverter::ToSimd128Register(&raw mut converter, op),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            rt::check!((*op).IsImmediate(), V8_Fatal, c"op->IsImmediate()");
            let mut converter = InstructionOperandConverter::new(this, instr);
            let constant = converter.ToConstant(op);
            let mut literal = DeoptimizationLiteral::new();
            if OptimizedCompilationInfo::IsWasm((*this).info_) && (*v8_flags.p()).wasm_deopt.to_bool() {
                match type_.representation() {
                    machine_representation::kWord32 => {
                        literal = DeoptimizationLiteral::new_i32(constant.ToInt32());
                    }
                    machine_representation::kWord64 => {
                        literal = DeoptimizationLiteral::new_isize(constant.ToInt64());
                    }
                    machine_representation::kFloat32 => {
                        literal = DeoptimizationLiteral::new_Float32(constant.ToFloat32Safe());
                    }
                    machine_representation::kFloat64 => {
                        literal = DeoptimizationLiteral::new_Float64(Float64::new_Double(Constant::ToFloat64(
                            &raw const constant,
                        )));
                    }
                    machine_representation::kTagged => {
                        let smi = Tagged_Smi::new_usize(constant.ToInt64() as usize);
                        literal = DeoptimizationLiteral::new_Tagged_Smi(smi);
                    }
                    _ => {
                        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                    }
                }
                let literal_id = Self::DefineDeoptimizationLiteral(this, literal);
                FrameTranslationBuilder::StoreLiteral(&raw mut (*this).translations_, literal_id);
                return;
            }
            match constant.type_() {
                Constant::kInt32 => {
                    if type_.representation() == machine_representation::kTagged {
                        // When pointers are 4 bytes, we can use int32 constants to represent
                        // Smis.
                        let smi = Tagged_Smi::new_usize(constant.ToInt32() as usize);
                        literal = DeoptimizationLiteral::new_f64(smi.value() as f64);
                    } else if type_.representation() == machine_representation::kBit {
                        if constant.ToInt32() == 0 {
                            literal = DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<False>(
                                FactoryBase::<Factory>::internal_false_value_4ebcb(
                                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                ),
                            ));
                        } else {
                            literal = DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<True>(
                                FactoryBase::<Factory>::internal_true_value_175bd(
                                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                                ),
                            ));
                        }
                    } else if type_.op_eq(MachineType::Uint32()) {
                        literal = DeoptimizationLiteral::new_f64(constant.ToInt32() as u32 as f64);
                    } else {
                        literal = DeoptimizationLiteral::new_f64(constant.ToInt32() as f64);
                    }
                }
                Constant::kInt64 => {
                    if type_.op_eq(MachineType::SignedBigInt64()) {
                        literal = DeoptimizationLiteral::new_isize(constant.ToInt64());
                    } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                        literal = DeoptimizationLiteral::new_usize(constant.ToInt64() as usize);
                    } else if type_.representation() == machine_representation::kWord64 {
                        // TODO(nicohartmann@, chromium:41497374): Disabling this CHECK
                        // because we can see cases where this is violated in unreachable
                        // code. We should re-enable once we have an idea on how to prevent
                        // this from happening.
                        // CHECK_EQ(
                        //     constant.ToInt64(),
                        //     static_cast<int64_t>(static_cast<double>(constant.ToInt64())));
                        literal = DeoptimizationLiteral::new_f64(constant.ToInt64() as f64);
                    } else {
                        // When pointers are 8 bytes, we can use int64 constants to represent
                        // Smis.
                        let smi = Tagged_Smi::new_usize(constant.ToInt64() as usize);
                        literal = DeoptimizationLiteral::new_f64(smi.value() as f64);
                    }
                }
                Constant::kFloat32 => {
                    literal = DeoptimizationLiteral::new_f64(constant.ToFloat32() as f64);
                }
                Constant::kFloat64 => {
                    if type_.op_eq(MachineType::HoleyFloat64()) {
                        FrameTranslationBuilder::StoreHoleyDoubleLiteral(
                            &raw mut (*this).translations_,
                            Float64::new_Double(Constant::ToFloat64(&raw const constant)),
                        );
                    } else {
                        FrameTranslationBuilder::StoreDoubleLiteral(
                            &raw mut (*this).translations_,
                            Float64::new_Double(Constant::ToFloat64(&raw const constant)),
                        );
                    }
                    return;
                }
                Constant::kHeapObject => {
                    literal = DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<HeapObject>(
                        Constant::ToHeapObject(&raw const constant),
                    ));
                }
                Constant::kCompressedHeapObject => {
                    literal = DeoptimizationLiteral::new_Handle_Object(Handle::<Object>::new_T_172::<HeapObject>(
                        Constant::ToHeapObject(&raw const constant),
                    ));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            if OptimizedCompilationInfo::function_context_specializing(Self::info(this))
                && literal.IsObject(Handle::<Object>::new_T_172::<JSFunction>(OptimizedCompilationInfo::closure(
                    Self::info(this),
                )))
            {
                FrameTranslationBuilder::StoreJSFrameFunction(&raw mut (*this).translations_);
            } else {
                let literal_id = Self::DefineDeoptimizationLiteral(this, literal);
                FrameTranslationBuilder::StoreLiteral(&raw mut (*this).translations_, literal_id);
            }
        }
    }

    pub unsafe fn AddDeoptimizationExit(
        this: *mut Self,
        instr: *mut Instruction,
        frame_state_offset: usize,
        immediate_args_count: usize,
    ) -> *mut DeoptimizationExit {
        Self::BuildTranslation(
            this,
            instr,
            -1,
            frame_state_offset,
            immediate_args_count,
            OutputFrameStateCombine::Ignore(),
        )
    }
}

impl OutOfLineCode {
    pub unsafe fn ctor(this: *mut Self, gen_: *mut CodeGenerator) {
        (*this).vptr = &raw const OutOfLineCode_VTABLE.0.0.slots as *const rt::Table;
        (*this).entry_ = Label::new();
        (*this).exit_ = Label::new();
        (*this).frame_ = CodeGenerator::frame(gen_);
        (*this).masm_ = CodeGenerator::masm(gen_);
        (*this).next_ = (*gen_).ools_;
        (*gen_).ools_ = this;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const OutOfLineCode_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInfo {
    pub condition: FlagsCondition,
    pub true_label: *mut Label,
    pub false_label: *mut Label,
    /// Whether there a hint that this branch is unlikely to change direction,
    /// such as a WebAssembly hinted branch or a trap.
    pub hinted: bool,
    pub fallthru: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandIterator {
    pub instr_: *mut Instruction,
    pub pos_: usize,
}

impl InstructionOperandIterator {
    #[inline]
    pub unsafe fn new(instr: *mut Instruction, pos: usize) -> Self { Self { instr_: instr, pos_: pos } }

    #[inline]
    pub unsafe fn instruction(self) -> *mut Instruction { self.instr_ }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) -> *mut InstructionOperand {
        Instruction::InputAt((*this).instr_, {
            let v_1 = (*this).pos_;
            (*this).pos_ = v_1.wrapping_add(1);
            v_1
        })
    }
}

/// These structs hold pc offsets for generated instructions and is only used
/// when tracing for turbolizer is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolizerCodeOffsetsInfo {
    pub code_start_register_check: i32,
    pub deopt_check: i32,
    pub blocks_start: i32,
    pub out_of_line_code: i32,
    pub deoptimization_exits: i32,
    pub pools: i32,
    pub jump_tables: i32,
}

impl TurbolizerCodeOffsetsInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code_start_register_check: -1,
            deopt_check: -1,
            blocks_start: -1,
            out_of_line_code: -1,
            deoptimization_exits: -1,
            pools: -1,
            jump_tables: -1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolizerInstructionStartInfo {
    pub gap_pc_offset: i32,
    pub arch_instr_pc_offset: i32,
    pub condition_pc_offset: i32,
}

/// Generates native code for a sequence of instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator {
    pub base: GapResolver_Assembler,
    pub zone_: *mut Zone,
    pub isolate_: *mut Isolate,
    pub frame_access_state_: *mut FrameAccessState,
    pub linkage_: *mut Linkage,
    pub instructions_: *mut InstructionSequence,
    pub unwinding_info_writer_: UnwindingInfoWriter,
    pub info_: *mut OptimizedCompilationInfo,
    pub labels_: *mut Label,
    pub return_label_: Label,
    pub current_block_: RpoNumber,
    pub start_source_position_: SourcePosition,
    pub current_source_position_: SourcePosition,
    pub masm_: MacroAssembler,
    pub resolver_: GapResolver,
    pub safepoints_: SafepointTableBuilder,
    pub handlers_: ZoneVector<CodeGenerator_HandlerInfo>,
    pub next_deoptimization_id_: i32,
    pub deopt_exit_start_offset_: i32,
    pub eager_deopt_count_: i32,
    pub lazy_deopt_count_: i32,
    pub deoptimization_exits_: ZoneDeque<*mut DeoptimizationExit>,
    pub protected_deoptimization_literals_: ZoneDeque<Handle<TrustedObject>>,
    pub deoptimization_literals_: ZoneDeque<DeoptimizationLiteral>,
    pub inlined_function_count_: usize,
    pub translations_: FrameTranslationBuilder,
    pub handler_table_offset_: i32,
    /// Deoptimization exits must be as small as possible, since their count grows
    /// with function size. {jump_deoptimization_entry_labels_} is an optimization
    /// to that effect, which extracts the (potentially large) instruction
    /// sequence for the final jump to the deoptimization entry into a single spot
    /// per InstructionStream object. All deopt exits can then near-call to this
    /// label. Note: not used on all architectures.
    pub jump_deoptimization_entry_labels_: [Label; kDeoptimizeKindCount as usize],
    /// The maximal combined height of all frames produced upon deoptimization, and
    /// the maximal number of pushed arguments for function calls. Applied as an
    /// offset to the first stack check of an optimized function.
    pub max_unoptimized_frame_height_: usize,
    pub max_pushed_argument_count_: usize,
    /// The number of incoming parameters for code using JS linkage (i.e.
    /// JavaScript functions). Only computed during AssembleCode.
    pub parameter_count_: u16,
    /// kArchCallCFunction could be reached either:
    ///   kArchCallCFunction;
    /// or:
    ///   kArchSaveCallerRegisters;
    ///   kArchCallCFunction;
    ///   kArchRestoreCallerRegisters;
    /// The boolean is used to distinguish the two cases. In the latter case, we
    /// also need to decide if FP registers need to be saved, which is controlled
    /// by fp_mode_.
    pub caller_registers_saved_: bool,
    pub fp_mode_: SaveFPRegsMode,
    pub jump_tables_: *mut CodeGenerator_JumpTable,
    pub ools_: *mut OutOfLineCode,
    pub osr_helper_: __Cr_optional_15d95<OsrHelper>,
    pub osr_pc_offset_: i32,
    pub source_position_table_builder_: SourcePositionTableBuilder,
    pub trapping_instructions_: ZoneVector<TrappingInstructionData>,
    pub effect_handlers_: ZoneVector<CodeGenerator_EffectHandlerInfo>,
    pub result_: CodeGenerator_CodeGenResult,
    pub block_starts_: ZoneVector<i32>,
    pub offsets_info_: TurbolizerCodeOffsetsInfo,
    pub instr_starts_: ZoneVector<TurbolizerInstructionStartInfo>,
    pub move_cycle_: MoveCycleState,
    pub code_: MaybeHandle<Code>,
    pub retained_maps_: SmallVector_Handle_Map_8,
    pub debug_name_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_vtable {
    pub destroy: unsafe fn(*mut CodeGenerator),
    pub delete: unsafe fn(*mut CodeGenerator),
    pub AssembleMove: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, *mut InstructionOperand),
    pub AssembleSwap: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, *mut InstructionOperand),
    pub Push: unsafe fn(*mut CodeGenerator, *mut InstructionOperand) -> AllocatedOperand,
    pub Pop: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, MachineRepresentation),
    pub PopTempStackSlots: unsafe fn(*mut CodeGenerator),
    pub MoveToTempLocation: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, MachineRepresentation),
    pub MoveTempLocationTo: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, MachineRepresentation),
    pub SetPendingMove: unsafe fn(*mut CodeGenerator, *mut MoveOperands),
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::dtor(this) }
}

pub static CodeGenerator_VTABLE: rt::Const<(rt::VTable<CodeGenerator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenerator_vtable {
        destroy: CodeGenerator::dtor,
        delete: |p0| unsafe {
            CodeGenerator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssembleMove: CodeGenerator::AssembleMove,
        AssembleSwap: CodeGenerator::AssembleSwap,
        Push: CodeGenerator::Push,
        Pop: CodeGenerator::Pop,
        PopTempStackSlots: CodeGenerator::PopTempStackSlots,
        MoveToTempLocation: CodeGenerator::MoveToTempLocation,
        MoveTempLocationTo: CodeGenerator::MoveTempLocationTo,
        SetPendingMove: CodeGenerator::SetPendingMove,
    },
},));

impl CodeGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_Handle_Map_8::base_dtor_3888b(&raw mut (*this).retained_maps_);
        ZoneDeque::<DeoptimizationLiteral>::dtor::<32, 32>(&raw mut (*this).deoptimization_literals_);
        ZoneDeque::<Handle<TrustedObject>>::dtor::<64, 64>(&raw mut (*this).protected_deoptimization_literals_);
        ZoneDeque::<*mut DeoptimizationExit>::dtor::<64, 64>(&raw mut (*this).deoptimization_exits_);
        SafepointTableBuilder::dtor(&raw mut (*this).safepoints_);
        MacroAssembler::dtor(&raw mut (*this).masm_);
        GapResolver_Assembler::dtor(this as *mut GapResolver_Assembler);
    }

    #[inline]
    pub unsafe fn has_background_code(this: *const Self) -> bool { !(*this).code_.base.is_null() }

    #[inline]
    pub unsafe fn retained_maps(this: *const Self) -> base_Vector_d161b<Handle<Map>> {
        base_VectorOf_T_256_63da7::<Handle<Map>, 8, 64>(&raw const (*this).retained_maps_)
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> *mut InstructionSequence { (*this).instructions_ }

    #[inline]
    pub unsafe fn frame_access_state(this: *const Self) -> *mut FrameAccessState { (*this).frame_access_state_ }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { FrameAccessState::frame((*this).frame_access_state_) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *mut Linkage { (*this).linkage_ }

    #[inline]
    pub unsafe fn GetLabel(this: *mut Self, rpo: RpoNumber) -> *mut Label { (*this).labels_.add(rpo.ToSize()) }

    #[inline]
    pub unsafe fn start_source_position(this: *const Self) -> SourcePosition { (*this).start_source_position_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { &raw mut (*this).masm_ }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *mut Self) -> *mut SafepointTableBuilder {
        &raw mut (*this).safepoints_
    }

    #[inline]
    pub unsafe fn handler_table_offset(this: *const Self) -> usize { (*this).handler_table_offset_ as usize }

    #[inline]
    pub unsafe fn block_starts(this: *const Self) -> *const ZoneVector<i32> { &raw const (*this).block_starts_ }

    #[inline]
    pub unsafe fn instr_starts(this: *const Self) -> *const ZoneVector<TurbolizerInstructionStartInfo> {
        &raw const (*this).instr_starts_
    }

    #[inline]
    pub unsafe fn offsets_info(this: *const Self) -> *const TurbolizerCodeOffsetsInfo {
        &raw const (*this).offsets_info_
    }

    pub const kBinarySearchSwitchMinimalCases: i32 = 4;

    #[inline]
    pub unsafe fn code_kind(this: *const Self) -> CodeKind { OptimizedCompilationInfo::code_kind((*this).info_) }
}

pub type CodeGenerator_CodeGenResult = u32;
impl CodeGenerator {
    pub const kSuccess: CodeGenerator_CodeGenResult = 0;
    pub const kTooManyDeoptimizationBailouts: CodeGenerator_CodeGenResult = 1;

    #[inline]
    pub unsafe fn result(this: *const Self) -> CodeGenerator_CodeGenResult { (*this).result_ }

    #[inline]
    pub unsafe fn resolver(this: *mut Self) -> *mut GapResolver { &raw mut (*this).resolver_ }

    #[inline]
    pub unsafe fn safepoints(this: *mut Self) -> *mut SafepointTableBuilder { &raw mut (*this).safepoints_ }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn osr_helper(this: *mut Self) -> *mut OsrHelper {
        __Cr_optional_15d95::<OsrHelper>::__Cr_op_deref_c7901(&raw mut (*this).osr_helper_)
    }
}

pub type CodeGenerator_PushTypeFlag = u32;
impl CodeGenerator {
    pub const kImmediatePush: CodeGenerator_PushTypeFlag = 1;
    pub const kRegisterPush: CodeGenerator_PushTypeFlag = 2;
    pub const kStackSlotPush: CodeGenerator_PushTypeFlag = 4;
    pub const kScalarPush: CodeGenerator_PushTypeFlag = CodeGenerator::kRegisterPush | CodeGenerator::kStackSlotPush;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_MoveType {
    pub _empty: u8,
}

pub type CodeGenerator_MoveType_Type = u32;
impl CodeGenerator_MoveType {
    pub const kRegisterToRegister: CodeGenerator_MoveType_Type = 0;
    pub const kRegisterToStack: CodeGenerator_MoveType_Type = 1;
    pub const kStackToRegister: CodeGenerator_MoveType_Type = 2;
    pub const kStackToStack: CodeGenerator_MoveType_Type = 3;
    pub const kConstantToRegister: CodeGenerator_MoveType_Type = 4;
    pub const kConstantToStack: CodeGenerator_MoveType_Type = 5;
}

// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_HandlerInfo {
    /// {handler} is nullptr if the Call should lazy deopt on exceptions.
    pub handler: *mut Label,
    pub pc_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_EffectHandlerInfo {
    pub tag_and_kind: EffectHandlerTagIndex,
    pub handler: *mut Label,
    pub pc_offset: i32,
    pub sig: CanonicalTypeIndex,
}

impl CodeGenerator_EffectHandlerInfo {
    #[inline]
    pub unsafe fn new(
        tag_index: EffectHandlerTagIndex,
        handler: *mut Label,
        pc_offset: i32,
        sig: CanonicalTypeIndex,
    ) -> Self {
        Self { tag_and_kind: tag_index, handler, pc_offset, sig }
    }
}
