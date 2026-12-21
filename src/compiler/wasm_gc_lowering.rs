// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-lowering.cc, src/compiler/wasm-gc-lowering.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{CppHeapPointerTagRange, EXTERNAL_STRING_RESOURCE_DATA_TAG, HEAP_OBJECT_TAG};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, SloppyTNode, TNode};
use crate::src::common::globals::{BranchHint, TAGGED_SIZE};
use crate::src::compiler::operator;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::graph_assembler::{GraphAssemblerLabel, GraphAssemblerLabel0};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::StoreRepresentation;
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
use crate::src::wasm::struct_types::ArrayType;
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::NO_SOURCE_POSITION, src::wasm::value_type::RefTypeKind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCLowering {
    pub base: AdvancedReducer,
    pub null_check_strategy: NullCheckStrategy,
    pub gasm: WasmGraphAssembler,
    pub module: Ptr<WasmModule>,
    pub dead: Ptr<Node>,
    pub mcgraph: Ptr<MachineGraph>,
    pub source_position_table: Ptr<SourcePositionTable>,
}

rt::derives!(WasmGCLowering, base: AdvancedReducer);

impl WasmGCLowering {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.gasm.destroy();
        AdvancedReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"WasmGCLowering".p() }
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
    unsafe fn destroy(this: *mut WasmGCLowering) { WasmGCLowering::destroy(&*this) }
}

pub static WASM_GC_LOWERING_VTABLE: rt::Const<(rt::VTable<WasmGCLoweringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmGCLoweringVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

// DCHECK(access.base_is_tagged);
pub unsafe fn tagged_offset(access: FieldAccess) -> i32 { access.offset.wrapping_sub(HEAP_OBJECT_TAG) }

impl WasmGCLowering {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        mcgraph: Ptr<MachineGraph>,
        module: Ptr<WasmModule>,
        disable_trap_handler: bool,
        source_position_table: Ptr<SourcePositionTable>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(WASM_GC_LOWERING_VTABLE));
        self.m().null_check_strategy = if is_trap_handler_enabled() && !disable_trap_handler {
            NullCheckStrategy::TrapHandler
        } else {
            NullCheckStrategy::Explicit
        };
        self.gasm.construct(mcgraph, mcgraph.zone());
        self.m().module = module;
        self.m().dead = mcgraph.dead();
        self.m().mcgraph = mcgraph;
        self.m().source_position_table = source_position_table;
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::WasmTypeCheck => self.reduce_wasm_type_check(node),
            IrOpcodeValue::WasmTypeCheckAbstract => self.reduce_wasm_type_check_abstract(node),
            IrOpcodeValue::WasmTypeCast => self.reduce_wasm_type_cast(node),
            IrOpcodeValue::WasmTypeCastAbstract => self.reduce_wasm_type_cast_abstract(node),
            IrOpcodeValue::AssertNotNull => self.reduce_assert_not_null(node),
            IrOpcodeValue::Null => self.reduce_null(node),
            IrOpcodeValue::IsNull => self.reduce_is_null(node),
            IrOpcodeValue::IsNotNull => self.reduce_is_not_null(node),
            IrOpcodeValue::RttCanon => self.reduce_rtt_canon(node),
            IrOpcodeValue::WasmAnyConvertExtern => self.reduce_wasm_any_convert_extern(node),
            IrOpcodeValue::WasmExternConvertAny => self.reduce_wasm_extern_convert_any(node),
            IrOpcodeValue::WasmStructGet => self.reduce_wasm_struct_get(node),
            IrOpcodeValue::WasmStructSet => self.reduce_wasm_struct_set(node),
            IrOpcodeValue::WasmArrayGet => self.reduce_wasm_array_get(node),
            IrOpcodeValue::WasmArraySet => self.reduce_wasm_array_set(node),
            IrOpcodeValue::WasmArrayLength => self.reduce_wasm_array_length(node),
            IrOpcodeValue::WasmArrayInitializeLength => self.reduce_wasm_array_initialize_length(node),
            IrOpcodeValue::StringAsWtf16 => self.reduce_string_as_wtf16(node),
            IrOpcodeValue::StringPrepareForGetCodeunit => self.reduce_string_prepare_for_get_codeunit(node),
            _ => Reducer::no_change(),
        }
    }

    pub unsafe fn null(&self, type_: ValueType) -> Ptr<Node> {
        let index: RootIndex = if type_.use_wasm_null() { RootIndex::WasmNull } else { RootIndex::NullValue };
        self.gasm.load_immutable(
            MachineType::Pointer(),
            self.gasm.load_root_register(),
            IsolateData::root_slot_offset(index),
        )
    }

    pub unsafe fn is_null(&self, object: Ptr<Node>, type_: ValueType) -> Ptr<Node> {
        let null_value = self
            .gasm
            .uint_ptr_constant(if type_.use_wasm_null() {
                crate::static_roots::WasmNull
            } else {
                crate::static_roots::NullValue
            } as usize)
            .to_node_ptr();
        self.gasm.tagged_equal(object, null_value)
    }

    /// TODO(manoskouk): Use the Callbacks infrastructure from wasm-compiler.h to
    /// unify all check/cast implementations.
    /// TODO(manoskouk): Find a way to optimize branches on typechecks.
    pub unsafe fn reduce_wasm_type_check(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCheck));
        let object = node.input_at(0);
        let rtt = node.input_at(1);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let rtt_depth = get_subtyping_depth(self.module, config.to.ref_index());
        let object_can_be_i31 = config.from.can_be_i31();
        self.gasm.initialize_effect_control(effect_input, control_input);
        rt::local!(GraphAssemblerLabel<1>, mut end_label = self.gasm.make_label_with_rep(MachineRepresentation::Word32));
        let is_cast_from_any = config.from.is_reference_to(generic_kind::ANY);
        if config.from.is_nullable() {
            let result: i32 = if config.to.is_nullable() { 1 } else { 0 };
            self.gasm.goto_if_with_hint::<Ptr<Node>>(
                self.is_null(object, WASM_ANY_REF.to_value_type()),
                end_label.p(),
                BranchHint::False,
                self.gasm.int32_constant(result),
            );
        }
        if object_can_be_i31 {
            self.gasm.goto_if::<Ptr<Node>>(self.gasm.is_smi(object), end_label.p(), self.gasm.int32_constant(0));
        }
        let map = self.gasm.load_map(object);
        rt::dcheck!(
            !self.module.type_(config.to.ref_index()).is_final
                || !matches!(config.exactness, SubtypeCheckExactness::MayBeSubtype)
        );
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            self.gasm.goto::<Ptr<Node>>(end_label.p(), self.gasm.tagged_equal(map, rtt));
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            rt::dcheck!(matches!(config.to.base.ref_type_kind(), RefTypeKind::Struct));
            rt::dcheck!(self.module.type_(config.to.ref_index()).has_descriptor());
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = self.gasm.is_data_ref_map(map);
                self.gasm.goto_if_not_with_hint::<Ptr<Node>>(
                    is_wasm_obj,
                    end_label.p(),
                    BranchHint::True,
                    self.gasm.int32_constant(0),
                );
            }
            let maybe_match = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            );
            self.gasm.goto::<Ptr<Node>>(end_label.p(), self.gasm.tagged_equal(maybe_match, rtt));
        } else {
            rt::dcheck!(matches!(config.exactness, SubtypeCheckExactness::MayBeSubtype));
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            self.gasm.goto_if_with_hint::<Ptr<Node>>(
                self.gasm.tagged_equal(map, rtt),
                end_label.p(),
                BranchHint::True,
                self.gasm.int32_constant(1),
            );
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = self.gasm.is_data_ref_map(map);
                self.gasm.goto_if_not_with_hint::<Ptr<Node>>(
                    is_wasm_obj,
                    end_label.p(),
                    BranchHint::True,
                    self.gasm.int32_constant(0),
                );
            }
            let type_info = self.gasm.load_wasm_type_info(map);
            rt::dcheck!(rtt_depth >= 0);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = self.gasm.build_change_smi_to_int_ptr(self.gasm.load_immutable_from_object(
                    MachineType::TaggedSigned(),
                    type_info,
                    (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                ));
                self.gasm.goto_if_not_with_hint::<Ptr<Node>>(
                    self.gasm.uint_less_than(self.gasm.int_ptr_constant(rtt_depth as isize), supertypes_length),
                    end_label.p(),
                    BranchHint::True,
                    self.gasm.int32_constant(0),
                );
            }
            let maybe_match = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::SUPERTYPES_OFFSET
                    .wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth))
                    .wrapping_sub(HEAP_OBJECT_TAG),
            );
            self.gasm.goto::<Ptr<Node>>(end_label.p(), self.gasm.tagged_equal(maybe_match, rtt));
        }
        self.gasm.bind::<1>(end_label.p());
        self.replace_with_value(
            node,
            end_label.phi_at(0),
            self.gasm.effect().to_node_ptr(),
            self.gasm.control().to_node_ptr(),
        );
        node.kill();
        // Meaningless argument.
        AdvancedReducer::replace(end_label.phi_at(0))
    }

    pub unsafe fn reduce_wasm_type_check_abstract(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCheckAbstract));
        let object = node.input_at(0);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let object_can_be_i31 = config.from.can_be_i31() || config.from.is_reference_to(generic_kind::EXTERN);
        self.gasm.initialize_effect_control(effect_input, control_input);
        let mut result: Ptr<Node> = Ptr::null();
        rt::local!(GraphAssemblerLabel<1>, mut end_label = self.gasm.make_label_with_rep(MachineRepresentation::Word32));
        rt::dcheck!(config.to.base.is_abstract_ref());
        let to_kind = config.to.generic_kind();
        'once: {
            // The none-types only perform a null check. They need no control flow.
            if is_null_kind(to_kind) {
                result = self.is_null(object, config.from);
                break 'once;
            }
            // Null checks performed by any other type check need control flow. We can
            // skip the null check if success is determined by a Smi check.
            if config.from.is_nullable() && !WASM_REF_I31.eq(config.to) {
                let result_2: i32 = if config.to.is_nullable() { 1 } else { 0 };
                self.gasm.goto_if_with_hint::<Ptr<Node>>(
                    self.is_null(object, WASM_ANY_REF.to_value_type()),
                    end_label.p(),
                    BranchHint::False,
                    self.gasm.int32_constant(result_2),
                );
            }
            // i31 is special in that the Smi check is the last thing to do.
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                result = if object_can_be_i31 { self.gasm.is_smi(object) } else { self.gasm.int32_constant(0) };
                break 'once;
            }
            if to_kind == generic_kind::EQ {
                if object_can_be_i31 {
                    self.gasm.goto_if_with_hint::<Ptr<Node>>(
                        self.gasm.is_smi(object),
                        end_label.p(),
                        BranchHint::False,
                        self.gasm.int32_constant(1),
                    );
                }
                result = self.gasm.is_data_ref_map(self.gasm.load_map(object));
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                self.gasm.goto_if_with_hint::<Ptr<Node>>(
                    self.gasm.is_smi(object),
                    end_label.p(),
                    BranchHint::False,
                    self.gasm.int32_constant(0),
                );
            }
            if to_kind == generic_kind::ARRAY {
                result = self.gasm.has_instance_type(object, instance_types::WASM_ARRAY_TYPE);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                result = self
                    .gasm
                    .word32_or(
                        SloppyTNode::new(self.gasm.has_instance_type(object, instance_types::WASM_STRUCT_TYPE)),
                        SloppyTNode::new(self.gasm.has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE)),
                    )
                    .to_node_ptr();
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                let instance_type = self.gasm.load_instance_type(self.gasm.load_map(object));
                result = self
                    .gasm
                    .uint32_less_than(
                        SloppyTNode::new(instance_type),
                        SloppyTNode::from_t_node(
                            self.gasm.uint32_constant(instance_types::FIRST_NONSTRING_TYPE as u32),
                        ),
                    )
                    .to_node_ptr();
                break 'once;
            }
            unreachable!();
        }
        rt::dcheck!(!result.is_null());
        if end_label.is_used() {
            self.gasm.goto::<Ptr<Node>>(end_label.p(), result);
            self.gasm.bind::<1>(end_label.p());
            result = end_label.phi_at(0);
        }
        self.replace_with_value(node, result, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        // Meaningless argument.
        AdvancedReducer::replace(result)
    }

    pub unsafe fn reduce_wasm_type_cast(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCast));
        let object = node.input_at(0);
        let rtt = node.input_at(1);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let rtt_depth = get_subtyping_depth(self.module, config.to.ref_index());
        let object_can_be_i31 = config.from.can_be_i31();
        self.gasm.initialize_effect_control(effect_input, control_input);
        rt::local!(GraphAssemblerLabel0, end_label = self.gasm.make_label());
        let is_cast_from_any = config.from.is_reference_to(generic_kind::ANY);
        if config.from.is_nullable() {
            let is_null = self.is_null(object, WASM_ANY_REF.to_value_type());
            if config.to.is_nullable() {
                self.gasm.goto_if_with_hint_2(is_null, end_label, BranchHint::False);
            } else if !V8_FLAGS.wasm_skip_null_checks.to_value() {
                self.gasm.trap_if(is_null, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            }
        }
        if object_can_be_i31 {
            self.gasm.trap_if(self.gasm.is_smi(object), trap_id::TRAP_ILLEGAL_CAST);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
        }
        let map = self.gasm.load_map(object);
        rt::dcheck!(
            !self.module.type_(config.to.ref_index()).is_final
                || !matches!(config.exactness, SubtypeCheckExactness::MayBeSubtype)
        );
        if matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly) {
            self.gasm.trap_unless(self.gasm.tagged_equal(map, rtt), trap_id::TRAP_ILLEGAL_CAST);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            self.gasm.goto_graph_assembler_label(end_label);
        } else if matches!(config.exactness, SubtypeCheckExactness::ExactMatchLastSupertype) {
            rt::dcheck!(matches!(config.to.base.ref_type_kind(), RefTypeKind::Struct));
            rt::dcheck!(self.module.type_(config.to.ref_index()).has_descriptor());
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = self.gasm.is_data_ref_map(map);
                self.gasm.trap_unless(is_wasm_obj, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            }
            let maybe_match = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                map,
                (offset_of!(Map, dependent_code) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            );
            self.gasm.trap_unless(self.gasm.tagged_equal(maybe_match, rtt), trap_id::TRAP_ILLEGAL_CAST);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            self.gasm.goto_graph_assembler_label(end_label);
        } else {
            rt::dcheck!(matches!(config.exactness, SubtypeCheckExactness::MayBeSubtype));
            // First, check if types happen to be equal. This has been shown to give
            // large speedups.
            self.gasm.goto_if_with_hint_2(self.gasm.tagged_equal(map, rtt), end_label, BranchHint::True);
            // Check if map instance type identifies a wasm object.
            if is_cast_from_any {
                let is_wasm_obj = self.gasm.is_data_ref_map(map);
                self.gasm.trap_unless(is_wasm_obj, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            }
            let type_info = self.gasm.load_wasm_type_info(map);
            rt::dcheck!(rtt_depth >= 0);
            // If the depth of the rtt is known to be less that the minimum supertype
            // array length, we can access the supertype without bounds-checking the
            // supertype array.
            if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
                let supertypes_length = self.gasm.build_change_smi_to_int_ptr(self.gasm.load_immutable_from_object(
                    MachineType::TaggedSigned(),
                    type_info,
                    (offset_of!(WasmTypeInfo, supertypes_length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
                ));
                self.gasm.trap_unless(
                    self.gasm.uint_less_than(self.gasm.int_ptr_constant(rtt_depth as isize), supertypes_length),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            }
            let maybe_match = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                type_info,
                WasmTypeInfo::SUPERTYPES_OFFSET
                    .wrapping_add(TAGGED_SIZE.wrapping_mul(rtt_depth))
                    .wrapping_sub(HEAP_OBJECT_TAG),
            );
            self.gasm.trap_unless(self.gasm.tagged_equal(maybe_match, rtt), trap_id::TRAP_ILLEGAL_CAST);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            self.gasm.goto_graph_assembler_label(end_label);
        }
        self.gasm.bind_0(end_label);
        self.replace_with_value(node, object, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_wasm_type_cast_abstract(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCastAbstract));
        let object = node.input_at(0);
        let effect_input = NodeProperties::get_effect_input(node, 0);
        let control_input = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let object_can_be_i31 = config.from.can_be_i31() || config.from.is_reference_to(generic_kind::EXTERN);
        self.gasm.initialize_effect_control(effect_input, control_input);
        rt::local!(GraphAssemblerLabel0, end_label = self.gasm.make_label());
        rt::dcheck!(config.to.base.is_abstract_ref());
        let to_kind = config.to.generic_kind();
        'once: {
            // The none-types only perform a null check.
            if is_null_kind(to_kind) {
                self.gasm.trap_unless(self.is_null(object, config.from), trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            // Null checks performed by any other type cast can only be skipped if
            // a Smi check is the only operation we'll need (i.e. the target type
            // is non-nullable (ref i31).
            if config.from.is_nullable() && !WASM_REF_I31.eq(config.to) {
                let is_null = self.is_null(object, config.from);
                if config.to.is_nullable() {
                    self.gasm.goto_if_with_hint_2(is_null, end_label, BranchHint::False);
                } else if !V8_FLAGS.wasm_skip_null_checks.to_value() {
                    self.gasm.trap_if(is_null, trap_id::TRAP_ILLEGAL_CAST);
                    self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                }
            }
            if to_kind == generic_kind::I31 {
                // If earlier optimization passes reached the limit of possible graph
                // transformations, we could DCHECK(object_can_be_i31) here.
                let success: Ptr<Node> =
                    if object_can_be_i31 { self.gasm.is_smi(object) } else { self.gasm.int32_constant(0) };
                self.gasm.trap_unless(success, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            if to_kind == generic_kind::EQ {
                if object_can_be_i31 {
                    self.gasm.goto_if_with_hint_2(self.gasm.is_smi(object), end_label, BranchHint::False);
                }
                self.gasm
                    .trap_unless(self.gasm.is_data_ref_map(self.gasm.load_map(object)), trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            // array, struct, string: i31 fails.
            if object_can_be_i31 {
                self.gasm.trap_if(self.gasm.is_smi(object), trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            }
            if to_kind == generic_kind::ARRAY {
                self.gasm.trap_unless(
                    self.gasm.has_instance_type(object, instance_types::WASM_ARRAY_TYPE),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            if to_kind == generic_kind::STRUCT {
                self.gasm.goto_if_with_hint_2(
                    self.gasm.has_instance_type(object, instance_types::WASM_STRUCT_TYPE),
                    end_label,
                    BranchHint::True,
                );
                self.gasm.trap_unless(
                    self.gasm.has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            if to_kind == generic_kind::STRING || to_kind == generic_kind::EXTERN_STRING {
                let instance_type = self.gasm.load_instance_type(self.gasm.load_map(object));
                self.gasm.trap_unless(
                    self.gasm
                        .uint32_less_than(
                            SloppyTNode::new(instance_type),
                            SloppyTNode::from_t_node(
                                self.gasm.uint32_constant(instance_types::FIRST_NONSTRING_TYPE as u32),
                            ),
                        )
                        .to_node_ptr(),
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                break 'once;
            }
            unreachable!();
        }
        if end_label.is_used() {
            self.gasm.goto_graph_assembler_label(end_label);
            self.gasm.bind_0(end_label);
        }
        self.replace_with_value(node, object, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_assert_not_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::AssertNotNull));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        self.gasm.initialize_effect_control(effect, control);
        let op_parameter = *operator::op_parameter::<
            AssertNotNullParameters,
            OpEqualTo<AssertNotNullParameters>,
            OpHash<AssertNotNullParameters>,
        >(node.op());
        // When able, implement a non-null assertion by loading from the object just
        // after the map word. This will trap for null and be handled by the trap
        // handler.
        if op_parameter.trap_id == trap_id::TRAP_NULL_DEREFERENCE {
            if !V8_FLAGS.wasm_skip_null_checks.to_value() {
                // For supertypes of i31ref, we would need to check for i31ref anyway
                // before loading from the object, so we might as well just check directly
                // for null.
                // Exnrefs can hold any JS value, so do not use the trapping null check.
                if matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                    || op_parameter.type_.can_be_i31()
                    || is_subtype_of_value_type(
                        WASM_EXN_REF.as_non_null().to_value_type(),
                        op_parameter.type_,
                        self.module,
                    )
                    || !op_parameter.type_.use_wasm_null()
                {
                    self.gasm.trap_if(self.is_null(object, op_parameter.type_), op_parameter.trap_id);
                    self.update_source_position(self.gasm.effect().to_node_ptr(), node);
                } else {
                    const { assert!(WasmStruct::HEADER_SIZE > TAGGED_SIZE) };
                    const { assert!(WasmCustomMap::HEADER_SIZE > TAGGED_SIZE) };
                    let trap_null = self.gasm.load_trap_on_null(
                        MachineType::Int32(),
                        object,
                        self.gasm.int_ptr_constant((TAGGED_SIZE - HEAP_OBJECT_TAG) as isize),
                    );
                    self.update_source_position(trap_null, node);
                }
            }
        } else {
            self.gasm.trap_if(self.is_null(object, op_parameter.type_), op_parameter.trap_id);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
        }
        self.replace_with_value(node, object, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(object)
    }

    pub unsafe fn reduce_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Null));
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(node.op());
        AdvancedReducer::replace(self.null(type_))
    }

    pub unsafe fn reduce_is_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::IsNull));
        let object = NodeProperties::get_value_input(node, 0);
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(node.op());
        AdvancedReducer::replace(self.is_null(object, type_))
    }

    pub unsafe fn reduce_is_not_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::IsNotNull));
        let object = NodeProperties::get_value_input(node, 0);
        let type_ = *op_parameter::<ValueType, OpEqualTo<ValueType>, OpHash<ValueType>>(node.op());
        AdvancedReducer::replace(
            self.gasm
                .word32_equal(
                    SloppyTNode::new(self.is_null(object, type_)),
                    SloppyTNode::new(self.gasm.int32_constant(0)),
                )
                .to_node_ptr(),
        )
    }

    pub unsafe fn reduce_rtt_canon(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::RttCanon));
        let type_index = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op());
        let instance_node = node.input_at(0);
        let maps_list = self.gasm.load_immutable(
            MachineType::TaggedPointer(),
            instance_node,
            WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32 - HEAP_OBJECT_TAG,
        );
        AdvancedReducer::replace(self.gasm.load_immutable(
            MachineType::TaggedPointer(),
            maps_list,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(type_index).wrapping_sub(HEAP_OBJECT_TAG),
        ))
    }

    pub unsafe fn reduce_wasm_any_convert_extern(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmAnyConvertExtern));
        let input = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        self.gasm.initialize_effect_control(effect, control);
        rt::local!(GraphAssemblerLabel<1>, mut end_label = self.gasm.make_label_with_rep(MachineRepresentation::Tagged));
        rt::local!(GraphAssemblerLabel0, null_label = self.gasm.make_label());
        rt::local!(GraphAssemblerLabel0, smi_label = self.gasm.make_label());
        rt::local!(GraphAssemblerLabel0, int_to_smi_label = self.gasm.make_label());
        rt::local!(GraphAssemblerLabel0, heap_number_label = self.gasm.make_label());
        rt::local!(GraphAssemblerLabel0, custom_map_wrapper_label = self.gasm.make_label());
        self.gasm.goto_if_2(self.is_null(input, WASM_EXTERN_REF.to_value_type()), null_label);
        self.gasm.goto_if_2(self.gasm.is_smi(input), smi_label);
        let is_heap_number = self.gasm.has_instance_type(input, instance_types::HEAP_NUMBER_TYPE);
        self.gasm.goto_if_2(is_heap_number, heap_number_label);
        self.gasm.goto_if_2(
            self.gasm.has_instance_type(input, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE),
            custom_map_wrapper_label,
        );
        // For anything else, just pass through the value.
        self.gasm.goto::<Ptr<Node>>(end_label.p(), input);
        self.gasm.bind_0(null_label);
        self.gasm.goto::<Ptr<Node>>(end_label.p(), self.null(WASM_NULL_REF.to_value_type()));
        // Canonicalize SMI.
        self.gasm.bind_0(smi_label);
        self.gasm.goto::<Ptr<Node>>(end_label.p(), input);
        // Convert HeapNumber to SMI if possible.
        self.gasm.bind_0(heap_number_label);
        let float_value = self.gasm.load_from_object(
            MachineType::Float64(),
            input,
            AccessBuilder::for_heap_number_value().offset.wrapping_sub(HEAP_OBJECT_TAG),
        );
        // Check range of float value.
        self.gasm.goto_if::<Ptr<Node>>(
            self.gasm.float64_less_than(float_value, self.gasm.float64_constant(INT31_MIN_VALUE as f64)),
            end_label.p(),
            input,
        );
        self.gasm.goto_if::<Ptr<Node>>(
            self.gasm.float64_less_than(self.gasm.float64_constant(INT31_MAX_VALUE as f64), float_value),
            end_label.p(),
            input,
        );
        // Check if value is -0.
        let is_minus_zero: Ptr<Node> = if self.mcgraph.machine().is64() {
            let minus_zero = self.gasm.int64_constant(bit_cast::<isize, f64>(Ptr::to(&mut -0.0)));
            let float_bits = self.gasm.bitcast_float64_to_int64(float_value);
            self.gasm.word64_equal(float_bits, minus_zero)
        } else {
            let minus_zero_lo_bits: i32 = 0;
            let minus_zero_hi_bits: i32 = 1 << 31;
            rt::local!(GraphAssemblerLabel<1>, mut done = self.gasm.make_label_with_rep(MachineRepresentation::Bit));
            let value_lo = self.gasm.float64_extract_low_word32(float_value);
            self.gasm.goto_if_not::<Ptr<Node>>(
                self.gasm
                    .word32_equal(
                        SloppyTNode::new(value_lo),
                        SloppyTNode::new(self.gasm.int32_constant(minus_zero_lo_bits)),
                    )
                    .to_node_ptr(),
                done.p(),
                self.gasm.int32_constant(0),
            );
            let value_hi = self.gasm.float64_extract_high_word32(float_value);
            self.gasm.goto::<TNode<BoolT>>(
                done.p(),
                self.gasm.word32_equal(
                    SloppyTNode::new(value_hi),
                    SloppyTNode::new(self.gasm.int32_constant(minus_zero_hi_bits)),
                ),
            );
            self.gasm.bind::<1>(done.p());
            done.phi_at(0)
        };
        self.gasm.goto_if::<Ptr<Node>>(is_minus_zero, end_label.p(), input);
        // Check if value is integral.
        let int_value = self.gasm.change_float64_to_int32(float_value);
        self.gasm.goto_if_2(
            self.gasm.float64_equal(float_value, self.gasm.change_int32_to_float64(int_value)),
            int_to_smi_label,
        );
        self.gasm.goto::<Ptr<Node>>(end_label.p(), input);
        self.gasm.bind_0(int_to_smi_label);
        self.gasm.goto::<Ptr<Node>>(end_label.p(), self.gasm.build_change_int32_to_smi(int_value));
        self.gasm.bind_0(custom_map_wrapper_label);
        self.gasm.goto::<Ptr<Node>>(
            end_label.p(),
            self.gasm.load_from_object(
                MachineType::TaggedPointer(),
                input,
                (offset_of!(WasmCustomMapWrapper, wrapped) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            ),
        );
        self.gasm.bind::<1>(end_label.p());
        self.replace_with_value(
            node,
            end_label.phi_at(0),
            self.gasm.effect().to_node_ptr(),
            self.gasm.control().to_node_ptr(),
        );
        node.kill();
        AdvancedReducer::replace(end_label.phi_at(0))
    }

    pub unsafe fn reduce_wasm_extern_convert_any(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmExternConvertAny));
        let object = node.input_at(0);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        rt::local!(GraphAssemblerLabel<1>, mut done = self.gasm.make_label_with_rep(MachineRepresentation::Tagged));
        self.gasm.goto_if::<Ptr<Node>>(
            self.is_null(object, WASM_ANY_REF.to_value_type()),
            done.p(),
            self.null(WASM_EXTERN_REF.to_value_type()),
        );
        self.gasm.goto_if::<Ptr<Node>>(self.gasm.is_smi(object), done.p(), object);
        self.gasm.goto_if_not::<Ptr<Node>>(
            self.gasm.has_instance_type(object, instance_types::WASM_CUSTOM_MAP_TYPE),
            done.p(),
            object,
        );
        // {object} is a WasmCustomMap.
        let maybe_wrapper = self.gasm.load_from_object(
            MachineType::TaggedPointer(),
            object,
            (offset_of!(WasmCustomMap, js_wrapper) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        );
        self.gasm.goto_if_not::<Ptr<Node>>(
            self.is_null(maybe_wrapper, WASM_EXTERN_REF.to_value_type()),
            done.p(),
            maybe_wrapper,
        );
        self.gasm.goto::<Ptr<Node>>(
            done.p(),
            self.gasm.call_builtin(
                builtin::WasmExternConvertAny,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                object,
            ),
        );
        self.gasm.bind::<1>(done.p());
        self.replace_with_value(
            node,
            done.phi_at(0),
            self.gasm.effect().to_node_ptr(),
            self.gasm.control().to_node_ptr(),
        );
        node.kill();
        AdvancedReducer::replace(done.phi_at(0))
    }

    pub unsafe fn reduce_wasm_struct_get(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmStructGet));
        let info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let type_ = MachineType::TypeForRepresentation(
            info.type_.field(info.field_index as u32).machine_representation(),
            info.is_signed,
        );
        let offset = self.gasm.field_offset(info.type_, info.field_index as u32);
        let explicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck)
            && (matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || info.field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        if explicit_null_check {
            self.gasm.trap_if(self.is_null(object, WASM_ANY_REF.to_value_type()), trap_id::TRAP_NULL_DEREFERENCE);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
        }
        let load: Ptr<Node> = if implicit_null_check {
            self.gasm.load_trap_on_null(type_, object, offset)
        } else if info.type_.mutability(info.field_index as u32) {
            self.gasm.load_from_object_node(type_, object, offset)
        } else {
            self.gasm.load_immutable_from_object_node(type_, object, offset)
        };
        if implicit_null_check {
            self.update_source_position(load, node);
        }
        self.replace_with_value(node, load, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(load)
    }

    pub unsafe fn reduce_wasm_struct_set(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmStructSet));
        let info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let explicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck)
            && (matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
                || info.field_index > MAX_STRUCT_FIELD_INDEX_FOR_IMPLICIT_NULL_CHECK);
        let implicit_null_check = matches!(info.null_check, CheckForNull::WithNullCheck) && !explicit_null_check;
        if explicit_null_check {
            self.gasm.trap_if(self.is_null(object, WASM_ANY_REF.to_value_type()), trap_id::TRAP_NULL_DEREFERENCE);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
        }
        let field_type = info.type_.field(info.field_index as u32);
        let offset = self.gasm.field_offset(info.type_, info.field_index as u32);
        let store: Ptr<Node> = if implicit_null_check {
            self.gasm.store_trap_on_null(
                StoreRepresentation::new(
                    field_type.machine_representation(),
                    if field_type.is_ref() {
                        WriteBarrierKind::FullWriteBarrier
                    } else {
                        WriteBarrierKind::NoWriteBarrier
                    },
                ),
                object,
                offset,
                value,
            )
        } else if info.type_.mutability(info.field_index as u32) {
            self.gasm.store_to_object_node(object_access_for_gc_stores(field_type), object, offset, value)
        } else {
            self.gasm.initialize_immutable_in_object_node(
                object_access_for_gc_stores(field_type),
                object,
                offset,
                value,
            )
        };
        if implicit_null_check {
            self.update_source_position(store, node);
        }
        self.replace_with_value(node, store, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(store)
    }

    pub unsafe fn reduce_wasm_array_get(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArrayGet));
        let info = *op_parameter::<WasmElementInfo, OpEqualTo<WasmElementInfo>, OpHash<WasmElementInfo>>(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let offset = self.gasm.wasm_array_element_offset(index, info.type_);
        let type_ =
            MachineType::TypeForRepresentation(info.type_.element_type().machine_representation(), info.is_signed);
        let value: Ptr<Node> = if info.type_.mutability() {
            self.gasm.load_from_object_node(type_, object, offset)
        } else {
            self.gasm.load_immutable_from_object_node(type_, object, offset)
        };
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_wasm_array_set(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArraySet));
        let type_ = *op_parameter::<Ptr<ArrayType>, OpEqualTo<Ptr<ArrayType>>, OpHash<Ptr<ArrayType>>>(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let value = NodeProperties::get_value_input(node, 2);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let offset = self.gasm.wasm_array_element_offset(index, type_);
        let access = object_access_for_gc_stores(type_.element_type());
        let store: Ptr<Node> = if type_.mutability() {
            self.gasm.store_to_object_node(access, object, offset, value)
        } else {
            self.gasm.initialize_immutable_in_object_node(access, object, offset, value)
        };
        AdvancedReducer::replace(store)
    }

    pub unsafe fn reduce_wasm_array_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArrayLength));
        let object = NodeProperties::get_value_input(node, 0);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let null_check = *op_parameter::<bool, OpEqualTo<bool>, OpHash<bool>>(node.op());
        if matches!(self.null_check_strategy, NullCheckStrategy::Explicit)
            && null_check as i32 == CheckForNull::WithNullCheck as i32
        {
            self.gasm.trap_if(self.is_null(object, WASM_ANY_REF.to_value_type()), trap_id::TRAP_NULL_DEREFERENCE);
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
        }
        let use_null_trap = matches!(self.null_check_strategy, NullCheckStrategy::TrapHandler)
            && null_check as i32 == CheckForNull::WithNullCheck as i32;
        let length: Ptr<Node> = if use_null_trap {
            self.gasm.load_trap_on_null(
                MachineType::Uint32(),
                object,
                self.gasm.int_ptr_constant((offset_of!(WasmArray, length) - HEAP_OBJECT_TAG as usize) as isize),
            )
        } else {
            self.gasm.load_immutable_from_object(
                MachineType::Uint32(),
                object,
                (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            )
        };
        if use_null_trap {
            self.update_source_position(length, node);
        }
        self.replace_with_value(node, length, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(length)
    }

    pub unsafe fn reduce_wasm_array_initialize_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArrayInitializeLength));
        let object = NodeProperties::get_value_input(node, 0);
        let length = NodeProperties::get_value_input(node, 1);
        self.gasm.initialize_effect_control(
            NodeProperties::get_effect_input(node, 0),
            NodeProperties::get_control_input(node, 0),
        );
        let set_length = self.gasm.initialize_immutable_in_object(
            ObjectAccess::new(MachineType::Uint32(), WriteBarrierKind::NoWriteBarrier),
            object,
            (offset_of!(WasmArray, length) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            length,
        );
        AdvancedReducer::replace(set_length)
    }

    pub unsafe fn reduce_string_as_wtf16(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StringAsWtf16));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let str_ = NodeProperties::get_value_input(node, 0);
        self.gasm.initialize_effect_control(effect, control);
        rt::local!(GraphAssemblerLabel<1>, mut done = self.gasm.make_label_with_rep(MachineRepresentation::TaggedPointer));
        let instance_type = self.gasm.load_instance_type(self.gasm.load_map(str_));
        let string_representation = self
            .gasm
            .word32_and(
                SloppyTNode::new(instance_type),
                SloppyTNode::new(self.gasm.int32_constant(STRING_REPRESENTATION_MASK as i32)),
            )
            .to_node_ptr();
        self.gasm.goto_if::<Ptr<Node>>(
            self.gasm
                .word32_equal(
                    SloppyTNode::new(string_representation),
                    SloppyTNode::new(self.gasm.int32_constant(kSeqStringTag as i32)),
                )
                .to_node_ptr(),
            done.p(),
            str_,
        );
        self.gasm.goto::<Ptr<Node>>(
            done.p(),
            self.gasm.call_builtin(
                builtin::WasmStringAsWtf16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
                str_,
            ),
        );
        self.gasm.bind::<1>(done.p());
        self.replace_with_value(
            node,
            done.phi_at(0),
            self.gasm.effect().to_node_ptr(),
            self.gasm.control().to_node_ptr(),
        );
        node.kill();
        AdvancedReducer::replace(done.phi_at(0))
    }

    pub unsafe fn reduce_string_prepare_for_get_codeunit(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StringPrepareForGetCodeunit));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let original_string = NodeProperties::get_value_input(node, 0);
        self.gasm.initialize_effect_control(effect, control);
        rt::local!(GraphAssemblerLabel<3>, mut dispatch = self.gasm.make_loop_label_with_3_reps(/* String. */ MachineRepresentation::TaggedPointer, /* Instance type. */ MachineRepresentation::Word32, MachineRepresentation::Word32)); // Offset.
        rt::local!(GraphAssemblerLabel<3>, mut next = self.gasm.make_label_with_3_reps(/* String. */ MachineRepresentation::TaggedPointer, /* Instance type. */ MachineRepresentation::Word32, MachineRepresentation::Word32)); // Offset.
        rt::local!(GraphAssemblerLabel<3>, mut direct_string = self.gasm.make_label_with_3_reps(/* String. */ MachineRepresentation::TaggedPointer, /* Instance type. */ MachineRepresentation::Word32, MachineRepresentation::Word32)); // Offset.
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
        rt::local!(GraphAssemblerLabel<3>, mut done = self.gasm.make_label_with_3_reps(/* String. */ MachineRepresentation::Tagged, /* Offset. */ MachineType::PointerRepresentation(), MachineRepresentation::Word32)); // Character width.
        let original_type = self.gasm.load_instance_type(self.gasm.load_map(original_string));
        self.gasm.goto_node(dispatch.p(), original_string, original_type, self.gasm.int32_constant(0));
        self.gasm.bind::<3>(dispatch.p());
        {
            rt::local!(GraphAssemblerLabel0, thin_string = self.gasm.make_label());
            rt::local!(GraphAssemblerLabel0, cons_string = self.gasm.make_label());
            let string = dispatch.phi_at(0);
            let instance_type = dispatch.phi_at(1);
            let offset = dispatch.phi_at(2);
            self.gasm.goto_if_node(
                self.gasm
                    .word32_equal(
                        SloppyTNode::from_t_node(self.gasm.word32_and(
                            SloppyTNode::new(instance_type),
                            SloppyTNode::new(self.gasm.int32_constant(IS_INDIRECT_STRING_MASK as i32)),
                        )),
                        SloppyTNode::new(self.gasm.int32_constant(IS_DIRECT_STRING_TAG)),
                    )
                    .to_node_ptr(),
                direct_string.p(),
                string,
                instance_type,
                offset,
            );
            // Handle indirect strings.
            let string_representation = self
                .gasm
                .word32_and(
                    SloppyTNode::new(instance_type),
                    SloppyTNode::new(self.gasm.int32_constant(STRING_REPRESENTATION_MASK as i32)),
                )
                .to_node_ptr();
            self.gasm.goto_if_2(
                self.gasm
                    .word32_equal(
                        SloppyTNode::new(string_representation),
                        SloppyTNode::new(self.gasm.int32_constant(kThinStringTag as i32)),
                    )
                    .to_node_ptr(),
                thin_string,
            );
            self.gasm.goto_if_2(
                self.gasm
                    .word32_equal(
                        SloppyTNode::new(string_representation),
                        SloppyTNode::new(self.gasm.int32_constant(kConsStringTag as i32)),
                    )
                    .to_node_ptr(),
                cons_string,
            );
            // Sliced string.
            let new_offset = self.gasm.int32_add(
                offset,
                self.gasm.build_change_smi_to_int32(self.gasm.load_immutable_from_object(
                    MachineType::TaggedSigned(),
                    string,
                    tagged_offset(AccessBuilder::for_sliced_string_offset()),
                )),
            );
            let parent = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_sliced_string_parent()),
            );
            let parent_type = self.gasm.load_instance_type(self.gasm.load_map(parent));
            self.gasm.goto_node(next.p(), parent, parent_type, new_offset);
            // Thin string.
            self.gasm.bind_0(thin_string);
            let actual = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_thin_string_actual()),
            );
            let actual_type = self.gasm.load_instance_type(self.gasm.load_map(actual));
            // ThinStrings always reference (internalized) direct strings.
            self.gasm.goto_node(direct_string.p(), actual, actual_type, offset);
            // Flat cons string. (Non-flat cons strings are ruled out by
            // string.as_wtf16.)
            self.gasm.bind_0(cons_string);
            let first = self.gasm.load_immutable_from_object(
                MachineType::TaggedPointer(),
                string,
                tagged_offset(AccessBuilder::for_cons_string_first()),
            );
            let first_type = self.gasm.load_instance_type(self.gasm.load_map(first));
            self.gasm.goto_node(next.p(), first, first_type, offset);
            self.gasm.bind::<3>(next.p());
            self.gasm.goto_node(dispatch.p(), next.phi_at(0), next.phi_at(1), next.phi_at(2));
        }
        self.gasm.bind::<3>(direct_string.p());
        {
            let string = direct_string.phi_at(0);
            let instance_type = direct_string.phi_at(1);
            let offset = direct_string.phi_at(2);
            let is_onebyte = self
                .gasm
                .word32_and(
                    SloppyTNode::new(instance_type),
                    SloppyTNode::new(self.gasm.int32_constant(STRING_ENCODING_MASK as i32)),
                )
                .to_node_ptr();
            // Char width shift is 1 - (is_onebyte).
            const { assert!(STRING_ENCODING_MASK == 1 << 3) };
            let charwidth_shift = self.gasm.int32_sub(
                self.gasm.int32_constant(1),
                self.gasm
                    .word32_shr(SloppyTNode::new(is_onebyte), SloppyTNode::new(self.gasm.int32_constant(3)))
                    .to_node_ptr(),
            );
            rt::local!(GraphAssemblerLabel0, external = self.gasm.make_label());
            let string_representation = self
                .gasm
                .word32_and(
                    SloppyTNode::new(instance_type),
                    SloppyTNode::new(self.gasm.int32_constant(STRING_REPRESENTATION_MASK as i32)),
                )
                .to_node_ptr();
            self.gasm.goto_if_2(
                self.gasm
                    .word32_equal(
                        SloppyTNode::new(string_representation),
                        SloppyTNode::new(self.gasm.int32_constant(kExternalStringTag as i32)),
                    )
                    .to_node_ptr(),
                external,
            );
            // Sequential string.
            rt::dcheck!(
                AccessBuilder::for_seq_one_byte_string_character().header_size
                    == AccessBuilder::for_seq_two_byte_string_character().header_size
            );
            let chars_start_offset = AccessBuilder::for_seq_one_byte_string_character().header_size;
            let mut final_offset = self.gasm.int32_add(
                self.gasm.int32_constant(chars_start_offset.wrapping_sub(HEAP_OBJECT_TAG)),
                self.gasm.word32_shl(offset, charwidth_shift),
            );
            self.gasm.goto_node(
                done.p(),
                string,
                self.gasm.build_change_int32_to_int_ptr(final_offset),
                charwidth_shift,
            );
            // External string.
            self.gasm.bind_0(external);
            self.gasm.goto_if_node(
                self.gasm
                    .word32_and(
                        SloppyTNode::new(instance_type),
                        SloppyTNode::new(self.gasm.int32_constant(UNCACHED_EXTERNAL_STRING_MASK as i32)),
                    )
                    .to_node_ptr(),
                done.p(),
                string,
                self.gasm.int_ptr_constant(0),
                self.gasm.int32_constant(CHAR_WIDTH_BAILOUT_SENTINEL),
            );
            let resource = self.gasm.build_load_external_pointer_from_object(
                string,
                AccessBuilder::for_external_string_resource_data().offset,
                CppHeapPointerTagRange::new(EXTERNAL_STRING_RESOURCE_DATA_TAG),
                self.gasm.load_root_register(),
            );
            let shifted_offset = self.gasm.word32_shl(offset, charwidth_shift);
            final_offset = self.gasm.int_ptr_add(resource, self.gasm.build_change_int32_to_int_ptr(shifted_offset));
            self.gasm.goto_node(done.p(), self.gasm.smi_constant(0), final_offset, charwidth_shift);
        }
        self.gasm.bind::<3>(done.p());
        let base = done.phi_at(0);
        let mut final_offset = done.phi_at(1);
        let charwidth_shift = done.phi_at(2);
        let base_proj = NodeProperties::find_projection(node, 0);
        let offset_proj = NodeProperties::find_projection(node, 1);
        let charwidth_proj = NodeProperties::find_projection(node, 2);
        if !base_proj.is_null() {
            self.replace_with_value(
                base_proj,
                base,
                self.gasm.effect().to_node_ptr(),
                self.gasm.control().to_node_ptr(),
            );
            base_proj.kill();
        }
        if !offset_proj.is_null() {
            self.replace_with_value(
                offset_proj,
                final_offset,
                self.gasm.effect().to_node_ptr(),
                self.gasm.control().to_node_ptr(),
            );
            offset_proj.kill();
        }
        if !charwidth_proj.is_null() {
            self.replace_with_value(
                charwidth_proj,
                charwidth_shift,
                self.gasm.effect().to_node_ptr(),
                self.gasm.control().to_node_ptr(),
            );
            charwidth_proj.kill();
        }
        // Wire up the dangling end of the new effect chain.
        self.replace_with_value(node, node, self.gasm.effect().to_node_ptr(), self.gasm.control().to_node_ptr());
        node.kill();
        AdvancedReducer::replace(base)
    }
}

pub const IS_DIRECT_STRING_TAG: i32 = 0;

impl WasmGCLowering {
    pub unsafe fn update_source_position(&self, new_node: Ptr<Node>, old_node: Ptr<Node>) {
        if !self.source_position_table.is_null() {
            let position = self.source_position_table.get_source_position(old_node);
            rt::dcheck!(position.script_offset() != NO_SOURCE_POSITION);
            self.source_position_table.set_source_position(new_node, position);
        }
    }
}
