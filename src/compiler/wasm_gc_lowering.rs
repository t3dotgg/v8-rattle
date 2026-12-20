// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-lowering.cc, src/compiler/wasm-gc-lowering.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{TagRange, kExternalStringResourceDataTag, kHeapObjectTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{BoolT, SloppyTNode, Uint32T, Word32T};
use crate::src::common::globals::{branch_hint, kTaggedSize};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::graph_assembler::{
    GraphAssembler, GraphAssemblerLabel_0, GraphAssemblerLabel_1, GraphAssemblerLabel_3,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::simplified_operator::{
    AssertNotNullParameters, FieldAccess, ObjectAccess, WasmElementInfo, WasmFieldInfo,
};
use crate::src::compiler::wasm_compiler_definitions::{
    NullCheckStrategy, WasmTypeCheckConfig, kCharWidthBailoutSentinel, kExactMatchLastSupertype, kExactMatchOnly,
    kWithNullCheck, null_check_strategy,
};
use crate::src::compiler::wasm_graph_assembler::{ObjectAccessForGCStores, WasmGraphAssembler};
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kNoWriteBarrier};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::v8_flags;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::instance_type::{
    kConsStringTag, kExternalStringTag, kIsIndirectStringMask, kSeqStringTag, kStringEncodingMask,
    kStringRepresentationMask, kThinStringTag, kUncachedExternalStringMask,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    IsNullKind, ValueType, generic_kind, kWasmAnyRef, kWasmExnRef, kWasmExternRef, kWasmNullRef, kWasmRefI31,
};
use crate::src::wasm::wasm_constants::{
    kInt31MaxValue, kInt31MinValue, kMaxStructFieldIndexForImplicitNullCheck, kMinimumSupertypeArraySize,
};
use crate::src::wasm::wasm_module::{GetSubtypingDepth, WasmModule};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::IsSubtypeOf_ValueType_ValueType_WasmModule_ptr;
use rt::offset_of;

pub unsafe fn TaggedOffset(access: FieldAccess) -> i32 { access.offset.wrapping_sub(kHeapObjectTag) }

impl WasmGCLowering {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        mcgraph: *mut MachineGraph,
        module: *const WasmModule,
        disable_trap_handler: bool,
        source_position_table: *mut SourcePositionTable,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const WasmGCLowering_VTABLE.0.0.slots as *const rt::Table;
        (*this).null_check_strategy_ = if IsTrapHandlerEnabled() && !disable_trap_handler {
            null_check_strategy::kTrapHandler
        } else {
            null_check_strategy::kExplicit
        };
        WasmGraphAssembler::ctor(&raw mut (*this).gasm_, mcgraph, MachineGraph::zone(mcgraph));
        (*this).module_ = module;
        (*this).dead_ = MachineGraph::Dead(mcgraph);
        (*this).mcgraph_ = mcgraph;
        (*this).source_position_table_ = source_position_table;
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kWasmTypeCheck => Self::ReduceWasmTypeCheck(this, node),
            IrOpcode::kWasmTypeCheckAbstract => Self::ReduceWasmTypeCheckAbstract(this, node),
            IrOpcode::kWasmTypeCast => Self::ReduceWasmTypeCast(this, node),
            IrOpcode::kWasmTypeCastAbstract => Self::ReduceWasmTypeCastAbstract(this, node),
            IrOpcode::kAssertNotNull => Self::ReduceAssertNotNull(this, node),
            IrOpcode::kNull => Self::ReduceNull(this, node),
            IrOpcode::kIsNull => Self::ReduceIsNull(this, node),
            IrOpcode::kIsNotNull => Self::ReduceIsNotNull(this, node),
            IrOpcode::kRttCanon => Self::ReduceRttCanon(this, node),
            IrOpcode::kWasmAnyConvertExtern => Self::ReduceWasmAnyConvertExtern(this, node),
            IrOpcode::kWasmExternConvertAny => Self::ReduceWasmExternConvertAny(this, node),
            IrOpcode::kWasmStructGet => Self::ReduceWasmStructGet(this, node),
            IrOpcode::kWasmStructSet => Self::ReduceWasmStructSet(this, node),
            IrOpcode::kWasmArrayGet => Self::ReduceWasmArrayGet(this, node),
            IrOpcode::kWasmArraySet => Self::ReduceWasmArraySet(this, node),
            IrOpcode::kWasmArrayLength => Self::ReduceWasmArrayLength(this, node),
            IrOpcode::kWasmArrayInitializeLength => Self::ReduceWasmArrayInitializeLength(this, node),
            IrOpcode::kStringAsWtf16 => Self::ReduceStringAsWtf16(this, node),
            IrOpcode::kStringPrepareForGetCodeunit => Self::ReduceStringPrepareForGetCodeunit(this, node),
            _ => Reducer::NoChange(),
        }
    }

    pub unsafe fn Null(this: *mut Self, type_: ValueType) -> *mut Node {
        let index: RootIndex = if type_.base.use_wasm_null() { root_index::kWasmNull } else { root_index::kNullValue };
        WasmGraphAssembler::LoadImmutable(
            &raw mut (*this).gasm_,
            MachineType::Pointer(),
            GraphAssembler::LoadRootRegister(&raw mut (*this).gasm_.base),
            IsolateData::root_slot_offset(index),
        )
    }

    pub unsafe fn IsNull(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        let null_value = GraphAssembler::UintPtrConstant(
            &raw mut (*this).gasm_.base,
            if type_.base.use_wasm_null() { crate::static_roots::WasmNull } else { crate::static_roots::NullValue }
                as usize,
        )
        .to_Node_ptr();
        GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, object, null_value)
    }

    /// TODO(manoskouk): Use the Callbacks infrastructure from wasm-compiler.h to
    /// unify all check/cast implementations.
    /// TODO(manoskouk): Find a way to optimize branches on typechecks.
    pub unsafe fn ReduceWasmTypeCheck(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::InputAt(node, 0);
        let rtt = Node::InputAt(node, 1);
        let effect_input = NodeProperties::GetEffectInput(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect_input, control_input);
        let mut end_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut end_label,
            &raw mut (*this).gasm_.base,
            machine_representation::kWord32,
        );
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        if config.from.base.is_nullable() {
            let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
            GraphAssembler::GotoIf_Node_ptr_BranchHint(
                &raw mut (*this).gasm_.base,
                Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
                &raw mut end_label,
                branch_hint::kFalse,
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, kResult),
            );
        }
        if object_can_be_i31 {
            GraphAssembler::GotoIf_Node_ptr(
                &raw mut (*this).gasm_.base,
                WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                &raw mut end_label,
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
            );
        }
        let map = WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object);
        if config.exactness == kExactMatchOnly {
            GraphAssembler::Goto_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut end_label,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, map, rtt),
            );
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::IsDataRefMap(&raw mut (*this).gasm_, map);
                GraphAssembler::GotoIfNot_Node_ptr_BranchHint(
                    &raw mut (*this).gasm_.base,
                    is_wasm_obj,
                    &raw mut end_label,
                    branch_hint::kTrue,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                );
            }
            let maybe_match = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code_) as i32).wrapping_sub(kHeapObjectTag),
            );
            GraphAssembler::Goto_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut end_label,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, maybe_match, rtt),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            GraphAssembler::GotoIf_Node_ptr_BranchHint(
                &raw mut (*this).gasm_.base,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, map, rtt),
                &raw mut end_label,
                branch_hint::kTrue,
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 1),
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::IsDataRefMap(&raw mut (*this).gasm_, map);
                GraphAssembler::GotoIfNot_Node_ptr_BranchHint(
                    &raw mut (*this).gasm_.base,
                    is_wasm_obj,
                    &raw mut end_label,
                    branch_hint::kTrue,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                );
            }
            let type_info = WasmGraphAssembler::LoadWasmTypeInfo(&raw mut (*this).gasm_, map);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = WasmGraphAssembler::BuildChangeSmiToIntPtr(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadImmutableFromObject(
                        &raw mut (*this).gasm_,
                        MachineType::TaggedSigned(),
                        type_info,
                        (offset_of!(WasmTypeInfo, supertypes_length_) as i32).wrapping_sub(kHeapObjectTag),
                    ),
                );
                GraphAssembler::GotoIfNot_Node_ptr_BranchHint(
                    &raw mut (*this).gasm_.base,
                    GraphAssembler::UintLessThan(
                        &raw mut (*this).gasm_.base,
                        GraphAssembler::IntPtrConstant(&raw mut (*this).gasm_.base, rtt_depth as isize),
                        supertypes_length,
                    ),
                    &raw mut end_label,
                    branch_hint::kTrue,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                );
            }
            let maybe_match = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::kSupertypesOffset
                    .wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))
                    .wrapping_sub(kHeapObjectTag),
            );
            GraphAssembler::Goto_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut end_label,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, maybe_match, rtt),
            );
        }
        GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut end_label);
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut end_label, 0),
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        // Meaningless argument.
        AdvancedReducer::Replace(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut end_label, 0))
    }

    pub unsafe fn ReduceWasmTypeCheckAbstract(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::InputAt(node, 0);
        let effect_input = NodeProperties::GetEffectInput(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect_input, control_input);
        let mut result: *mut Node = std::ptr::null_mut::<Node>();
        let mut end_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut end_label,
            &raw mut (*this).gasm_.base,
            machine_representation::kWord32,
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if IsNullKind(to_kind) {
                result = Self::IsNull(this, object, config.from);
                break 'once;
            }
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable() && !kWasmRefI31.base.op_eq(config.to) {
                let kResult: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                GraphAssembler::GotoIf_Node_ptr_BranchHint(
                    &raw mut (*this).gasm_.base,
                    Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
                    &raw mut end_label,
                    branch_hint::kFalse,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, kResult),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object)
                } else {
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0)
                };
                break 'once;
            }
            if to_kind == generic_kind::kEq {
                if object_can_be_i31 {
                    GraphAssembler::GotoIf_Node_ptr_BranchHint(
                        &raw mut (*this).gasm_.base,
                        WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                        &raw mut end_label,
                        branch_hint::kFalse,
                        GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 1),
                    );
                }
                result = WasmGraphAssembler::IsDataRefMap(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object),
                );
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                GraphAssembler::GotoIf_Node_ptr_BranchHint(
                    &raw mut (*this).gasm_.base,
                    WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                    &raw mut end_label,
                    branch_hint::kFalse,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                );
            }
            if to_kind == generic_kind::kArray {
                result = WasmGraphAssembler::HasInstanceType(
                    &raw mut (*this).gasm_,
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                result = GraphAssembler::Word32Or(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(WasmGraphAssembler::HasInstanceType(
                        &raw mut (*this).gasm_,
                        object,
                        instance_types::WASM_STRUCT_TYPE,
                    )),
                    SloppyTNode::<Word32T>::new(WasmGraphAssembler::HasInstanceType(
                        &raw mut (*this).gasm_,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                    )),
                )
                .to_Node_ptr();
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                let instance_type = WasmGraphAssembler::LoadInstanceType(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object),
                );
                result = GraphAssembler::Uint32LessThan(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Uint32T>::new(instance_type),
                    SloppyTNode::<Uint32T>::internal_new_T_456_79adf(GraphAssembler::Uint32Constant(
                        &raw mut (*this).gasm_.base,
                        instance_types::FIRST_NONSTRING_TYPE as u32,
                    )),
                )
                .to_Node_ptr();
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if GraphAssemblerLabel_1::IsUsed(&raw const end_label) {
            GraphAssembler::Goto_Node_ptr(&raw mut (*this).gasm_.base, &raw mut end_label, result);
            GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut end_label);
            result = GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut end_label, 0);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            result,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        // Meaningless argument.
        AdvancedReducer::Replace(result)
    }

    pub unsafe fn ReduceWasmTypeCast(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::InputAt(node, 0);
        let rtt = Node::InputAt(node, 1);
        let effect_input = NodeProperties::GetEffectInput(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let rtt_depth = GetSubtypingDepth((*this).module_, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect_input, control_input);
        rt::local!(end_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(end_label, &raw mut (*this).gasm_.base);
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::kAny);
        if config.from.base.is_nullable() {
            let is_null = Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType());
            if config.to.base.is_nullable() {
                GraphAssembler::GotoIf_BranchHint(&raw mut (*this).gasm_.base, is_null, end_label, branch_hint::kFalse);
            } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                WasmGraphAssembler::TrapIf(&raw mut (*this).gasm_, is_null, trap_id::kTrapIllegalCast);
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
            }
        }
        if object_can_be_i31 {
            WasmGraphAssembler::TrapIf(
                &raw mut (*this).gasm_,
                WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
        }
        let map = WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object);
        if config.exactness == kExactMatchOnly {
            WasmGraphAssembler::TrapUnless(
                &raw mut (*this).gasm_,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, map, rtt),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
            GraphAssembler::Goto(&raw mut (*this).gasm_.base, end_label);
        } else if config.exactness == kExactMatchLastSupertype {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::IsDataRefMap(&raw mut (*this).gasm_, map);
                WasmGraphAssembler::TrapUnless(&raw mut (*this).gasm_, is_wasm_obj, trap_id::kTrapIllegalCast);
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
            }
            let maybe_match = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code_) as i32).wrapping_sub(kHeapObjectTag),
            );
            WasmGraphAssembler::TrapUnless(
                &raw mut (*this).gasm_,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, maybe_match, rtt),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
            GraphAssembler::Goto(&raw mut (*this).gasm_.base, end_label);
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            GraphAssembler::GotoIf_BranchHint(
                &raw mut (*this).gasm_.base,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, map, rtt),
                end_label,
                branch_hint::kTrue,
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::IsDataRefMap(&raw mut (*this).gasm_, map);
                WasmGraphAssembler::TrapUnless(&raw mut (*this).gasm_, is_wasm_obj, trap_id::kTrapIllegalCast);
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
            }
            let type_info = WasmGraphAssembler::LoadWasmTypeInfo(&raw mut (*this).gasm_, map);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= kMinimumSupertypeArraySize {
                let supertypes_length = WasmGraphAssembler::BuildChangeSmiToIntPtr(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadImmutableFromObject(
                        &raw mut (*this).gasm_,
                        MachineType::TaggedSigned(),
                        type_info,
                        (offset_of!(WasmTypeInfo, supertypes_length_) as i32).wrapping_sub(kHeapObjectTag),
                    ),
                );
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    GraphAssembler::UintLessThan(
                        &raw mut (*this).gasm_.base,
                        GraphAssembler::IntPtrConstant(&raw mut (*this).gasm_.base, rtt_depth as isize),
                        supertypes_length,
                    ),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
            }
            let maybe_match = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::kSupertypesOffset
                    .wrapping_add(kTaggedSize.wrapping_mul(rtt_depth))
                    .wrapping_sub(kHeapObjectTag),
            );
            WasmGraphAssembler::TrapUnless(
                &raw mut (*this).gasm_,
                GraphAssembler::TaggedEqual(&raw mut (*this).gasm_.base, maybe_match, rtt),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
            GraphAssembler::Goto(&raw mut (*this).gasm_.base, end_label);
        }
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, end_label);
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(object)
    }

    pub unsafe fn ReduceWasmTypeCastAbstract(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::InputAt(node, 0);
        let effect_input = NodeProperties::GetEffectInput(node, 0);
        let control_input = NodeProperties::GetControlInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let object_can_be_i31 =
            config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::kExtern);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect_input, control_input);
        rt::local!(end_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(end_label, &raw mut (*this).gasm_.base);
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if IsNullKind(to_kind) {
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    Self::IsNull(this, object, config.from),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need (i.e. the target type
            // is non-nullable (ref i31).
            if config.from.base.is_nullable() && !kWasmRefI31.base.op_eq(config.to) {
                let is_null = Self::IsNull(this, object, config.from);
                if config.to.base.is_nullable() {
                    GraphAssembler::GotoIf_BranchHint(
                        &raw mut (*this).gasm_.base,
                        is_null,
                        end_label,
                        branch_hint::kFalse,
                    );
                } else if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                    WasmGraphAssembler::TrapIf(&raw mut (*this).gasm_, is_null, trap_id::kTrapIllegalCast);
                    Self::UpdateSourcePosition(
                        this,
                        GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                        node,
                    );
                }
            }
            if to_kind == generic_kind::kI31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: *mut Node = if object_can_be_i31 {
                    WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object)
                } else {
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0)
                };
                WasmGraphAssembler::TrapUnless(&raw mut (*this).gasm_, success, trap_id::kTrapIllegalCast);
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::kEq {
                if object_can_be_i31 {
                    GraphAssembler::GotoIf_BranchHint(
                        &raw mut (*this).gasm_.base,
                        WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                        end_label,
                        branch_hint::kFalse,
                    );
                }
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::IsDataRefMap(
                        &raw mut (*this).gasm_,
                        WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object),
                    ),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                WasmGraphAssembler::TrapIf(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
            }
            if to_kind == generic_kind::kArray {
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::HasInstanceType(
                        &raw mut (*this).gasm_,
                        object,
                        instance_types::WASM_ARRAY_TYPE,
                    ),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::kStruct {
                GraphAssembler::GotoIf_BranchHint(
                    &raw mut (*this).gasm_.base,
                    WasmGraphAssembler::HasInstanceType(
                        &raw mut (*this).gasm_,
                        object,
                        instance_types::WASM_STRUCT_TYPE,
                    ),
                    end_label,
                    branch_hint::kTrue,
                );
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::HasInstanceType(
                        &raw mut (*this).gasm_,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                    ),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::kString || to_kind == generic_kind::kExternString {
                let instance_type = WasmGraphAssembler::LoadInstanceType(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, object),
                );
                WasmGraphAssembler::TrapUnless(
                    &raw mut (*this).gasm_,
                    GraphAssembler::Uint32LessThan(
                        &raw mut (*this).gasm_.base,
                        SloppyTNode::<Uint32T>::new(instance_type),
                        SloppyTNode::<Uint32T>::internal_new_T_456_79adf(GraphAssembler::Uint32Constant(
                            &raw mut (*this).gasm_.base,
                            instance_types::FIRST_NONSTRING_TYPE as u32,
                        )),
                    )
                    .to_Node_ptr(),
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                    node,
                );
                break 'once;
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if GraphAssemblerLabel_0::IsUsed(end_label) {
            GraphAssembler::Goto(&raw mut (*this).gasm_.base, end_label);
            GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, end_label);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(object)
    }

    pub unsafe fn ReduceAssertNotNull(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let object = NodeProperties::GetValueInput(node, 0);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
        let op_parameter = *OpParameter::<
            AssertNotNullParameters,
            compiler_OpEqualTo_686cf<AssertNotNullParameters>,
            compiler_OpHash_b52b5<AssertNotNullParameters>,
        >(Node::op(node));
        // When able, implement a non-null assertion by loading from the object just
        // after the map word. This will trap for null and be handled by the trap
        // handler.
        if op_parameter.trap_id == trap_id::kTrapNullDereference {
            if !(*v8_flags.p()).wasm_skip_null_checks.to_bool() {
                // For supertypes of i31ref, we would need to check for i31ref anyway
                // before loading from the object, so we might as well just check directly
                // for null.
                // Exnrefs can hold any JS value, so do not use the trapping null check.
                if (*this).null_check_strategy_ == null_check_strategy::kExplicit
                    || op_parameter.type_.base.can_be_i31()
                    || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        kWasmExnRef.AsNonNull().base.to_ValueType(),
                        op_parameter.type_,
                        (*this).module_,
                    )
                    || !op_parameter.type_.base.use_wasm_null()
                {
                    WasmGraphAssembler::TrapIf(
                        &raw mut (*this).gasm_,
                        Self::IsNull(this, object, op_parameter.type_),
                        op_parameter.trap_id,
                    );
                    Self::UpdateSourcePosition(
                        this,
                        GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                        node,
                    );
                } else {
                    const { assert!(WasmStruct::kHeaderSize > kTaggedSize) };
                    const { assert!(WasmCustomMap::kHeaderSize > kTaggedSize) };
                    let trap_null = GraphAssembler::LoadTrapOnNull(
                        &raw mut (*this).gasm_.base,
                        MachineType::Int32(),
                        object,
                        GraphAssembler::IntPtrConstant(
                            &raw mut (*this).gasm_.base,
                            (kTaggedSize - kHeapObjectTag) as isize,
                        ),
                    );
                    Self::UpdateSourcePosition(this, trap_null, node);
                }
            }
        } else {
            WasmGraphAssembler::TrapIf(
                &raw mut (*this).gasm_,
                Self::IsNull(this, object, op_parameter.type_),
                op_parameter.trap_id,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(object)
    }

    pub unsafe fn ReduceNull(this: *mut Self, node: *mut Node) -> Reduction {
        let type_ = *OpParameter::<ValueType, compiler_OpEqualTo_686cf<ValueType>, compiler_OpHash_b52b5<ValueType>>(
            Node::op(node),
        );
        AdvancedReducer::Replace(Self::Null(this, type_))
    }

    pub unsafe fn ReduceIsNull(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let type_ = *OpParameter::<ValueType, compiler_OpEqualTo_686cf<ValueType>, compiler_OpHash_b52b5<ValueType>>(
            Node::op(node),
        );
        AdvancedReducer::Replace(Self::IsNull(this, object, type_))
    }

    pub unsafe fn ReduceIsNotNull(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let type_ = *OpParameter::<ValueType, compiler_OpEqualTo_686cf<ValueType>, compiler_OpHash_b52b5<ValueType>>(
            Node::op(node),
        );
        AdvancedReducer::Replace(
            GraphAssembler::Word32Equal(
                &raw mut (*this).gasm_.base,
                SloppyTNode::<Word32T>::new(Self::IsNull(this, object, type_)),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn ReduceRttCanon(this: *mut Self, node: *mut Node) -> Reduction {
        let type_index = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node));
        let instance_node = Node::InputAt(node, 0);
        let maps_list = WasmGraphAssembler::LoadImmutable(
            &raw mut (*this).gasm_,
            MachineType::TaggedPointer(),
            instance_node,
            WasmTrustedInstanceData::kManagedObjectMapsOffset as i32 - kHeapObjectTag,
        );
        AdvancedReducer::Replace(WasmGraphAssembler::LoadImmutable(
            &raw mut (*this).gasm_,
            MachineType::TaggedPointer(),
            maps_list,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(type_index)
                .wrapping_sub(kHeapObjectTag),
        ))
    }

    pub unsafe fn ReduceWasmAnyConvertExtern(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
        let mut end_label = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut end_label,
            &raw mut (*this).gasm_.base,
            machine_representation::kTagged,
        );
        rt::local!(null_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(null_label, &raw mut (*this).gasm_.base);
        rt::local!(smi_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(smi_label, &raw mut (*this).gasm_.base);
        rt::local!(int_to_smi_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(int_to_smi_label, &raw mut (*this).gasm_.base);
        rt::local!(heap_number_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(heap_number_label, &raw mut (*this).gasm_.base);
        rt::local!(custom_map_wrapper_label, GraphAssemblerLabel_0);
        GraphAssembler::MakeLabel(custom_map_wrapper_label, &raw mut (*this).gasm_.base);
        GraphAssembler::GotoIf(
            &raw mut (*this).gasm_.base,
            Self::IsNull(this, input, kWasmExternRef.base.to_ValueType()),
            null_label,
        );
        GraphAssembler::GotoIf(
            &raw mut (*this).gasm_.base,
            WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, input),
            smi_label,
        );
        let is_heap_number =
            WasmGraphAssembler::HasInstanceType(&raw mut (*this).gasm_, input, instance_types::HEAP_NUMBER_TYPE);
        GraphAssembler::GotoIf(&raw mut (*this).gasm_.base, is_heap_number, heap_number_label);
        GraphAssembler::GotoIf(
            &raw mut (*this).gasm_.base,
            WasmGraphAssembler::HasInstanceType(
                &raw mut (*this).gasm_,
                input,
                instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
            ),
            custom_map_wrapper_label,
        );
        // For anything else, just pass through the value.
        GraphAssembler::Goto_Node_ptr(&raw mut (*this).gasm_.base, &raw mut end_label, input);
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, null_label);
        GraphAssembler::Goto_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut end_label,
            Self::Null(this, kWasmNullRef.base.to_ValueType()),
        );
        // Canonicalize SMI.
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, smi_label);
        GraphAssembler::Goto_Node_ptr(&raw mut (*this).gasm_.base, &raw mut end_label, input);
        // Convert HeapNumber to SMI if possible.
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, heap_number_label);
        let float_value = WasmGraphAssembler::LoadFromObject(
            &raw mut (*this).gasm_,
            MachineType::Float64(),
            input,
            AccessBuilder::ForHeapNumberValue().offset.wrapping_sub(kHeapObjectTag),
        );
        // Check range of float value.
        GraphAssembler::GotoIf_Node_ptr(
            &raw mut (*this).gasm_.base,
            GraphAssembler::Float64LessThan(
                &raw mut (*this).gasm_.base,
                float_value,
                GraphAssembler::Float64Constant(&raw mut (*this).gasm_.base, kInt31MinValue as f64),
            ),
            &raw mut end_label,
            input,
        );
        GraphAssembler::GotoIf_Node_ptr(
            &raw mut (*this).gasm_.base,
            GraphAssembler::Float64LessThan(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Float64Constant(&raw mut (*this).gasm_.base, kInt31MaxValue as f64),
                float_value,
            ),
            &raw mut end_label,
            input,
        );
        // Check if value is -0.
        let is_minus_zero: *mut Node = if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).mcgraph_)) {
            let minus_zero = GraphAssembler::Int64Constant(
                &raw mut (*this).gasm_.base,
                base_bit_cast_T_144_2b5b3::<f64, isize>(&-0.0),
            );
            let float_bits = GraphAssembler::BitcastFloat64ToInt64(&raw mut (*this).gasm_.base, float_value);
            GraphAssembler::Word64Equal(&raw mut (*this).gasm_.base, float_bits, minus_zero)
        } else {
            let kMinusZeroLoBits: i32 = 0;
            let kMinusZeroHiBits: i32 = 1 << 31;
            let mut done = rt::room!(GraphAssemblerLabel_1);
            GraphAssembler::MakeLabel_MachineRepresentation(
                &raw mut done,
                &raw mut (*this).gasm_.base,
                machine_representation::kBit,
            );
            let value_lo = GraphAssembler::Float64ExtractLowWord32(&raw mut (*this).gasm_.base, float_value);
            GraphAssembler::GotoIfNot_Node_ptr(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(value_lo),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kMinusZeroLoBits,
                    )),
                )
                .to_Node_ptr(),
                &raw mut done,
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
            );
            let value_hi = GraphAssembler::Float64ExtractHighWord32(&raw mut (*this).gasm_.base, float_value);
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<BoolT>(
                &raw mut (*this).gasm_.base,
                &raw mut done,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(value_hi),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kMinusZeroHiBits,
                    )),
                ),
            );
            GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut done);
            GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0)
        };
        GraphAssembler::GotoIf_Node_ptr(&raw mut (*this).gasm_.base, is_minus_zero, &raw mut end_label, input);
        // Check if value is integral.
        let int_value = GraphAssembler::ChangeFloat64ToInt32(&raw mut (*this).gasm_.base, float_value);
        GraphAssembler::GotoIf(
            &raw mut (*this).gasm_.base,
            GraphAssembler::Float64Equal(
                &raw mut (*this).gasm_.base,
                float_value,
                GraphAssembler::ChangeInt32ToFloat64(&raw mut (*this).gasm_.base, int_value),
            ),
            int_to_smi_label,
        );
        GraphAssembler::Goto_Node_ptr(&raw mut (*this).gasm_.base, &raw mut end_label, input);
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, int_to_smi_label);
        GraphAssembler::Goto_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut end_label,
            WasmGraphAssembler::BuildChangeInt32ToSmi(&raw mut (*this).gasm_, int_value),
        );
        GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, custom_map_wrapper_label);
        GraphAssembler::Goto_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut end_label,
            WasmGraphAssembler::LoadFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                input,
                (offset_of!(WasmCustomMapWrapper, wrapped_) as i32).wrapping_sub(kHeapObjectTag),
            ),
        );
        GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut end_label);
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut end_label, 0),
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut end_label, 0))
    }

    pub unsafe fn ReduceWasmExternConvertAny(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::InputAt(node, 0);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let mut done = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut done,
            &raw mut (*this).gasm_.base,
            machine_representation::kTagged,
        );
        GraphAssembler::GotoIf_Node_ptr(
            &raw mut (*this).gasm_.base,
            Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
            &raw mut done,
            Self::Null(this, kWasmExternRef.base.to_ValueType()),
        );
        GraphAssembler::GotoIf_Node_ptr(
            &raw mut (*this).gasm_.base,
            WasmGraphAssembler::IsSmi(&raw mut (*this).gasm_, object),
            &raw mut done,
            object,
        );
        GraphAssembler::GotoIfNot_Node_ptr(
            &raw mut (*this).gasm_.base,
            WasmGraphAssembler::HasInstanceType(&raw mut (*this).gasm_, object, instance_types::WASM_CUSTOM_MAP_TYPE),
            &raw mut done,
            object,
        );
        // {object} is a WasmCustomMap.
        let maybe_wrapper = WasmGraphAssembler::LoadFromObject(
            &raw mut (*this).gasm_,
            MachineType::TaggedPointer(),
            object,
            (offset_of!(WasmCustomMap, js_wrapper_) as i32).wrapping_sub(kHeapObjectTag),
        );
        GraphAssembler::GotoIfNot_Node_ptr(
            &raw mut (*this).gasm_.base,
            Self::IsNull(this, maybe_wrapper, kWasmExternRef.base.to_ValueType()),
            &raw mut done,
            maybe_wrapper,
        );
        GraphAssembler::Goto_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut done,
            WasmGraphAssembler::CallBuiltin_Node_ptr(
                &raw mut (*this).gasm_,
                builtin::WasmExternConvertAny,
                <Flags<u8>>::base_new_T_a7beb(Operator::kEliminatable),
                object,
            ),
        );
        GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut done);
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0),
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0))
    }

    pub unsafe fn ReduceWasmStructGet(this: *mut Self, node: *mut Node) -> Reduction {
        let info = *OpParameter::<
            WasmFieldInfo,
            compiler_OpEqualTo_686cf<WasmFieldInfo>,
            compiler_OpHash_b52b5<WasmFieldInfo>,
        >(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let type_ = MachineType::TypeForRepresentation(
            StructType::field(info.type_, info.field_index as u32).base.machine_representation(),
            info.is_signed,
        );
        let offset = WasmGraphAssembler::FieldOffset(&raw mut (*this).gasm_, info.type_, info.field_index as u32);
        let explicit_null_check = info.null_check == kWithNullCheck
            && ((*this).null_check_strategy_ == null_check_strategy::kExplicit
                || info.field_index > kMaxStructFieldIndexForImplicitNullCheck);
        let implicit_null_check = info.null_check == kWithNullCheck && !explicit_null_check;
        if explicit_null_check {
            WasmGraphAssembler::TrapIf(
                &raw mut (*this).gasm_,
                Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
                trap_id::kTrapNullDereference,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
        }
        let load: *mut Node = if implicit_null_check {
            GraphAssembler::LoadTrapOnNull(&raw mut (*this).gasm_.base, type_, object, offset)
        } else if StructTypeBase::mutability(info.type_ as *const StructTypeBase, info.field_index as u32) {
            WasmGraphAssembler::LoadFromObject_Node_ptr(&raw mut (*this).gasm_, type_, object, offset)
        } else {
            WasmGraphAssembler::LoadImmutableFromObject_Node_ptr(&raw mut (*this).gasm_, type_, object, offset)
        };
        if implicit_null_check {
            Self::UpdateSourcePosition(this, load, node);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            load,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(load)
    }

    pub unsafe fn ReduceWasmStructSet(this: *mut Self, node: *mut Node) -> Reduction {
        let info = *OpParameter::<
            WasmFieldInfo,
            compiler_OpEqualTo_686cf<WasmFieldInfo>,
            compiler_OpHash_b52b5<WasmFieldInfo>,
        >(Node::op(node));
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let object = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let explicit_null_check = info.null_check == kWithNullCheck
            && ((*this).null_check_strategy_ == null_check_strategy::kExplicit
                || info.field_index > kMaxStructFieldIndexForImplicitNullCheck);
        let implicit_null_check = info.null_check == kWithNullCheck && !explicit_null_check;
        if explicit_null_check {
            WasmGraphAssembler::TrapIf(
                &raw mut (*this).gasm_,
                Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
                trap_id::kTrapNullDereference,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
        }
        let field_type = StructType::field(info.type_, info.field_index as u32);
        let offset = WasmGraphAssembler::FieldOffset(&raw mut (*this).gasm_, info.type_, info.field_index as u32);
        let store: *mut Node = if implicit_null_check {
            GraphAssembler::StoreTrapOnNull(
                &raw mut (*this).gasm_.base,
                StoreRepresentation::new(
                    field_type.base.machine_representation(),
                    if field_type.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier },
                ),
                object,
                offset,
                value,
            )
        } else if StructTypeBase::mutability(info.type_ as *const StructTypeBase, info.field_index as u32) {
            WasmGraphAssembler::StoreToObject_Node_ptr(
                &raw mut (*this).gasm_,
                ObjectAccessForGCStores(field_type),
                object,
                offset,
                value,
            )
        } else {
            WasmGraphAssembler::InitializeImmutableInObject_Node_ptr(
                &raw mut (*this).gasm_,
                ObjectAccessForGCStores(field_type),
                object,
                offset,
                value,
            )
        };
        if implicit_null_check {
            Self::UpdateSourcePosition(this, store, node);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            store,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(store)
    }

    pub unsafe fn ReduceWasmArrayGet(this: *mut Self, node: *mut Node) -> Reduction {
        let info = *OpParameter::<
            WasmElementInfo,
            compiler_OpEqualTo_686cf<WasmElementInfo>,
            compiler_OpHash_b52b5<WasmElementInfo>,
        >(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let index = NodeProperties::GetValueInput(node, 1);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let offset = WasmGraphAssembler::WasmArrayElementOffset(&raw mut (*this).gasm_, index, info.type_);
        let type_ = MachineType::TypeForRepresentation(
            (*info.type_).element_type().base.machine_representation(),
            info.is_signed,
        );
        let value: *mut Node = if (*info.type_).base.mutability() {
            WasmGraphAssembler::LoadFromObject_Node_ptr(&raw mut (*this).gasm_, type_, object, offset)
        } else {
            WasmGraphAssembler::LoadImmutableFromObject_Node_ptr(&raw mut (*this).gasm_, type_, object, offset)
        };
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceWasmArraySet(this: *mut Self, node: *mut Node) -> Reduction {
        let type_ = *OpParameter::<
            *const ArrayType,
            compiler_OpEqualTo_686cf<*const ArrayType>,
            compiler_OpHash_b52b5<*const ArrayType>,
        >(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let index = NodeProperties::GetValueInput(node, 1);
        let value = NodeProperties::GetValueInput(node, 2);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let offset = WasmGraphAssembler::WasmArrayElementOffset(&raw mut (*this).gasm_, index, type_);
        let access = ObjectAccessForGCStores((*type_).element_type());
        let store: *mut Node = if (*type_).base.mutability() {
            WasmGraphAssembler::StoreToObject_Node_ptr(&raw mut (*this).gasm_, access, object, offset, value)
        } else {
            WasmGraphAssembler::InitializeImmutableInObject_Node_ptr(
                &raw mut (*this).gasm_,
                access,
                object,
                offset,
                value,
            )
        };
        AdvancedReducer::Replace(store)
    }

    pub unsafe fn ReduceWasmArrayLength(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let null_check =
            *OpParameter::<bool, compiler_OpEqualTo_686cf<bool>, compiler_OpHash_b52b5<bool>>(Node::op(node));
        if (*this).null_check_strategy_ == null_check_strategy::kExplicit && null_check as i32 == kWithNullCheck as i32
        {
            WasmGraphAssembler::TrapIf(
                &raw mut (*this).gasm_,
                Self::IsNull(this, object, kWasmAnyRef.base.to_ValueType()),
                trap_id::kTrapNullDereference,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
        }
        let use_null_trap = (*this).null_check_strategy_ == null_check_strategy::kTrapHandler
            && null_check as i32 == kWithNullCheck as i32;
        let length: *mut Node = if use_null_trap {
            GraphAssembler::LoadTrapOnNull(
                &raw mut (*this).gasm_.base,
                MachineType::Uint32(),
                object,
                GraphAssembler::IntPtrConstant(
                    &raw mut (*this).gasm_.base,
                    (offset_of!(WasmArray, length_) - kHeapObjectTag as usize) as isize,
                ),
            )
        } else {
            WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::Uint32(),
                object,
                (offset_of!(WasmArray, length_) as i32).wrapping_sub(kHeapObjectTag),
            )
        };
        if use_null_trap {
            Self::UpdateSourcePosition(this, length, node);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            length,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(length)
    }

    pub unsafe fn ReduceWasmArrayInitializeLength(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let length = NodeProperties::GetValueInput(node, 1);
        GraphAssembler::InitializeEffectControl(
            &raw mut (*this).gasm_.base,
            NodeProperties::GetEffectInput(node, 0),
            NodeProperties::GetControlInput(node, 0),
        );
        let set_length = WasmGraphAssembler::InitializeImmutableInObject(
            &raw mut (*this).gasm_,
            ObjectAccess::new(MachineType::Uint32(), kNoWriteBarrier),
            object,
            (offset_of!(WasmArray, length_) as i32).wrapping_sub(kHeapObjectTag),
            length,
        );
        AdvancedReducer::Replace(set_length)
    }

    pub unsafe fn ReduceStringAsWtf16(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let str_ = NodeProperties::GetValueInput(node, 0);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
        let mut done = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut done,
            &raw mut (*this).gasm_.base,
            machine_representation::kTaggedPointer,
        );
        let instance_type = WasmGraphAssembler::LoadInstanceType(
            &raw mut (*this).gasm_,
            WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, str_),
        );
        let string_representation = GraphAssembler::Word32And(
            &raw mut (*this).gasm_.base,
            SloppyTNode::<Word32T>::new(instance_type),
            SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                &raw mut (*this).gasm_.base,
                kStringRepresentationMask as i32,
            )),
        )
        .to_Node_ptr();
        GraphAssembler::GotoIf_Node_ptr(
            &raw mut (*this).gasm_.base,
            GraphAssembler::Word32Equal(
                &raw mut (*this).gasm_.base,
                SloppyTNode::<Word32T>::new(string_representation),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    &raw mut (*this).gasm_.base,
                    kSeqStringTag as i32,
                )),
            )
            .to_Node_ptr(),
            &raw mut done,
            str_,
        );
        GraphAssembler::Goto_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut done,
            WasmGraphAssembler::CallBuiltin_Node_ptr(
                &raw mut (*this).gasm_,
                builtin::WasmStringAsWtf16,
                <Flags<u8>>::base_new_T_a7beb(Operator::kEliminatable),
                str_,
            ),
        );
        GraphAssembler::Bind::<1>(&raw mut (*this).gasm_.base, &raw mut done);
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0),
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(GraphAssemblerLabel_1::compiler_PhiAt_usize_f98d5(&raw mut done, 0))
    }

    pub unsafe fn ReduceStringPrepareForGetCodeunit(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let original_string = NodeProperties::GetValueInput(node, 0);
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
        let mut dispatch = rt::room!(GraphAssemblerLabel_3); // Offset.
        GraphAssembler::MakeLoopLabel_bda6(
            &raw mut dispatch,
            &raw mut (*this).gasm_.base,
            /* String. */ machine_representation::kTaggedPointer,
            /* Instance type. */ machine_representation::kWord32,
            machine_representation::kWord32,
        );
        let mut next = rt::room!(GraphAssemblerLabel_3); // Offset.
        GraphAssembler::MakeLabel_1c40(
            &raw mut next,
            &raw mut (*this).gasm_.base,
            /* String. */ machine_representation::kTaggedPointer,
            /* Instance type. */ machine_representation::kWord32,
            machine_representation::kWord32,
        );
        let mut direct_string = rt::room!(GraphAssemblerLabel_3); // Offset.
        GraphAssembler::MakeLabel_1c40(
            &raw mut direct_string,
            &raw mut (*this).gasm_.base,
            /* String. */ machine_representation::kTaggedPointer,
            /* Instance type. */ machine_representation::kWord32,
            machine_representation::kWord32,
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves, this
        // pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address and
        // any slice offset. The third, "character width", is a shift width, i.e. it
        // is 0 for one-byte strings, 1 for two-byte strings,
        // kCharWidthBailoutSentinel for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        let mut done = rt::room!(GraphAssemblerLabel_3); // Character width.
        GraphAssembler::MakeLabel_1c40(
            &raw mut done,
            &raw mut (*this).gasm_.base,
            /* String. */ machine_representation::kTagged,
            /* Offset. */ MachineType::PointerRepresentation(),
            machine_representation::kWord32,
        );
        let original_type = WasmGraphAssembler::LoadInstanceType(
            &raw mut (*this).gasm_,
            WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, original_string),
        );
        GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
            &raw mut (*this).gasm_.base,
            &raw mut dispatch,
            original_string,
            original_type,
            GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
        );
        GraphAssembler::Bind::<3>(&raw mut (*this).gasm_.base, &raw mut dispatch);
        {
            rt::local!(thin_string, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(thin_string, &raw mut (*this).gasm_.base);
            rt::local!(cons_string, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(cons_string, &raw mut (*this).gasm_.base);
            let string = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut dispatch, 0);
            let instance_type = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut dispatch, 1);
            let offset = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut dispatch, 2);
            GraphAssembler::GotoIf_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::internal_new_T_456_79adf(GraphAssembler::Word32And(
                        &raw mut (*this).gasm_.base,
                        SloppyTNode::<Word32T>::new(instance_type),
                        SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                            &raw mut (*this).gasm_.base,
                            kIsIndirectStringMask as i32,
                        )),
                    )),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        WasmGCLowering_ReduceStringPrepareForGetCodeunit_kIsDirectStringTag,
                    )),
                )
                .to_Node_ptr(),
                &raw mut direct_string,
                string,
                instance_type,
                offset,
            );
            // Handle indirect strings.
            let string_representation = GraphAssembler::Word32And(
                &raw mut (*this).gasm_.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    &raw mut (*this).gasm_.base,
                    kStringRepresentationMask as i32,
                )),
            )
            .to_Node_ptr();
            GraphAssembler::GotoIf(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kThinStringTag as i32,
                    )),
                )
                .to_Node_ptr(),
                thin_string,
            );
            GraphAssembler::GotoIf(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kConsStringTag as i32,
                    )),
                )
                .to_Node_ptr(),
                cons_string,
            );
            // Sliced string.
            let new_offset = GraphAssembler::Int32Add(
                &raw mut (*this).gasm_.base,
                offset,
                WasmGraphAssembler::BuildChangeSmiToInt32(
                    &raw mut (*this).gasm_,
                    WasmGraphAssembler::LoadImmutableFromObject(
                        &raw mut (*this).gasm_,
                        MachineType::TaggedSigned(),
                        string,
                        TaggedOffset(AccessBuilder::ForSlicedStringOffset()),
                    ),
                ),
            );
            let parent = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                string,
                TaggedOffset(AccessBuilder::ForSlicedStringParent()),
            );
            let parent_type = WasmGraphAssembler::LoadInstanceType(
                &raw mut (*this).gasm_,
                WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, parent),
            );
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut next,
                parent,
                parent_type,
                new_offset,
            );
            // Thin string.
            GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, thin_string);
            let actual = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                string,
                TaggedOffset(AccessBuilder::ForThinStringActual()),
            );
            let actual_type = WasmGraphAssembler::LoadInstanceType(
                &raw mut (*this).gasm_,
                WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, actual),
            );
            // ThinStrings always reference (internalized) direct strings.
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut direct_string,
                actual,
                actual_type,
                offset,
            );
            // Flat cons string. (Non-flat cons strings are ruled out by
            // string.as_wtf16.)
            GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, cons_string);
            let first = WasmGraphAssembler::LoadImmutableFromObject(
                &raw mut (*this).gasm_,
                MachineType::TaggedPointer(),
                string,
                TaggedOffset(AccessBuilder::ForConsStringFirst()),
            );
            let first_type = WasmGraphAssembler::LoadInstanceType(
                &raw mut (*this).gasm_,
                WasmGraphAssembler::LoadMap(&raw mut (*this).gasm_, first),
            );
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut next,
                first,
                first_type,
                offset,
            );
            GraphAssembler::Bind::<3>(&raw mut (*this).gasm_.base, &raw mut next);
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut dispatch,
                GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut next, 0),
                GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut next, 1),
                GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut next, 2),
            );
        }
        GraphAssembler::Bind::<3>(&raw mut (*this).gasm_.base, &raw mut direct_string);
        {
            let string = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut direct_string, 0);
            let instance_type = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut direct_string, 1);
            let offset = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut direct_string, 2);
            let is_onebyte = GraphAssembler::Word32And(
                &raw mut (*this).gasm_.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    &raw mut (*this).gasm_.base,
                    kStringEncodingMask as i32,
                )),
            )
            .to_Node_ptr();
            // Char width shift is 1 - (is_onebyte).
            const { assert!(kStringEncodingMask == 1 << 3) };
            let charwidth_shift = GraphAssembler::Int32Sub(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 1),
                GraphAssembler::Word32Shr(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(is_onebyte),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 3)),
                )
                .to_Node_ptr(),
            );
            rt::local!(external, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(external, &raw mut (*this).gasm_.base);
            let string_representation = GraphAssembler::Word32And(
                &raw mut (*this).gasm_.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    &raw mut (*this).gasm_.base,
                    kStringRepresentationMask as i32,
                )),
            )
            .to_Node_ptr();
            GraphAssembler::GotoIf(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32Equal(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kExternalStringTag as i32,
                    )),
                )
                .to_Node_ptr(),
                external,
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::ForSeqOneByteStringCharacter().header_size;
            let mut final_offset = GraphAssembler::Int32Add(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Int32Constant(
                    &raw mut (*this).gasm_.base,
                    chars_start_offset.wrapping_sub(kHeapObjectTag),
                ),
                GraphAssembler::Word32Shl(&raw mut (*this).gasm_.base, offset, charwidth_shift),
            );
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut done,
                string,
                WasmGraphAssembler::BuildChangeInt32ToIntPtr(&raw mut (*this).gasm_, final_offset),
                charwidth_shift,
            );
            // External string.
            GraphAssembler::Bind_0(&raw mut (*this).gasm_.base, external);
            GraphAssembler::GotoIf_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                GraphAssembler::Word32And(
                    &raw mut (*this).gasm_.base,
                    SloppyTNode::<Word32T>::new(instance_type),
                    SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        kUncachedExternalStringMask as i32,
                    )),
                )
                .to_Node_ptr(),
                &raw mut done,
                string,
                GraphAssembler::IntPtrConstant(&raw mut (*this).gasm_.base, 0),
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, kCharWidthBailoutSentinel),
            );
            let resource = WasmGraphAssembler::BuildLoadExternalPointerFromObject(
                &raw mut (*this).gasm_,
                string,
                AccessBuilder::ForExternalStringResourceData().offset,
                TagRange::new(kExternalStringResourceDataTag),
                GraphAssembler::LoadRootRegister(&raw mut (*this).gasm_.base),
            );
            let shifted_offset = GraphAssembler::Word32Shl(&raw mut (*this).gasm_.base, offset, charwidth_shift);
            final_offset = GraphAssembler::IntPtrAdd(
                &raw mut (*this).gasm_.base,
                resource,
                WasmGraphAssembler::BuildChangeInt32ToIntPtr(&raw mut (*this).gasm_, shifted_offset),
            );
            GraphAssembler::Goto_Node_ptr_Node_ptr_Node_ptr(
                &raw mut (*this).gasm_.base,
                &raw mut done,
                WasmGraphAssembler::SmiConstant(&raw mut (*this).gasm_, 0),
                final_offset,
                charwidth_shift,
            );
        }
        GraphAssembler::Bind::<3>(&raw mut (*this).gasm_.base, &raw mut done);
        let base = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut done, 0);
        let mut final_offset = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut done, 1);
        let charwidth_shift = GraphAssemblerLabel_3::compiler_PhiAt_usize_f98d5(&raw mut done, 2);
        let base_proj = NodeProperties::FindProjection(node, 0);
        let offset_proj = NodeProperties::FindProjection(node, 1);
        let charwidth_proj = NodeProperties::FindProjection(node, 2);
        if !base_proj.is_null() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                base_proj,
                base,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            );
            Node::Kill(base_proj);
        }
        if !offset_proj.is_null() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                offset_proj,
                final_offset,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            );
            Node::Kill(offset_proj);
        }
        if !charwidth_proj.is_null() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                charwidth_proj,
                charwidth_shift,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            );
            Node::Kill(charwidth_proj);
        }
        // Wire up the dangling end of the new effect chain.
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            node,
            GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
        );
        Node::Kill(node);
        AdvancedReducer::Replace(base)
    }
}

pub const WasmGCLowering_ReduceStringPrepareForGetCodeunit_kIsDirectStringTag: i32 = 0;

impl WasmGCLowering {
    pub unsafe fn UpdateSourcePosition(this: *mut Self, new_node: *mut Node, old_node: *mut Node) {
        if !(*this).source_position_table_.is_null() {
            let position = SourcePositionTable::GetSourcePosition_Node_ptr((*this).source_position_table_, old_node);
            SourcePositionTable::SetSourcePosition((*this).source_position_table_, new_node, position);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCLowering {
    pub base: AdvancedReducer,
    pub null_check_strategy_: NullCheckStrategy,
    pub gasm_: WasmGraphAssembler,
    pub module_: *const WasmModule,
    pub dead_: *mut Node,
    pub mcgraph_: *const MachineGraph,
    pub source_position_table_: *mut SourcePositionTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCLowering_vtable {
    pub destroy: unsafe fn(*mut WasmGCLowering),
    pub delete: unsafe fn(*mut WasmGCLowering),
    pub reducer_name: unsafe fn(*const WasmGCLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut WasmGCLowering),
    pub Reduce: unsafe fn(*mut WasmGCLowering, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmGCLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCLowering) { WasmGCLowering::dtor(this) }
}

pub static WasmGCLowering_VTABLE: rt::Const<(rt::VTable<WasmGCLowering_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCLowering_vtable {
        destroy: WasmGCLowering::dtor,
        delete: |p0| unsafe {
            WasmGCLowering::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: WasmGCLowering::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: WasmGCLowering::Reduce,
    },
},));

impl WasmGCLowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmGraphAssembler::dtor(&raw mut (*this).gasm_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmGCLowering".as_ptr() }
}
