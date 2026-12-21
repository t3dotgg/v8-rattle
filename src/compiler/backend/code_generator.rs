// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator.cc, src/compiler/backend/code-generator.h

use std::ptr;
use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{UnwrapIterImplFalse, copy, sort_with_comp_2};
use crate::lib::deque::{__deque_iterator, eq};
use crate::lib::iterator::ne;
use crate::lib::memory::{allocator, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::ostream::print_str;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_207_VALUE, SOURCE_LOCATION_IMPL_431_VALUE, SOURCE_LOCATION_IMPL_752_VALUE,
    SOURCE_LOCATION_IMPL_86_VALUE, source_location,
};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{pair, swap_mut};
use crate::lib::variant::variant_3;
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_25, BitField, FlagsConditionField, FlagsModeField};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_eq, check_not_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, vector_of, vector_of_small_vector, vector_of_unique_array};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::source_position;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::OptimizedCompilationJob;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::macro_assembler::FrameScope;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilderSafepoint};
use crate::src::codegen::source_position::{
    InliningPosition, SourcePosition, SourcePositionInfo, print_source_position, print_source_position_info_vector,
};
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, MoveCycleState};
use crate::src::common::globals::{
    DEOPTIMIZE_KIND_COUNT, DeoptimizeKind, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE,
    SaveFPRegsMode, StubCallMode,
};
use crate::src::compiler::backend::code_generator_impl::{
    DeoptimizationExit, InstructionOperandConverter, OUT_OF_LINE_CODE_VTABLE, OutOfLineCode,
};
use crate::src::compiler::backend::gap_resolver::{GapResolver, GapResolverAssembler};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BRANCH_END_OFFSET_OF_FALSE_BLOCK, BRANCH_END_OFFSET_OF_TRUE_BLOCK,
    CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION, CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION, ConstantType,
    DeoptimizationEntry, FrameStateDescriptor, GapPosition, ImmediateOperand, Instruction, InstructionBlock,
    InstructionOperand, InstructionSequence, JSToWasmFrameStateDescriptor, LocationOperand, MoveOperands, ReferenceMap,
    RpoNumber, StateValueDescriptor, StateValueList,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, FlagsMode, negate_flags_condition};
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::osr::OsrHelper;
use crate::src::copies::base::logging::cmp_eq_impl_u16;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::deoptimizer::deoptimize_reason::always_preserve_deopt_reason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_translation_builder::FrameTranslationBuilder;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_uses_deoptimization_data};
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationLiteral};
use crate::src::objects::fixed_array::{DEFAULT_MODE, ProtectedFixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedSmi, TaggedUnion};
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
use crate::src::zone::zone_containers::{IntVector, NewWithSig, ZoneDeque, ZoneMap, ZoneMapLabel, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::compiler::backend::instruction_codes::LAZY_DEOPT_ON_THROW_SENTINEL,
    src::objects::object_predicates::is_smi_smi, src::utils::utils::is_int32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchInfo {
    pub condition: FlagsCondition,
    pub true_label: Ptr<Label>,
    pub false_label: Ptr<Label>,
    /// Whether there a hint that this branch is unlikely to change direction,
    /// such as a WebAssembly hinted branch or a trap.
    pub hinted: bool,
    pub fallthru: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandIterator {
    pub instr: Ptr<Instruction>,
    pub pos: usize,
}

impl InstructionOperandIterator {
    #[inline]
    pub unsafe fn new(instr: Ptr<Instruction>, pos: usize) -> Self { Self { instr, pos } }

    #[inline]
    pub unsafe fn instruction(self) -> Ptr<Instruction> { self.instr }

    #[inline]
    pub unsafe fn advance(&self) -> Ptr<InstructionOperand> {
        self.instr.input_at_mut({
            let v = self.pos;
            self.m().pos = v.wrapping_add(1);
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
    pub zone: Ptr<Zone>,
    pub isolate: Ptr<Isolate>,
    pub frame_access_state: Ptr<FrameAccessState>,
    pub linkage: Ptr<Linkage>,
    pub instructions: Ptr<InstructionSequence>,
    pub unwinding_info_writer: UnwindingInfoWriter,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub labels: Ptr<Label>,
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
    pub deoptimization_exits: ZoneDeque<Ptr<DeoptimizationExit>>,
    pub protected_deoptimization_literals: ZoneDeque<Handle_2<TrustedObject>>,
    pub deoptimization_literals: ZoneDeque<DeoptimizationLiteral>,
    pub retained_constants: ZoneVector<Handle_2<HeapObject>>,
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
    pub jump_tables: Ptr<JumpTable>,
    pub simd128_constants: ZoneMap<pair<usize, usize>, Label>,
    pub simd256_constants: ZoneMapLabel,
    pub ools: Ptr<OutOfLineCode>,
    pub osr_helper: optional_3<OsrHelper>,
    pub osr_pc_offset: i32,
    pub source_position_table_builder: SourcePositionTableBuilder,
    pub trapping_instructions: ZoneVector<TrappingInstructionData>,
    pub effect_handlers: ZoneVector<EffectHandlerInfo>,
    pub result: CodeGenResult,
    pub block_starts: IntVector,
    pub offsets_info: TurbolizerCodeOffsetsInfo,
    pub instr_starts: ZoneVector<TurbolizerInstructionStartInfo>,
    pub move_cycle: MoveCycleState,
    pub code: MaybeHandle<Code>,
    pub retained_maps: SmallVector<Handle_2<Map>, 8>,
    pub debug_name: Ptr<i8>,
}

rt::derives!(CodeGenerator, base: GapResolverAssembler);

impl CodeGenerator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CodeGeneratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.retained_maps.destroy();
        self.simd256_constants.destroy();
        self.simd128_constants.destroy();
        self.deoptimization_literals.destroy::<32, 32>();
        self.protected_deoptimization_literals.destroy::<64, 64>();
        self.deoptimization_exits.destroy::<64, 64>();
        self.safepoints.destroy();
        self.masm.destroy();
        GapResolverAssembler::destroy(self);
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
    pub handler: Ptr<Label>,
    pub pc_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectHandlerInfo {
    pub tag_and_kind: EffectHandlerTagIndex,
    pub handler: Ptr<Label>,
    pub pc_offset: i32,
    pub sig: CanonicalTypeIndex,
}

impl EffectHandlerInfo {
    #[inline]
    pub unsafe fn new(
        tag_index: EffectHandlerTagIndex,
        handler: Ptr<Label>,
        pc_offset: i32,
        sig: CanonicalTypeIndex,
    ) -> Self {
        Self { tag_and_kind: tag_index, handler, pc_offset, sig }
    }
}

impl CodeGenerator {
    #[inline]
    pub unsafe fn has_background_code(&self) -> bool { !self.code.is_null() }

    #[inline]
    pub unsafe fn retained_maps(&self) -> Vector<Handle_2<Map>> { vector_of_small_vector(self.retained_maps.p()) }

    #[inline]
    pub unsafe fn instructions(&self) -> Ptr<InstructionSequence> { self.instructions }

    #[inline]
    pub unsafe fn frame_access_state(&self) -> Ptr<FrameAccessState> { self.frame_access_state }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.frame_access_state.frame() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn linkage(&self) -> Ptr<Linkage> { self.linkage }

    #[inline]
    pub unsafe fn get_label(&self, rpo: RpoNumber) -> Ptr<Label> { self.labels.add(rpo.to_size()) }

    #[inline]
    pub unsafe fn start_source_position(&self) -> SourcePosition { self.start_source_position }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> { self.masm.p() }

    #[inline]
    pub unsafe fn safepoint_table_builder(&self) -> Ptr<SafepointTableBuilder> { self.safepoints.p() }

    #[inline]
    pub unsafe fn handler_table_offset(&self) -> usize { self.handler_table_offset as usize }

    #[inline]
    pub unsafe fn block_starts(&self) -> Ptr<IntVector> { self.block_starts.p() }

    #[inline]
    pub unsafe fn instr_starts(&self) -> Ptr<ZoneVector<TurbolizerInstructionStartInfo>> { self.instr_starts.p() }

    #[inline]
    pub unsafe fn offsets_info(&self) -> Ptr<TurbolizerCodeOffsetsInfo> { self.offsets_info.p() }

    pub const BINARY_SEARCH_SWITCH_MINIMAL_CASES: i32 = 4;

    #[inline]
    pub unsafe fn code_kind(&self) -> CodeKind { self.info.code_kind() }

    #[inline]
    pub unsafe fn result(&self) -> CodeGenResult { self.result }

    #[inline]
    pub unsafe fn resolver(&self) -> Ptr<GapResolver> { self.resolver.p() }

    #[inline]
    pub unsafe fn safepoints(&self) -> Ptr<SafepointTableBuilder> { self.safepoints.p() }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<OptimizedCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn osr_helper(&self) -> Ptr<OsrHelper> { self.osr_helper.deref_mut() }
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
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::destroy(&*this) }
}

pub static CODE_GENERATOR_VTABLE: rt::Const<(rt::VTable<CodeGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeGeneratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assemble_move: |p0, p1, p2| unsafe { (*p0).assemble_move(Ptr::new(p1), Ptr::new(p2)) },
        assemble_swap: |p0, p1, p2| unsafe { (*p0).assemble_swap(Ptr::new(p1), Ptr::new(p2)) },
        push: |p0, p1| unsafe { (*p0).push(Ptr::new(p1)) },
        pop: |p0, p1, p2| unsafe { (*p0).pop(Ptr::new(p1), MachineRepresentation::from_raw(p2)) },
        pop_temp_stack_slots: |p0| unsafe { (*p0).pop_temp_stack_slots() },
        move_to_temp_location: |p0, p1, p2| unsafe {
            (*p0).move_to_temp_location(Ptr::new(p1), MachineRepresentation::from_raw(p2))
        },
        move_temp_location_to: |p0, p1, p2| unsafe {
            (*p0).move_temp_location_to(Ptr::new(p1), MachineRepresentation::from_raw(p2))
        },
        set_pending_move: |p0, p1| unsafe { (*p0).set_pending_move(Ptr::new(p1)) },
    },
},));

rt::forward!(EffectHandlerInfo as NewWithSig<EffectHandlerTagIndex, Ptr<Label>, i32, CanonicalTypeIndex>: new(tag_index: EffectHandlerTagIndex, handler: Ptr<Label>, pc_offset: i32, sig: CanonicalTypeIndex) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTable {
    pub label: Label,
    pub next: Ptr<JumpTable>,
    pub targets: Vector<Ptr<Label>>,
}

impl JumpTable {
    #[inline]
    pub unsafe fn new(next: Ptr<Self>, targets: Vector<Ptr<Label>>) -> Self {
        Self { label: Label::new(), next, targets }
    }

    #[inline]
    pub unsafe fn label(&self) -> Ptr<Label> { self.label.p() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn targets(&self) -> Ptr<Vector<Ptr<Label>>> { self.targets.p() }
}

impl CodeGenerator {
    pub unsafe fn construct(
        &self,
        codegen_zone: Ptr<Zone>,
        frame: Ptr<Frame>,
        linkage: Ptr<Linkage>,
        instructions: Ptr<InstructionSequence>,
        info: Ptr<OptimizedCompilationInfo>,
        isolate: Ptr<Isolate>,
        osr_helper: optional_3<OsrHelper>,
        start_source_position: i32,
        jump_opt: Ptr<JumpOptimizationInfo>,
        options: Ptr<AssemblerOptions>,
        builtin: Builtin,
        max_unoptimized_frame_height: usize,
        max_pushed_argument_count: usize,
        debug_name: Ptr<i8>,
    ) {
        *self.p().cast::<GapResolverAssembler>().m() = GapResolverAssembler::new();
        self.m().vptr = Ptr::new(rt::table!(CODE_GENERATOR_VTABLE));
        self.m().zone = codegen_zone;
        self.m().isolate = isolate;
        self.m().frame_access_state = Ptr::null();
        self.m().linkage = linkage;
        self.m().instructions = instructions;
        self.unwinding_info_writer.construct(codegen_zone);
        self.m().info = info;
        self.m().labels = codegen_zone.allocate_array::<Label>(instructions.instruction_block_count() as usize);
        self.m().return_label = Label::new();
        self.m().current_block = RpoNumber::invalid();
        self.m().start_source_position = SourcePosition::new(start_source_position, SourcePosition::NOT_INLINED);
        self.m().current_source_position = SourcePosition::unknown();
        self.masm.construct_zone_assembler_options(
            isolate,
            variant_3::from_0::<_, Ptr<Ptr<Zone>>>(codegen_zone),
            *options,
            CodeObjectRequired::new(false),
            unique_ptr::new(),
        );
        self.m().resolver = GapResolver::new(self.p().cast());
        self.safepoints.construct(codegen_zone);
        self.m().handlers = ZoneVector::<CodeGeneratorHandlerInfo>::new(codegen_zone);
        self.m().next_deoptimization_id = 0;
        self.m().deopt_exit_start_offset = 0;
        self.m().eager_deopt_count = 0;
        self.m().lazy_deopt_count = 0;
        self.m().deoptimization_exits = ZoneDeque::<Ptr<DeoptimizationExit>>::new(codegen_zone);
        self.m().protected_deoptimization_literals = ZoneDeque::<Handle_2<TrustedObject>>::new(codegen_zone);
        self.m().deoptimization_literals = ZoneDeque::<DeoptimizationLiteral>::new(codegen_zone);
        self.m().retained_constants = ZoneVector::<Handle_2<HeapObject>>::new(codegen_zone);
        self.m().inlined_function_count = 0;
        self.m().translations = FrameTranslationBuilder::new(codegen_zone);
        self.m().handler_table_offset = 0;
        rt::construct_array(
            self.jump_deoptimization_entry_labels.p().cast::<Label>(),
            rt::len(self.jump_deoptimization_entry_labels.p()),
            |e_1| *e_1.m() = Label::new(),
        );
        self.m().max_unoptimized_frame_height = max_unoptimized_frame_height;
        self.m().max_pushed_argument_count = max_pushed_argument_count;
        self.m().parameter_count = 0;
        self.m().caller_registers_saved = false;
        self.m().jump_tables = Ptr::null();
        self.simd128_constants.construct(codegen_zone);
        self.simd256_constants.construct(codegen_zone);
        self.m().ools = Ptr::null();
        self.m().osr_helper = osr_helper;
        self.m().osr_pc_offset = -1;
        self.source_position_table_builder.construct(codegen_zone, RecordingMode::RECORD_SOURCE_POSITIONS);
        self.m().trapping_instructions = ZoneVector::<TrappingInstructionData>::new(codegen_zone);
        self.m().effect_handlers = ZoneVector::<EffectHandlerInfo>::new(codegen_zone);
        self.m().result = CodeGenResult::Success;
        self.m().block_starts = IntVector::new(codegen_zone);
        self.m().offsets_info = TurbolizerCodeOffsetsInfo::new();
        self.m().instr_starts = ZoneVector::<TurbolizerInstructionStartInfo>::new(codegen_zone);
        self.m().move_cycle = MoveCycleState::new();
        self.m().code = MaybeHandle::<Code>::new();
        self.retained_maps.construct();
        self.m().debug_name = debug_name;
        let mut i: i32 = 0;
        while i < instructions.instruction_block_count() {
            rt::new_at(self.labels.offset(i as isize), Label::new());
            i += 1;
        }
        self.create_frame_access_state(frame);
        check_eq!(info.is_osr(), self.osr_helper.base.has_value_2(), c"info->is_osr() == osr_helper_.has_value()");
        self.masm.set_jump_optimization_info(jump_opt);
        let code_kind = info.code_kind();
        if matches!(
            code_kind,
            CodeKind::WASM_FUNCTION
                | CodeKind::WASM_TO_CAPI_FUNCTION
                | CodeKind::WASM_TO_JS_FUNCTION
                | CodeKind::JS_TO_WASM_FUNCTION
        ) {
            self.masm.set_abort_hard(true);
        }
        self.masm.set_builtin(builtin);
    }

    pub unsafe fn record_trapping_instruction(&self, instr_offset: u32) {
        self.trapping_instructions.push_back(Ptr::to(&mut TrappingInstructionData { instr_offset }));
    }

    /// Create the FrameAccessState object. The Frame is immutable from here on.
    pub unsafe fn create_frame_access_state(&self, frame: Ptr<Frame>) {
        self.finish_frame(frame);
        self.m().frame_access_state = self.zone().make(FrameAccessState::new(frame));
    }

    /// Returns true if an offset should be applied to the given stack check. There
    /// are two reasons that this could happen:
    /// 1. The optimized frame is smaller than the corresponding deoptimized frames
    ///    and an offset must be applied in order to be able to deopt safely.
    /// 2. The current function pushes a large number of arguments to the stack.
    ///    These are not accounted for by the initial frame setup.
    pub unsafe fn should_apply_offset_to_stack_check(&self, instr: Ptr<Instruction>, offset: Ptr<u32>) -> bool {
        rt::dcheck!(matches!(instr.arch_opcode(), ArchOpcode::ArchStackPointerGreaterThan));
        let kind = <BitField<StackCheckKind, 23, 2>>::decode(instr.opcode());
        if !matches!(kind, StackCheckKind::JSFunctionEntry | StackCheckKind::Wasm) {
            return false;
        }
        *offset.m() = self.get_stack_check_offset();
        let stack_check_offset = *offset;
        stack_check_offset > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as u32
    }

    pub unsafe fn get_stack_check_offset(&self) -> u32 {
        if !self.frame_access_state().has_frame() {
            rt::dcheck!(self.max_unoptimized_frame_height == 0);
            rt::dcheck!(self.max_pushed_argument_count == 0);
            return 0;
        }
        let incoming_parameter_count = self.linkage.get_incoming_descriptor().parameter_slot_count();
        rt::dcheck!(is_int32(incoming_parameter_count as isize));
        let optimized_frame_height = (incoming_parameter_count as i32)
            .wrapping_mul(SYSTEM_POINTER_SIZE)
            .wrapping_add(self.frame().get_total_frame_slot_count().wrapping_mul(SYSTEM_POINTER_SIZE));
        rt::dcheck!(is_int32(self.max_unoptimized_frame_height as isize));
        let signed_max_unoptimized_frame_height = self.max_unoptimized_frame_height as i32;
        // The offset is either the delta between the optimized frames and the
        // unoptimized frame, or the maximal number of bytes pushed to the stack
        // while preparing for function calls, whichever is bigger.
        let frame_height_delta = signed_max_unoptimized_frame_height.wrapping_sub(optimized_frame_height).max(0) as u32;
        let max_pushed_argument_bytes =
            self.max_pushed_argument_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize) as u32;
        frame_height_delta.max(max_pushed_argument_bytes)
    }

    pub unsafe fn assemble_deoptimizer_call(&self, exit: Ptr<DeoptimizationExit>) -> CodeGenResult {
        let deoptimization_id = exit.deoptimization_id();
        if deoptimization_id > Deoptimizer::MAX_NUMBER_OF_ENTRIES {
            return CodeGenResult::TooManyDeoptimizationBailouts;
        }
        let deopt_kind = exit.kind();
        let deoptimization_reason = exit.reason();
        let jump_deoptimization_entry_label =
            self.jump_deoptimization_entry_labels.p().cast::<Label>().offset(deopt_kind as isize);
        if matches!(deopt_kind, DeoptimizeKind::Lazy | DeoptimizeKind::LazyAfterFastCall) {
            self.m().lazy_deopt_count = self.lazy_deopt_count.wrapping_add(1);
            self.masm().bind_exception_handler(exit.label());
        } else {
            self.m().eager_deopt_count = self.eager_deopt_count.wrapping_add(1);
            self.masm().bind(exit.label());
        }
        let target = Deoptimizer::get_deoptimization_entry(deopt_kind);
        self.masm().call_for_deoptimization(
            target,
            deoptimization_id,
            exit.label(),
            deopt_kind,
            exit.continue_label(),
            jump_deoptimization_entry_label,
        );
        // record_deopt_reason has to be right after the call so that the deopt is
        // associated with the correct pc.
        if self.info().source_positions() || always_preserve_deopt_reason(deoptimization_reason) {
            self.masm().record_deopt_reason(deoptimization_reason, exit.node_id(), exit.pos(), deoptimization_id);
        }
        exit.set_emitted();
        CodeGenResult::Success
    }

    pub unsafe fn maybe_emit_out_of_line_constant_pool(&self) {}

    /// Generate native code. After calling assemble_code, call finalize_code to
    /// produce the actual code object. If an error occurs during either phase,
    /// finalize_code returns an empty MaybeHandle.
    /// Does not need to run on main thread.
    pub unsafe fn assemble_code(&self) {
        let info = self.info();
        let call_descriptor = self.linkage().get_incoming_descriptor();
        rt::dcheck!(
            !(call_descriptor.is_c_function_call() && !matches!(info.code_kind(), CodeKind::BYTECODE_HANDLER))
                || call_descriptor.initialize_root_register()
        );
        // Compute incoming parameter count for code using JS linkage. This will
        // ultimately set the parameter count on the resulting Code object.
        if call_descriptor.is_js_function_call() {
            self.m().parameter_count = call_descriptor.parameter_slot_count() as u16;
            if Builtins::IsBuiltinId(info.builtin()) {
                let _cmp = cmp_eq_impl_u16(self.parameter_count, Builtins::GetStackParameterCount(info.builtin()));
                rt::check!(_cmp, v8_fatal, c"parameter_count_ == Builtins::GetStackParameterCount(info->builtin())");
            } else if info.has_bytecode_array() {
                check_eq!(
                    self.parameter_count,
                    info.bytecode_array().parameter_count(),
                    c"parameter_count_ == info->bytecode_array()->parameter_count()"
                );
            }
        }
        // Open a frame scope to indicate that there is a frame on the stack.  The
        // MANUAL indicates that the scope shouldn't actually generate code to set up
        // the frame (that is done in AssemblePrologue).
        let _frame_scope = rt::scoped(FrameScope::new(self.masm(), StackFrame::MANUAL));
        if info.source_positions() {
            self.assemble_source_position_source_position(self.start_source_position());
        }
        self.m().offsets_info.code_start_register_check = self.masm().pc_offset();
        self.masm().code_entry();
        // Check that {JAVA_SCRIPT_CALL_CODE_START_REGISTER} has been set correctly.
        if FlagValues::DEBUG_CODE.to_value() && info.called_with_code_start_register() {
            self.masm().record_comment(
                string_view::of(c"-- Prologue: check code start register --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_431_VALUE.p() }),
            );
            self.assemble_code_start_register_check();
        }
        // Check that {JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER} has been set correctly.
        if FlagValues::DEBUG_CODE.to_value() && call_descriptor.is_js_function_call() {
            self.masm().record_comment(
                string_view::of(c"-- Prologue: check dispatch handle register --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_207_VALUE.p() }),
            );
            self.assemble_dispatch_handle_register_check();
        }
        self.m().offsets_info.deopt_check = self.masm().pc_offset();
        // We want to bailout only from JS functions, which are the only ones
        // that are optimized.
        if info.is_optimizing() {
            rt::dcheck!(call_descriptor.is_js_function_call());
            self.masm().record_comment(
                string_view::of(c"-- Prologue: check for deoptimization --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_752_VALUE.p() }),
            );
            if FlagValues::DEBUG_CODE.to_value() {
                self.assert_not_deoptimized();
            }
        }
        // Define deoptimization literals for all inlined functions.
        // DCHECK_EQ(0u, deoptimization_literals.size());
        let range = info.inlined_functions();
        for inlined in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            if !inlined.shared_info.equals(info.shared_info()) {
                let index = self.define_deoptimization_literal(DeoptimizationLiteral::with_object(
                    Handle::from_handle(inlined.shared_info),
                ));
                inlined.register_inlined_function_id(index as usize);
            }
        }
        self.m().inlined_function_count = self.deoptimization_literals.size();
        self.unwinding_info_writer.set_number_of_instruction_blocks(self.instructions().instruction_block_count());
        if info.trace_turbo_json() {
            self.block_starts.assign(self.instructions().instruction_blocks().size(), Ptr::to(&mut -1));
            self.instr_starts.assign(
                self.instructions().instructions().size(),
                Ptr::to(&mut TurbolizerInstructionStartInfo {
                    gap_pc_offset: -1,
                    arch_instr_pc_offset: -1,
                    condition_pc_offset: -1,
                }),
            );
        }
        // Assemble instructions in assembly order.
        self.m().offsets_info.blocks_start = self.masm().pc_offset();
        let range_2 = self.instructions().ao_blocks();
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let block = *at_2;
            // Align loop headers on vendor recommended boundaries.
            if block.should_align_loop_header() {
                self.masm().loop_header_align();
            } else if block.should_align_switch_target() {
                self.masm().switch_target_align();
            } else {
                block.should_align_branch_target();
            }
            if info.trace_turbo_json() {
                *self.block_starts.index_mut(block.rpo_number().to_int() as usize).m() = self.masm().pc_offset();
            }
            // Bind a label for a block.
            self.m().current_block = block.rpo_number();
            self.unwinding_info_writer.begin_instruction_block(self.masm().pc_offset(), block);
            if FlagValues::CODE_COMMENTS.to_value() && !block.omitted_by_jump_threading() {
                rt::object!(buffer = ostringstream::construct());
                print_str(print_str(buffer.cast(), c"-- B".p()).shl_i32(block.rpo_number().to_int()), c" start".p());
                if block.is_deferred() {
                    print_str(buffer.cast(), c" (deferred)".p());
                }
                if !block.needs_frame() {
                    print_str(buffer.cast(), c" (no frame)".p());
                }
                if block.must_construct_frame() {
                    print_str(buffer.cast(), c" (construct frame)".p());
                }
                if block.must_deconstruct_frame() {
                    print_str(buffer.cast(), c" (deconstruct frame)".p());
                }
                if block.is_loop_header() {
                    print_str(
                        print_str(buffer.cast(), c" (loop up to ".p()).shl_i32(block.loop_end().to_int()),
                        c")".p(),
                    );
                }
                if block.loop_header().is_valid() {
                    print_str(
                        print_str(buffer.cast(), c" (in loop ".p()).shl_i32(block.loop_header().to_int()),
                        c")".p(),
                    );
                }
                print_str(buffer.cast(), c" --".p());
                rt::temp!(t, string);
                self.masm().record_comment(
                    string_view::from_value(
                        ({
                            buffer.str(t.p());
                            t.live()
                        })
                        .c_str(),
                    ),
                    SourceLocation::new(),
                );
            }
            self.frame_access_state().mark_has_frame(block.needs_frame());
            self.masm().bind(self.get_label(self.current_block));
            if block.must_construct_frame() {
                rt::dcheck!(self.frame_access_state().has_frame());
                self.assemble_construct_frame();
                // We need to setup the root register after we assemble the prologue, to
                // avoid clobbering callee saved registers in case of C linkage and
                // using the roots.
                // TODO(mtrofin): investigate how we can avoid doing this repeatedly.
                if call_descriptor.initialize_root_register() {
                    self.masm().initialize_root_register();
                }
            }
            self.m().result = self.assemble_block(block);
            if !matches!(self.result, CodeGenResult::Success) {
                return;
            }
            self.unwinding_info_writer.end_instruction_block(block);
        }
        // Assemble all out-of-line code.
        self.m().offsets_info.out_of_line_code = self.masm().pc_offset();
        if !self.ools.is_null() {
            self.masm().record_comment(
                string_view::of(c"-- Out of line code --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_86_VALUE.p() }),
            );
            let mut ool = self.ools;
            while !ool.is_null() {
                self.masm().bind(ool.entry());
                ool.generate();
                if ool.exit().is_bound() {
                    self.masm().jmp(ool.exit(), LabelDistance::Far);
                }
                ool = ool.next();
            }
        }
        // This nop operation is needed to ensure that the trampoline is not
        // confused with the pc of the call before deoptimization.
        // The test regress/regress-259 is an example of where we need it.
        self.masm().nop();
        // For some targets, we must make sure that constant and veneer pools are
        // emitted before emitting the deoptimization exits.
        self.prepare_for_deoptimization_exits(self.deoptimization_exits.p());
        self.m().deopt_exit_start_offset = self.masm().pc_offset();
        // Assemble deoptimization exits.
        self.m().offsets_info.deoptimization_exits = self.masm().pc_offset();
        let mut last_updated: i32 = 0;
        // We sort the deoptimization exits here so that the lazy ones will be visited
        // last. We need this as lazy deopts might need additional instructions.
        let cmp = |a: Ptr<DeoptimizationExit>, b: Ptr<DeoptimizationExit>| -> bool {
            // The deoptimization exits are sorted so that lazy deopt exits appear after
            // eager deopts.
            let a_kind_val: i32 = if matches!(a.kind(), DeoptimizeKind::Eager) { 0 } else { 1 };
            let b_kind_val: i32 = if matches!(b.kind(), DeoptimizeKind::Eager) { 0 } else { 1 };
            rt::dcheck!(
                !(a_kind_val == 1)
                    || (matches!(a.kind(), DeoptimizeKind::Lazy)
                        || matches!(a.kind(), DeoptimizeKind::LazyAfterFastCall))
            );
            rt::dcheck!(
                !(b_kind_val == 1)
                    || (matches!(b.kind(), DeoptimizeKind::Lazy)
                        || matches!(b.kind(), DeoptimizeKind::LazyAfterFastCall))
            );
            if a_kind_val != b_kind_val {
                return a_kind_val < b_kind_val;
            }
            a.pc_offset() < b.pc_offset()
        };
        sort_with_comp_2::<
            _,
            _,
            __deque_iterator<Ptr<DeoptimizationExit>>,
            UnwrapIterImplFalse<__deque_iterator<Ptr<DeoptimizationExit>>>,
        >(self.deoptimization_exits.begin_mut(), self.deoptimization_exits.end_mut::<64>(), cmp);
        let begin = self.deoptimization_exits.begin_mut();
        let end = self.deoptimization_exits.end_mut::<64>();
        while !eq(begin, end) {
            'next: {
                let exit = *begin.deref();
                if exit.emitted() {
                    break 'next;
                }
                exit.set_deoptimization_id({
                    let v = self.next_deoptimization_id;
                    self.m().next_deoptimization_id = v.wrapping_add(1);
                    v
                });
                self.m().result = self.assemble_deoptimizer_call(exit);
                if !matches!(self.result, CodeGenResult::Success) {
                    return;
                }
                // update_deoptimization_info expects lazy deopts to be visited in pc_offset
                // order, which is always the case since they are added to
                // deoptimization_exits in that order, and the optional sort operation
                // above preserves that order.
                if matches!(exit.kind(), DeoptimizeKind::Lazy)
                    || matches!(exit.kind(), DeoptimizeKind::LazyAfterFastCall)
                {
                    let trampoline_pc = exit.label().pos();
                    last_updated = self.safepoints().update_deoptimization_info(
                        exit.pc_offset(),
                        trampoline_pc,
                        last_updated,
                        exit.deoptimization_id(),
                    );
                }
            }
            begin.inc::<64>();
        }
        self.m().offsets_info.pools = self.masm().pc_offset();
        // TODO(jgruber): Move all inlined metadata generation into a new,
        // architecture-independent version of finish_code. Currently, this includes
        // the safepoint table, handler table, constant pool, and code comments, in
        // that order.
        self.finish_code();
        self.m().offsets_info.jump_tables = self.masm().pc_offset();
        // Emit the jump tables.
        if !self.jump_tables.is_null() {
            self.masm().align(SYSTEM_POINTER_SIZE);
            let mut table = self.jump_tables;
            while !table.is_null() {
                self.masm().bind(table.label());
                self.assemble_jump_table(*table.targets());
                table = table.next();
            }
        }
        self.assemble_retained_constants();
        // The PerfJitLogger logs code up until here, excluding the safepoint
        // table. Resolve the unwinding info now so it is aware of the same code
        // size as reported by perf.
        self.unwinding_info_writer.finish(self.masm().pc_offset());
        // Final alignment before starting on the metadata section.
        self.masm().align(InstructionStream::METADATA_ALIGNMENT);
        self.safepoints().emit(self.masm().cast(), self.frame().get_total_frame_slot_count());
        // Emit the exception handler table.
        if !self.handlers.empty() {
            self.m().handler_table_offset = HandlerTable::emit_return_table_start(self.masm().cast());
            let mut i: usize = 0;
            while i < self.handlers.size() {
                let pos: i32 = if !self.handlers.index_mut(i).handler.is_null() {
                    self.handlers.index_mut(i).handler.pos()
                } else {
                    HandlerTable::LAZY_DEOPT
                };
                HandlerTable::emit_return_entry(self.masm().cast(), self.handlers.index_mut(i).pc_offset, pos);
                i += 1;
            }
        }
        self.masm().finalize_jump_optimization_info();
        self.m().result = CodeGenResult::Success;
    }

    pub unsafe fn assemble_arch_jump(&self, target: RpoNumber) {
        if !self.is_next_in_assembly_order(target) {
            self.assemble_arch_jump_regardless_of_assembly_order(target);
        }
    }

    pub unsafe fn get_source_position_table(&self, ret: Ptr<UniqueArray<u8>>) {
        self.source_position_table_builder.to_source_position_table_vector(ret);
    }

    pub unsafe fn get_trapping_instructions_data(&self, ret: Ptr<UniqueArray<u8>>) {
        unique_copy_of::<_, _, Vector<u8>>(
            ret,
            Vector::<u8>::cast::<TrappingInstructionData>(vector_of(self.trapping_instructions.p())),
        );
    }

    pub unsafe fn prepare_code_on_background(&self, local_isolate: Ptr<LocalIsolate>) {
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        let mut code = Handle_2::<Code>::new();
        if self.build_code_object(local_isolate).to_handle(code.p()) {
            self.m().code =
                MaybeHandle::<Code>::from_handle(local_isolate.heap_mut().new_persistent_handle_object(code));
            rt::object!(
                SmallVector<Handle_2<Map>, 8>,
                t = OptimizedCompilationJob::collect_retained_maps(
                    <DirectHandle<Code>>::from_handle(code),
                    self.info.detach_canonical_handles()
                )
            );
            self.retained_maps.assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(t);
        }
    }

    pub unsafe fn build_code_object(&self, local_isolate: Ptr<LocalIsolate>) -> MaybeHandle<Code> {
        if !matches!(self.result, CodeGenResult::Success) {
            self.masm().aborted_code_generation();
            return MaybeHandle::new();
        }
        // Allocate the source position table.
        let source_positions = self.source_position_table_builder.to_source_position_table_local_isolate(local_isolate);
        // Allocate and install the code.
        let mut desc = CodeDesc::new();
        self.masm().get_code_with_safepoint_table_builder(
            local_isolate,
            desc.p(),
            self.safepoints().cast(),
            self.handler_table_offset,
        );
        if !self.unwinding_info_writer.eh_frame_writer().is_null() {
            self.unwinding_info_writer.eh_frame_writer().get_eh_frame(desc.p());
        }
        rt::local!(
            builder = CodeBuilder::construct_with_local_isolate(local_isolate, desc.p(), self.info().code_kind())
        );
        builder
            .set_builtin(self.info().builtin())
            .set_inlined_bytecode_size(self.info().inlined_bytecode_size())
            .set_parameter_count(self.parameter_count)
            .set_source_position_table(source_positions)
            .set_is_turbofanned()
            .set_stack_slots(self.frame().get_total_frame_slot_count())
            .set_profiler_data(self.info().profiler_data())
            .set_osr_offset(self.info().osr_offset());
        if self.info().function_context_specializing() {
            builder.set_is_context_specialized();
        }
        if code_kind_uses_deoptimization_data(self.info().code_kind()) {
            builder.set_deoptimization_data(self.generate_deoptimization_data(local_isolate));
            rt::dcheck!(self.info().has_bytecode_array() || matches!(self.info().code_kind(), CodeKind::WASM_FUNCTION));
        }
        let maybe_code = builder.try_build();
        let mut code = Handle_2::<Code>::new();
        if !maybe_code.to_handle(code.p()) {
            self.masm().aborted_code_generation();
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(code)
    }

    pub unsafe fn finalize_code(&self) -> MaybeHandle<Code> {
        let mut code = Handle_2::<Code>::new();
        if self.code.to_handle(code.p()) {
            code = handle::<_, Handle_2<Code>>(code.deref(), self.isolate());
        } else if !self.build_code_object(self.isolate().main_thread_local_isolate()).to_handle(code.p()) {
            return MaybeHandle::new();
        }
        if code.has_source_position_table() {
            let logger = self.isolate().v8_file_logger();
            if logger.is_listening_to_code_events() {
                logger.code_line_pos_info_record_event(
                    code.instruction_start(),
                    code.source_position_table(),
                    JitCodeEventCodeType::JIT_CODE,
                );
            }
        }
        MaybeHandle::from_handle(code)
    }

    /// Checks if {block} will appear directly after {current_block} when
    /// assembling code, in which case, a fall-through can be used.
    pub unsafe fn is_next_in_assembly_order(&self, block: RpoNumber) -> bool {
        self.instructions()
            .instruction_block_at_mut(self.current_block)
            .ao_number()
            .is_next(self.instructions().instruction_block_at_mut(block).ao_number())
    }

    /// Record a safepoint with the given pointer map. When pc_offset is 0, then
    /// the current pc is used to define the safepoint. Otherwise the provided
    /// pc_offset is used.
    pub unsafe fn record_safepoint(&self, references: Ptr<ReferenceMap>, pc_offset: i32) {
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = self.safepoints().define_safepoint(self.masm().cast(), pc_offset)
        );
        safepoint.define_tagged_stack_slots(self.frame().tagged_slots());
        let frame_header_offset = self.frame().get_fixed_slot_count();
        let range = references.reference_operands();
        for operand in rt::each(range.begin(), range.end()) {
            if operand.is_stack_slot() {
                let index = LocationOperand::cast_instruction_operand(operand).index();
                rt::dcheck!(0 <= index);
                // We might index values in the fixed part of the frame (i.e. the
                // closure pointer or the context pointer); these are not spill slots
                // and therefore don't work with the SafepointTable currently, but
                // we also don't need to worry about them, since the GC has special
                // knowledge about those fields anyway.
                if index < frame_header_offset {
                    continue;
                }
                safepoint.define_tagged_stack_slot(index);
            }
        }
    }

    /// In special cases (such as stack checks before initializing the frame),
    /// tagged slots are not yet initialized and hence not safe to visit, so any
    /// safepoints should not include them.
    pub unsafe fn record_safepoint_without_tagged_slots(&self) {
        rt::object!(SafepointTableBuilderSafepoint, t = self.safepoints().define_safepoint(self.masm().cast(), 0));
    }

    /// Check if a heap object can be materialized by loading from a heap root,
    /// which is cheaper on some platforms than materializing the actual heap
    /// object constant.
    pub unsafe fn is_materializable_from_root(
        &self,
        object: Handle_2<HeapObject>,
        index_return: Ptr<RootIndex>,
    ) -> bool {
        if !self.isolate().is_null() {
            return self.isolate().roots_table().is_root_handle(object, index_return)
                && RootsTable::is_immortal_immovable(*index_return);
        }
        false
    }

    /// Assemble instructions for the specified block.
    pub unsafe fn assemble_block(&self, block: Ptr<InstructionBlock>) -> CodeGenResult {
        if block.is_handler() {
            self.masm().exception_handler();
        }
        let mut i = block.code_start();
        while i < block.code_end() {
            let result = self.assemble_instruction(i, block);
            if !matches!(result, CodeGenResult::Success) {
                return result;
            }
            i += 1;
        }
        CodeGenResult::Success
    }

    pub unsafe fn is_valid_push(source: InstructionOperand, push_type: Flags<u32, u32, u32>) -> bool {
        if source.is_immediate() && bitand_4(push_type, Self::IMMEDIATE_PUSH).to_mask_type() != 0 {
            return true;
        }
        if source.is_register() && bitand_4(push_type, Self::REGISTER_PUSH).to_mask_type() != 0 {
            return true;
        }
        if source.is_stack_slot() && bitand_4(push_type, Self::STACK_SLOT_PUSH).to_mask_type() != 0 {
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
        instr: Ptr<Instruction>,
        push_type: Flags<u32, u32, u32>,
        pushes: Ptr<ZoneVector<Ptr<MoveOperands>>>,
    ) {
        pushes.clear();
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            let inner_pos = GapPosition::from_raw(i as u32);
            let parallel_move = instr.get_parallel_move_mut(inner_pos);
            if !parallel_move.is_null() {
                for move_ in rt::values(parallel_move.begin_mut(), parallel_move.end_mut()) {
                    let source = *move_.source_mut();
                    let destination = *move_.destination_mut();
                    // If there are any moves from slots that will be overridden by pushes,
                    // then the full gap resolver must be used since optimization with
                    // pushes don't participate in the parallel move and might clobber
                    // values needed for the gap resolve.
                    if source.is_any_stack_slot()
                        && LocationOperand::cast_instruction_operand(source.p()).index() >= FIRST_PUSH_COMPATIBLE_INDEX
                    {
                        pushes.clear();
                        return;
                    }
                    // TODO(danno): Right now, only consider moves from the FIRST gap for
                    // pushes. Theoretically, we could extract pushes for both gaps (there
                    // are cases where this happens), but the logic for that would also have
                    // to check to make sure that non-memory inputs to the pushes from the
                    // LAST gap don't get clobbered in the FIRST gap.
                    if i == GapPosition::FIRST_GAP_POSITION as i32 {
                        if destination.is_stack_slot()
                            && LocationOperand::cast_instruction_operand(destination.p()).index()
                                >= FIRST_PUSH_COMPATIBLE_INDEX
                        {
                            let index = LocationOperand::cast_instruction_operand(destination.p()).index();
                            if Self::is_valid_push(source, push_type) {
                                if index >= pushes.size() as i32 {
                                    pushes.resize_usize(index.wrapping_add(1) as usize);
                                }
                                *pushes.index_mut(index as usize).m() = move_;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        // For now, only support a set of continuous pushes at the end of the list.
        let push_count_upper_bound = pushes.size();
        let mut push_begin = push_count_upper_bound;
        let range = reversed(pushes);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let move_ = *begin.deref();
            if move_.is_null() {
                break;
            }
            push_begin = push_begin.wrapping_sub(1);
            begin.inc();
        }
        let push_count = pushes.size().wrapping_sub(push_begin);
        copy::<_, _, Ptr<MoveOperands>>(
            pushes.begin_mut().add(push_begin),
            pushes.begin_mut().add(push_begin).add(push_count),
            pushes.begin_mut(),
        );
        pushes.resize_usize(push_count);
    }
}

pub const FIRST_PUSH_COMPATIBLE_INDEX: i32 = RETURN_ADDRESS_STACK_SLOT_COUNT;

impl MoveType {
    // Detect what type of move or swap needs to be performed. Note that these
    // functions do not take into account the representation (Tagged, FP,
    // ...etc).

    pub unsafe fn infer_move(source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) -> MoveTypeType {
        if source.is_constant() {
            if destination.is_any_register() {
                return MoveTypeType::ConstantToRegister;
            } else {
                rt::dcheck!(destination.is_any_stack_slot());
                return MoveTypeType::ConstantToStack;
            }
        }
        rt::dcheck!(LocationOperand::cast_mut(source).is_compatible(LocationOperand::cast_mut(destination)));
        if source.is_any_register() {
            if destination.is_any_register() { MoveTypeType::RegisterToRegister } else { MoveTypeType::RegisterToStack }
        } else if destination.is_any_register() {
            MoveTypeType::StackToRegister
        } else {
            MoveTypeType::StackToStack
        }
    }

    pub unsafe fn infer_swap(source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) -> MoveTypeType {
        rt::dcheck!(LocationOperand::cast_mut(source).is_compatible(LocationOperand::cast_mut(destination)));
        if source.is_any_register() {
            if destination.is_any_register() { MoveTypeType::RegisterToRegister } else { MoveTypeType::RegisterToStack }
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
        &self,
        branch: Ptr<BranchInfo>,
        mut condition: FlagsCondition,
        instr: Ptr<Instruction>,
    ) -> RpoNumber {
        // Assemble a branch after this instruction.
        let i = InstructionOperandConverter::new(self.p(), instr);
        let mut true_rpo = i.input_rpo(instr.input_count().wrapping_sub(BRANCH_END_OFFSET_OF_TRUE_BLOCK));
        let mut false_rpo = i.input_rpo(instr.input_count().wrapping_sub(BRANCH_END_OFFSET_OF_FALSE_BLOCK));
        if true_rpo.eq(false_rpo) {
            return true_rpo;
        }
        if self.is_next_in_assembly_order(true_rpo)
            || self.instructions().instruction_block_at_mut(false_rpo).is_loop_header_in_assembly_order()
        {
            // true block is next, can fall through if condition negated.
            // false block is loop header, can save one jump if condition negated.
            swap_mut(true_rpo.p(), false_rpo.p());
            condition = negate_flags_condition(condition);
        }
        branch.m().condition = condition;
        branch.m().true_label = self.get_label(true_rpo);
        branch.m().false_label = self.get_label(false_rpo);
        branch.m().hinted = <BitField<bool, 25, 1>>::decode::<{ <BitField<bool, 25, 1>>::MASK_BOOL }>(instr.opcode());
        branch.m().fallthru = self.is_next_in_assembly_order(false_rpo);
        RpoNumber::invalid()
    }

    /// Assemble code for the specified instruction.
    pub unsafe fn assemble_instruction(&self, instruction_index: i32, block: Ptr<InstructionBlock>) -> CodeGenResult {
        let instr = self.instructions().instruction_at(instruction_index);
        if self.info().trace_turbo_json() {
            self.instr_starts.index_mut(instruction_index as usize).m().gap_pc_offset = self.masm().pc_offset();
        }
        let mut first_unused_stack_slot: i32 = 0;
        let mode = FlagsModeField::decode(instr.opcode());
        if !matches!(mode, FlagsMode::Flags_trap) {
            self.assemble_source_position(instr);
        }
        let adjust_stack = self.get_slot_above_sp_before_tail_call(instr, first_unused_stack_slot.p());
        if adjust_stack {
            self.assemble_tail_call_before_gap(instr, first_unused_stack_slot);
        }
        if instr.opcode() == ArchOpcode::ArchNop as u32
            && block.successors().empty()
            && block.code_end().wrapping_sub(block.code_start()) == 1
        {
            // When the frame-less dummy end block in Turbofan contains a Phi node,
            // don't attempt to access spill slots.
            // TODO(dmercadier): When the switch to Turboshaft is complete, this
            // will no longer be required.
        } else {
            self.assemble_gaps(instr);
        }
        if adjust_stack {
            self.assemble_tail_call_after_gap(instr, first_unused_stack_slot);
        }
        rt::dcheck!(
            !block.must_deconstruct_frame()
                || (instr != self.instructions().instruction_at(block.last_instruction_index())
                    || instr.is_ret()
                    || instr.is_jump())
        );
        if instr.is_jump() && block.must_deconstruct_frame() {
            self.assemble_deconstruct_frame();
        }
        if self.info().trace_turbo_json() {
            self.instr_starts.index_mut(instruction_index as usize).m().arch_instr_pc_offset = self.masm().pc_offset();
        }
        // Assemble architecture-specific code for the instruction.
        let result = self.assemble_arch_instruction(instr);
        if !matches!(result, CodeGenResult::Success) {
            return result;
        }
        if self.info().trace_turbo_json() {
            self.instr_starts.index_mut(instruction_index as usize).m().condition_pc_offset = self.masm().pc_offset();
        }
        let mut condition = FlagsConditionField::decode(instr.opcode());
        match mode {
            FlagsMode::Flags_branch | FlagsMode::Flags_conditional_branch => {
                if matches!(mode, FlagsMode::Flags_conditional_branch) {
                    let i = InstructionOperandConverter::new(self.p(), instr);
                    condition =
                        FlagsCondition::from_raw(
                            i.to_constant(instr.input_at_mut(
                                instr.input_count().wrapping_sub(CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION),
                            ))
                            .to_int64() as u8,
                        );
                }
                let mut branch = rt::room!(BranchInfo);
                let target = self.compute_branch_info(branch.p(), condition, instr);
                if target.is_valid() {
                    // redundant branch.
                    if !self.is_next_in_assembly_order(target) {
                        self.assemble_arch_jump(target);
                    }
                    return CodeGenResult::Success;
                }
                if matches!(mode, FlagsMode::Flags_branch) {
                    // Assemble architecture-specific branch.
                    self.assemble_arch_branch(instr, branch.p());
                } else {
                    self.assemble_arch_conditional_branch(instr, branch.p());
                }
            }
            FlagsMode::Flags_deoptimize => {
                // Assemble a conditional eager deoptimization after this instruction.
                let frame_state_offset = <BitField<i32, 25, 7>>::decode::<
                    { <BitField<i32, 25, 7>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_25 },
                >(instr.opcode()) as usize;
                let immediate_args_count = <BitField<i32, 23, 2>>::decode::<
                    { <BitField<i32, 23, 2>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as usize;
                let exit = self.add_deoptimization_exit(instr, frame_state_offset, immediate_args_count);
                let mut branch = rt::room!(BranchInfo);
                branch.condition = condition;
                branch.true_label = exit.label();
                branch.false_label = exit.continue_label();
                branch.hinted = true;
                branch.fallthru = true;
                self.assemble_arch_deopt_branch(instr, branch.p());
                self.masm().bind(exit.continue_label());
            }
            FlagsMode::Flags_set => {
                // Assemble a boolean materialization after this instruction.
                self.assemble_arch_boolean(instr, condition);
            }
            FlagsMode::Flags_select => {
                self.assemble_arch_select(instr, condition);
            }
            FlagsMode::Flags_trap => {
                self.assemble_arch_trap(instr, condition);
            }
            FlagsMode::Flags_conditional_trap => {
                let i = InstructionOperandConverter::new(self.p(), instr);
                condition = FlagsCondition::from_raw(
                    i.to_constant(
                        instr.input_at_mut(instr.input_count().wrapping_sub(CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION)),
                    )
                    .to_int64() as u8,
                );
                self.assemble_arch_conditional_trap(instr, condition);
            }
            FlagsMode::Flags_none => {}
        }
        CodeGenResult::Success
    }

    pub unsafe fn assemble_source_position(&self, instr: Ptr<Instruction>) {
        let mut source_position = SourcePosition::unknown();
        if instr.is_nop() && instr.are_moves_redundant() {
            return;
        }
        if !self.instructions().get_source_position(instr, source_position.p()) {
            return;
        }
        self.assemble_source_position_source_position(source_position);
    }

    pub unsafe fn assemble_source_position_source_position(&self, source_position: SourcePosition) {
        if source_position::eq(source_position, self.current_source_position) {
            return;
        }
        self.m().current_source_position = source_position;
        if !source_position.is_known() {
            return;
        }
        self.source_position_table_builder.add_position(self.masm().pc_offset() as usize, source_position, false, true);
        if FlagValues::CODE_COMMENTS.to_value() {
            let info = self.info();
            if !info.is_optimizing() {
                if !info.is_wasm() {
                    return;
                }
            }
            rt::object!(buffer = ostringstream::construct());
            print_str(buffer.cast(), c"-- ".p());
            // Turbolizer only needs the source position, as it can reconstruct
            // the inlining stack from other information.
            if info.trace_turbo_json()
                || self.masm().isolate().is_null()
                || self.masm().isolate().concurrent_recompilation_enabled()
            {
                print_source_position(buffer.cast(), source_position.p());
            } else {
                rt::object!(vector<SourcePositionInfo, allocator<SourcePositionInfo>>, t = source_position.inlining_stack(self.masm().isolate(), info));
                print_source_position_info_vector(buffer.cast(), t);
            }
            print_str(buffer.cast(), c" --".p());
            rt::temp!(t, string);
            self.masm().record_comment(
                string_view::from_value(
                    ({
                        buffer.str(t.p());
                        t.live()
                    })
                    .c_str(),
                ),
                SourceLocation::new(),
            );
        }
    }

    /// Returns true if a instruction is a tail call that needs to adjust the stack
    /// pointer before execution. The stack slot index to the empty slot above the
    /// adjusted stack pointer is returned in |slot|.
    pub unsafe fn get_slot_above_sp_before_tail_call(&self, instr: Ptr<Instruction>, slot: Ptr<i32>) -> bool {
        if instr.is_tail_call() {
            let g = InstructionOperandConverter::new(self.p(), instr);
            *slot.m() = g.input_int32(instr.input_count().wrapping_sub(1));
            return true;
        }
        false
    }

    /// Determines how to call helper stubs depending on the code kind.
    pub unsafe fn determine_stub_call_mode(&self) -> StubCallMode {
        let code_kind = self.info().code_kind();
        if matches!(code_kind, CodeKind::WASM_FUNCTION) {
            return StubCallMode::CallWasmRuntimeStub;
        }
        if matches!(code_kind, CodeKind::WASM_TO_CAPI_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION) {
            return StubCallMode::CallBuiltinPointer;
        }
        StubCallMode::CallCodeObject
    }

    pub unsafe fn assemble_gaps(&self, instr: Ptr<Instruction>) {
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            let inner_pos = GapPosition::from_raw(i as u32);
            let move_ = instr.get_parallel_move_mut(inner_pos);
            if !move_.is_null() {
                self.resolver().resolve(move_);
            }
            i += 1;
        }
    }
}

pub unsafe fn create_inlining_positions(
    info: Ptr<OptimizedCompilationInfo>,
    local_isolate: Ptr<LocalIsolate>,
) -> DirectHandle<TrustedPodArray<InliningPosition>> {
    let inlined_functions = info.inlined_functions();
    let inlined_functions_len = inlined_functions.size() as u32;
    let inl_positions = TrustedPodArray::<InliningPosition>::make_local_isolate(local_isolate, inlined_functions_len);
    for i in 0..inlined_functions_len {
        inl_positions.set(i, inlined_functions.index(i as usize).position.p());
    }
    inl_positions
}

impl CodeGenerator {
    pub unsafe fn generate_deoptimization_data(
        &self,
        local_isolate: Ptr<LocalIsolate>,
    ) -> Handle_2<DeoptimizationData> {
        let info = self.info();
        let deopt_count = self.deoptimization_exits.size() as i32;
        if deopt_count == 0 && !info.is_osr() {
            return DeoptimizationData::empty_local_isolate(local_isolate);
        }
        let data = DeoptimizationData::make_local_isolate(local_isolate, deopt_count);
        let translation_array = self.translations.to_frame_translation(local_isolate.factory());
        data.set_frame_translation(translation_array.deref());
        data.set_inlined_function_count(Smi::from_int(self.inlined_function_count as i32));
        data.set_optimization_id(Smi::from_int(info.optimization_id()));
        data.set_deopt_exit_start(Smi::from_int(self.deopt_exit_start_offset));
        data.set_eager_deopt_count(Smi::from_int(self.eager_deopt_count));
        data.set_lazy_deopt_count(Smi::from_int(self.lazy_deopt_count));
        if info.has_shared_info() {
            let sfi_wrapper = local_isolate
                .factory()
                .new_shared_function_info_wrapper::<LocalIsolate>(DirectHandle::from_handle(info.shared_info()));
            data.set_wrapped_shared_function_info(TaggedUnion::from_tagged(sfi_wrapper.deref()));
        } else {
            data.set_wrapped_shared_function_info(TaggedUnion::from_tagged_smi(Smi::zero()));
        }
        let protected_deopt_literals_len = self.protected_deoptimization_literals.size() as u32;
        let protected_literals = <DirectHandle<ProtectedFixedArray>>::from_handle(
            local_isolate.factory().new_protected_fixed_array(protected_deopt_literals_len),
        );
        for i in 0..protected_deopt_literals_len {
            let object = *self.protected_deoptimization_literals.index_mut(i as usize);
            check!(!object.base.is_null(), c"!object.is_null()");
            protected_literals.set_value(i, TaggedUnion::from_tagged(object.deref()), DEFAULT_MODE);
        }
        data.set_protected_literal_array(protected_literals.deref());
        let deopt_literals_len = self.deoptimization_literals.size() as u32;
        let literals = local_isolate.factory().new_deoptimization_literal_array(deopt_literals_len);
        for i in 0..deopt_literals_len {
            let object = self
                .deoptimization_literals
                .index_mut_deoptimization_literal(i as usize)
                .reify_local_isolate(local_isolate);
            check!(!object.is_null(), c"!object.is_null()");
            literals.set(i as i32, object.deref_object());
        }
        data.set_literal_array(literals.deref());
        let inl_pos = create_inlining_positions(info, local_isolate);
        data.set_inlining_positions(inl_pos.deref());
        if info.is_osr() {
            rt::dcheck!(0 <= self.osr_pc_offset);
            data.set_osr_bytecode_offset(Smi::from_int(self.info.osr_offset().to_int()));
            data.set_osr_pc_offset(Smi::from_int(self.osr_pc_offset));
        } else {
            let osr_offset = BytecodeOffset::none();
            data.set_osr_bytecode_offset(Smi::from_int(osr_offset.to_int()));
            data.set_osr_pc_offset(Smi::from_int(-1));
        }
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *self.deoptimization_exits.index_mut(i as usize);
            check_not_null!(deoptimization_exit, c"(deoptimization_exit) != nullptr");
            rt::dcheck!(i == deoptimization_exit.deoptimization_id());
            data.set_bytecode_offset(i, deoptimization_exit.bailout_id());
            data.set_translation_index(i, Smi::from_int(deoptimization_exit.translation_id()));
            data.set_pc(i, Smi::from_int(deoptimization_exit.pc_offset()));
        }
        data
    }

    pub unsafe fn generate_wasm_deoptimization_data(&self, ret: Ptr<UniqueArray<u8>>) {
        let _cmp = matches!(self.result, CodeGenResult::Success);
        rt::check!(_cmp, v8_fatal, c"result_ == kSuccess");
        let deopt_count = self.deoptimization_exits.size() as i32;
        if deopt_count == 0 {
            *ret.m() = UniqueArray::new();
            return;
        }
        // Lazy deopts are not supported in wasm.
        rt::dcheck!(self.lazy_deopt_count == 0);
        // Wasm doesn't use the JS inlining handling via deopt info.
        rt::dcheck!(self.inlined_function_count == 0);
        rt::object!(mut deopt_entries = UniqueArray::<WasmDeoptEntry>::make_wasm_deopt_entry(deopt_count as usize));
        // Populate deoptimization entries.
        for i in 0..deopt_count {
            let deoptimization_exit = *self.deoptimization_exits.index_mut(i as usize);
            check_not_null!(deoptimization_exit, c"(deoptimization_exit) != nullptr");
            check_eq!(i, deoptimization_exit.deoptimization_id(), c"i == deoptimization_exit->deoptimization_id()");
            *deopt_entries.index(i as usize).m() = WasmDeoptEntry {
                bytecode_offset: deoptimization_exit.bailout_id(),
                translation_index: deoptimization_exit.translation_id(),
            };
        }
        let frame_translations = self.translations.to_frame_translation_wasm();
        WasmDeoptDataProcessor::serialize(
            ret,
            self.deopt_exit_start_offset,
            self.eager_deopt_count,
            frame_translations,
            vector_of_unique_array(deopt_entries.p()),
            self.deoptimization_literals.p(),
        );
        let _result = rt::guard(ret);
        core::mem::forget(_result);
    }

    pub unsafe fn generate_wasm_effect_handlers(&self, ret: Ptr<UniqueArray<u8>>) {
        let mut size: usize = 0;
        for i in 0..self.effect_handlers.size() {
            size = size.wrapping_add(LEBHelper::sizeof_u32v(self.effect_handlers.index_mut(i).pc_offset as usize));
            size = size.wrapping_add(LEBHelper::sizeof_u32v(
                self.effect_handlers.index_mut(i).tag_and_kind.raw_value() as usize,
            ));
            if !self.effect_handlers.index_mut(i).tag_and_kind.is_switch() {
                size =
                    size.wrapping_add(LEBHelper::sizeof_u32v(self.effect_handlers.index_mut(i).handler.pos() as usize));
                size = size.wrapping_add(LEBHelper::sizeof_u32v(self.effect_handlers.index_mut(i).sig.index as usize));
            }
        }
        UniqueArray::make(ret, size);
        let _bytes = rt::guard(ret);
        let mut ptr = ret.data();
        let mut i: usize = 0;
        while i < self.effect_handlers.size() {
            LEBHelper::write_u32v(ptr.p(), self.effect_handlers.index_mut(i).pc_offset as u32);
            LEBHelper::write_u32v(ptr.p(), self.effect_handlers.index_mut(i).tag_and_kind.raw_value());
            if !self.effect_handlers.index_mut(i).tag_and_kind.is_switch() {
                LEBHelper::write_u32v(ptr.p(), self.effect_handlers.index_mut(i).handler.pos() as u32);
                LEBHelper::write_u32v(ptr.p(), self.effect_handlers.index_mut(i).sig.index);
            }
            i += 1;
        }
        // DCHECK_EQ(ptr, bytes.end());
        core::mem::forget(_bytes);
    }

    /// Adds a jump table that is emitted after the actual code.  Returns label
    /// pointing to the beginning of the table.  {targets} is assumed to be static
    /// or zone allocated.
    pub unsafe fn add_jump_table(&self, targets: Vector<Ptr<Label>>) -> Ptr<Label> {
        self.m().jump_tables = self.zone().make(JumpTable::new(self.jump_tables, targets));
        self.jump_tables.label()
    }

    // ===========================================================================
    // ================== Deoptimization table construction. =====================
    // ===========================================================================

    pub unsafe fn record_call_position(&self, instr: Ptr<Instruction>) {
        let needs_frame_state = instr.has_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
        self.record_safepoint(instr.reference_map(), 0);
        let i = InstructionOperandConverter::new(self.p(), instr);
        let mut index = (instr.input_count() as i32).wrapping_sub(1);
        if instr.has_call_descriptor_flag(CallDescriptorFlag::HAS_EFFECT_HANDLER) {
            let num_handlers = i.to_constant(instr.input_at_mut(index as usize)).to_int32();
            // Start from the first handler, order matters.
            let mut handler_idx = index.wrapping_sub(3i32.wrapping_mul(num_handlers));
            while handler_idx < index {
                let mut tag_index: EffectHandlerTagIndex = {
                    let v = rt::room!(EffectHandlerTagIndex);
                    *v.tag_and_kind().m() =
                        i.to_constant(instr.input_at_mut(handler_idx.wrapping_add(2) as usize)).to_int32() as u32;
                    v
                };
                if !tag_index.is_switch() {
                    let mut sig = CanonicalTypeIndex {
                        base: TypeIndex {
                            index: i.to_constant(instr.input_at_mut((handler_idx + 1) as usize)).to_int32() as u32,
                        },
                    };
                    let handler_rpo = i.to_constant(instr.input_at_mut(handler_idx as usize)).to_rpo_number();
                    self.effect_handlers.emplace_back_2(
                        tag_index.p(),
                        Ptr::to(&mut self.get_label(handler_rpo)),
                        Ptr::to(&mut self.masm().pc_offset()),
                        sig.p(),
                    );
                } else {
                    self.effect_handlers.emplace_back_i32(
                        tag_index.p(),
                        Ptr::to(&mut Ptr::null()),
                        Ptr::to(&mut self.masm().pc_offset()),
                        Ptr::to(&mut CanonicalTypeIndex::invalid()),
                    );
                }
                handler_idx = handler_idx.wrapping_add(3);
            }
            index = index.wrapping_sub(3i32.wrapping_mul(num_handlers)).wrapping_sub(1);
        }
        if instr.has_call_descriptor_flag(CallDescriptorFlag::HasExceptionHandler) {
            let handler_input = i.to_constant(instr.input_at_mut(index as usize));
            index = index.wrapping_sub(1);
            if matches!(handler_input.type_(), ConstantType::RpoNumber) {
                let handler_rpo = handler_input.to_rpo_number();
                rt::dcheck!(self.instructions().instruction_block_at_mut(handler_rpo).is_handler());
                self.handlers.push_back(Ptr::to(&mut CodeGeneratorHandlerInfo {
                    handler: self.get_label(handler_rpo),
                    pc_offset: self.masm().pc_offset_for_safepoint(),
                }));
            } else {
                // We should lazy deopt on throw.
                rt::dcheck!(handler_input.to_int32() == LAZY_DEOPT_ON_THROW_SENTINEL);
                self.handlers.push_back(Ptr::to(&mut CodeGeneratorHandlerInfo {
                    handler: Ptr::null(),
                    pc_offset: self.masm().pc_offset_for_safepoint(),
                }));
            }
        }
        if needs_frame_state {
            self.record_deopt_info(instr, self.masm().pc_offset_for_safepoint());
        }
    }

    pub unsafe fn record_deopt_info(&self, instr: Ptr<Instruction>, pc_offset: i32) {
        // If the frame state is present, it starts at argument 1 - after
        // the code address.
        let frame_state_offset: usize = 1;
        let descriptor = self.get_deoptimization_entry(instr, frame_state_offset).descriptor();
        self.build_translation(instr, pc_offset, frame_state_offset, 0, descriptor.state_combine());
    }

    pub unsafe fn define_protected_deoptimization_literal(&self, object: Handle_2<TrustedObject>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < self.protected_deoptimization_literals.size() {
            if self.protected_deoptimization_literals.index_mut(i as usize).equals(object) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        self.protected_deoptimization_literals.push_back_copy::<64>(object.p());
        i as i32
    }

    pub unsafe fn define_deoptimization_literal(&self, literal: DeoptimizationLiteral) -> i32 {
        literal.validate();
        let mut i: u32 = 0;
        while (i as usize) < self.deoptimization_literals.size() {
            self.deoptimization_literals.index_mut_deoptimization_literal(i as usize).validate();
            if (*self.deoptimization_literals.index_mut_deoptimization_literal(i as usize)).eq(literal.p()) {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        self.deoptimization_literals.push_back_copy::<32>(literal.p());
        i as i32
    }

    pub unsafe fn has_protected_deoptimization_literal(&self, object: Handle_2<TrustedObject>) -> bool {
        let mut i: u32 = 0;
        while (i as usize) < self.protected_deoptimization_literals.size() {
            if self.protected_deoptimization_literals.index(i as usize).equals(object) {
                return true;
            }
            i = i.wrapping_add(1);
        }
        false
    }

    pub unsafe fn get_deoptimization_entry(
        &self,
        instr: Ptr<Instruction>,
        frame_state_offset: usize,
    ) -> Ptr<DeoptimizationEntry> {
        let i = InstructionOperandConverter::new(self.p(), instr);
        let state_id = i.input_int32(frame_state_offset);
        self.instructions().get_deoptimization_entry(state_id)
    }

    pub unsafe fn translate_state_value_descriptor(
        &self,
        desc: Ptr<StateValueDescriptor>,
        nested: Ptr<StateValueList>,
        iter: Ptr<InstructionOperandIterator>,
    ) {
        if desc.is_nested_object() {
            self.translations.begin_captured_object(nested.size() as i32);
            let begin = nested.begin();
            let end = nested.end();
            while begin.ne(end) {
                let field = begin.deref();
                self.translate_state_value_descriptor(field.desc, field.nested, iter);
                begin.inc();
            }
        } else if desc.is_arguments_elements() {
            self.translations.arguments_elements(desc.arguments_type());
        } else if desc.is_arguments_length() {
            self.translations.arguments_length();
        } else if desc.is_rest_length() {
            self.translations.rest_length();
        } else if desc.is_duplicate() {
            self.translations.duplicate_object(desc.id() as i32);
        } else if desc.is_plain() {
            let op = iter.advance();
            if (*desc).offset() == 0 {
                self.add_translation_for_operand(iter.instruction(), op, desc.type_());
            } else if op.is_stack_slot() {
                self.translations
                    .store_int32_stack_slot_with_offset(LocationOperand::cast_mut(op).index(), (*desc).offset());
            } else {
                let converter = InstructionOperandConverter::new(self.p(), iter.instruction());
                self.translations.store_int32_register_with_offset(converter.to_register(op), (*desc).offset());
            }
        } else if desc.is_string_concat() {
            self.translations.string_concat();
            let begin = nested.begin();
            let end = nested.end();
            while begin.ne(end) {
                let field = begin.deref();
                self.translate_state_value_descriptor(field.desc, field.nested, iter);
                begin.inc();
            }
        } else {
            // DCHECK(desc->is_optimized_out());
            self.translations.store_optimized_out();
        }
    }

    pub unsafe fn translate_frame_state_descriptor_operands(
        &self,
        desc: Ptr<FrameStateDescriptor>,
        iter: Ptr<InstructionOperandIterator>,
    ) {
        let mut index: usize = 0;
        let values = desc.get_state_value_descriptors();
        let it = values.begin();
        while it.ne(values.end()) {
            self.translate_state_value_descriptor(it.deref().desc, it.deref().nested, iter);
            it.inc();
            index = index.wrapping_add(1);
        }
        rt::dcheck!(desc.get_size() == index);
    }

    pub unsafe fn build_translation_for_frame_state_descriptor(
        &self,
        descriptor: Ptr<FrameStateDescriptor>,
        iter: Ptr<InstructionOperandIterator>,
        state_combine: OutputFrameStateCombine,
    ) {
        // Outer-most state must be added to translation first.
        if !descriptor.outer_state().is_null() {
            self.build_translation_for_frame_state_descriptor(descriptor.outer_state(), iter, state_combine);
        }
        let mut shared_info = Handle_2::<SharedFunctionInfo>::new();
        if !descriptor.shared_info().to_handle(shared_info.p()) {
            if !self.info().has_shared_info() && !matches!(descriptor.type_(), FrameStateType::LiftoffFunction) {
                // Stub with no SharedFunctionInfo.
                return;
            }
            shared_info = self.info().shared_info();
        }
        let bailout_id = descriptor.bailout_id();
        let shared_info_id: i32 = if shared_info.base.is_null() {
            self.define_deoptimization_literal(DeoptimizationLiteral::with_unsigned_bigint64(0))
        } else {
            self.define_deoptimization_literal(DeoptimizationLiteral::with_object(Handle::from_handle(shared_info)))
        };
        rt::check!(
            !shared_info.base.is_null() || V8_FLAGS.wasm_deopt.to_value(),
            v8_fatal,
            c"shared_info.is_null() implies v8_flags.wasm_deopt"
        );
        let height = descriptor.get_height() as u32;
        match descriptor.type_() {
            FrameStateType::UnoptimizedFunction => {
                let bytecode_array_id = self.define_protected_deoptimization_literal(Handle_2::from_handle(
                    descriptor.bytecode_array().to_handle_checked(),
                ));
                let mut return_offset: i32 = 0;
                let mut return_count: i32 = 0;
                if !state_combine.is_output_ignored() {
                    return_offset = state_combine.get_offset_to_poke_at() as i32;
                    return_count = iter.instruction().output_count() as i32;
                }
                self.translations.begin_interpreted_frame(
                    bailout_id,
                    shared_info_id,
                    bytecode_array_id,
                    height,
                    return_offset,
                    return_count,
                );
            }
            FrameStateType::InlinedExtraArguments => {
                self.translations.begin_inlined_extra_arguments(
                    shared_info_id,
                    height,
                    descriptor.bytecode_array().to_handle_checked().parameter_count() as u32,
                );
            }
            FrameStateType::ConstructCreateStub => {
                self.translations.begin_construct_create_stub_frame(shared_info_id, height);
            }
            FrameStateType::ConstructInvokeStub => {
                self.translations.begin_construct_invoke_stub_frame(shared_info_id);
            }
            FrameStateType::BuiltinContinuation => {
                self.translations.begin_builtin_continuation_frame(bailout_id, shared_info_id, height);
            }
            FrameStateType::WasmInlinedIntoJS => {
                self.translations.begin_wasm_inlined_into_js_frame(bailout_id, shared_info_id, height);
            }
            FrameStateType::JSToWasmBuiltinContinuation => {
                let js_to_wasm_descriptor = descriptor.cast::<JSToWasmFrameStateDescriptor>();
                self.translations.begin_js_to_wasm_builtin_continuation_frame(
                    bailout_id,
                    shared_info_id,
                    height,
                    js_to_wasm_descriptor.return_kind(),
                );
            }
            FrameStateType::LiftoffFunction => {
                self.translations.begin_liftoff_frame(bailout_id, height, descriptor.get_wasm_function_index());
            }
            FrameStateType::JavaScriptBuiltinContinuation => {
                self.translations.begin_java_script_builtin_continuation_frame(bailout_id, shared_info_id, height);
            }
            FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                self.translations.begin_java_script_builtin_continuation_with_catch_frame(
                    bailout_id,
                    shared_info_id,
                    height,
                );
            }
        }
        self.translate_frame_state_descriptor_operands(descriptor, iter);
    }

    pub unsafe fn build_translation(
        &self,
        instr: Ptr<Instruction>,
        pc_offset: i32,
        mut frame_state_offset: usize,
        immediate_args_count: usize,
        state_combine: OutputFrameStateCombine,
    ) -> Ptr<DeoptimizationExit> {
        let entry = self.get_deoptimization_entry(instr, frame_state_offset);
        let descriptor = entry.descriptor();
        frame_state_offset = frame_state_offset.wrapping_add(1);
        let translation_index = self.translations.begin_translation(
            descriptor.get_frame_count() as i32,
            descriptor.get_js_frame_count() as i32,
            entry.feedback().is_valid(),
        );
        if entry.feedback().is_valid() {
            let literal = DeoptimizationLiteral::with_object(Handle::from_handle(entry.feedback().vector));
            let literal_id = self.define_deoptimization_literal(literal);
            self.translations.add_update_feedback(literal_id, entry.feedback().slot.to_int());
        }
        let mut iter = InstructionOperandIterator::new(instr, frame_state_offset);
        self.build_translation_for_frame_state_descriptor(descriptor, iter.p(), state_combine);
        // DEBUG
        let exit = self.zone().make(DeoptimizationExit::new(
            self.current_source_position,
            descriptor.bailout_id(),
            translation_index,
            pc_offset,
            entry.kind(),
            entry.reason(),
            0,
        ));
        if immediate_args_count != 0 {
            let immediate_args = self.zone().make(ZoneVector::<Ptr<ImmediateOperand>>::new(self.zone()));
            let imm_iter = InstructionOperandIterator::new(
                instr,
                frame_state_offset.wrapping_sub(immediate_args_count).wrapping_sub(1),
            );
            for _ in 0..immediate_args_count {
                immediate_args.emplace_back(Ptr::to(&mut ImmediateOperand::cast_mut(imm_iter.advance())));
            }
            exit.set_immediate_args(immediate_args);
        }
        self.deoptimization_exits.push_back_copy::<64>(exit.p());
        exit
    }

    pub unsafe fn add_translation_for_operand(
        &self,
        instr: Ptr<Instruction>,
        op: Ptr<InstructionOperand>,
        type_: MachineType,
    ) {
        if op.is_stack_slot() {
            if matches!(type_.representation(), MachineRepresentation::Bit) {
                self.translations.store_bool_stack_slot(LocationOperand::cast_mut(op).index());
            } else if type_.eq(MachineType::Int8()) || type_.eq(MachineType::Int16()) || type_.eq(MachineType::Int32())
            {
                self.translations.store_int32_stack_slot(LocationOperand::cast_mut(op).index());
            } else if type_.eq(MachineType::Uint8())
                || type_.eq(MachineType::Uint16())
                || type_.eq(MachineType::Uint32())
            {
                self.translations.store_uint32_stack_slot(LocationOperand::cast_mut(op).index());
            } else if type_.eq(MachineType::Int64()) {
                self.translations.store_int64_stack_slot(LocationOperand::cast_mut(op).index());
            } else if type_.eq(MachineType::SignedBigInt64()) {
                self.translations.store_signed_bigint64_stack_slot(LocationOperand::cast_mut(op).index());
            } else if type_.eq(MachineType::UnsignedBigInt64()) {
                self.translations.store_unsigned_bigint64_stack_slot(LocationOperand::cast_mut(op).index());
            } else {
                check!(matches!(type_.representation(), MachineRepresentation::Tagged) || matches!(type_.representation(), MachineRepresentation::Compressed), c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                self.translations.store_stack_slot(LocationOperand::cast_mut(op).index());
            }
        } else if op.is_fp_stack_slot() {
            match type_.representation() {
                MachineRepresentation::Float32 => {
                    self.translations.store_float_stack_slot(LocationOperand::cast_mut(op).index());
                }
                MachineRepresentation::Float64 => {
                    if matches!(type_.semantic(), MachineSemantic::HoleyFloat64) {
                        self.translations.store_holey_double_stack_slot(LocationOperand::cast_mut(op).index());
                    } else {
                        self.translations.store_double_stack_slot(LocationOperand::cast_mut(op).index());
                    }
                }
                MachineRepresentation::Simd128 => {
                    self.translations.store_simd128_stack_slot(LocationOperand::cast_mut(op).index());
                }
                _ => {
                    unreachable!();
                }
            }
        } else if op.is_register() {
            let converter = InstructionOperandConverter::new(self.p(), instr);
            if matches!(type_.representation(), MachineRepresentation::Bit) {
                self.translations.store_bool_register(converter.to_register(op));
            } else if type_.eq(MachineType::Int8()) || type_.eq(MachineType::Int16()) || type_.eq(MachineType::Int32())
            {
                self.translations.store_int32_register(converter.to_register(op));
            } else if type_.eq(MachineType::Uint8())
                || type_.eq(MachineType::Uint16())
                || type_.eq(MachineType::Uint32())
            {
                self.translations.store_uint32_register(converter.to_register(op));
            } else if type_.eq(MachineType::Int64()) {
                self.translations.store_int64_register(converter.to_register(op));
            } else if type_.eq(MachineType::SignedBigInt64()) {
                self.translations.store_signed_bigint64_register(converter.to_register(op));
            } else if type_.eq(MachineType::UnsignedBigInt64()) {
                self.translations.store_unsigned_bigint64_register(converter.to_register(op));
            } else {
                check!(matches!(type_.representation(), MachineRepresentation::Tagged) || matches!(type_.representation(), MachineRepresentation::Compressed), c"MachineRepresentation::kTagged == type.representation() || MachineRepresentation::kCompressed == type.representation()");
                self.translations.store_register(converter.to_register(op));
            }
        } else if op.is_fp_register() {
            let converter = InstructionOperandConverter::new(self.p(), instr);
            match type_.representation() {
                MachineRepresentation::Float32 => {
                    self.translations.store_float_register(converter.to_float_register(op));
                }
                MachineRepresentation::Float64 => {
                    if matches!(type_.semantic(), MachineSemantic::HoleyFloat64) {
                        self.translations.store_holey_double_register(converter.to_double_register(op));
                    } else {
                        self.translations.store_double_register(converter.to_double_register(op));
                    }
                }
                MachineRepresentation::Simd128 => {
                    self.translations.store_simd128_register(converter.to_simd128_register(op));
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            check!(op.is_immediate(), c"op->IsImmediate()");
            let converter = InstructionOperandConverter::new(self.p(), instr);
            let constant = converter.to_constant(op);
            let mut literal = DeoptimizationLiteral::new();
            if self.info.is_wasm() && V8_FLAGS.wasm_deopt.to_value() {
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
                            constant.to_float64(),
                        ));
                    }
                    MachineRepresentation::Tagged => {
                        // DCHECK(!pointer_compression_is_enabled() || base::IsInRange(constant.to_int64(), 0u, UINT32_MAX));
                        let smi = TaggedSmi::with_ptr(constant.to_int64() as usize);
                        rt::dcheck!(is_smi_smi(smi));
                        literal = DeoptimizationLiteral::with_smi(smi);
                    }
                    _ => {
                        unimplemented!();
                    }
                }
                let literal_id = self.define_deoptimization_literal(literal);
                self.translations.store_literal(literal_id);
                return;
            }
            match constant.type_() {
                ConstantType::Int32 => {
                    if matches!(type_.representation(), MachineRepresentation::Tagged) {
                        // When pointers are 4 bytes, we can use int32 constants to represent
                        // Smis.
                        rt::dcheck!(4 == SYSTEM_POINTER_SIZE);
                        let smi = TaggedSmi::with_ptr(constant.to_int32() as usize);
                        rt::dcheck!(is_smi_smi(smi));
                        literal = DeoptimizationLiteral::with_number_f64(smi.value() as f64);
                    } else if matches!(type_.representation(), MachineRepresentation::Bit) {
                        if constant.to_int32() == 0 {
                            literal = DeoptimizationLiteral::with_object(Handle::from_handle(
                                self.isolate().factory().false_value(),
                            ));
                        } else {
                            rt::dcheck!(1 == constant.to_int32());
                            literal = DeoptimizationLiteral::with_object(Handle::from_handle(
                                self.isolate().factory().true_value(),
                            ));
                        }
                    } else if type_.eq(MachineType::Uint32()) {
                        literal = DeoptimizationLiteral::with_number_f64(constant.to_int32() as u32 as f64);
                    } else {
                        literal = DeoptimizationLiteral::with_number_f64(constant.to_int32() as f64);
                    }
                }
                ConstantType::Int64 => {
                    rt::dcheck!(8 == SYSTEM_POINTER_SIZE);
                    if type_.eq(MachineType::SignedBigInt64()) {
                        literal = DeoptimizationLiteral::with_signed_bigint64(constant.to_int64());
                    } else if type_.eq(MachineType::UnsignedBigInt64()) {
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
                        rt::dcheck!(matches!(type_.representation(), MachineRepresentation::Tagged));
                        let smi = TaggedSmi::with_ptr(constant.to_int64() as usize);
                        rt::dcheck!(is_smi_smi(smi));
                        literal = DeoptimizationLiteral::with_number_f64(smi.value() as f64);
                    }
                }
                ConstantType::Float32 => {
                    rt::dcheck!(
                        matches!(type_.representation(), MachineRepresentation::Float32)
                            || matches!(type_.representation(), MachineRepresentation::Tagged)
                    );
                    literal = DeoptimizationLiteral::with_number_f64(constant.to_float32() as f64);
                }
                ConstantType::Float64 => {
                    rt::dcheck!(
                        matches!(type_.representation(), MachineRepresentation::Float64)
                            || matches!(type_.representation(), MachineRepresentation::Tagged)
                    );
                    if type_.eq(MachineType::HoleyFloat64()) {
                        self.translations.store_holey_double_literal(Float64::with_value_double(constant.to_float64()));
                    } else {
                        self.translations.store_double_literal(Float64::with_value_double(constant.to_float64()));
                    }
                    return;
                }
                ConstantType::HeapObject => {
                    rt::dcheck!(matches!(type_.representation(), MachineRepresentation::Tagged));
                    literal = DeoptimizationLiteral::with_object(Handle::from_handle(constant.to_heap_object()));
                }
                ConstantType::CompressedHeapObject => {
                    rt::dcheck!(MachineType::AnyTagged().eq(type_));
                    literal = DeoptimizationLiteral::with_object(Handle::from_handle(constant.to_heap_object()));
                }
                _ => {
                    unreachable!();
                }
            }
            if self.info().function_context_specializing()
                && literal.is_object(Handle::from_handle(self.info().closure()))
            {
                self.translations.store_js_frame_function();
            } else {
                let literal_id = self.define_deoptimization_literal(literal);
                self.translations.store_literal(literal_id);
            }
        }
    }

    pub unsafe fn add_deoptimization_exit(
        &self,
        instr: Ptr<Instruction>,
        frame_state_offset: usize,
        immediate_args_count: usize,
    ) -> Ptr<DeoptimizationExit> {
        self.build_translation(instr, -1, frame_state_offset, immediate_args_count, OutputFrameStateCombine::ignore())
    }
}

impl OutOfLineCode {
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>) {
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_CODE_VTABLE));
        self.m().entry = Label::new();
        self.m().exit = Label::new();
        self.m().frame = gen_.frame();
        self.m().masm = gen_.masm();
        self.m().next = gen_.ools;
        gen_.m().ools = self.p();
    }

    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_CODE_VTABLE)); }
}
