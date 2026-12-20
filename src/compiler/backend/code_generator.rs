// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator.cc, src/compiler/backend/code-generator.h

use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{UnwrapIterImplFalse, copy, sort_with_comp};
use crate::lib::deque::{DequeIteratorDeoptimizationExit, DequeRecyclingZoneAllocator, eq};
use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::lib::memory::UniquePtrAssemblerBuffer;
use crate::lib::optional::{OptionalStorageBaseOsrHelper, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_325_VALUE, SOURCE_LOCATION_IMPL_449_VALUE, SOURCE_LOCATION_IMPL_516_VALUE,
    SOURCE_LOCATION_IMPL_715_VALUE, source_location,
};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::swap_ref;
use crate::lib::variant::variant_2;
use crate::lib::vector::{VectorInlinedFunctionHolder, VectorSourcePositionInfo};
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_25, BitFieldBool25, BitFieldFlagsCondition, BitFieldFlagsMode,
    BitFieldI32_23_2, BitFieldI32_25, BitFieldStackCheckKind,
};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::flags::{FlagsFooEnum, bitand_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{
    check, check_eq, check_eq_4, check_not_null, cmp_eq_impl, cmp_eq_impl_13, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::small_vector::SmallVectorMapHandleAllocator;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2, vector_of_ref};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::source_position;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::OptimizedCompilationJob;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::macro_assembler::FrameScope;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilderSafepoint};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::source_position::{
    InliningPosition, SourcePosition, print_source_position, print_source_position_info_vector,
};
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, MoveCycleState};
use crate::src::common::globals::{
    DEOPTIMIZE_KIND_COUNT, DeoptimizeKind, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE,
    SaveFPRegsMode, StubCallMode,
};
use crate::src::compiler::backend::code_generator_impl::{
    DeoptimizationExit, InstructionOperandConverter, OUT_OF_LINE_CODE_VTABLE, OutOfLineCode, OutOfLineCodeVtable,
};
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolverAssembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BRANCH_END_OFFSET_OF_FALSE_BLOCK, BRANCH_END_OFFSET_OF_TRUE_BLOCK,
    CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION, CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION, Constant, ConstantType,
    DeoptimizationEntry, FrameStateDescriptor, GapPosition, ImmediateOperand, Instruction, InstructionBlock,
    InstructionOperand, InstructionSequence, JSToWasmFrameStateDescriptor, LocationOperand, MoveOperands, ReferenceMap,
    RpoNumber, StateValueDescriptor, StateValueList, StateValueListIterator,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, FlagsMode, negate_flags_condition};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call;
use crate::src::copies::base::logging::cmp_eq_impl_code_gen_result;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::deoptimizer::deoptimize_reason::always_preserve_deopt_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_translation_builder::FrameTranslationBuilder;
use crate::src::diagnostics::eh_frame::EhFrameWriter;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_uses_deoptimization_data};
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationLiteral, DeoptimizationLiteralArray};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{DEFAULT_MODE, ProtectedFixedArray, TaggedArrayBaseProtectedFixedArray};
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
use crate::src::objects::tagged::{Tagged, TaggedSmi, TaggedSmiUnionSharedFunctionInfoWrapper, TaggedSmiUnionTrustedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{CanonicalTypeIndex, TypeIndex};
use crate::src::wasm::wasm_deopt_data::{WasmDeoptDataProcessor, WasmDeoptEntry};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};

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
    pub instr: *mut Instruction,
    pub pos: usize,
}

impl InstructionOperandIterator {
    #[inline]
    pub unsafe fn new(instr: *mut Instruction, pos: usize) -> Self { Self { instr, pos } }

    #[inline]
    pub unsafe fn instruction(self) -> *mut Instruction { self.instr }

    #[inline]
    pub unsafe fn advance(this: *mut Self) -> *mut InstructionOperand {
        Instruction::input_at_mut((*this).instr, {
            let v = (*this).pos;
            (*this).pos = v.wrapping_add(1);
            v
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
    pub base: GapResolverAssembler,
    pub zone: *mut Zone,
    pub isolate: *mut Isolate,
    pub frame_access_state: *mut FrameAccessState,
    pub linkage: *mut Linkage,
    pub instructions: *mut InstructionSequence,
    pub unwinding_info_writer: UnwindingInfoWriter,
    pub info: *mut OptimizedCompilationInfo,
    pub labels: *mut Label,
    pub return_label: Label,
    pub current_block: RpoNumber,
    pub start_source_position: SourcePosition,
    pub current_source_position: SourcePosition,
    pub masm: MacroAssembler,
    pub resolver: GapResolver,
    pub safepoints: SafepointTableBuilder,
    pub handlers: ZoneVector<CodeGeneratorHandlerInfo>,
    pub next_deoptimization_id: i32,
    pub deopt_exit_start_offset: i32,
    pub eager_deopt_count: i32,
    pub lazy_deopt_count: i32,
    pub deoptimization_exits: ZoneDeque<*mut DeoptimizationExit>,
    pub protected_deoptimization_literals: ZoneDeque<Handle<TrustedObject>>,
    pub deoptimization_literals: ZoneDeque<DeoptimizationLiteral>,
    pub inlined_function_count: usize,
    pub translations: FrameTranslationBuilder,
    pub handler_table_offset: i32,
    /// Deoptimization exits must be as small as possible, since their count grows
    /// with function size. {jump_deoptimization_entry_labels} is an optimization
    /// to that effect, which extracts the (potentially large) instruction
    /// sequence for the final jump to the deoptimization entry into a single spot
    /// per InstructionStream object. All deopt exits can then near-call to this
    /// label. Note: not used on all architectures.
    pub jump_deoptimization_entry_labels: [Label; DEOPTIMIZE_KIND_COUNT as usize],
    /// The maximal combined height of all frames produced upon deoptimization, and
    /// the maximal number of pushed arguments for function calls. Applied as an
    /// offset to the first stack check of an optimized function.
    pub max_unoptimized_frame_height: usize,
    pub max_pushed_argument_count: usize,
    /// The number of incoming parameters for code using JS linkage (i.e.
    /// JavaScript functions). Only computed during assemble_code.
    pub parameter_count: u16,
    /// ArchCallCFunction could be reached either:
    ///   ArchCallCFunction;
    /// or:
    ///   ArchSaveCallerRegisters;
    ///   ArchCallCFunction;
    ///   ArchRestoreCallerRegisters;
    /// The boolean is used to distinguish the two cases. In the latter case, we
    /// also need to decide if FP registers need to be saved, which is controlled
    /// by fp_mode.
    pub caller_registers_saved: bool,
    pub fp_mode: SaveFPRegsMode,
    pub jump_tables: *mut JumpTable,
    pub ools: *mut OutOfLineCode,
    pub osr_helper: optional<OsrHelper>,
    pub osr_pc_offset: i32,
    pub source_position_table_builder: SourcePositionTableBuilder,
    pub trapping_instructions: ZoneVector<TrappingInstructionData>,
    pub effect_handlers: ZoneVector<EffectHandlerInfo>,
    pub result: CodeGenResult,
    pub block_starts: ZoneVector<i32>,
    pub offsets_info: TurbolizerCodeOffsetsInfo,
    pub instr_starts: ZoneVector<TurbolizerInstructionStartInfo>,
    pub move_cycle: MoveCycleState,
    pub code: MaybeHandle<Code>,
    pub retained_maps: SmallVectorMapHandleAllocator,
    pub debug_name: *const i8,
}

impl CodeGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SmallVectorMapHandleAllocator::destroy(&raw mut (*this).retained_maps);
        ZoneDeque::<DeoptimizationLiteral>::destroy::<32, 32>(&raw mut (*this).deoptimization_literals);
        ZoneDeque::<Handle<TrustedObject>>::destroy::<64, 64>(&raw mut (*this).protected_deoptimization_literals);
        ZoneDeque::<*mut DeoptimizationExit>::destroy::<64, 64>(&raw mut (*this).deoptimization_exits);
        SafepointTableBuilder::destroy(&raw mut (*this).safepoints);
        MacroAssembler::destroy(&raw mut (*this).masm);
        GapResolverAssembler::destroy(this as *mut GapResolverAssembler);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeGenResult {
    Success,
    TooManyDeoptimizationBailouts,
}

pub type CodeGeneratorPushTypeFlag = u32;
impl CodeGenerator {
    pub const IMMEDIATE_PUSH: CodeGeneratorPushTypeFlag = 1;
    pub const REGISTER_PUSH: CodeGeneratorPushTypeFlag = 2;
    pub const STACK_SLOT_PUSH: CodeGeneratorPushTypeFlag = 4;
    pub const SCALAR_PUSH: CodeGeneratorPushTypeFlag = Self::REGISTER_PUSH | Self::STACK_SLOT_PUSH;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveType {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveTypeType {
    RegisterToRegister,
    RegisterToStack,
    StackToRegister,
    StackToStack,
    ConstantToRegister,
    ConstantToStack,
}

// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorHandlerInfo {
    /// {handler} is nullptr if the Call should lazy deopt on exceptions.
    pub handler: *mut Label,
    pub pc_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectHandlerInfo {
    pub tag_and_kind: EffectHandlerTagIndex,
    pub handler: *mut Label,
    pub pc_offset: i32,
    pub sig: CanonicalTypeIndex,
}

impl EffectHandlerInfo {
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

impl CodeGenerator {
    #[inline]
    pub unsafe fn has_background_code(this: *const Self) -> bool { !(*this).code.base.is_null() }

    #[inline]
    pub unsafe fn retained_maps(this: *const Self) -> ConstVector<Handle<Map>> {
        vector_of_2::<
            *const SmallVectorMapHandleAllocator,
            ConstVector<Handle<Map>>,
            *const Handle<Map>,
            SmallVectorMapHandleAllocator,
        >(&raw const (*this).retained_maps)
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> *mut InstructionSequence { (*this).instructions }

    #[inline]
    pub unsafe fn frame_access_state(this: *const Self) -> *mut FrameAccessState { (*this).frame_access_state }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { FrameAccessState::frame((*this).frame_access_state) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *mut Linkage { (*this).linkage }

    #[inline]
    pub unsafe fn get_label(this: *mut Self, rpo: RpoNumber) -> *mut Label { (*this).labels.add(rpo.to_size()) }

    #[inline]
    pub unsafe fn start_source_position(this: *const Self) -> SourcePosition { (*this).start_source_position }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { &raw mut (*this).masm }

    #[inline]
    pub unsafe fn safepoint_table_builder(this: *mut Self) -> *mut SafepointTableBuilder { &raw mut (*this).safepoints }

    #[inline]
    pub unsafe fn handler_table_offset(this: *const Self) -> usize { (*this).handler_table_offset as usize }

    #[inline]
    pub unsafe fn block_starts(this: *const Self) -> *const ZoneVector<i32> { &raw const (*this).block_starts }

    #[inline]
    pub unsafe fn instr_starts(this: *const Self) -> *const ZoneVector<TurbolizerInstructionStartInfo> {
        &raw const (*this).instr_starts
    }

    #[inline]
    pub unsafe fn offsets_info(this: *const Self) -> *const TurbolizerCodeOffsetsInfo {
        &raw const (*this).offsets_info
    }

    pub const BINARY_SEARCH_SWITCH_MINIMAL_CASES: i32 = 4;

    #[inline]
    pub unsafe fn code_kind(this: *const Self) -> CodeKind { OptimizedCompilationInfo::code_kind((*this).info) }

    #[inline]
    pub unsafe fn result(this: *const Self) -> CodeGenResult { (*this).result }

    #[inline]
    pub unsafe fn resolver(this: *mut Self) -> *mut GapResolver { &raw mut (*this).resolver }

    #[inline]
    pub unsafe fn safepoints(this: *mut Self) -> *mut SafepointTableBuilder { &raw mut (*this).safepoints }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn osr_helper(this: *mut Self) -> *mut OsrHelper {
        optional::<OsrHelper>::deref_mut_2(&raw mut (*this).osr_helper)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorVtable {
    pub destroy: unsafe fn(*mut CodeGenerator),
    pub delete: unsafe fn(*mut CodeGenerator),
    pub assemble_move: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, *mut InstructionOperand),
    pub assemble_swap: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, *mut InstructionOperand),
    pub push: unsafe fn(*mut CodeGenerator, *mut InstructionOperand) -> AllocatedOperand,
    pub pop: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, u8),
    pub pop_temp_stack_slots: unsafe fn(*mut CodeGenerator),
    pub move_to_temp_location: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, u8),
    pub move_temp_location_to: unsafe fn(*mut CodeGenerator, *mut InstructionOperand, u8),
    pub set_pending_move: unsafe fn(*mut CodeGenerator, *mut MoveOperands),
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::destroy(this) }
}

pub static CODE_GENERATOR_VTABLE: rt::Const<(rt::VTable<CodeGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGeneratorVtable {
        destroy: CodeGenerator::destroy,
        delete: |p0| unsafe {
            CodeGenerator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assemble_move: CodeGenerator::assemble_move,
        assemble_swap: CodeGenerator::assemble_swap,
        push: CodeGenerator::push,
        pop: |p0, p1, p2| unsafe { CodeGenerator::pop(p0, p1, MachineRepresentation::machine_representation(p2)) },
        pop_temp_stack_slots: CodeGenerator::pop_temp_stack_slots,
        move_to_temp_location: |p0, p1, p2| unsafe {
            CodeGenerator::move_to_temp_location(p0, p1, MachineRepresentation::machine_representation(p2))
        },
        move_temp_location_to: |p0, p1, p2| unsafe {
            CodeGenerator::move_temp_location_to(p0, p1, MachineRepresentation::machine_representation(p2))
        },
        set_pending_move: CodeGenerator::set_pending_move,
    },
},));

pub trait New<T, U, V, W>: Sized {
    unsafe fn new(sig: T, supertype: U, is_final: V, is_shared: W) -> Self;
}

impl New<EffectHandlerTagIndex, *mut Label, i32, CanonicalTypeIndex> for EffectHandlerInfo {
    #[inline(always)]
    unsafe fn new(
        tag_index: EffectHandlerTagIndex,
        handler: *mut Label,
        pc_offset: i32,
        sig: CanonicalTypeIndex,
    ) -> Self {
        EffectHandlerInfo::new(tag_index, handler, pc_offset, sig)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTable {
    pub label: Label,
    pub next: *mut JumpTable,
    pub targets: Vector<*mut Label>,
}

impl JumpTable {
    #[inline]
    pub unsafe fn new(next: *mut Self, targets: Vector<*mut Label>) -> Self {
        Self { label: Label::new(), next, targets }
    }

    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }

    #[inline]
    pub unsafe fn targets(this: *const Self) -> *const Vector<*mut Label> { &raw const (*this).targets }
}

impl CodeGenerator {
    pub unsafe fn construct(
        this: *mut Self,
        codegen_zone: *mut Zone,
        frame: *mut Frame,
        linkage: *mut Linkage,
        instructions: *mut InstructionSequence,
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        osr_helper: optional<OsrHelper>,
        start_source_position: i32,
        jump_opt: *mut JumpOptimizationInfo,
        options: *const AssemblerOptions,
        builtin: Builtin,
        max_unoptimized_frame_height: usize,
        max_pushed_argument_count: usize,
        debug_name: *const i8,
    ) {
        *(this as *mut GapResolverAssembler) = GapResolverAssembler::new();
        (*this).base.vptr = &raw const CODE_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).zone = codegen_zone;
        (*this).isolate = isolate;
        (*this).frame_access_state = std::ptr::null_mut::<FrameAccessState>();
        (*this).linkage = linkage;
        (*this).instructions = instructions;
        UnwindingInfoWriter::construct(&raw mut (*this).unwinding_info_writer, codegen_zone);
        (*this).info = info;
        (*this).labels = Zone::allocate_array::<Label>(
            codegen_zone,
            InstructionSequence::instruction_block_count(instructions) as usize,
        );
        (*this).return_label = Label::new();
        (*this).current_block = RpoNumber::invalid();
        (*this).start_source_position = SourcePosition::new(start_source_position, SourcePosition::NOT_INLINED);
        (*this).current_source_position = SourcePosition::unknown();
        MacroAssembler::construct_zone_assembler_options(
            &raw mut (*this).masm,
            isolate,
            <variant_2<*mut Zone, *mut AccountingAllocator>>::new_2::<*mut *mut Zone>(codegen_zone),
            *options,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
            UniquePtrAssemblerBuffer::new(),
        );
        (*this).resolver = GapResolver::new(this as *mut GapResolverAssembler);
        SafepointTableBuilder::construct(&raw mut (*this).safepoints, codegen_zone);
        (*this).handlers = ZoneVector::<CodeGeneratorHandlerInfo>::new(codegen_zone);
        (*this).next_deoptimization_id = 0;
        (*this).deopt_exit_start_offset = 0;
        (*this).eager_deopt_count = 0;
        (*this).lazy_deopt_count = 0;
        (*this).deoptimization_exits = ZoneDeque::<*mut DeoptimizationExit>::new(codegen_zone);
        (*this).protected_deoptimization_literals = ZoneDeque::<Handle<TrustedObject>>::new(codegen_zone);
        (*this).deoptimization_literals = ZoneDeque::<DeoptimizationLiteral>::new(codegen_zone);
        (*this).inlined_function_count = 0;
        (*this).translations = FrameTranslationBuilder::new(codegen_zone);
        (*this).handler_table_offset = 0;
        rt::construct_array(
            &raw mut (*this).jump_deoptimization_entry_labels as *mut Label,
            rt::len(&raw const (*this).jump_deoptimization_entry_labels),
            |e_1| *e_1 = Label::new(),
        );
        (*this).max_unoptimized_frame_height = max_unoptimized_frame_height;
        (*this).max_pushed_argument_count = max_pushed_argument_count;
        (*this).parameter_count = 0;
        (*this).caller_registers_saved = false;
        (*this).jump_tables = std::ptr::null_mut::<JumpTable>();
        (*this).ools = std::ptr::null_mut::<OutOfLineCode>();
        (*this).osr_helper = osr_helper;
        (*this).osr_pc_offset = -1;
        SourcePositionTableBuilder::construct(
            &raw mut (*this).source_position_table_builder,
            codegen_zone,
            RecordingMode::RECORD_SOURCE_POSITIONS,
        );
        (*this).trapping_instructions = ZoneVector::<TrappingInstructionData>::new(codegen_zone);
        (*this).effect_handlers = ZoneVector::<EffectHandlerInfo>::new(codegen_zone);
        (*this).result = CodeGenResult::Success;
        (*this).block_starts = ZoneVector::<i32>::new(codegen_zone);
        (*this).offsets_info = TurbolizerCodeOffsetsInfo::new();
        (*this).instr_starts = ZoneVector::<TurbolizerInstructionStartInfo>::new(codegen_zone);
        (*this).move_cycle = MoveCycleState::new();
        (*this).code = MaybeHandle::<Code>::new();
        SmallVectorMapHandleAllocator::construct_3(&raw mut (*this).retained_maps);
        (*this).debug_name = debug_name;
        let mut i: i32 = 0;
        while i < InstructionSequence::instruction_block_count(instructions) {
            rt::new_at((*this).labels.offset(i as isize), Label::new());
            i += 1;
        }
        Self::create_frame_access_state(this, frame);
        check_eq_4!(
            OptimizedCompilationInfo::is_osr(info),
            OptionalStorageBaseOsrHelper::has_value_3(&raw const (*this).osr_helper.base.base.base.base.base),
            c"info->is_osr() == osr_helper_.has_value()"
        );
        AssemblerBase::set_jump_optimization_info(&raw mut (*this).masm.base.base.base.base.base, jump_opt);
        let code_kind = OptimizedCompilationInfo::code_kind(info);
        if matches!(
            code_kind,
            CodeKind::WASM_FUNCTION
                | CodeKind::WASM_TO_CAPI_FUNCTION
                | CodeKind::WASM_TO_JS_FUNCTION
                | CodeKind::JS_TO_WASM_FUNCTION
        ) {
            MacroAssemblerBase::set_abort_hard(&raw mut (*this).masm.base.base.base, true);
        }
        MacroAssemblerBase::set_builtin(&raw mut (*this).masm.base.base.base, builtin);
    }

    pub unsafe fn record_trapping_instruction(this: *mut Self, instr_offset: u32) {
        ZoneVector::<TrappingInstructionData>::push_back_move(
            &raw mut (*this).trapping_instructions,
            &mut TrappingInstructionData { instr_offset },
        );
    }

    /// Create the FrameAccessState object. The Frame is immutable from here on.
    pub unsafe fn create_frame_access_state(this: *mut Self, frame: *mut Frame) {
        Self::finish_frame(this, frame);
        (*this).frame_access_state = Zone::make::<FrameAccessState>(Self::zone(this), FrameAccessState::new(frame));
    }

    /// Returns true if an offset should be applied to the given stack check. There
    /// are two reasons that this could happen:
    /// 1. The optimized frame is smaller than the corresponding deoptimized frames
    ///    and an offset must be applied in order to be able to deopt safely.
    /// 2. The current function pushes a large number of arguments to the stack.
    ///    These are not accounted for by the initial frame setup.
    pub unsafe fn should_apply_offset_to_stack_check(
        this: *mut Self,
        instr: *mut Instruction,
        offset: *mut u32,
    ) -> bool {
        let kind = BitFieldStackCheckKind::decode_stack_check_kind(Instruction::opcode(instr));
        if !matches!(kind, StackCheckKind::JSFunctionEntry | StackCheckKind::Wasm) {
            return false;
        }
        *offset = Self::get_stack_check_offset(this);
        let stack_check_offset = *offset;
        stack_check_offset > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as u32
    }

    pub unsafe fn get_stack_check_offset(this: *mut Self) -> u32 {
        if !FrameAccessState::has_frame(Self::frame_access_state(this)) {
            return 0;
        }
        let incoming_parameter_count =
            CallDescriptor::parameter_slot_count(Linkage::get_incoming_descriptor((*this).linkage));
        let optimized_frame_height = (incoming_parameter_count as i32)
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_add(Frame::get_total_frame_slot_count(Self::frame(this)).wrapping_mul(SYSTEM_POINTER_SIZE));
        let signed_max_unoptimized_frame_height = (*this).max_unoptimized_frame_height as i32;
        // The offset is either the delta between the optimized frames and the
        // unoptimized frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes =
            (*this).max_pushed_argument_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize) as u32;
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    pub unsafe fn assemble_deoptimizer_call(this: *mut Self, exit: *mut DeoptimizationExit) -> CodeGenResult {
        let deoptimization_id = DeoptimizationExit::deoptimization_id(exit);
        if deoptimization_id > Deoptimizer::MAX_NUMBER_OF_ENTRIES {
            return CodeGenResult::TooManyDeoptimizationBailouts;
        }
        let deopt_kind = DeoptimizationExit::kind(exit);
        let deoptimization_reason = DeoptimizationExit::reason(exit);
        let jump_deoptimization_entry_label =
            (&raw mut (*this).jump_deoptimization_entry_labels as *mut Label).offset(deopt_kind as isize);
        if matches!(deopt_kind, DeoptimizeKind::Lazy | DeoptimizeKind::LazyAfterFastCall) {
            (*this).lazy_deopt_count = (*this).lazy_deopt_count.wrapping_add(1);
            MacroAssembler::bind_exception_handler(Self::masm(this), DeoptimizationExit::label(exit));
        } else {
            (*this).eager_deopt_count = (*this).eager_deopt_count.wrapping_add(1);
            Assembler::bind(Self::masm(this) as *mut Assembler, DeoptimizationExit::label(exit));
        }
        let target = Deoptimizer::get_deoptimization_entry(deopt_kind);
        MacroAssembler::call_for_deoptimization(
            Self::masm(this),
            target,
            deoptimization_id,
            DeoptimizationExit::label(exit),
            deopt_kind,
            DeoptimizationExit::continue_label(exit),
            jump_deoptimization_entry_label,
        );
        // record_deopt_reason has to be right after the call so that the deopt is
        // associated with the correct pc.
        if OptimizedCompilationInfo::source_positions(Self::info(this))
            || always_preserve_deopt_reason(deoptimization_reason)
        {
            Assembler::record_deopt_reason(
                Self::masm(this) as *mut Assembler,
                deoptimization_reason,
                DeoptimizationExit::node_id(exit),
                DeoptimizationExit::pos(exit),
                deoptimization_id,
            );
        }
        DeoptimizationExit::set_emitted(exit);
        CodeGenResult::Success
    }

    pub unsafe fn maybe_emit_out_of_line_constant_pool(this: *mut Self) {}

    /// Generate native code. After calling assemble_code, call finalize_code to
    /// produce the actual code object. If an error occurs during either phase,
    /// finalize_code returns an empty MaybeHandle.
    /// Does not need to run on main thread.
    pub unsafe fn assemble_code(this: *mut Self) {
        let info = Self::info(this);
        let call_descriptor = Linkage::get_incoming_descriptor(Self::linkage(this));
        // Compute incoming parameter count for code using JS linkage. This will
        // ultimately set the parameter count on the resulting Code object.
        if CallDescriptor::is_js_function_call(call_descriptor) {
            (*this).parameter_count = CallDescriptor::parameter_slot_count(call_descriptor) as u16;
            if Builtins::IsBuiltinId(OptimizedCompilationInfo::builtin(info)) {
                let _cmp = cmp_eq_impl_13::<u16, i32>(
                    (*this).parameter_count,
                    Builtins::GetStackParameterCount(OptimizedCompilationInfo::builtin(info)),
                );
                rt::check!(_cmp, v8_fatal, c"parameter_count_ == Builtins::GetStackParameterCount(info->builtin())");
            } else if OptimizedCompilationInfo::has_bytecode_array(info) {
                let _cmp = cmp_eq_impl(
                    (*this).parameter_count,
                    BytecodeArray::parameter_count(OptimizedCompilationInfo::bytecode_array(info).arrow().arrow()),
                );
                rt::check!(_cmp, v8_fatal, c"parameter_count_ == info->bytecode_array()->parameter_count()");
            }
        }
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done in AssemblePrologue).
        let _frame_scope = rt::scoped(FrameScope::new(Self::masm(this), StackFrame::MANUAL));
        if OptimizedCompilationInfo::source_positions(info) {
            Self::assemble_source_position_source_position(this, Self::start_source_position(this));
        }
        (*this).offsets_info.code_start_register_check =
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        MacroAssembler::code_entry(Self::masm(this));
        // Check that {JAVA_SCRIPT_CALL_CODE_START_REGISTER} has been set correctly.
        if FlagValues::DEBUG_CODE.to_bool() && OptimizedCompilationInfo::called_with_code_start_register(info) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Prologue: check code start register --".as_ptr(),
                    __size: 41,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_516_VALUE.p() }),
            );
            Self::assemble_code_start_register_check(this);
        }
        // Check that {JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER} has been set correctly.
        if FlagValues::DEBUG_CODE.to_bool() && CallDescriptor::is_js_function_call(call_descriptor) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Prologue: check dispatch handle register --".as_ptr(),
                    __size: 46,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_715_VALUE.p() }),
            );
            Self::assemble_dispatch_handle_register_check(this);
        }
        (*this).offsets_info.deopt_check = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // We want to bailout only from JS functions, which are the only ones
        // that are optimized.
        if OptimizedCompilationInfo::is_optimizing(info) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Prologue: check for deoptimization --".as_ptr(),
                    __size: 40,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_325_VALUE.p() }),
            );
            if FlagValues::DEBUG_CODE.to_bool() {
                Self::assert_not_deoptimized(this);
            }
        }
        // Define deoptimization literals for all inlined functions.
        let range = OptimizedCompilationInfo::inlined_functions(info);
        for inlined in
            rt::each(VectorInlinedFunctionHolder::begin(range).__i, VectorInlinedFunctionHolder::end(range).__i)
        {
            if !(*inlined).shared_info.equals(OptimizedCompilationInfo::shared_info(info)) {
                let index = Self::define_deoptimization_literal(
                    this,
                    DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<SharedFunctionInfo>(
                        (*inlined).shared_info,
                    )),
                );
                InlinedFunctionHolder::register_inlined_function_id(inlined, index as usize);
            }
        }
        (*this).inlined_function_count =
            DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::size(&raw const (*this).deoptimization_literals.base);
        UnwindingInfoWriter::set_number_of_instruction_blocks(
            &raw mut (*this).unwinding_info_writer,
            InstructionSequence::instruction_block_count(Self::instructions(this)),
        );
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            ZoneVector::<i32>::assign_usize(
                &raw mut (*this).block_starts,
                ZoneVector::<*mut InstructionBlock>::size(InstructionSequence::instruction_blocks(Self::instructions(
                    this,
                ))),
                &-1,
            );
            ZoneVector::<TurbolizerInstructionStartInfo>::assign_usize(
                &raw mut (*this).instr_starts,
                ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::instructions(this))),
                &TurbolizerInstructionStartInfo {
                    gap_pc_offset: -1,
                    arch_instr_pc_offset: -1,
                    condition_pc_offset: -1,
                },
            );
        }
        // Assemble instructions in assembly order.
        (*this).offsets_info.blocks_start = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        let range_2 = InstructionSequence::ao_blocks(Self::instructions(this));
        for at_2 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_2),
            ZoneVector::<*mut InstructionBlock>::end_const(range_2),
        ) {
            let block = *at_2 as *const InstructionBlock;
            // Align loop headers on vendor recommended boundaries.
            if InstructionBlock::should_align_loop_header(block) {
                Assembler::loop_header_align(Self::masm(this) as *mut Assembler);
            } else if InstructionBlock::should_align_switch_target(block) {
                Assembler::switch_target_align(Self::masm(this) as *mut Assembler);
            } else {
                InstructionBlock::should_align_branch_target(block);
            }
            if OptimizedCompilationInfo::trace_turbo_json(info) {
                *ZoneVector::<i32>::index(
                    &raw mut (*this).block_starts,
                    InstructionBlock::rpo_number(block).to_int() as usize,
                ) = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
            }
            // Bind a label for a block.
            (*this).current_block = InstructionBlock::rpo_number(block);
            UnwindingInfoWriter::begin_instruction_block(
                &raw mut (*this).unwinding_info_writer,
                AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                block,
            );
            if FlagValues::CODE_COMMENTS.to_bool() && !InstructionBlock::omitted_by_jump_threading(block) {
                rt::object!(buffer = basic_ostringstream::construct());
                print_str(
                    basic_ostream::shl_i32(
                        print_str(buffer as *mut basic_ostream, c"-- B".as_ptr()),
                        InstructionBlock::rpo_number(block).to_int(),
                    ),
                    c" start".as_ptr(),
                );
                if InstructionBlock::is_deferred(block) {
                    print_str(buffer as *mut basic_ostream, c" (deferred)".as_ptr());
                }
                if !InstructionBlock::needs_frame(block) {
                    print_str(buffer as *mut basic_ostream, c" (no frame)".as_ptr());
                }
                if InstructionBlock::must_construct_frame(block) {
                    print_str(buffer as *mut basic_ostream, c" (construct frame)".as_ptr());
                }
                if InstructionBlock::must_deconstruct_frame(block) {
                    print_str(buffer as *mut basic_ostream, c" (deconstruct frame)".as_ptr());
                }
                if InstructionBlock::is_loop_header(block) {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(buffer as *mut basic_ostream, c" (loop up to ".as_ptr()),
                            InstructionBlock::loop_end(block).to_int(),
                        ),
                        c")".as_ptr(),
                    );
                }
                if InstructionBlock::loop_header(block).is_valid() {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(buffer as *mut basic_ostream, c" (in loop ".as_ptr()),
                            InstructionBlock::loop_header(block).to_int(),
                        ),
                        c")".as_ptr(),
                    );
                }
                print_str(buffer as *mut basic_ostream, c" --".as_ptr());
                {
                    rt::temp!(t, basic_string<i8>);
                    AssemblerBase::record_comment(
                        Self::masm(this) as *mut AssemblerBase,
                        basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str({
                            basic_ostringstream::str(t.p(), buffer);
                            t.live()
                        })),
                        SourceLocation::new(),
                    );
                }
            }
            FrameAccessState::mark_has_frame(Self::frame_access_state(this), InstructionBlock::needs_frame(block));
            Assembler::bind(Self::masm(this) as *mut Assembler, Self::get_label(this, (*this).current_block));
            if InstructionBlock::must_construct_frame(block) {
                Self::assemble_construct_frame(this);
                // We need to setup the root register after we assemble the prologue, to
                // avoid clobbering callee saved registers in case of C linkage and
                // using the roots.
                // TODO(mtrofin): investigate how we can avoid doing this repeatedly.
                if CallDescriptor::initialize_root_register(call_descriptor) {
                    MacroAssembler::initialize_root_register(Self::masm(this));
                }
            }
            (*this).result = Self::assemble_block(this, block);
            if !matches!((*this).result, CodeGenResult::Success) {
                return;
            }
            UnwindingInfoWriter::end_instruction_block(&raw mut (*this).unwinding_info_writer, block);
        }
        // Assemble all out-of-line code.
        (*this).offsets_info.out_of_line_code = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        if !(*this).ools.is_null() {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"-- Out of line code --".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_449_VALUE.p() }),
            );
            let mut ool = (*this).ools;
            while !ool.is_null() {
                Assembler::bind(Self::masm(this) as *mut Assembler, OutOfLineCode::entry(ool));
                ((**(ool as *const *const OutOfLineCodeVtable)).generate)(ool);
                if (*OutOfLineCode::exit(ool)).is_bound() {
                    Assembler::jmp(Self::masm(this) as *mut Assembler, OutOfLineCode::exit(ool), LabelDistance::Far);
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
        Self::prepare_for_deoptimization_exits(this, &raw mut (*this).deoptimization_exits);
        (*this).deopt_exit_start_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // Assemble deoptimization exits.
        (*this).offsets_info.deoptimization_exits = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        let mut last_updated: i32 = 0;
        // We sort the deoptimization exits here so that the lazy ones will be visited
        // last. We need this as lazy deopts might need additional instructions.
        let cmp = AssembleCodeClosure { _empty: 0 };
        sort_with_comp::<
            DequeIteratorDeoptimizationExit,
            AssembleCodeClosure,
            DequeIteratorDeoptimizationExit,
            (),
            UnwrapIterImplFalse<DequeIteratorDeoptimizationExit>,
        >(
            DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::begin::<64>(
                &raw mut (*this).deoptimization_exits.base,
            ),
            DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::end::<64>(
                &raw mut (*this).deoptimization_exits.base,
            ),
            cmp,
        );
        let mut begin = DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::begin::<64>(
            &raw mut (*this).deoptimization_exits.base,
        );
        let end = DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::end::<64>(
            &raw mut (*this).deoptimization_exits.base,
        );
        while !eq::<*mut DeoptimizationExit>(begin, end) {
            'next: {
                let exit = *begin.deref();
                if DeoptimizationExit::emitted(exit) {
                    break 'next;
                }
                let v = (*this).next_deoptimization_id;
                (*this).next_deoptimization_id = v.wrapping_add(1);
                DeoptimizationExit::set_deoptimization_id(exit, v);
                (*this).result = Self::assemble_deoptimizer_call(this, exit);
                if !matches!((*this).result, CodeGenResult::Success) {
                    return;
                }
                // update_deoptimization_info expects lazy deopts to be visited in pc_offset
                // order, which is always the case since they are added to
                // deoptimization_exits in that order, and the optional sort operation
                // above preserves that order.
                if matches!(DeoptimizationExit::kind(exit), DeoptimizeKind::Lazy)
                    || matches!(DeoptimizationExit::kind(exit), DeoptimizeKind::LazyAfterFastCall)
                {
                    let trampoline_pc = (*DeoptimizationExit::label(exit)).pos();
                    last_updated = SafepointTableBuilder::update_deoptimization_info(
                        Self::safepoints(this),
                        DeoptimizationExit::pc_offset(exit),
                        trampoline_pc,
                        last_updated,
                        DeoptimizationExit::deoptimization_id(exit),
                    );
                }
            }
            DequeIteratorDeoptimizationExit::inc::<64>(&raw mut begin);
        }
        (*this).offsets_info.pools = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // TODO(jgruber): Move all inlined metadata generation into a new,
        // architecture-independent version of finish_code. Currently, this includes
        // the safepoint table, handler table, constant pool, and code comments, in
        // that order.
        Self::finish_code(this);
        (*this).offsets_info.jump_tables = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        // Emit the jump tables.
        if !(*this).jump_tables.is_null() {
            Assembler::align(Self::masm(this) as *mut Assembler, SYSTEM_POINTER_SIZE);
            let mut table = (*this).jump_tables;
            while !table.is_null() {
                Assembler::bind(Self::masm(this) as *mut Assembler, JumpTable::label(table));
                Self::assemble_jump_table(this, *JumpTable::targets(table));
                table = JumpTable::next(table);
            }
        }
        // The PerfJitLogger logs code up until here, excluding the safepoint
        // table. Resolve the unwinding info now so it is aware of the same code
        // size as reported by perf.
        UnwindingInfoWriter::finish(
            &raw mut (*this).unwinding_info_writer,
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
        );
        // Final alignment before starting on the metadata section.
        Assembler::align(Self::masm(this) as *mut Assembler, InstructionStream::METADATA_ALIGNMENT);
        SafepointTableBuilder::emit(
            Self::safepoints(this),
            Self::masm(this) as *mut Assembler,
            Frame::get_total_frame_slot_count(Self::frame(this)),
        );
        // Emit the exception handler table.
        if !ZoneVector::<CodeGeneratorHandlerInfo>::empty(&raw const (*this).handlers) {
            (*this).handler_table_offset = HandlerTable::emit_return_table_start(Self::masm(this) as *mut Assembler);
            let mut i: usize = 0;
            while i < ZoneVector::<CodeGeneratorHandlerInfo>::size(&raw const (*this).handlers) {
                let pos: i32 = if !(*ZoneVector::<CodeGeneratorHandlerInfo>::index(&raw mut (*this).handlers, i))
                    .handler
                    .is_null()
                {
                    (*(*ZoneVector::<CodeGeneratorHandlerInfo>::index(&raw mut (*this).handlers, i)).handler).pos()
                } else {
                    HandlerTable::LAZY_DEOPT
                };
                HandlerTable::emit_return_entry(
                    Self::masm(this) as *mut Assembler,
                    (*ZoneVector::<CodeGeneratorHandlerInfo>::index(&raw mut (*this).handlers, i)).pc_offset,
                    pos,
                );
                i += 1;
            }
        }
        Assembler::finalize_jump_optimization_info(Self::masm(this) as *mut Assembler);
        (*this).result = CodeGenResult::Success;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssembleCodeClosure {
    pub _empty: u8,
}

impl AssembleCodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const DeoptimizationExit, b: *const DeoptimizationExit) -> bool {
        // The deoptimization exits are sorted so that lazy deopt exits appear after
        // eager deopts.
        let a_kind_val: i32 = if matches!(DeoptimizationExit::kind(a), DeoptimizeKind::Eager) { 0 } else { 1 };
        let b_kind_val: i32 = if matches!(DeoptimizationExit::kind(b), DeoptimizeKind::Eager) { 0 } else { 1 };
        if a_kind_val != b_kind_val {
            return a_kind_val < b_kind_val;
        }
        DeoptimizationExit::pc_offset(a) < DeoptimizationExit::pc_offset(b)
    }
}

impl Call<DeoptimizationExit> for AssembleCodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const DeoptimizationExit, b: *const DeoptimizationExit) -> bool {
        AssembleCodeClosure::call(this, a, b)
    }
}

impl CodeGenerator {
    pub unsafe fn assemble_arch_jump(this: *mut Self, target: RpoNumber) {
        if !Self::is_next_in_assembly_order(this, target) {
            Self::assemble_arch_jump_regardless_of_assembly_order(this, target);
        }
    }

    pub unsafe fn get_source_position_table(ret: *mut UniqueArray<u8>, this: *mut Self) {
        SourcePositionTableBuilder::to_source_position_table_vector(
            ret,
            &raw mut (*this).source_position_table_builder,
        );
    }

    pub unsafe fn get_trapping_instructions_data(ret: *mut UniqueArray<u8>, this: *mut Self) {
        unique_copy_of_2::<u8, Vector<u8>, Vector<u8>>(
            ret,
            Vector::<u8>::cast(vector_of::<ZoneVector<TrappingInstructionData>, TrappingInstructionData>(
                &raw mut (*this).trapping_instructions,
            )),
        );
    }

    pub unsafe fn prepare_code_on_background(this: *mut Self, local_isolate: *mut LocalIsolate) {
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        let mut code = Handle::<Code>::new();
        if Self::build_code_object(this, local_isolate).to_handle(&raw mut code) {
            (*this).code = MaybeHandle::<Code>::from_handle::<Code>(LocalHeap::new_persistent_handle_object::<Code>(
                LocalIsolate::heap(local_isolate),
                code,
            ));
            {
                rt::temp!(t, SmallVectorMapHandleAllocator);
                OptimizedCompilationJob::collect_retained_maps(
                    t.p(),
                    DirectHandle::<Code>::from_handle(code),
                    OptimizedCompilationInfo::detach_canonical_handles((*this).info),
                );
                SmallVectorMapHandleAllocator::assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(
                    &raw mut (*this).retained_maps,
                    t.live(),
                );
            }
        }
    }

    pub unsafe fn build_code_object(this: *mut Self, local_isolate: *mut LocalIsolate) -> MaybeHandle<Code> {
        if !matches!((*this).result, CodeGenResult::Success) {
            let object = Self::masm(this) as *mut AssemblerBase;
            AssemblerBase::aborted_code_generation(object);
            return MaybeHandle::new();
        }
        // Allocate the source position table.
        let source_positions = SourcePositionTableBuilder::to_source_position_table_local_isolate(
            &raw mut (*this).source_position_table_builder,
            local_isolate,
        );
        // Allocate and install the code.
        let mut desc = CodeDesc::new();
        Assembler::get_code_with_safepoint_table_builder(
            Self::masm(this) as *mut Assembler,
            local_isolate,
            &raw mut desc,
            Self::safepoints(this) as *mut SafepointTableBuilderBase,
            (*this).handler_table_offset,
        );
        if !UnwindingInfoWriter::eh_frame_writer(&raw mut (*this).unwinding_info_writer).is_null() {
            EhFrameWriter::get_eh_frame(
                UnwindingInfoWriter::eh_frame_writer(&raw mut (*this).unwinding_info_writer),
                &raw mut desc,
            );
        }
        rt::local!(
            builder = CodeBuilder::construct_with_local_isolate(
                local_isolate,
                &raw const desc,
                OptimizedCompilationInfo::code_kind(Self::info(this))
            )
        );
        CodeBuilder::set_osr_offset(
            CodeBuilder::set_profiler_data(
                CodeBuilder::set_stack_slots(
                    CodeBuilder::set_is_turbofanned(CodeBuilder::set_source_position_table(
                        CodeBuilder::set_parameter_count(
                            CodeBuilder::set_inlined_bytecode_size(
                                CodeBuilder::set_builtin(builder, OptimizedCompilationInfo::builtin(Self::info(this))),
                                OptimizedCompilationInfo::inlined_bytecode_size(Self::info(this)),
                            ),
                            (*this).parameter_count,
                        ),
                        source_positions,
                    )),
                    Frame::get_total_frame_slot_count(Self::frame(this)),
                ),
                OptimizedCompilationInfo::profiler_data(Self::info(this)),
            ),
            OptimizedCompilationInfo::osr_offset(Self::info(this)),
        );
        if OptimizedCompilationInfo::function_context_specializing(Self::info(this)) {
            CodeBuilder::set_is_context_specialized(builder);
        }
        if code_kind_uses_deoptimization_data(OptimizedCompilationInfo::code_kind(Self::info(this))) {
            CodeBuilder::set_deoptimization_data(builder, Self::generate_deoptimization_data(this, local_isolate));
        }
        let maybe_code = CodeBuilder::try_build(builder);
        let mut code = Handle::<Code>::new();
        if !maybe_code.to_handle(&raw mut code) {
            let object = Self::masm(this) as *mut AssemblerBase;
            AssemblerBase::aborted_code_generation(object);
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<Code>(code)
    }

    pub unsafe fn finalize_code(this: *mut Self) -> MaybeHandle<Code> {
        let mut code = Handle::<Code>::new();
        if (*this).code.to_handle(&raw mut code) {
            code = handle::<Tagged<Code>, Code>(code.deref(), Self::isolate(this));
        } else if !Self::build_code_object(this, Isolate::main_thread_local_isolate(Self::isolate(this)))
            .to_handle(&raw mut code)
        {
            return MaybeHandle::new();
        }
        if Code::has_source_position_table(code.arrow().arrow()) {
            let logger = Isolate::v8_file_logger(Self::isolate(this));
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::code_line_pos_info_record_event(
                    logger,
                    Code::instruction_start(code.arrow().arrow()),
                    Code::source_position_table(code.arrow().arrow()),
                    JitCodeEventCodeType::JIT_CODE,
                );
            }
        }
        MaybeHandle::from_handle::<Code>(code)
    }

    /// Checks if {block} will appear directly after {current_block} when
    /// assembling code, in which case, a fall-through can be used.
    pub unsafe fn is_next_in_assembly_order(this: *const Self, block: RpoNumber) -> bool {
        InstructionBlock::ao_number(InstructionSequence::instruction_block_at(
            Self::instructions(this),
            (*this).current_block,
        ))
        .is_next(InstructionBlock::ao_number(InstructionSequence::instruction_block_at(
            Self::instructions(this),
            block,
        )))
    }

    /// Record a safepoint with the given pointer map. When pc_offset is 0, then
    /// the current pc is used to define the safepoint. Otherwise the provided
    /// pc_offset is used.
    pub unsafe fn record_safepoint(this: *mut Self, references: *mut ReferenceMap, pc_offset: i32) {
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = SafepointTableBuilder::define_safepoint(
                Self::safepoints(this),
                Self::masm(this) as *mut Assembler,
                pc_offset
            )
        );
        SafepointTableBuilderSafepoint::define_tagged_stack_slots(safepoint, Frame::tagged_slots(Self::frame(this)));
        let frame_header_offset = Frame::get_fixed_slot_count(Self::frame(this));
        let range = ReferenceMap::reference_operands(references);
        for operand in rt::each(
            ZoneVector::<InstructionOperand>::begin_const(range),
            ZoneVector::<InstructionOperand>::end_const(range),
        ) {
            if InstructionOperand::is_stack_slot(operand) {
                let index = LocationOperand::cast_instruction_operand(operand).index();
                // We might index values in the fixed part of the frame (i.e. the
                // closure pointer or the context pointer); these are not spill slots
                // and therefore don't work with the SafepointTable currently, but
                // we also don't need to worry about them, since the GC has special
                // knowledge about those fields anyway.
                if index < frame_header_offset {
                    continue;
                }
                SafepointTableBuilderSafepoint::define_tagged_stack_slot(safepoint, index);
            }
        }
    }

    /// In special cases (such as stack checks before initializing the frame),
    /// tagged slots are not yet initialized and hence not safe to visit, so any
    /// safepoints should not include them.
    pub unsafe fn record_safepoint_without_tagged_slots(this: *mut Self) {
        {
            rt::temp!(t, SafepointTableBuilderSafepoint);
            SafepointTableBuilder::define_safepoint(
                t.p(),
                Self::safepoints(this),
                Self::masm(this) as *mut Assembler,
                0,
            );
            t.live();
        }
    }

    /// Check if a heap object can be materialized by loading from a heap root,
    /// which is cheaper on some platforms than materializing the actual heap
    /// object constant.
    pub unsafe fn is_materializable_from_root(
        this: *mut Self,
        object: Handle<HeapObject>,
        index_return: *mut RootIndex,
    ) -> bool {
        if !Self::isolate(this).is_null() {
            return RootsTable::is_root_handle(Isolate::roots_table(Self::isolate(this)), object, index_return)
                && RootsTable::is_immortal_immovable(*index_return);
        }
        false
    }

    /// Assemble instructions for the specified block.
    pub unsafe fn assemble_block(this: *mut Self, block: *const InstructionBlock) -> CodeGenResult {
        if InstructionBlock::is_handler(block) {
            MacroAssembler::exception_handler(Self::masm(this));
        }
        let mut i = InstructionBlock::code_start(block);
        while i < InstructionBlock::code_end(block) {
            let result = Self::assemble_instruction(this, i, block);
            if !matches!(result, CodeGenResult::Success) {
                return result;
            }
            i += 1;
        }
        CodeGenResult::Success
    }

    pub unsafe fn is_valid_push(source: InstructionOperand, push_type: FlagsFooEnum) -> bool {
        if source.is_immediate()
            && bitand_4::<CodeGeneratorPushTypeFlag, u32>(push_type, Self::IMMEDIATE_PUSH).to_u32() != 0
        {
            return true;
        }
        if InstructionOperand::is_register(&raw const source)
            && bitand_4::<CodeGeneratorPushTypeFlag, u32>(push_type, Self::REGISTER_PUSH).to_u32() != 0
        {
            return true;
        }
        if InstructionOperand::is_stack_slot(&raw const source)
            && bitand_4::<CodeGeneratorPushTypeFlag, u32>(push_type, Self::STACK_SLOT_PUSH).to_u32() != 0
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
    pub unsafe fn get_push_compatible_moves(
        instr: *mut Instruction,
        push_type: FlagsFooEnum,
        pushes: *mut ZoneVector<*mut MoveOperands>,
    ) {
        ZoneVector::<*mut MoveOperands>::clear(pushes);
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            let inner_pos = GapPosition::gap_position(i as u32);
            let parallel_move = Instruction::get_parallel_move(instr, inner_pos);
            if !parallel_move.is_null() {
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(parallel_move as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(parallel_move as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    let source = *MoveOperands::source_mut(move_);
                    let destination = *MoveOperands::destination_mut(move_);
                    // If there are any moves from slots that will be overridden by pushes,
                    // then the full gap resolver must be used since optimization with
                    // pushes don't participate in the parallel move and might clobber
                    // values needed for the gap resolve.
                    if InstructionOperand::is_any_stack_slot(&raw const source)
                        && LocationOperand::cast_instruction_operand(&raw const source).index()
                            >= FIRST_PUSH_COMPATIBLE_INDEX
                    {
                        ZoneVector::<*mut MoveOperands>::clear(pushes);
                        return;
                    }
                    // TODO(danno): Right now, only consider moves from the FIRST gap for
                    // pushes. Theoretically, we could extract pushes for both gaps (there
                    // are cases where this happens), but the logic for that would also have
                    // to check to make sure that non-memory inputs to the pushes from the
                    // LAST gap don't get clobbered in the FIRST gap.
                    if i == GapPosition::FIRST_GAP_POSITION as i32 {
                        if InstructionOperand::is_stack_slot(&raw const destination)
                            && LocationOperand::cast_instruction_operand(&raw const destination).index()
                                >= FIRST_PUSH_COMPATIBLE_INDEX
                        {
                            let index = LocationOperand::cast_instruction_operand(&raw const destination).index();
                            if Self::is_valid_push(source, push_type) {
                                if index >= ZoneVector::<*mut MoveOperands>::size(pushes) as i32 {
                                    ZoneVector::<*mut MoveOperands>::resize(pushes, index.wrapping_add(1) as usize);
                                }
                                *ZoneVector::<*mut MoveOperands>::index(pushes, index as usize) = move_;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        // For now, only support a set of continuous pushes at the end of the list.
        let push_count_upper_bound = ZoneVector::<*mut MoveOperands>::size(pushes);
        let mut push_begin = push_count_upper_bound;
        let range = reversed::<
            *mut ZoneVector<*mut MoveOperands>,
            reverse_iterator<*mut *mut MoveOperands>,
            ZoneVector<*mut MoveOperands>,
        >(pushes);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<*mut MoveOperands>(begin, end) {
            let move_ = *begin.deref();
            if move_.is_null() {
                break;
            }
            push_begin = push_begin.wrapping_sub(1);
            reverse_iterator::<*mut *mut MoveOperands>::inc_3(&raw mut begin);
        }
        let push_count = ZoneVector::<*mut MoveOperands>::size(pushes).wrapping_sub(push_begin);
        copy::<*mut *mut MoveOperands, *mut *mut MoveOperands, *mut *mut MoveOperands>(
            ZoneVector::<*mut MoveOperands>::begin(pushes).add(push_begin),
            ZoneVector::<*mut MoveOperands>::begin(pushes).add(push_begin).add(push_count),
            ZoneVector::<*mut MoveOperands>::begin(pushes),
        );
        ZoneVector::<*mut MoveOperands>::resize(pushes, push_count);
    }
}

pub const FIRST_PUSH_COMPATIBLE_INDEX: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl MoveType {
    // Detect what type of move or swap needs to be performed. Note that these
    // functions do not take into account the representation (Tagged, FP,
    // ...etc).

    pub unsafe fn infer_move(source: *mut InstructionOperand, destination: *mut InstructionOperand) -> MoveTypeType {
        if (*source).is_constant() {
            if InstructionOperand::is_any_register(destination) {
                return MoveTypeType::ConstantToRegister;
            } else {
                return MoveTypeType::ConstantToStack;
            }
        }
        if InstructionOperand::is_any_register(source) {
            if InstructionOperand::is_any_register(destination) {
                MoveTypeType::RegisterToRegister
            } else {
                MoveTypeType::RegisterToStack
            }
        } else if InstructionOperand::is_any_register(destination) {
            MoveTypeType::StackToRegister
        } else {
            MoveTypeType::StackToStack
        }
    }

    pub unsafe fn infer_swap(source: *mut InstructionOperand, destination: *mut InstructionOperand) -> MoveTypeType {
        if InstructionOperand::is_any_register(source) {
            if InstructionOperand::is_any_register(destination) {
                MoveTypeType::RegisterToRegister
            } else {
                MoveTypeType::RegisterToStack
            }
        } else {
            MoveTypeType::StackToStack
        }
    }
}

impl CodeGenerator {
    /// Compute branch info from given instruction. Returns a valid rpo number
    /// if the branch is redundant, the returned rpo number point to the target
    /// basic block.
    pub unsafe fn compute_branch_info(
        this: *mut Self,
        branch: *mut BranchInfo,
        mut condition: FlagsCondition,
        instr: *mut Instruction,
    ) -> RpoNumber {
        // Assemble a branch after this instruction.
        let mut i = InstructionOperandConverter::new(this, instr);
        let mut true_rpo = InstructionOperandConverter::input_rpo(
            &raw mut i,
            Instruction::input_count(instr).wrapping_sub(BRANCH_END_OFFSET_OF_TRUE_BLOCK),
        );
        let mut false_rpo = InstructionOperandConverter::input_rpo(
            &raw mut i,
            Instruction::input_count(instr).wrapping_sub(BRANCH_END_OFFSET_OF_FALSE_BLOCK),
        );
        if true_rpo.eq(false_rpo) {
            return true_rpo;
        }
        if Self::is_next_in_assembly_order(this, true_rpo)
            || InstructionBlock::is_loop_header_in_assembly_order(InstructionSequence::instruction_block_at(
                Self::instructions(this),
                false_rpo,
            ))
        {
            // true block is next, can fall through if condition negated.
            // false block is loop header, can save one jump if condition negated.
            swap_ref::<RpoNumber>(&raw mut true_rpo, &raw mut false_rpo);
            condition = negate_flags_condition(condition);
        }
        (*branch).condition = condition;
        (*branch).true_label = Self::get_label(this, true_rpo);
        (*branch).false_label = Self::get_label(this, false_rpo);
        (*branch).hinted = BitFieldBool25::decode::<{ BitFieldBool25::MASK_BOOL }>(Instruction::opcode(instr));
        (*branch).fallthru = Self::is_next_in_assembly_order(this, false_rpo);
        RpoNumber::invalid()
    }

    /// Assemble code for the specified instruction.
    pub unsafe fn assemble_instruction(
        this: *mut Self,
        instruction_index: i32,
        block: *const InstructionBlock,
    ) -> CodeGenResult {
        let instr = InstructionSequence::instruction_at(Self::instructions(this), instruction_index);
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::index(
                &raw mut (*this).instr_starts,
                instruction_index as usize,
            ))
            .gap_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        let mut first_unused_stack_slot: i32 = 0;
        let mode = BitFieldFlagsMode::decode_flags_mode(Instruction::opcode(instr));
        if !matches!(mode, FlagsMode::Flags_trap) {
            Self::assemble_source_position(this, instr);
        }
        let adjust_stack = Self::get_slot_above_sp_before_tail_call(this, instr, &raw mut first_unused_stack_slot);
        if adjust_stack {
            Self::assemble_tail_call_before_gap(this, instr, first_unused_stack_slot);
        }
        if Instruction::opcode(instr) == ArchOpcode::ArchNop as u32
            && ZoneVector::<RpoNumber>::empty(InstructionBlock::successors_const(block))
            && InstructionBlock::code_end(block).wrapping_sub(InstructionBlock::code_start(block)) == 1
        {
            // When the frame-less dummy end block in Turbofan contains a Phi node,
            // don't attempt to access spill slots.
            // TODO(dmercadier): When the switch to Turboshaft is complete, this
            // will no longer be required.
        } else {
            Self::assemble_gaps(this, instr);
        }
        if adjust_stack {
            Self::assemble_tail_call_after_gap(this, instr, first_unused_stack_slot);
        }
        if Instruction::is_jump(instr) && InstructionBlock::must_deconstruct_frame(block) {
            Self::assemble_deconstruct_frame(this);
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::index(
                &raw mut (*this).instr_starts,
                instruction_index as usize,
            ))
            .arch_instr_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        // Assemble architecture-specific code for the instruction.
        let result = Self::assemble_arch_instruction(this, instr);
        if !matches!(result, CodeGenResult::Success) {
            return result;
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            (*ZoneVector::<TurbolizerInstructionStartInfo>::index(
                &raw mut (*this).instr_starts,
                instruction_index as usize,
            ))
            .condition_pc_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        }
        let mut condition = BitFieldFlagsCondition::decode_flags_condition(Instruction::opcode(instr));
        match mode {
            FlagsMode::Flags_branch | FlagsMode::Flags_conditional_branch => {
                if matches!(mode, FlagsMode::Flags_conditional_branch) {
                    let i = InstructionOperandConverter::new(this, instr);
                    condition = FlagsCondition::flags_condition(
                        i.to_constant(Instruction::input_at_mut(
                            instr,
                            Instruction::input_count(instr).wrapping_sub(CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION),
                        ))
                        .to_int64() as u8,
                    );
                }
                let mut branch = rt::room!(BranchInfo);
                let target = Self::compute_branch_info(this, &raw mut branch, condition, instr);
                if target.is_valid() {
                    // redundant branch.
                    if !Self::is_next_in_assembly_order(this, target) {
                        Self::assemble_arch_jump(this, target);
                    }
                    return CodeGenResult::Success;
                }
                if matches!(mode, FlagsMode::Flags_branch) {
                    // Assemble architecture-specific branch.
                    Self::assemble_arch_branch(this, instr, &raw mut branch);
                } else {
                    Self::assemble_arch_conditional_branch(this, instr, &raw mut branch);
                }
            }
            FlagsMode::Flags_deoptimize => {
                // Assemble a conditional eager deoptimization after this instruction.
                let frame_state_offset = BitFieldI32_25::decode_u32::<
                    { BitFieldI32_25::MASK_I32 },
                    { BIT_FIELD_SHIFT_25 },
                >(Instruction::opcode(instr)) as usize;
                let immediate_args_count = BitFieldI32_23_2::decode_u32::<
                    { BitFieldI32_23_2::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(Instruction::opcode(instr)) as usize;
                let exit = Self::add_deoptimization_exit(this, instr, frame_state_offset, immediate_args_count);
                let mut branch = rt::room!(BranchInfo);
                branch.condition = condition;
                branch.true_label = DeoptimizationExit::label(exit);
                branch.false_label = DeoptimizationExit::continue_label(exit);
                branch.hinted = true;
                branch.fallthru = true;
                Self::assemble_arch_deopt_branch(this, instr, &raw mut branch);
                Assembler::bind(Self::masm(this) as *mut Assembler, DeoptimizationExit::continue_label(exit));
            }
            FlagsMode::Flags_set => {
                // Assemble a boolean materialization after this instruction.
                Self::assemble_arch_boolean(this, instr, condition);
            }
            FlagsMode::Flags_select => {
                Self::assemble_arch_select(this, instr, condition);
            }
            FlagsMode::Flags_trap => {
                Self::assemble_arch_trap(this, instr, condition);
            }
            FlagsMode::Flags_conditional_trap => {
                let i = InstructionOperandConverter::new(this, instr);
                condition = FlagsCondition::flags_condition(
                    i.to_constant(Instruction::input_at_mut(
                        instr,
                        Instruction::input_count(instr).wrapping_sub(CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION),
                    ))
                    .to_int64() as u8,
                );
                Self::assemble_arch_conditional_trap(this, instr, condition);
            }
            FlagsMode::Flags_none => {}
        }
        CodeGenResult::Success
    }

    pub unsafe fn assemble_source_position(this: *mut Self, instr: *mut Instruction) {
        let mut source_position = SourcePosition::unknown();
        if Instruction::is_nop(instr) && Instruction::are_moves_redundant(instr) {
            return;
        }
        if !InstructionSequence::get_source_position(Self::instructions(this), instr, &raw mut source_position) {
            return;
        }
        Self::assemble_source_position_source_position(this, source_position);
    }

    pub unsafe fn assemble_source_position_source_position(this: *mut Self, source_position: SourcePosition) {
        if source_position::eq(source_position, (*this).current_source_position) {
            return;
        }
        (*this).current_source_position = source_position;
        if !source_position.is_known() {
            return;
        }
        SourcePositionTableBuilder::add_position(
            &raw mut (*this).source_position_table_builder,
            AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase) as usize,
            source_position,
            false,
            true,
        );
        if FlagValues::CODE_COMMENTS.to_bool() {
            let info = Self::info(this);
            if !OptimizedCompilationInfo::is_optimizing(info) {
                if !OptimizedCompilationInfo::is_wasm(info) {
                    return;
                }
            }
            rt::object!(buffer = basic_ostringstream::construct());
            print_str(buffer as *mut basic_ostream, c"-- ".as_ptr());
            // Turbolizer only needs the source position, as it can reconstruct
            // the inlining stack from other information.
            if OptimizedCompilationInfo::trace_turbo_json(info)
                || MacroAssemblerBase::isolate(Self::masm(this) as *const MacroAssemblerBase).is_null()
                || Isolate::concurrent_recompilation_enabled(MacroAssemblerBase::isolate(
                    Self::masm(this) as *const MacroAssemblerBase
                ))
            {
                print_source_position(buffer as *mut basic_ostream, &raw const source_position);
            } else {
                {
                    rt::temp!(t, VectorSourcePositionInfo);
                    SourcePosition::inlining_stack(
                        t.p(),
                        &raw const source_position,
                        MacroAssemblerBase::isolate(Self::masm(this) as *const MacroAssemblerBase),
                        info,
                    );
                    print_source_position_info_vector(buffer as *mut basic_ostream, t.live());
                }
            }
            print_str(buffer as *mut basic_ostream, c" --".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    basic_string_view::<i8, CharTraitsI8>::from_s(<basic_string<i8>>::c_str({
                        basic_ostringstream::str(t.p(), buffer);
                        t.live()
                    })),
                    SourceLocation::new(),
                );
            }
        }
    }

    /// Returns true if a instruction is a tail call that needs to adjust the stack
    /// pointer before execution. The stack slot index to the empty slot above the
    /// adjusted stack pointer is returned in |slot|.
    pub unsafe fn get_slot_above_sp_before_tail_call(this: *mut Self, instr: *mut Instruction, slot: *mut i32) -> bool {
        if Instruction::is_tail_call(instr) {
            let mut g = InstructionOperandConverter::new(this, instr);
            *slot =
                InstructionOperandConverter::input_int32(&raw mut g, Instruction::input_count(instr).wrapping_sub(1));
            return true;
        }
        false
    }

    /// Determines how to call helper stubs depending on the code kind.
    pub unsafe fn determine_stub_call_mode(this: *const Self) -> StubCallMode {
        let code_kind = OptimizedCompilationInfo::code_kind(Self::info(this));
        if matches!(code_kind, CodeKind::WASM_FUNCTION) {
            return StubCallMode::CallWasmRuntimeStub;
        }
        if matches!(code_kind, CodeKind::WASM_TO_CAPI_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION) {
            return StubCallMode::CallBuiltinPointer;
        }
        StubCallMode::CallCodeObject
    }

    pub unsafe fn assemble_gaps(this: *mut Self, instr: *mut Instruction) {
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            let inner_pos = GapPosition::gap_position(i as u32);
            let move_ = Instruction::get_parallel_move(instr, inner_pos);
            if !move_.is_null() {
                GapResolver::resolve(Self::resolver(this), move_);
            }
            i += 1;
        }
    }
}

pub unsafe fn create_inlining_positions(
    info: *mut OptimizedCompilationInfo,
    local_isolate: *mut LocalIsolate,
) -> DirectHandle<TrustedPodArray<InliningPosition>> {
    let inlined_functions = OptimizedCompilationInfo::inlined_functions(info) as *const VectorInlinedFunctionHolder;
    let inlined_functions_len = VectorInlinedFunctionHolder::size(inlined_functions) as u32;
    let inl_positions = TrustedPodArray::<InliningPosition>::make_local_isolate(local_isolate, inlined_functions_len);
    for i in 0..inlined_functions_len {
        PodArrayBase::<InliningPosition, TrustedByteArray>::set(
            inl_positions.arrow().arrow().arrow() as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
            i,
            &raw const (*VectorInlinedFunctionHolder::index_const(inlined_functions, i as usize)).position,
        );
    }
    inl_positions
}

impl CodeGenerator {
    pub unsafe fn generate_deoptimization_data(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
    ) -> Handle<DeoptimizationData> {
        let info = Self::info(this);
        let deopt_count =
            DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::size(&raw const (*this).deoptimization_exits.base)
                as i32;
        if deopt_count == 0 && !OptimizedCompilationInfo::is_osr(info) {
            return DeoptimizationData::empty_local_isolate(local_isolate);
        }
        let data = DeoptimizationData::make_local_isolate(local_isolate, deopt_count);
        let translation_array = FrameTranslationBuilder::to_frame_translation(
            &raw mut (*this).translations,
            LocalIsolate::factory(local_isolate),
        );
        DeoptimizationData::set_frame_translation(data.arrow().arrow(), translation_array.deref());
        DeoptimizationData::set_inlined_function_count(
            data.arrow().arrow(),
            Smi::from_int((*this).inlined_function_count as i32),
        );
        DeoptimizationData::set_optimization_id(
            data.arrow().arrow(),
            Smi::from_int(OptimizedCompilationInfo::optimization_id(info)),
        );
        DeoptimizationData::set_deopt_exit_start(data.arrow().arrow(), Smi::from_int((*this).deopt_exit_start_offset));
        DeoptimizationData::set_eager_deopt_count(data.arrow().arrow(), Smi::from_int((*this).eager_deopt_count));
        DeoptimizationData::set_lazy_deopt_count(data.arrow().arrow(), Smi::from_int((*this).lazy_deopt_count));
        if OptimizedCompilationInfo::has_shared_info(info) {
            let sfi_wrapper = FactoryBase::<LocalFactory>::new_shared_function_info_wrapper::<LocalIsolate>(
                LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
                DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(info)),
            );
            DeoptimizationData::set_wrapped_shared_function_info(
                data.arrow().arrow(),
                TaggedSmiUnionSharedFunctionInfoWrapper::from_tagged::<SharedFunctionInfoWrapper>(sfi_wrapper.deref()),
            );
        } else {
            DeoptimizationData::set_wrapped_shared_function_info(
                data.arrow().arrow(),
                TaggedSmiUnionSharedFunctionInfoWrapper::from_tagged_smi(Smi::zero()),
            );
        }
        let protected_deopt_literals_len = DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::size(
            &raw const (*this).protected_deoptimization_literals.base,
        ) as u32;
        let protected_literals =
            DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<LocalFactory>::new_protected_fixed_array::<
                LocalIsolate,
                LocalHeap,
            >(
                LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
                protected_deopt_literals_len,
            ));
        for i in 0..protected_deopt_literals_len {
            let object = *DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::index::<64>(
                &raw mut (*this).protected_deoptimization_literals.base,
                i as usize,
            );
            check!(!object.base.is_null(), c"!object.is_null()");
            TaggedArrayBaseProtectedFixedArray::set_value_protected_fixed_array(
                protected_literals.arrow().arrow().arrow() as *mut TaggedArrayBaseProtectedFixedArray,
                i,
                TaggedSmiUnionTrustedObject::from_tagged::<TrustedObject>(object.deref()),
                DEFAULT_MODE,
            );
        }
        DeoptimizationData::set_protected_literal_array(data.arrow().arrow(), protected_literals.deref());
        let deopt_literals_len =
            DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::size(&raw const (*this).deoptimization_literals.base)
                as u32;
        let literals = FactoryBase::<LocalFactory>::new_deoptimization_literal_array::<LocalIsolate, LocalHeap>(
            LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
            deopt_literals_len,
        );
        for i in 0..deopt_literals_len {
            let object = DeoptimizationLiteral::reify::<LocalIsolate, LocalFactory>(
                DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::index::<32>(
                    &raw mut (*this).deoptimization_literals.base,
                    i as usize,
                ),
                local_isolate,
            );
            check!(!object.is_null(), c"!object.is_null()");
            DeoptimizationLiteralArray::set(literals.arrow().arrow().arrow(), i as i32, object.deref_object());
        }
        DeoptimizationData::set_literal_array(data.arrow().arrow(), literals.deref());
        let inl_pos = create_inlining_positions(info, local_isolate);
        DeoptimizationData::set_inlining_positions(data.arrow().arrow(), inl_pos.deref());
        if OptimizedCompilationInfo::is_osr(info) {
            DeoptimizationData::set_osr_bytecode_offset(
                data.arrow().arrow(),
                Smi::from_int(OptimizedCompilationInfo::osr_offset((*this).info).to_int()),
            );
            DeoptimizationData::set_osr_pc_offset(data.arrow().arrow(), Smi::from_int((*this).osr_pc_offset));
        } else {
            let osr_offset = BytecodeOffset::none();
            DeoptimizationData::set_osr_bytecode_offset(data.arrow().arrow(), Smi::from_int(osr_offset.to_int()));
            DeoptimizationData::set_osr_pc_offset(data.arrow().arrow(), Smi::from_int(-1));
        }
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::index::<64>(
                &raw mut (*this).deoptimization_exits.base,
                i as usize,
            );
            check_not_null!(deoptimization_exit, c"(deoptimization_exit) != nullptr");
            DeoptimizationData::set_bytecode_offset(
                data.arrow().arrow(),
                i,
                DeoptimizationExit::bailout_id(deoptimization_exit),
            );
            DeoptimizationData::set_translation_index(
                data.arrow().arrow(),
                i,
                Smi::from_int(DeoptimizationExit::translation_id(deoptimization_exit)),
            );
            DeoptimizationData::set_pc(
                data.arrow().arrow(),
                i,
                Smi::from_int(DeoptimizationExit::pc_offset(deoptimization_exit)),
            );
        }
        data
    }

    pub unsafe fn generate_wasm_deoptimization_data(ret: *mut UniqueArray<u8>, this: *mut Self) {
        let _cmp = cmp_eq_impl_code_gen_result((*this).result, CodeGenResult::Success);
        rt::check!(_cmp, v8_fatal, c"result_ == kSuccess");
        let deopt_count =
            DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::size(&raw const (*this).deoptimization_exits.base)
                as i32;
        if deopt_count == 0 {
            *ret = <UniqueArray<u8>>::new();
            return;
        }
        // Lazy deopts are not supported in wasm.
        // Wasm doesn't use the JS inlining handling via deopt info.
        let mut deopt_entries = rt::room!(UniqueArray<WasmDeoptEntry>);
        <UniqueArray<WasmDeoptEntry>>::make_wasm_deopt_entry(&raw mut deopt_entries, deopt_count as usize);
        let _deopt_entries = rt::guard(&raw mut deopt_entries);
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::index::<64>(
                &raw mut (*this).deoptimization_exits.base,
                i as usize,
            ) as *const DeoptimizationExit;
            check_not_null!(deoptimization_exit, c"(deoptimization_exit) != nullptr");
            check_eq!(
                i,
                DeoptimizationExit::deoptimization_id(deoptimization_exit),
                c"i == deoptimization_exit->deoptimization_id()"
            );
            *<UniqueArray<WasmDeoptEntry>>::index(&raw const deopt_entries, i as usize) = WasmDeoptEntry {
                bytecode_offset: DeoptimizationExit::bailout_id(deoptimization_exit),
                translation_index: DeoptimizationExit::translation_id(deoptimization_exit),
            };
        }
        let frame_translations = FrameTranslationBuilder::to_frame_translation_wasm(&raw mut (*this).translations);
        WasmDeoptDataProcessor::serialize(
            ret,
            (*this).deopt_exit_start_offset,
            (*this).eager_deopt_count,
            frame_translations,
            vector_of_ref::<UniqueArray<WasmDeoptEntry>, Vector<WasmDeoptEntry>, *mut WasmDeoptEntry>(
                &raw mut deopt_entries,
            ),
            &raw const (*this).deoptimization_literals,
        );
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn generate_wasm_effect_handlers(ret: *mut UniqueArray<u8>, this: *mut Self) {
        let mut size: usize = 0;
        for i in 0..ZoneVector::<EffectHandlerInfo>::size(&raw const (*this).effect_handlers) {
            size = size.wrapping_add(LEBHelper::sizeof_u32v(
                (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).pc_offset as usize,
            ));
            size = size.wrapping_add(LEBHelper::sizeof_u32v(
                (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).tag_and_kind.raw_value()
                    as usize,
            ));
            if !(*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).tag_and_kind.is_switch()
            {
                size = size.wrapping_add(LEBHelper::sizeof_u32v(
                    (*(*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).handler).pos()
                        as usize,
                ));
                size = size.wrapping_add(LEBHelper::sizeof_u32v(
                    (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).sig.base.index
                        as usize,
                ));
            }
        }
        <UniqueArray<u8>>::make(ret, size);
        let _bytes = rt::guard(ret);
        let mut ptr = <UniqueArray<u8>>::data(ret);
        let mut i: usize = 0;
        while i < ZoneVector::<EffectHandlerInfo>::size(&raw const (*this).effect_handlers) {
            LEBHelper::write_u32v(
                &raw mut ptr,
                (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).pc_offset as u32,
            );
            LEBHelper::write_u32v(
                &raw mut ptr,
                (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).tag_and_kind.raw_value(),
            );
            if !(*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).tag_and_kind.is_switch()
            {
                LEBHelper::write_u32v(
                    &raw mut ptr,
                    (*(*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).handler).pos()
                        as u32,
                );
                LEBHelper::write_u32v(
                    &raw mut ptr,
                    (*ZoneVector::<EffectHandlerInfo>::index(&raw mut (*this).effect_handlers, i)).sig.base.index,
                );
            }
            i += 1;
        }
        core::mem::forget(_bytes);
    }

    /// Adds a jump table that is emitted after the actual code.  Returns label
    /// pointing to the beginning of the table.  {targets} is assumed to be static
    /// or zone allocated.
    pub unsafe fn add_jump_table(this: *mut Self, targets: Vector<*mut Label>) -> *mut Label {
        (*this).jump_tables = Zone::make::<JumpTable>(Self::zone(this), JumpTable::new((*this).jump_tables, targets));
        JumpTable::label((*this).jump_tables)
    }

    // ===========================================================================
    // ================== Deoptimization table construction. =====================
    // ===========================================================================

    pub unsafe fn record_call_position(this: *mut Self, instr: *mut Instruction) {
        let needs_frame_state = Instruction::has_call_descriptor_flag(instr, CallDescriptorFlag::NeedsFrameState);
        Self::record_safepoint(this, Instruction::reference_map(instr), 0);
        let i = InstructionOperandConverter::new(this, instr);
        let mut index = (Instruction::input_count(instr) as i32).wrapping_sub(1);
        if Instruction::has_call_descriptor_flag(instr, CallDescriptorFlag::HasEffectHandler) {
            let num_handlers = i.to_constant(Instruction::input_at_mut(instr, index as usize)).to_int32();
            // Start from the first handler, order matters.
            let mut handler_idx = index.wrapping_sub(3i32.wrapping_mul(num_handlers));
            while handler_idx < index {
                let mut tag_index: EffectHandlerTagIndex = {
                    let mut v = rt::room!(EffectHandlerTagIndex);
                    *v.tag_and_kind() = i
                        .to_constant(Instruction::input_at_mut(instr, handler_idx.wrapping_add(2) as usize))
                        .to_int32() as u32;
                    v
                };
                if !tag_index.is_switch() {
                    let mut sig = CanonicalTypeIndex {
                        base: TypeIndex {
                            index: i
                                .to_constant(Instruction::input_at_mut(instr, (handler_idx + 1) as usize))
                                .to_int32() as u32,
                        },
                    };
                    let handler_rpo =
                        i.to_constant(Instruction::input_at_mut(instr, handler_idx as usize)).to_rpo_number();
                    ZoneVector::<EffectHandlerInfo>::emplace_back_ref::<
                        EffectHandlerTagIndex,
                        *mut Label,
                        i32,
                        CanonicalTypeIndex,
                    >(
                        &raw mut (*this).effect_handlers,
                        &raw mut tag_index,
                        &mut Self::get_label(this, handler_rpo),
                        &mut AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                        &raw mut sig,
                    );
                } else {
                    ZoneVector::<EffectHandlerInfo>::emplace_back_mutrtcvoid(
                        &raw mut (*this).effect_handlers,
                        &raw mut tag_index,
                        &mut std::ptr::null_mut::<rt::c_void>(),
                        &mut AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase),
                        &mut CanonicalTypeIndex::invalid(),
                    );
                }
                handler_idx = handler_idx.wrapping_add(3);
            }
            index = index.wrapping_sub(3i32.wrapping_mul(num_handlers)).wrapping_sub(1);
        }
        if Instruction::has_call_descriptor_flag(instr, CallDescriptorFlag::HasExceptionHandler) {
            let handler_input = i.to_constant(Instruction::input_at_mut(instr, index as usize));
            index = index.wrapping_sub(1);
            if matches!(handler_input.type_(), ConstantType::RpoNumber) {
                let handler_rpo = handler_input.to_rpo_number();
                ZoneVector::<CodeGeneratorHandlerInfo>::push_back_move(
                    &raw mut (*this).handlers,
                    &mut CodeGeneratorHandlerInfo {
                        handler: Self::get_label(this, handler_rpo),
                        pc_offset: AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
                    },
                );
            } else {
                // We should lazy deopt on throw.
                ZoneVector::<CodeGeneratorHandlerInfo>::push_back_move(
                    &raw mut (*this).handlers,
                    &mut CodeGeneratorHandlerInfo {
                        handler: std::ptr::null_mut::<Label>(),
                        pc_offset: AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
                    },
                );
            }
        }
        if needs_frame_state {
            Self::record_deopt_info(
                this,
                instr,
                AssemblerBase::pc_offset_for_safepoint(Self::masm(this) as *const AssemblerBase),
            );
        }
    }

    pub unsafe fn record_deopt_info(this: *mut Self, instr: *mut Instruction, pc_offset: i32) {
        // If the frame state is present, it starts at argument 1 - after
        // the code address.
        let frame_state_offset: usize = 1;
        let descriptor =
            DeoptimizationEntry::descriptor(Self::get_deoptimization_entry(this, instr, frame_state_offset));
        Self::build_translation(
            this,
            instr,
            pc_offset,
            frame_state_offset,
            0,
            FrameStateDescriptor::state_combine(descriptor),
        );
    }

    pub unsafe fn define_protected_deoptimization_literal(this: *mut Self, object: Handle<TrustedObject>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize)
            < DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::size(
                &raw const (*this).protected_deoptimization_literals.base,
            )
        {
            if (*DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::index::<64>(
                &raw mut (*this).protected_deoptimization_literals.base,
                i as usize,
            ))
            .equals(object)
            {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::push_back::<64>(
            &raw mut (*this).protected_deoptimization_literals.base,
            &raw const object,
        );
        i as i32
    }

    pub unsafe fn define_deoptimization_literal(this: *mut Self, literal: DeoptimizationLiteral) -> i32 {
        literal.validate();
        let mut i: u32 = 0;
        while (i as usize)
            < DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::size(
                &raw const (*this).deoptimization_literals.base,
            )
        {
            (*DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::index::<32>(
                &raw mut (*this).deoptimization_literals.base,
                i as usize,
            ))
            .validate();
            if DeoptimizationLiteral::eq(
                DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::index::<32>(
                    &raw mut (*this).deoptimization_literals.base,
                    i as usize,
                ),
                &raw const literal,
            ) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        DequeRecyclingZoneAllocator::<DeoptimizationLiteral>::push_back::<32>(
            &raw mut (*this).deoptimization_literals.base,
            &raw const literal,
        );
        i as i32
    }

    pub unsafe fn has_protected_deoptimization_literal(this: *const Self, object: Handle<TrustedObject>) -> bool {
        let mut i: u32 = 0;
        while (i as usize)
            < DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::size(
                &raw const (*this).protected_deoptimization_literals.base,
            )
        {
            if (*DequeRecyclingZoneAllocator::<Handle<TrustedObject>>::index_const(
                &raw const (*this).protected_deoptimization_literals.base,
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

    pub unsafe fn get_deoptimization_entry(
        this: *mut Self,
        instr: *mut Instruction,
        frame_state_offset: usize,
    ) -> *const DeoptimizationEntry {
        let mut i = InstructionOperandConverter::new(this, instr);
        let state_id = InstructionOperandConverter::input_int32(&raw mut i, frame_state_offset);
        InstructionSequence::get_deoptimization_entry(Self::instructions(this), state_id)
    }

    pub unsafe fn translate_state_value_descriptor(
        this: *mut Self,
        desc: *mut StateValueDescriptor,
        nested: *mut StateValueList,
        iter: *mut InstructionOperandIterator,
    ) {
        if (*desc).is_nested_object() {
            FrameTranslationBuilder::begin_captured_object(
                &raw mut (*this).translations,
                StateValueList::size(nested) as i32,
            );
            let mut begin = StateValueList::begin(nested);
            let end = StateValueList::end(nested);
            while begin.ne(end) {
                let field = StateValueListIterator::deref(&raw mut begin);
                Self::translate_state_value_descriptor(this, field.desc, field.nested, iter);
                StateValueListIterator::inc(&raw mut begin);
            }
        } else if (*desc).is_arguments_elements() {
            FrameTranslationBuilder::arguments_elements(&raw mut (*this).translations, (*desc).arguments_type());
        } else if (*desc).is_arguments_length() {
            FrameTranslationBuilder::arguments_length(&raw mut (*this).translations);
        } else if (*desc).is_rest_length() {
            FrameTranslationBuilder::rest_length(&raw mut (*this).translations);
        } else if (*desc).is_duplicate() {
            FrameTranslationBuilder::duplicate_object(&raw mut (*this).translations, (*desc).id() as i32);
        } else if (*desc).is_plain() {
            let op = InstructionOperandIterator::advance(iter);
            Self::add_translation_for_operand(this, (*iter).instruction(), op, (*desc).type_());
        } else if (*desc).is_string_concat() {
            FrameTranslationBuilder::string_concat(&raw mut (*this).translations);
            let mut begin = StateValueList::begin(nested);
            let end = StateValueList::end(nested);
            while begin.ne(end) {
                let field = StateValueListIterator::deref(&raw mut begin);
                Self::translate_state_value_descriptor(this, field.desc, field.nested, iter);
                StateValueListIterator::inc(&raw mut begin);
            }
        } else {
            FrameTranslationBuilder::store_optimized_out(&raw mut (*this).translations);
        }
    }

    pub unsafe fn translate_frame_state_descriptor_operands(
        this: *mut Self,
        desc: *mut FrameStateDescriptor,
        iter: *mut InstructionOperandIterator,
    ) {
        let mut index: usize = 0;
        let values = FrameStateDescriptor::get_state_value_descriptors(desc);
        let mut it = StateValueList::begin(values);
        while it.ne(StateValueList::end(values)) {
            Self::translate_state_value_descriptor(
                this,
                StateValueListIterator::deref(&raw mut it).desc,
                StateValueListIterator::deref(&raw mut it).nested,
                iter,
            );
            StateValueListIterator::inc(&raw mut it);
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn build_translation_for_frame_state_descriptor(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        iter: *mut InstructionOperandIterator,
        state_combine: OutputFrameStateCombine,
    ) {
        // Outer-most state must be added to translation first.
        if !FrameStateDescriptor::outer_state(descriptor).is_null() {
            Self::build_translation_for_frame_state_descriptor(
                this,
                FrameStateDescriptor::outer_state(descriptor),
                iter,
                state_combine,
            );
        }
        let mut shared_info = Handle::<SharedFunctionInfo>::new();
        if !FrameStateDescriptor::shared_info(descriptor).to_handle(&raw mut shared_info) {
            if !OptimizedCompilationInfo::has_shared_info(Self::info(this))
                && !matches!(FrameStateDescriptor::type_(descriptor), FrameStateType::LiftoffFunction)
            {
                // Stub with no SharedFunctionInfo.
                return;
            }
            shared_info = OptimizedCompilationInfo::shared_info(Self::info(this));
        }
        let bailout_id = FrameStateDescriptor::bailout_id(descriptor);
        let shared_info_id: i32 = if shared_info.base.is_null() {
            Self::define_deoptimization_literal(this, DeoptimizationLiteral::with_unsigned_bigint64(0))
        } else {
            Self::define_deoptimization_literal(
                this,
                DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<SharedFunctionInfo>(shared_info)),
            )
        };
        rt::check!(
            !shared_info.base.is_null() || (*V8_FLAGS.p()).wasm_deopt.to_bool(),
            v8_fatal,
            c"shared_info.is_null() implies v8_flags.wasm_deopt"
        );
        let height = FrameStateDescriptor::get_height(descriptor) as u32;
        match FrameStateDescriptor::type_(descriptor) {
            FrameStateType::UnoptimizedFunction => {
                let bytecode_array_id = Self::define_protected_deoptimization_literal(
                    this,
                    Handle::<TrustedObject>::from_handle::<BytecodeArray>(
                        FrameStateDescriptor::bytecode_array(descriptor).to_handle_checked(),
                    ),
                );
                let mut return_offset: i32 = 0;
                let mut return_count: i32 = 0;
                if !state_combine.is_output_ignored() {
                    return_offset = state_combine.get_offset_to_poke_at() as i32;
                    return_count = Instruction::output_count((*iter).instruction()) as i32;
                }
                FrameTranslationBuilder::begin_interpreted_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    bytecode_array_id,
                    height,
                    return_offset,
                    return_count,
                );
            }
            FrameStateType::InlinedExtraArguments => {
                FrameTranslationBuilder::begin_inlined_extra_arguments(
                    &raw mut (*this).translations,
                    shared_info_id,
                    height,
                    BytecodeArray::parameter_count(
                        FrameStateDescriptor::bytecode_array(descriptor).to_handle_checked().arrow().arrow(),
                    ) as u32,
                );
            }
            FrameStateType::ConstructCreateStub => {
                FrameTranslationBuilder::begin_construct_create_stub_frame(
                    &raw mut (*this).translations,
                    shared_info_id,
                    height,
                );
            }
            FrameStateType::ConstructInvokeStub => {
                FrameTranslationBuilder::begin_construct_invoke_stub_frame(
                    &raw mut (*this).translations,
                    shared_info_id,
                );
            }
            FrameStateType::BuiltinContinuation => {
                FrameTranslationBuilder::begin_builtin_continuation_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            FrameStateType::WasmInlinedIntoJS => {
                FrameTranslationBuilder::begin_wasm_inlined_into_js_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            FrameStateType::JSToWasmBuiltinContinuation => {
                let js_to_wasm_descriptor = descriptor as *const JSToWasmFrameStateDescriptor;
                FrameTranslationBuilder::begin_js_to_wasm_builtin_continuation_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    height,
                    JSToWasmFrameStateDescriptor::return_kind(js_to_wasm_descriptor),
                );
            }
            FrameStateType::LiftoffFunction => {
                FrameTranslationBuilder::begin_liftoff_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    height,
                    FrameStateDescriptor::get_wasm_function_index(descriptor),
                );
            }
            FrameStateType::JavaScriptBuiltinContinuation => {
                FrameTranslationBuilder::begin_java_script_builtin_continuation_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
            FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                FrameTranslationBuilder::begin_java_script_builtin_continuation_with_catch_frame(
                    &raw mut (*this).translations,
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
        }
        Self::translate_frame_state_descriptor_operands(this, descriptor, iter);
    }

    pub unsafe fn build_translation(
        this: *mut Self,
        instr: *mut Instruction,
        pc_offset: i32,
        mut frame_state_offset: usize,
        immediate_args_count: usize,
        state_combine: OutputFrameStateCombine,
    ) -> *mut DeoptimizationExit {
        let entry = Self::get_deoptimization_entry(this, instr, frame_state_offset);
        let descriptor = DeoptimizationEntry::descriptor(entry);
        frame_state_offset = frame_state_offset.wrapping_add(1);
        let translation_index = FrameTranslationBuilder::begin_translation(
            &raw mut (*this).translations,
            FrameStateDescriptor::get_frame_count(descriptor) as i32,
            FrameStateDescriptor::get_js_frame_count(descriptor) as i32,
            (*DeoptimizationEntry::feedback(entry)).is_valid(),
        );
        if (*DeoptimizationEntry::feedback(entry)).is_valid() {
            let literal = DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<FeedbackVector>(
                (*DeoptimizationEntry::feedback(entry)).vector,
            ));
            let literal_id = Self::define_deoptimization_literal(this, literal);
            FrameTranslationBuilder::add_update_feedback(
                &raw mut (*this).translations,
                literal_id,
                (*DeoptimizationEntry::feedback(entry)).slot.to_int(),
            );
        }
        let mut iter = InstructionOperandIterator::new(instr, frame_state_offset);
        Self::build_translation_for_frame_state_descriptor(this, descriptor, &raw mut iter, state_combine);
        // DEBUG
        let exit = Zone::make::<DeoptimizationExit>(
            Self::zone(this),
            DeoptimizationExit::new(
                (*this).current_source_position,
                FrameStateDescriptor::bailout_id(descriptor),
                translation_index,
                pc_offset,
                DeoptimizationEntry::kind(entry),
                DeoptimizationEntry::reason(entry),
                0,
            ),
        );
        if immediate_args_count != 0 {
            let immediate_args = Zone::make::<ZoneVector<*mut ImmediateOperand>>(
                Self::zone(this),
                ZoneVector::<*mut ImmediateOperand>::new(Self::zone(this)),
            );
            let mut imm_iter = InstructionOperandIterator::new(
                instr,
                frame_state_offset.wrapping_sub(immediate_args_count).wrapping_sub(1),
            );
            for _ in 0..immediate_args_count {
                ZoneVector::<*mut ImmediateOperand>::emplace_back(
                    immediate_args,
                    &mut ImmediateOperand::cast(InstructionOperandIterator::advance(&raw mut imm_iter)),
                );
            }
            DeoptimizationExit::set_immediate_args(exit, immediate_args);
        }
        DequeRecyclingZoneAllocator::<*mut DeoptimizationExit>::push_back::<64>(
            &raw mut (*this).deoptimization_exits.base,
            &raw const exit,
        );
        exit
    }

    pub unsafe fn add_translation_for_operand(
        this: *mut Self,
        instr: *mut Instruction,
        op: *mut InstructionOperand,
        type_: MachineType,
    ) {
        if InstructionOperand::is_stack_slot(op) {
            if matches!(type_.representation(), MachineRepresentation::Bit) {
                FrameTranslationBuilder::store_bool_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else if type_.op_eq(MachineType::Int8())
                || type_.op_eq(MachineType::Int16())
                || type_.op_eq(MachineType::Int32())
            {
                FrameTranslationBuilder::store_int32_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else if type_.op_eq(MachineType::Uint8())
                || type_.op_eq(MachineType::Uint16())
                || type_.op_eq(MachineType::Uint32())
            {
                FrameTranslationBuilder::store_uint32_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else if type_.op_eq(MachineType::Int64()) {
                FrameTranslationBuilder::store_int64_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else if type_.op_eq(MachineType::SignedBigInt64()) {
                FrameTranslationBuilder::store_signed_bigint64_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                FrameTranslationBuilder::store_unsigned_bigint64_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            } else {
                check!(matches!(type_.representation(), MachineRepresentation::Tagged) || matches!(type_.representation(), MachineRepresentation::Compressed), c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                FrameTranslationBuilder::store_stack_slot(
                    &raw mut (*this).translations,
                    (*LocationOperand::cast(op)).index(),
                );
            }
        } else if InstructionOperand::is_fp_stack_slot(op) {
            match type_.representation() {
                MachineRepresentation::Float32 => {
                    FrameTranslationBuilder::store_float_stack_slot(
                        &raw mut (*this).translations,
                        (*LocationOperand::cast(op)).index(),
                    );
                }
                MachineRepresentation::Float64 => {
                    if matches!(type_.semantic(), MachineSemantic::HoleyFloat64) {
                        FrameTranslationBuilder::store_holey_double_stack_slot(
                            &raw mut (*this).translations,
                            (*LocationOperand::cast(op)).index(),
                        );
                    } else {
                        FrameTranslationBuilder::store_double_stack_slot(
                            &raw mut (*this).translations,
                            (*LocationOperand::cast(op)).index(),
                        );
                    }
                }
                MachineRepresentation::Simd128 => {
                    FrameTranslationBuilder::store_simd128_stack_slot(
                        &raw mut (*this).translations,
                        (*LocationOperand::cast(op)).index(),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        } else if InstructionOperand::is_register(op) {
            let mut converter = InstructionOperandConverter::new(this, instr);
            if matches!(type_.representation(), MachineRepresentation::Bit) {
                FrameTranslationBuilder::store_bool_register(&raw mut (*this).translations, converter.to_register(op));
            } else if type_.op_eq(MachineType::Int8())
                || type_.op_eq(MachineType::Int16())
                || type_.op_eq(MachineType::Int32())
            {
                FrameTranslationBuilder::store_int32_register(&raw mut (*this).translations, converter.to_register(op));
            } else if type_.op_eq(MachineType::Uint8())
                || type_.op_eq(MachineType::Uint16())
                || type_.op_eq(MachineType::Uint32())
            {
                FrameTranslationBuilder::store_uint32_register(
                    &raw mut (*this).translations,
                    converter.to_register(op),
                );
            } else if type_.op_eq(MachineType::Int64()) {
                FrameTranslationBuilder::store_int64_register(&raw mut (*this).translations, converter.to_register(op));
            } else if type_.op_eq(MachineType::SignedBigInt64()) {
                FrameTranslationBuilder::store_signed_bigint64_register(
                    &raw mut (*this).translations,
                    converter.to_register(op),
                );
            } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                FrameTranslationBuilder::store_unsigned_bigint64_register(
                    &raw mut (*this).translations,
                    converter.to_register(op),
                );
            } else {
                check!(matches!(type_.representation(), MachineRepresentation::Tagged) || matches!(type_.representation(), MachineRepresentation::Compressed), c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                FrameTranslationBuilder::store_register(&raw mut (*this).translations, converter.to_register(op));
            }
        } else if InstructionOperand::is_fp_register(op) {
            let mut converter = InstructionOperandConverter::new(this, instr);
            match type_.representation() {
                MachineRepresentation::Float32 => {
                    FrameTranslationBuilder::store_float_register(
                        &raw mut (*this).translations,
                        InstructionOperandConverter::to_float_register(&raw mut converter, op),
                    );
                }
                MachineRepresentation::Float64 => {
                    if matches!(type_.semantic(), MachineSemantic::HoleyFloat64) {
                        FrameTranslationBuilder::store_holey_double_register(
                            &raw mut (*this).translations,
                            InstructionOperandConverter::to_double_register(&raw mut converter, op),
                        );
                    } else {
                        FrameTranslationBuilder::store_double_register(
                            &raw mut (*this).translations,
                            InstructionOperandConverter::to_double_register(&raw mut converter, op),
                        );
                    }
                }
                MachineRepresentation::Simd128 => {
                    FrameTranslationBuilder::store_simd128_register(
                        &raw mut (*this).translations,
                        InstructionOperandConverter::to_simd128_register(&raw mut converter, op),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            check!((*op).is_immediate(), c"op->IsImmediate()");
            let mut converter = InstructionOperandConverter::new(this, instr);
            let constant = converter.to_constant(op);
            let mut literal = DeoptimizationLiteral::new();
            if OptimizedCompilationInfo::is_wasm((*this).info) && (*V8_FLAGS.p()).wasm_deopt.to_bool() {
                match type_.representation() {
                    MachineRepresentation::Word32 => {
                        literal = DeoptimizationLiteral::with_int32(constant.to_int32());
                    }
                    MachineRepresentation::Word64 => {
                        literal = DeoptimizationLiteral::with_signed_bigint64(constant.to_int64());
                    }
                    MachineRepresentation::Float32 => {
                        literal = DeoptimizationLiteral::with_number(constant.to_float32_safe());
                    }
                    MachineRepresentation::Float64 => {
                        literal = DeoptimizationLiteral::with_number_float64(Float64::with_value_double(
                            Constant::to_float64(&raw const constant),
                        ));
                    }
                    MachineRepresentation::Tagged => {
                        let smi = TaggedSmi::with_ptr(constant.to_int64() as usize);
                        literal = DeoptimizationLiteral::with_smi(smi);
                    }
                    _ => {
                        unimplemented!();
                    }
                }
                let literal_id = Self::define_deoptimization_literal(this, literal);
                FrameTranslationBuilder::store_literal(&raw mut (*this).translations, literal_id);
                return;
            }
            match constant.type_() {
                ConstantType::Int32 => {
                    if matches!(type_.representation(), MachineRepresentation::Tagged) {
                        // When pointers are 4 bytes, we can use int32 constants to represent
                        // Smis.
                        let smi = TaggedSmi::with_ptr(constant.to_int32() as usize);
                        literal = DeoptimizationLiteral::with_number_f64(smi.value() as f64);
                    } else if matches!(type_.representation(), MachineRepresentation::Bit) {
                        if constant.to_int32() == 0 {
                            literal = DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<False>(
                                FactoryBase::<Factory>::false_value(
                                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                                ),
                            ));
                        } else {
                            literal = DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<True>(
                                FactoryBase::<Factory>::true_value(
                                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                                ),
                            ));
                        }
                    } else if type_.op_eq(MachineType::Uint32()) {
                        literal = DeoptimizationLiteral::with_number_f64(constant.to_int32() as u32 as f64);
                    } else {
                        literal = DeoptimizationLiteral::with_number_f64(constant.to_int32() as f64);
                    }
                }
                ConstantType::Int64 => {
                    if type_.op_eq(MachineType::SignedBigInt64()) {
                        literal = DeoptimizationLiteral::with_signed_bigint64(constant.to_int64());
                    } else if type_.op_eq(MachineType::UnsignedBigInt64()) {
                        literal = DeoptimizationLiteral::with_unsigned_bigint64(constant.to_int64() as usize);
                    } else if matches!(type_.representation(), MachineRepresentation::Word64) {
                        // TODO(nicohartmann@, chromium:41497374): Disabling this CHECK
                        // because we can see cases where this is violated in unreachable
                        // code. We should re-enable once we have an idea on how to prevent
                        // this from happening.
                        // CHECK_EQ(
                        //     constant.to_int64(),
                        //     static_cast<int64_t>(static_cast<double>(constant.to_int64())));
                        literal = DeoptimizationLiteral::with_number_f64(constant.to_int64() as f64);
                    } else {
                        // When pointers are 8 bytes, we can use int64 constants to represent
                        // Smis.
                        let smi = TaggedSmi::with_ptr(constant.to_int64() as usize);
                        literal = DeoptimizationLiteral::with_number_f64(smi.value() as f64);
                    }
                }
                ConstantType::Float32 => {
                    literal = DeoptimizationLiteral::with_number_f64(constant.to_float32() as f64);
                }
                ConstantType::Float64 => {
                    if type_.op_eq(MachineType::HoleyFloat64()) {
                        FrameTranslationBuilder::store_holey_double_literal(
                            &raw mut (*this).translations,
                            Float64::with_value_double(Constant::to_float64(&raw const constant)),
                        );
                    } else {
                        FrameTranslationBuilder::store_double_literal(
                            &raw mut (*this).translations,
                            Float64::with_value_double(Constant::to_float64(&raw const constant)),
                        );
                    }
                    return;
                }
                ConstantType::HeapObject => {
                    literal = DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<HeapObject>(
                        Constant::to_heap_object(&raw const constant),
                    ));
                }
                ConstantType::CompressedHeapObject => {
                    literal = DeoptimizationLiteral::with_object(Handle::<Object>::from_handle::<HeapObject>(
                        Constant::to_heap_object(&raw const constant),
                    ));
                }
                _ => {
                    unreachable!();
                }
            }
            if OptimizedCompilationInfo::function_context_specializing(Self::info(this))
                && literal.is_object(Handle::<Object>::from_handle::<JSFunction>(OptimizedCompilationInfo::closure(
                    Self::info(this),
                )))
            {
                FrameTranslationBuilder::store_js_frame_function(&raw mut (*this).translations);
            } else {
                let literal_id = Self::define_deoptimization_literal(this, literal);
                FrameTranslationBuilder::store_literal(&raw mut (*this).translations, literal_id);
            }
        }
    }

    pub unsafe fn add_deoptimization_exit(
        this: *mut Self,
        instr: *mut Instruction,
        frame_state_offset: usize,
        immediate_args_count: usize,
    ) -> *mut DeoptimizationExit {
        Self::build_translation(
            this,
            instr,
            -1,
            frame_state_offset,
            immediate_args_count,
            OutputFrameStateCombine::ignore(),
        )
    }
}

impl OutOfLineCode {
    pub unsafe fn construct(this: *mut Self, gen_: *mut CodeGenerator) {
        (*this).vptr = &raw const OUT_OF_LINE_CODE_VTABLE.0.0.slots as *const rt::Table;
        (*this).entry = Label::new();
        (*this).exit = Label::new();
        (*this).frame = CodeGenerator::frame(gen_);
        (*this).masm = CodeGenerator::masm(gen_);
        (*this).next = (*gen_).ools;
        (*gen_).ools = this;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const OUT_OF_LINE_CODE_VTABLE.0.0.slots as *const rt::Table;
    }
}
