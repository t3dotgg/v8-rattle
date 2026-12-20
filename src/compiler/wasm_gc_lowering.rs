// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-lowering.cc, src/compiler/wasm-gc-lowering.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{EXTERNAL_STRING_RESOURCE_DATA_TAG, HEAP_OBJECT_TAG, TagRange};
use crate::lib::array::{Array0, Array0_2, array};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, SloppyTNode, TNode, Uint32T, Word32T};
use crate::src::common::globals::{BranchHint, TAGGED_SIZE};
use crate::src::compiler::operator;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel, GraphAssemblerLabel0};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, OperatorProperty, op_parameter};
use crate::src::compiler::simplified_operator::{
    AssertNotNullParameters, FieldAccess, ObjectAccess, WasmElementInfo, WasmFieldInfo,
};
use crate::src::compiler::wasm_compiler_definitions::{
    CHAR_WIDTH_BAILOUT_SENTINEL, CheckForNull, NullCheckStrategy, SubtypeCheckExactness, WasmTypeCheckConfig,
};
use crate::src::compiler::wasm_graph_assembler::{WasmGraphAssembler, object_access_for_gc_stores};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, STRING_ENCODING_MASK, STRING_REPRESENTATION_MASK, UNCACHED_EXTERNAL_STRING_MASK,
    kConsStringTag, kExternalStringTag, kSeqStringTag, kThinStringTag,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::roots::roots::RootIndex;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    ValueType, WASM_ANY_REF, WASM_EXN_REF, WASM_EXTERN_REF, WASM_NULL_REF, WASM_REF_I31, generic_kind, is_null_kind,
};
use crate::src::wasm::wasm_constants::{
    INT31_MAX_VALUE, INT31_MIN_VALUE, MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_module::{WasmModule, get_subtyping_depth};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmCustomMapWrapper, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_subtyping::is_subtype_of_value_type;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCLowering {
    pub base: AdvancedReducer,
    pub null_check_strategy: NullCheckStrategy,
    pub gasm: WasmGraphAssembler,
    pub module: *const WasmModule,
    pub dead: *mut Node,
    pub mcgraph: *const MachineGraph,
    pub source_position_table: *mut SourcePositionTable,
}

impl WasmGCLowering {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmGraphAssembler::destroy(&raw mut (*this).gasm);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmGCLowering".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCLoweringVtable {
    pub destroy: unsafe fn(*mut WasmGCLowering),
    pub delete: unsafe fn(*mut WasmGCLowering),
    pub reducer_name: unsafe fn(*const WasmGCLowering) -> *const i8,
    pub finalize: unsafe fn(*mut WasmGCLowering),
    pub reduce: unsafe fn(*mut WasmGCLowering, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmGCLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCLowering) { WasmGCLowering::destroy(this) }
}

pub static WASM_GC_LOWERING_VTABLE: rt::Const<(rt::VTable<WasmGCLoweringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmGCLoweringVtable {
        destroy: WasmGCLowering::destroy,
        delete: |p0| unsafe {
            WasmGCLowering::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: WasmGCLowering::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: WasmGCLowering::reduce,
    },
},));

pub unsafe fn tagged_offset(access: FieldAccess) -> i32 { access.offset.wrapping_sub(HEAP_OBJECT_TAG) }

impl WasmGCLowering {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        mcgraph: *mut MachineGraph,
        module: *const WasmModule,
        disable_trap_handler: bool,
        source_position_table: *mut SourcePositionTable,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const WASM_GC_LOWERING_VTABLE.0.0.slots as *const rt::Table;
        (*this).null_check_strategy = if is_trap_handler_enabled() && !disable_trap_handler {
            NullCheckStrategy::TrapHandler
        } else {
            NullCheckStrategy::Explicit
        };
        WasmGraphAssembler::construct(&raw mut (*this).gasm, mcgraph, MachineGraph::zone(mcgraph));
        (*this).module = module;
        (*this).dead = MachineGraph::dead(mcgraph);
        (*this).mcgraph = mcgraph;
        (*this).source_position_table = source_position_table;
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::WasmTypeCheck => Self::reduce_wasm_type_check(this, node),
            IrOpcodeValue::WasmTypeCheckAbstract => Self::reduce_wasm_type_check_abstract(this, node),
            IrOpcodeValue::WasmTypeCast => Self::reduce_wasm_type_cast(this, node),
            IrOpcodeValue::WasmTypeCastAbstract => Self::reduce_wasm_type_cast_abstract(this, node),
            IrOpcodeValue::AssertNotNull => Self::reduce_assert_not_null(this, node),
            IrOpcodeValue::Null => Self::reduce_null(this, node),
            IrOpcodeValue::IsNull => Self::reduce_is_null(this, node),
            IrOpcodeValue::IsNotNull => Self::reduce_is_not_null(this, node),
            IrOpcodeValue::RttCanon => Self::reduce_rtt_canon(this, node),
            IrOpcodeValue::WasmAnyConvertExtern => Self::reduce_wasm_any_convert_extern(this, node),
            IrOpcodeValue::WasmExternConvertAny => Self::reduce_wasm_extern_convert_any(this, node),
            IrOpcodeValue::WasmStructGet => Self::reduce_wasm_struct_get(this, node),
            IrOpcodeValue::WasmStructSet => Self::reduce_wasm_struct_set(this, node),
            IrOpcodeValue::WasmArrayGet => Self::reduce_wasm_array_get(this, node),
            IrOpcodeValue::WasmArraySet => Self::reduce_wasm_array_set(this, node),
            IrOpcodeValue::WasmArrayLength => Self::reduce_wasm_array_length(this, node),
            IrOpcodeValue::WasmArrayInitializeLength => Self::reduce_wasm_array_initialize_length(this, node),
            IrOpcodeValue::StringAsWtf16 => Self::reduce_string_as_wtf16(this, node),
            IrOpcodeValue::StringPrepareForGetCodeunit => Self::reduce_string_prepare_for_get_codeunit(this, node),
            _ => Reducer::no_change(),
        }
    }

    pub unsafe fn null(this: *mut Self, type_: ValueType) -> *mut Node {
        let index: RootIndex = if type_.base.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        WasmGraphAssembler::load_immutable(
            &raw mut (*this).gasm,
            MachineType::Pointer(),
            GraphAssembler::load_root_register(&raw mut (*this).gasm.base),
            IsolateData::root_slot_offset(index),
        )
    }

    pub unsafe fn is_null(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        let null_value = GraphAssembler::uint_ptr_constant(
            &raw mut (*this).gasm.base,
            if type_.base.use_wasm_null() { crate::static_roots::WasmNull } else { crate::static_roots::NullValue }
                as usize,
        )
        .to_node_ptr();
        GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, object, null_value)
    }

    /// TODO(manoskouk): Use the Callbacks infrastructure from wasm-compiler.h to
    /// unify all check/cast implementations.
    /// TODO(manoskouk): Find a way to optimize branches on typechecks.
    pub unsafe fn reduce_wasm_type_check(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::input_at(node, 0);
        let rtt = Node::input_at(node, 1);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect_input, control_input);
        let mut end_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut end_label,
            &raw mut (*this).gasm.base,
            MachineRepresentation::Word32,
        );
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        if config.from.base.is_nullable() {
            let result: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
            GraphAssembler::goto_if_with_hint::<*mut Node>(
                &raw mut (*this).gasm.base,
                Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
                &raw mut end_label,
                BranchHint::False,
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, result),
            );
        }
        if object_can_be_i31 {
            GraphAssembler::goto_if::<*mut Node>(
                &raw mut (*this).gasm.base,
                WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                &raw mut end_label,
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
            );
        }
        let map = WasmGraphAssembler::load_map(&raw mut (*this).gasm, object);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            GraphAssembler::goto::<*mut Node>(
                &raw mut (*this).gasm.base,
                &raw mut end_label,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, map, rtt),
            );
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::is_data_ref_map(&raw mut (*this).gasm, map);
                GraphAssembler::goto_if_not_with_hint::<*mut Node>(
                    &raw mut (*this).gasm.base,
                    is_wasm_obj,
                    &raw mut end_label,
                    BranchHint::True,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                );
            }
            let maybe_match = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            );
            GraphAssembler::goto::<*mut Node>(
                &raw mut (*this).gasm.base,
                &raw mut end_label,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, maybe_match, rtt),
            );
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            GraphAssembler::goto_if_with_hint::<*mut Node>(
                &raw mut (*this).gasm.base,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, map, rtt),
                &raw mut end_label,
                BranchHint::True,
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 1),
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::is_data_ref_map(&raw mut (*this).gasm, map);
                GraphAssembler::goto_if_not_with_hint::<*mut Node>(
                    &raw mut (*this).gasm.base,
                    is_wasm_obj,
                    &raw mut end_label,
                    BranchHint::True,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                );
            }
            let type_info = WasmGraphAssembler::load_wasm_type_info(&raw mut (*this).gasm, map);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = WasmGraphAssembler::build_change_smi_to_int_ptr(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_immutable_from_object(
                        &raw mut (*this).gasm,
                        MachineType::TaggedSigned(),
                        type_info,
                        (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                    ),
                );
                GraphAssembler::goto_if_not_with_hint::<*mut Node>(
                    &raw mut (*this).gasm.base,
                    GraphAssembler::uint_less_than(
                        &raw mut (*this).gasm.base,
                        GraphAssembler::int_ptr_constant(&raw mut (*this).gasm.base, rtt_depth as isize),
                        supertypes_length,
                    ),
                    &raw mut end_label,
                    BranchHint::True,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                );
            }
            let maybe_match = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::SUPERTYPES_OFFSET
                    .wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth))
                    .wrapping_sub(HEAP_OBJECT_TAG),
            );
            GraphAssembler::goto::<*mut Node>(
                &raw mut (*this).gasm.base,
                &raw mut end_label,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, maybe_match, rtt),
            );
        }
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            &raw mut end_label,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            <GraphAssemblerLabel<1>>::phi_at_2(&raw mut end_label, 0),
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        // Meaningless argument.
        AdvancedReducer::replace(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut end_label, 0))
    }

    pub unsafe fn reduce_wasm_type_check_abstract(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::input_at(node, 0);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect_input, control_input);
        let mut result: *mut Node = std::ptr::null_mut::<Node>();
        let mut end_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut end_label,
            &raw mut (*this).gasm.base,
            MachineRepresentation::Word32,
        );
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = Self::is_null(this, object, config.from);
                break 'once;
            }
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.base.is_nullable() && !WASM_REF_I31.base.eq(config.to) {
                let result_2: i32 = if config.to.base.is_nullable() { 1 } else { 0 };
                GraphAssembler::goto_if_with_hint::<*mut Node>(
                    &raw mut (*this).gasm.base,
                    Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
                    &raw mut end_label,
                    BranchHint::False,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, result_2),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 {
                    WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object)
                } else {
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0)
                };
                break 'once;
            }
            if to_kind == generic_kind::EQ {
                if object_can_be_i31 {
                    GraphAssembler::goto_if_with_hint::<*mut Node>(
                        &raw mut (*this).gasm.base,
                        WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                        &raw mut end_label,
                        BranchHint::False,
                        GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 1),
                    );
                }
                result = WasmGraphAssembler::is_data_ref_map(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_map(&raw mut (*this).gasm, object),
                );
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                GraphAssembler::goto_if_with_hint::<*mut Node>(
                    &raw mut (*this).gasm.base,
                    WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                    &raw mut end_label,
                    BranchHint::False,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                );
            }
            if to_kind == generic_kind::ARRAY {
                result = WasmGraphAssembler::has_instance_type(
                    &raw mut (*this).gasm,
                    object,
                    instance_types::WASM_ARRAY_TYPE,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                result = GraphAssembler::word32_or(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(WasmGraphAssembler::has_instance_type(
                        &raw mut (*this).gasm,
                        object,
                        instance_types::WASM_STRUCT_TYPE,
                    )),
                    SloppyTNode::<Word32T>::new(WasmGraphAssembler::has_instance_type(
                        &raw mut (*this).gasm,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                    )),
                )
                .to_node_ptr();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                let instance_type = WasmGraphAssembler::load_instance_type(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_map(&raw mut (*this).gasm, object),
                );
                result = GraphAssembler::uint32_less_than(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Uint32T>::new(instance_type),
                    SloppyTNode::<Uint32T>::from_t_node(GraphAssembler::uint32_constant(
                        &raw mut (*this).gasm.base,
                        instance_types::FIRST_NONSTRING_TYPE as u32,
                    )),
                )
                .to_node_ptr();
                break 'once;
            }
            unreachable!();
        }
        if <GraphAssemblerLabel<1>>::is_used(&raw const end_label) {
            GraphAssembler::goto::<*mut Node>(&raw mut (*this).gasm.base, &raw mut end_label, result);
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                &raw mut end_label,
            );
            result = <GraphAssemblerLabel<1>>::phi_at_2(&raw mut end_label, 0);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            result,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        // Meaningless argument.
        AdvancedReducer::replace(result)
    }

    pub unsafe fn reduce_wasm_type_cast(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::input_at(node, 0);
        let rtt = Node::input_at(node, 1);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let rtt_depth = get_subtyping_depth((*this).module, config.to.ref_index());
        let object_can_be_i31 = config.from.base.can_be_i31();
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect_input, control_input);
        rt::local!(GraphAssemblerLabel0, end_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        let is_cast_from_any = config.from.base.is_reference_to(generic_kind::ANY);
        if config.from.base.is_nullable() {
            let is_null = Self::is_null(this, object, WASM_ANY_REF.base.to_value_type());
            if config.to.base.is_nullable() {
                GraphAssembler::goto_if_with_hint_branch_hint(
                    &raw mut (*this).gasm.base,
                    is_null,
                    end_label,
                    BranchHint::False,
                );
            } else if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                WasmGraphAssembler::trap_if(&raw mut (*this).gasm, is_null, trap_id::TRAP_ILLEGAL_CAST);
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
            }
        }
        if object_can_be_i31 {
            WasmGraphAssembler::trap_if(
                &raw mut (*this).gasm,
                WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
        }
        let map = WasmGraphAssembler::load_map(&raw mut (*this).gasm, object);
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            WasmGraphAssembler::trap_unless(
                &raw mut (*this).gasm,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, map, rtt),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
            GraphAssembler::goto_graph_assembler_label(&raw mut (*this).gasm.base, end_label);
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::is_data_ref_map(&raw mut (*this).gasm, map);
                WasmGraphAssembler::trap_unless(&raw mut (*this).gasm, is_wasm_obj, trap_id::TRAP_ILLEGAL_CAST);
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
            }
            let maybe_match = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            );
            WasmGraphAssembler::trap_unless(
                &raw mut (*this).gasm,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, maybe_match, rtt),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
            GraphAssembler::goto_graph_assembler_label(&raw mut (*this).gasm.base, end_label);
        } else {
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            GraphAssembler::goto_if_with_hint_branch_hint(
                &raw mut (*this).gasm.base,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, map, rtt),
                end_label,
                BranchHint::True,
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = WasmGraphAssembler::is_data_ref_map(&raw mut (*this).gasm, map);
                WasmGraphAssembler::trap_unless(&raw mut (*this).gasm, is_wasm_obj, trap_id::TRAP_ILLEGAL_CAST);
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
            }
            let type_info = WasmGraphAssembler::load_wasm_type_info(&raw mut (*this).gasm, map);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = WasmGraphAssembler::build_change_smi_to_int_ptr(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_immutable_from_object(
                        &raw mut (*this).gasm,
                        MachineType::TaggedSigned(),
                        type_info,
                        (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                    ),
                );
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    GraphAssembler::uint_less_than(
                        &raw mut (*this).gasm.base,
                        GraphAssembler::int_ptr_constant(&raw mut (*this).gasm.base, rtt_depth as isize),
                        supertypes_length,
                    ),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
            }
            let maybe_match = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::SUPERTYPES_OFFSET
                    .wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth))
                    .wrapping_sub(HEAP_OBJECT_TAG),
            );
            WasmGraphAssembler::trap_unless(
                &raw mut (*this).gasm,
                GraphAssembler::tagged_equal(&raw mut (*this).gasm.base, maybe_match, rtt),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
            GraphAssembler::goto_graph_assembler_label(&raw mut (*this).gasm.base, end_label);
        }
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            end_label,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_wasm_type_cast_abstract(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::input_at(node, 0);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let object_can_be_i31 = config.from.base.can_be_i31() || config.from.base.is_reference_to(generic_kind::EXTERN);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect_input, control_input);
        rt::local!(GraphAssemblerLabel0, end_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        let to_kind = config.to.base.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    Self::is_null(this, object, config.from),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need (i.e. the target type
            // is non-nullable (ref i31).
            if config.from.base.is_nullable() && !WASM_REF_I31.base.eq(config.to) {
                let is_null = Self::is_null(this, object, config.from);
                if config.to.base.is_nullable() {
                    GraphAssembler::goto_if_with_hint_branch_hint(
                        &raw mut (*this).gasm.base,
                        is_null,
                        end_label,
                        BranchHint::False,
                    );
                } else if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                    WasmGraphAssembler::trap_if(&raw mut (*this).gasm, is_null, trap_id::TRAP_ILLEGAL_CAST);
                    Self::update_source_position(
                        this,
                        GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                        node,
                    );
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: *mut Node = if object_can_be_i31 {
                    WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object)
                } else {
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0)
                };
                WasmGraphAssembler::trap_unless(&raw mut (*this).gasm, success, trap_id::TRAP_ILLEGAL_CAST);
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::EQ {
                if object_can_be_i31 {
                    GraphAssembler::goto_if_with_hint_branch_hint(
                        &raw mut (*this).gasm.base,
                        WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                        end_label,
                        BranchHint::False,
                    );
                }
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::is_data_ref_map(
                        &raw mut (*this).gasm,
                        WasmGraphAssembler::load_map(&raw mut (*this).gasm, object),
                    ),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                WasmGraphAssembler::trap_if(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
            }
            if to_kind == generic_kind::ARRAY {
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::has_instance_type(
                        &raw mut (*this).gasm,
                        object,
                        instance_types::WASM_ARRAY_TYPE,
                    ),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                GraphAssembler::goto_if_with_hint_branch_hint(
                    &raw mut (*this).gasm.base,
                    WasmGraphAssembler::has_instance_type(
                        &raw mut (*this).gasm,
                        object,
                        instance_types::WASM_STRUCT_TYPE,
                    ),
                    end_label,
                    BranchHint::True,
                );
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::has_instance_type(
                        &raw mut (*this).gasm,
                        object,
                        instance_types::WASM_CUSTOM_MAP_TYPE,
                    ),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                let instance_type = WasmGraphAssembler::load_instance_type(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_map(&raw mut (*this).gasm, object),
                );
                WasmGraphAssembler::trap_unless(
                    &raw mut (*this).gasm,
                    GraphAssembler::uint32_less_than(
                        &raw mut (*this).gasm.base,
                        SloppyTNode::<Uint32T>::new(instance_type),
                        SloppyTNode::<Uint32T>::from_t_node(GraphAssembler::uint32_constant(
                            &raw mut (*this).gasm.base,
                            instance_types::FIRST_NONSTRING_TYPE as u32,
                        )),
                    )
                    .to_node_ptr(),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(
                    this,
                    GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                    node,
                );
                break 'once;
            }
            unreachable!();
        }
        if GraphAssemblerLabel0::is_used(end_label) {
            GraphAssembler::goto_graph_assembler_label(&raw mut (*this).gasm.base, end_label);
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                end_label,
            );
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_assert_not_null(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
        let op_parameter = *operator::op_parameter::<
            AssertNotNullParameters,
            OpEqualTo<AssertNotNullParameters>,
            OpHash<AssertNotNullParameters>,
        >(Node::op(node));
        // When able, implement a non-null assertion by loading from the object just
        // after the map word. This will trap for null and be handled by the trap
        // handler.
        if op_parameter.trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if !(*V8_FLAGS.p()).wasm_skip_null_checks.to_bool() {
                // For supertypes of i31ref, we would need to check for i31ref anyway
                // before loading from the object, so we might as well just check directly
                // for null.
                // Exnrefs can hold any JS value, so do not use the trapping null check.
                if matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                    || op_parameter.type_.base.can_be_i31()
                    || is_subtype_of_value_type(
                        WASM_EXN_REF.as_non_null().base.to_value_type(),
                        op_parameter.type_,
                        (*this).module,
                    )
                    || !op_parameter.type_.base.use_wasm_null()
                {
                    WasmGraphAssembler::trap_if(
                        &raw mut (*this).gasm,
                        Self::is_null(this, object, op_parameter.type_),
                        op_parameter.trap_id,
                    );
                    Self::update_source_position(
                        this,
                        GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                        node,
                    );
                } else {
                    const { assert!(WasmStruct::HEADER_SIZE > TAGGED_SIZE) };
                    const { assert!(WasmCustomMap::HEADER_SIZE > TAGGED_SIZE) };
                    let trap_null = GraphAssembler::load_trap_on_null(
                        &raw mut (*this).gasm.base,
                        MachineType::Int32(),
                        object,
                        GraphAssembler::int_ptr_constant(
                            &raw mut (*this).gasm.base,
                            (TAGGED_SIZE - HEAP_OBJECT_TAG) as isize,
                        ),
                    );
                    Self::update_source_position(this, trap_null, node);
                }
            }
        } else {
            WasmGraphAssembler::trap_if(
                &raw mut (*this).gasm,
                Self::is_null(this, object, op_parameter.type_),
                op_parameter.trap_id,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            object,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_null(this: *mut Self, node: *mut Node) -> Reduction {
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(Node::op(node));
        AdvancedReducer::replace(Self::null(this, type_))
    }

    pub unsafe fn reduce_is_null(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(Node::op(node));
        AdvancedReducer::replace(Self::is_null(this, object, type_))
    }

    pub unsafe fn reduce_is_not_null(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(Node::op(node));
        AdvancedReducer::replace(
            GraphAssembler::word32_equal(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Word32T>::new(Self::is_null(this, object, type_)),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0)),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn reduce_rtt_canon(this: *mut Self, node: *mut Node) -> Reduction {
        let type_index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node));
        let instance_node = Node::input_at(node, 0);
        let maps_list = WasmGraphAssembler::load_immutable(
            &raw mut (*this).gasm,
            MachineType::TaggedPointer(),
            instance_node,
            WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32 - HEAP_OBJECT_TAG,
        );
        AdvancedReducer::replace(WasmGraphAssembler::load_immutable(
            &raw mut (*this).gasm,
            MachineType::TaggedPointer(),
            maps_list,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(type_index).wrapping_sub(HEAP_OBJECT_TAG),
        ))
    }

    pub unsafe fn reduce_wasm_any_convert_extern(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
        let mut end_label = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut end_label,
            &raw mut (*this).gasm.base,
            MachineRepresentation::Tagged,
        );
        rt::local!(GraphAssemblerLabel0, null_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        rt::local!(GraphAssemblerLabel0, smi_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        rt::local!(GraphAssemblerLabel0, int_to_smi_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        rt::local!(GraphAssemblerLabel0, heap_number_label = GraphAssembler::make_label(&raw mut (*this).gasm.base));
        rt::local!(
            GraphAssemblerLabel0,
            custom_map_wrapper_label = GraphAssembler::make_label(&raw mut (*this).gasm.base)
        );
        GraphAssembler::goto_if_2(
            &raw mut (*this).gasm.base,
            Self::is_null(this, input, WASM_EXTERN_REF.base.to_value_type()),
            null_label,
        );
        GraphAssembler::goto_if_2(
            &raw mut (*this).gasm.base,
            WasmGraphAssembler::is_smi(&raw mut (*this).gasm, input),
            smi_label,
        );
        let is_heap_number =
            WasmGraphAssembler::has_instance_type(&raw mut (*this).gasm, input, instance_types::HEAP_NUMBER_TYPE);
        GraphAssembler::goto_if_2(&raw mut (*this).gasm.base, is_heap_number, heap_number_label);
        GraphAssembler::goto_if_2(
            &raw mut (*this).gasm.base,
            WasmGraphAssembler::has_instance_type(
                &raw mut (*this).gasm,
                input,
                instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
            ),
            custom_map_wrapper_label,
        );
        // For anything else, just pass through the value.
        GraphAssembler::goto::<*mut Node>(&raw mut (*this).gasm.base, &raw mut end_label, input);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            null_label,
        );
        GraphAssembler::goto::<*mut Node>(
            &raw mut (*this).gasm.base,
            &raw mut end_label,
            Self::null(this, WASM_NULL_REF.base.to_value_type()),
        );
        // Canonicalize SMI.
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            smi_label,
        );
        GraphAssembler::goto::<*mut Node>(&raw mut (*this).gasm.base, &raw mut end_label, input);
        // Convert HeapNumber to SMI if possible.
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            heap_number_label,
        );
        let float_value = WasmGraphAssembler::load_from_object(
            &raw mut (*this).gasm,
            MachineType::Float64(),
            input,
            AccessBuilder::for_heap_number_value().offset.wrapping_sub(HEAP_OBJECT_TAG),
        );
        // Check range of float value.
        GraphAssembler::goto_if::<*mut Node>(
            &raw mut (*this).gasm.base,
            GraphAssembler::float64_less_than(
                &raw mut (*this).gasm.base,
                float_value,
                GraphAssembler::float64_constant(&raw mut (*this).gasm.base, INT31_MIN_VALUE as f64),
            ),
            &raw mut end_label,
            input,
        );
        GraphAssembler::goto_if::<*mut Node>(
            &raw mut (*this).gasm.base,
            GraphAssembler::float64_less_than(
                &raw mut (*this).gasm.base,
                GraphAssembler::float64_constant(&raw mut (*this).gasm.base, INT31_MAX_VALUE as f64),
                float_value,
            ),
            &raw mut end_label,
            input,
        );
        // Check if value is -0.
        let is_minus_zero: *mut Node = if MachineOperatorBuilder::is64(MachineGraph::machine((*this).mcgraph)) {
            let minus_zero = GraphAssembler::int64_constant(&raw mut (*this).gasm.base, bit_cast::<f64, isize>(&-0.0));
            let float_bits = GraphAssembler::bitcast_float64_to_int64(&raw mut (*this).gasm.base, float_value);
            GraphAssembler::word64_equal(&raw mut (*this).gasm.base, float_bits, minus_zero)
        } else {
            let minus_zero_lo_bits: i32 = 0;
            let minus_zero_hi_bits: i32 = 1 << 31;
            let mut done = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_label_machine_representation(
                &raw mut done,
                &raw mut (*this).gasm.base,
                MachineRepresentation::Bit,
            );
            let value_lo = GraphAssembler::float64_extract_low_word32(&raw mut (*this).gasm.base, float_value);
            GraphAssembler::goto_if_not::<*mut Node>(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(value_lo),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        minus_zero_lo_bits,
                    )),
                )
                .to_node_ptr(),
                &raw mut done,
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
            );
            let value_hi = GraphAssembler::float64_extract_high_word32(&raw mut (*this).gasm.base, float_value);
            GraphAssembler::goto::<TNode<BoolT>>(
                &raw mut (*this).gasm.base,
                &raw mut done,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(value_hi),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        minus_zero_hi_bits,
                    )),
                ),
            );
            GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                &raw mut done,
            );
            <GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0)
        };
        GraphAssembler::goto_if::<*mut Node>(&raw mut (*this).gasm.base, is_minus_zero, &raw mut end_label, input);
        // Check if value is integral.
        let int_value = GraphAssembler::change_float64_to_int32(&raw mut (*this).gasm.base, float_value);
        GraphAssembler::goto_if_2(
            &raw mut (*this).gasm.base,
            GraphAssembler::float64_equal(
                &raw mut (*this).gasm.base,
                float_value,
                GraphAssembler::change_int32_to_float64(&raw mut (*this).gasm.base, int_value),
            ),
            int_to_smi_label,
        );
        GraphAssembler::goto::<*mut Node>(&raw mut (*this).gasm.base, &raw mut end_label, input);
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            int_to_smi_label,
        );
        GraphAssembler::goto::<*mut Node>(
            &raw mut (*this).gasm.base,
            &raw mut end_label,
            WasmGraphAssembler::build_change_int32_to_smi(&raw mut (*this).gasm, int_value),
        );
        GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            custom_map_wrapper_label,
        );
        GraphAssembler::goto::<*mut Node>(
            &raw mut (*this).gasm.base,
            &raw mut end_label,
            WasmGraphAssembler::load_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                input,
                (offset_of!(WasmCustomMapWrapper, wrapped) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            ),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            &raw mut end_label,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            <GraphAssemblerLabel<1>>::phi_at_2(&raw mut end_label, 0),
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut end_label, 0))
    }

    pub unsafe fn reduce_wasm_extern_convert_any(this: *mut Self, node: *mut Node) -> Reduction {
        let object = Node::input_at(node, 0);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let mut done = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut done,
            &raw mut (*this).gasm.base,
            MachineRepresentation::Tagged,
        );
        GraphAssembler::goto_if::<*mut Node>(
            &raw mut (*this).gasm.base,
            Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
            &raw mut done,
            Self::null(this, WASM_EXTERN_REF.base.to_value_type()),
        );
        GraphAssembler::goto_if::<*mut Node>(
            &raw mut (*this).gasm.base,
            WasmGraphAssembler::is_smi(&raw mut (*this).gasm, object),
            &raw mut done,
            object,
        );
        GraphAssembler::goto_if_not::<*mut Node>(
            &raw mut (*this).gasm.base,
            WasmGraphAssembler::has_instance_type(&raw mut (*this).gasm, object, instance_types::WASM_CUSTOM_MAP_TYPE),
            &raw mut done,
            object,
        );
        // {object} is a WasmCustomMap.
        let maybe_wrapper = WasmGraphAssembler::load_from_object(
            &raw mut (*this).gasm,
            MachineType::TaggedPointer(),
            object,
            (offset_of!(WasmCustomMap, js_wrapper) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        );
        GraphAssembler::goto_if_not::<*mut Node>(
            &raw mut (*this).gasm.base,
            Self::is_null(this, maybe_wrapper, WASM_EXTERN_REF.base.to_value_type()),
            &raw mut done,
            maybe_wrapper,
        );
        GraphAssembler::goto::<*mut Node>(
            &raw mut (*this).gasm.base,
            &raw mut done,
            WasmGraphAssembler::call_builtin(
                &raw mut (*this).gasm,
                builtin::WasmExternConvertAny,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                object,
            ),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            &raw mut done,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            <GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0),
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0))
    }

    pub unsafe fn reduce_wasm_struct_get(this: *mut Self, node: *mut Node) -> Reduction {
        let info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let type_ = MachineType::TypeForRepresentation(
            StructType::field(info.type_, info.field_index as u32).base.machine_representation(),
            info.is_signed,
        );
        let offset = WasmGraphAssembler::field_offset(&raw mut (*this).gasm, info.type_, info.field_index as u32);
        let explicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck)
            && (matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || info.field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        if explicit_null_check {
            WasmGraphAssembler::trap_if(
                &raw mut (*this).gasm,
                Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
        }
        let load: *mut Node = if implicit_null_check {
            GraphAssembler::load_trap_on_null(&raw mut (*this).gasm.base, type_, object, offset)
        } else if StructTypeBase::mutability(info.type_ as *const StructTypeBase, info.field_index as u32) {
            WasmGraphAssembler::load_from_object_node(&raw mut (*this).gasm, type_, object, offset)
        } else {
            WasmGraphAssembler::load_immutable_from_object_node(&raw mut (*this).gasm, type_, object, offset)
        };
        if implicit_null_check {
            Self::update_source_position(this, load, node);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            load,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(load)
    }

    pub unsafe fn reduce_wasm_struct_set(this: *mut Self, node: *mut Node) -> Reduction {
        let info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let explicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck)
            && (matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
                || info.field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        if explicit_null_check {
            WasmGraphAssembler::trap_if(
                &raw mut (*this).gasm,
                Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
        }
        let field_type = StructType::field(info.type_, info.field_index as u32);
        let offset = WasmGraphAssembler::field_offset(&raw mut (*this).gasm, info.type_, info.field_index as u32);
        let store: *mut Node = if implicit_null_check {
            GraphAssembler::store_trap_on_null(
                &raw mut (*this).gasm.base,
                StoreRepresentation::new(
                    field_type.base.machine_representation(),
                    if field_type.base.is_ref() {
                        WriteBarrierKind::FullWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                ),
                object,
                offset,
                value,
            )
        } else if StructTypeBase::mutability(info.type_ as *const StructTypeBase, info.field_index as u32) {
            WasmGraphAssembler::store_to_object_node(
                &raw mut (*this).gasm,
                object_access_for_gc_stores(field_type),
                object,
                offset,
                value,
            )
        } else {
            WasmGraphAssembler::initialize_immutable_in_object_node(
                &raw mut (*this).gasm,
                object_access_for_gc_stores(field_type),
                object,
                offset,
                value,
            )
        };
        if implicit_null_check {
            Self::update_source_position(this, store, node);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            store,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(store)
    }

    pub unsafe fn reduce_wasm_array_get(this: *mut Self, node: *mut Node) -> Reduction {
        let info =
            *op_parameter::<WasmElementInfo, OpEqualTo<WasmElementInfo>, OpHash<WasmElementInfo>>(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let offset = WasmGraphAssembler::wasm_array_element_offset(&raw mut (*this).gasm, index, info.type_);
        let type_ = MachineType::TypeForRepresentation(
            (*info.type_).element_type().base.machine_representation(),
            info.is_signed,
        );
        let value: *mut Node = if (*info.type_).base.mutability() {
            WasmGraphAssembler::load_from_object_node(&raw mut (*this).gasm, type_, object, offset)
        } else {
            WasmGraphAssembler::load_immutable_from_object_node(&raw mut (*this).gasm, type_, object, offset)
        };
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_wasm_array_set(this: *mut Self, node: *mut Node) -> Reduction {
        let type_ =
            *op_parameter::<*const ArrayType, OpEqualTo<*const ArrayType>, OpHash<*const ArrayType>>(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let value = NodeProperties::get_value_input(node, 2);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let offset = WasmGraphAssembler::wasm_array_element_offset(&raw mut (*this).gasm, index, type_);
        let access = object_access_for_gc_stores((*type_).element_type());
        let store: *mut Node = if (*type_).base.mutability() {
            WasmGraphAssembler::store_to_object_node(&raw mut (*this).gasm, access, object, offset, value)
        } else {
            WasmGraphAssembler::initialize_immutable_in_object_node(
                &raw mut (*this).gasm,
                access,
                object,
                offset,
                value,
            )
        };
        AdvancedReducer::replace(store)
    }

    pub unsafe fn reduce_wasm_array_length(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let null_check = *op_parameter::<bool, OpEqualTo<bool>, OpHash<bool>>(Node::op(node));
        if matches!((*this).null_check_strategy, NullCheckStrategy::Explicit)
            && null_check as i32 == CheckForNull::WithNullCheck as i32
        {
            WasmGraphAssembler::trap_if(
                &raw mut (*this).gasm,
                Self::is_null(this, object, WASM_ANY_REF.base.to_value_type()),
                trap_id::TRAP_NULL_DEREFERENCE,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
        }
        let use_null_trap = matches!((*this).null_check_strategy, NullCheckStrategy::TrapHandler)
            && null_check as i32 == CheckForNull::WithNullCheck as i32;
        let length: *mut Node = if use_null_trap {
            GraphAssembler::load_trap_on_null(
                &raw mut (*this).gasm.base,
                MachineType::Uint32(),
                object,
                GraphAssembler::int_ptr_constant(
                    &raw mut (*this).gasm.base,
                    (offset_of!(WasmArray, length) - HEAP_OBJECT_TAG as usize) as isize,
                ),
            )
        } else {
            WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::Uint32(),
                object,
                (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            )
        };
        if use_null_trap {
            Self::update_source_position(this, length, node);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            length,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(length)
    }

    pub unsafe fn reduce_wasm_array_initialize_length(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let length = NodeProperties::get_value_input(node, 1);
        GraphAssembler::initialize_effect_control(
            &raw mut (*this).gasm.base,
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let set_length = WasmGraphAssembler::initialize_immutable_in_object(
            &raw mut (*this).gasm,
            ObjectAccess::new(MachineType::Uint32(), WriteBarrierKind::NoWriteBarrier),
            object,
            (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            length,
        );
        AdvancedReducer::replace(set_length)
    }

    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let str_ = NodeProperties::get_value_input(node, 0);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
        let mut done = rt::room!(GraphAssemblerLabel<1>);
        GraphAssembler::make_label_machine_representation(
            &raw mut done,
            &raw mut (*this).gasm.base,
            MachineRepresentation::TaggedPointer,
        );
        let instance_type = WasmGraphAssembler::load_instance_type(
            &raw mut (*this).gasm,
            WasmGraphAssembler::load_map(&raw mut (*this).gasm, str_),
        );
        let string_representation = GraphAssembler::word32_and(
            &raw mut (*this).gasm.base,
            SloppyTNode::<Word32T>::new(instance_type),
            SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                &raw mut (*this).gasm.base,
                STRING_REPRESENTATION_MASK as i32,
            )),
        )
        .to_node_ptr();
        GraphAssembler::goto_if::<*mut Node>(
            &raw mut (*this).gasm.base,
            GraphAssembler::word32_equal(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Word32T>::new(string_representation),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                    &raw mut (*this).gasm.base,
                    kSeqStringTag as i32,
                )),
            )
            .to_node_ptr(),
            &raw mut done,
            str_,
        );
        GraphAssembler::goto::<*mut Node>(
            &raw mut (*this).gasm.base,
            &raw mut done,
            WasmGraphAssembler::call_builtin(
                &raw mut (*this).gasm,
                builtin::WasmStringAsWtf16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                str_,
            ),
        );
        GraphAssembler::bind::<1, array<*mut Node, 1>, array<MachineRepresentation, 1>>(
            &raw mut (*this).gasm.base,
            &raw mut done,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            <GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0),
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(<GraphAssemblerLabel<1>>::phi_at_2(&raw mut done, 0))
    }

    pub unsafe fn reduce_string_prepare_for_get_codeunit(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let original_string = NodeProperties::get_value_input(node, 0);
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
        let mut dispatch = rt::room!(GraphAssemblerLabel<3>); // Offset.
        GraphAssembler::make_loop_label_machine_representation_machine_representation(
            &raw mut dispatch,
            &raw mut (*this).gasm.base,
            /* String. */ MachineRepresentation::TaggedPointer,
            /* Instance type. */ MachineRepresentation::Word32,
            MachineRepresentation::Word32,
        );
        let mut next = rt::room!(GraphAssemblerLabel<3>); // Offset.
        GraphAssembler::make_label_machine_representation_machine_representation_machine_representation(
            &raw mut next,
            &raw mut (*this).gasm.base,
            /* String. */ MachineRepresentation::TaggedPointer,
            /* Instance type. */ MachineRepresentation::Word32,
            MachineRepresentation::Word32,
        );
        let mut direct_string = rt::room!(GraphAssemblerLabel<3>); // Offset.
        GraphAssembler::make_label_machine_representation_machine_representation_machine_representation(
            &raw mut direct_string,
            &raw mut (*this).gasm.base,
            /* String. */ MachineRepresentation::TaggedPointer,
            /* Instance type. */ MachineRepresentation::Word32,
            MachineRepresentation::Word32,
        );
        // These values will be used to replace the original node's projections.
        // The first, "string", is either a SeqString or Tagged<Smi>(0) (in case of
        // external string). Notably this makes it GC-safe: if that string moves, this
        // pointer will be updated accordingly. The second, "offset", has full
        // register width so that it can be used to store external pointers: for
        // external strings, we add up the character backing store's base address and
        // any slice offset. The third, "character width", is a shift width, i.e. it
        // is 0 for one-byte strings, 1 for two-byte strings,
        // CHAR_WIDTH_BAILOUT_SENTINEL for uncached external strings (for which
        // "string"/"offset" are invalid and unusable).
        let mut done = rt::room!(GraphAssemblerLabel<3>); // Character width.
        GraphAssembler::make_label_machine_representation_machine_representation_machine_representation(
            &raw mut done,
            &raw mut (*this).gasm.base,
            /* String. */ MachineRepresentation::Tagged,
            /* Offset. */ MachineType::PointerRepresentation(),
            MachineRepresentation::Word32,
        );
        let original_type = WasmGraphAssembler::load_instance_type(
            &raw mut (*this).gasm,
            WasmGraphAssembler::load_map(&raw mut (*this).gasm, original_string),
        );
        GraphAssembler::goto_node_ptr(
            &raw mut (*this).gasm.base,
            &raw mut dispatch,
            original_string,
            original_type,
            GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
        );
        GraphAssembler::bind::<3, array<*mut Node, 3>, array<MachineRepresentation, 3>>(
            &raw mut (*this).gasm.base,
            &raw mut dispatch,
        );
        {
            rt::local!(GraphAssemblerLabel0, thin_string = GraphAssembler::make_label(&raw mut (*this).gasm.base));
            rt::local!(GraphAssemblerLabel0, cons_string = GraphAssembler::make_label(&raw mut (*this).gasm.base));
            let string = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut dispatch, 0);
            let instance_type = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut dispatch, 1);
            let offset = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut dispatch, 2);
            GraphAssembler::goto_if_node(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::from_t_node(GraphAssembler::word32_and(
                        &raw mut (*this).gasm.base,
                        SloppyTNode::<Word32T>::new(instance_type),
                        SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                            &raw mut (*this).gasm.base,
                            IS_INDIRECT_STRING_MASK as i32,
                        )),
                    )),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        IS_DIRECT_STRING_TAG,
                    )),
                )
                .to_node_ptr(),
                &raw mut direct_string,
                string,
                instance_type,
                offset,
            );
            // Handle indirect strings.
            let string_representation = GraphAssembler::word32_and(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                    &raw mut (*this).gasm.base,
                    STRING_REPRESENTATION_MASK as i32,
                )),
            )
            .to_node_ptr();
            GraphAssembler::goto_if_2(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        kThinStringTag as i32,
                    )),
                )
                .to_node_ptr(),
                thin_string,
            );
            GraphAssembler::goto_if_2(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        kConsStringTag as i32,
                    )),
                )
                .to_node_ptr(),
                cons_string,
            );
            // Sliced string.
            let new_offset = GraphAssembler::int32_add(
                &raw mut (*this).gasm.base,
                offset,
                WasmGraphAssembler::build_change_smi_to_int32(
                    &raw mut (*this).gasm,
                    WasmGraphAssembler::load_immutable_from_object(
                        &raw mut (*this).gasm,
                        MachineType::TaggedSigned(),
                        string,
                        tagged_offset(AccessBuilder::for_sliced_string_offset()),
                    ),
                ),
            );
            let parent = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_sliced_string_parent()),
            );
            let parent_type = WasmGraphAssembler::load_instance_type(
                &raw mut (*this).gasm,
                WasmGraphAssembler::load_map(&raw mut (*this).gasm, parent),
            );
            GraphAssembler::goto_node_ptr(&raw mut (*this).gasm.base, &raw mut next, parent, parent_type, new_offset);
            // Thin string.
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                thin_string,
            );
            let actual = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_thin_string_actual()),
            );
            let actual_type = WasmGraphAssembler::load_instance_type(
                &raw mut (*this).gasm,
                WasmGraphAssembler::load_map(&raw mut (*this).gasm, actual),
            );
            // ThinStrings always reference (internalized) direct strings.
            GraphAssembler::goto_node_ptr(
                &raw mut (*this).gasm.base,
                &raw mut direct_string,
                actual,
                actual_type,
                offset,
            );
            // Flat cons string. (Non-flat cons strings are ruled out by
            // string.as_wtf16.)
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                cons_string,
            );
            let first = WasmGraphAssembler::load_immutable_from_object(
                &raw mut (*this).gasm,
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_cons_string_first()),
            );
            let first_type = WasmGraphAssembler::load_instance_type(
                &raw mut (*this).gasm,
                WasmGraphAssembler::load_map(&raw mut (*this).gasm, first),
            );
            GraphAssembler::goto_node_ptr(&raw mut (*this).gasm.base, &raw mut next, first, first_type, offset);
            GraphAssembler::bind::<3, array<*mut Node, 3>, array<MachineRepresentation, 3>>(
                &raw mut (*this).gasm.base,
                &raw mut next,
            );
            GraphAssembler::goto_node_ptr(
                &raw mut (*this).gasm.base,
                &raw mut dispatch,
                <GraphAssemblerLabel<3>>::phi_at_2(&raw mut next, 0),
                <GraphAssemblerLabel<3>>::phi_at_2(&raw mut next, 1),
                <GraphAssemblerLabel<3>>::phi_at_2(&raw mut next, 2),
            );
        }
        GraphAssembler::bind::<3, array<*mut Node, 3>, array<MachineRepresentation, 3>>(
            &raw mut (*this).gasm.base,
            &raw mut direct_string,
        );
        {
            let string = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut direct_string, 0);
            let instance_type = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut direct_string, 1);
            let offset = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut direct_string, 2);
            let is_onebyte = GraphAssembler::word32_and(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                    &raw mut (*this).gasm.base,
                    STRING_ENCODING_MASK as i32,
                )),
            )
            .to_node_ptr();
            // Char width shift is 1 - (is_onebyte).
            const { assert!(STRING_ENCODING_MASK == 1 << 3) };
            let charwidth_shift = GraphAssembler::int32_sub(
                &raw mut (*this).gasm.base,
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 1),
                GraphAssembler::word32_shr(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(is_onebyte),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 3)),
                )
                .to_node_ptr(),
            );
            rt::local!(GraphAssemblerLabel0, external = GraphAssembler::make_label(&raw mut (*this).gasm.base));
            let string_representation = GraphAssembler::word32_and(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Word32T>::new(instance_type),
                SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                    &raw mut (*this).gasm.base,
                    STRING_REPRESENTATION_MASK as i32,
                )),
            )
            .to_node_ptr();
            GraphAssembler::goto_if_2(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_equal(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(string_representation),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        kExternalStringTag as i32,
                    )),
                )
                .to_node_ptr(),
                external,
            );
            // Sequential string.
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let mut final_offset = GraphAssembler::int32_add(
                &raw mut (*this).gasm.base,
                GraphAssembler::int32_constant(
                    &raw mut (*this).gasm.base,
                    chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG),
                ),
                GraphAssembler::word32_shl(&raw mut (*this).gasm.base, offset, charwidth_shift),
            );
            GraphAssembler::goto_node_ptr(
                &raw mut (*this).gasm.base,
                &raw mut done,
                string,
                WasmGraphAssembler::build_change_int32_to_int_ptr(&raw mut (*this).gasm, final_offset),
                charwidth_shift,
            );
            // External string.
            GraphAssembler::bind::<0, Array0_2<*mut Node>, Array0<MachineRepresentation, 1>>(
                &raw mut (*this).gasm.base,
                external,
            );
            GraphAssembler::goto_if_node(
                &raw mut (*this).gasm.base,
                GraphAssembler::word32_and(
                    &raw mut (*this).gasm.base,
                    SloppyTNode::<Word32T>::new(instance_type),
                    SloppyTNode::<Word32T>::new(GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        UNCACHED_EXTERNAL_STRING_MASK as i32,
                    )),
                )
                .to_node_ptr(),
                &raw mut done,
                string,
                GraphAssembler::int_ptr_constant(&raw mut (*this).gasm.base, 0),
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let resource = WasmGraphAssembler::build_load_external_pointer_from_object(
                &raw mut (*this).gasm,
                string,
                AccessBuilder::for_external_string_resource_data().offset,
                TagRange::new(EXTERNAL_STRING_RESOURCE_DATA_TAG),
                GraphAssembler::load_root_register(&raw mut (*this).gasm.base),
            );
            let shifted_offset = GraphAssembler::word32_shl(&raw mut (*this).gasm.base, offset, charwidth_shift);
            final_offset = GraphAssembler::int_ptr_add(
                &raw mut (*this).gasm.base,
                resource,
                WasmGraphAssembler::build_change_int32_to_int_ptr(&raw mut (*this).gasm, shifted_offset),
            );
            GraphAssembler::goto_node_ptr(
                &raw mut (*this).gasm.base,
                &raw mut done,
                WasmGraphAssembler::smi_constant(&raw mut (*this).gasm, 0),
                final_offset,
                charwidth_shift,
            );
        }
        GraphAssembler::bind::<3, array<*mut Node, 3>, array<MachineRepresentation, 3>>(
            &raw mut (*this).gasm.base,
            &raw mut done,
        );
        let base = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut done, 0);
        let mut final_offset = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut done, 1);
        let charwidth_shift = <GraphAssemblerLabel<3>>::phi_at_2(&raw mut done, 2);
        let base_proj = NodeProperties::find_projection(node, 0);
        let offset_proj = NodeProperties::find_projection(node, 1);
        let charwidth_proj = NodeProperties::find_projection(node, 2);
        if !base_proj.is_null() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                base_proj,
                base,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
            );
            Node::kill(base_proj);
        }
        if !offset_proj.is_null() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                offset_proj,
                final_offset,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
            );
            Node::kill(offset_proj);
        }
        if !charwidth_proj.is_null() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                charwidth_proj,
                charwidth_shift,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
            );
            Node::kill(charwidth_proj);
        }
        // Wire up the dangling end of the new effect chain.
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            node,
            GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
            GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
        );
        Node::kill(node);
        AdvancedReducer::replace(base)
    }
}

pub const IS_DIRECT_STRING_TAG: i32 = 0;

impl WasmGCLowering {
    pub unsafe fn update_source_position(this: *mut Self, new_node: *mut Node, old_node: *mut Node) {
        if !(*this).source_position_table.is_null() {
            let position = SourcePositionTable::get_source_position((*this).source_position_table, old_node);
            SourcePositionTable::set_source_position((*this).source_position_table, new_node, position);
        }
    }
}
