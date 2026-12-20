// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-inlining-into-js.cc, src/compiler/wasm-inlining-into-js.h

use crate::include::v8_internal::is64;
use crate::lib::memory::allocator;
use crate::lib::utility::pair;
use crate::opaque::SharedFlagTag;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tnode::{SloppyTNode, Uint32T};
use crate::src::common::globals::MIN_PARAMETER_INDEX;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, trap_id};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::graph_assembler::GraphAssembler;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness,
};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, NoValidationTag};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{
    ModuleTypeIndex, Nullability, TypeIndex, ValueType, WASM_BOTTOM, WASM_I32, WASM_I64, generic_kind,
};
use crate::src::wasm::wasm_constants::ARRAY_REF_CODE;
use crate::src::wasm::wasm_linkage::WASM_INSTANCE_DATA_PARAMETER_INDEX;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_GET, EXPR_ARRAY_GET_S, EXPR_ARRAY_GET_U, EXPR_ARRAY_LEN, EXPR_ARRAY_SET,
    EXPR_DROP, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_LOCAL_GET, EXPR_REF_CAST, EXPR_REF_CAST_NULL, EXPR_STRUCT_GET,
    EXPR_STRUCT_GET_S, EXPR_STRUCT_GET_U, EXPR_STRUCT_SET, WasmOpcode, WasmOpcodes,
};
use crate::src::zone::zone::Zone;

/// The WasmIntoJsInliner provides support for inlining very small wasm functions
/// which only contain very specific supported instructions into JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInliner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImpl {
    pub base: Decoder,
    pub module: *const WasmModule,
    pub mcgraph: *mut MachineGraph,
    pub body: *const FunctionBody,
    pub parameters: *mut *mut Node,
    pub graph: *mut TFGraph,
    pub trusted_data_node: *mut Node,
    pub gasm: WasmGraphAssembler,
    pub source_position_table: *mut SourcePositionTable,
    pub instruction_start: *const u8,
    pub inlining_id: i32,
    pub is_inlineable: bool,
}

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const WASM_INTO_JS_INLINER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        WasmGraphAssembler::destroy(&raw mut (*this).gasm);
        Decoder::destroy(this as *mut Decoder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImplValue {
    pub node: *mut Node,
    pub type_: ValueType,
}

impl WasmIntoJSInlinerImplValue {
    #[inline]
    pub unsafe fn null_check(self) -> CheckForNull {
        if self.type_.base.is_nullable() { CheckForNull::WithNullCheck } else { CheckForNull::WithoutNullCheck }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).type_ = (*p1).type_;
        this
    }
}

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
        body: *const FunctionBody,
        bytes: ConstVector<u8>,
        source_position_table: *mut SourcePositionTable,
        inlining_id: i32,
    ) {
        Decoder::construct_with_start(this as *mut Decoder, bytes.begin(), bytes.end(), 0);
        (*this).base.vptr = &raw const WASM_INTO_JS_INLINER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).module = module;
        (*this).mcgraph = mcgraph;
        (*this).body = body;
        (*this).graph = MachineGraph::graph(mcgraph);
        WasmGraphAssembler::construct(&raw mut (*this).gasm, mcgraph, zone);
        (*this).source_position_table = source_position_table;
        (*this).instruction_start = (*this).base.pc;
        (*this).inlining_id = inlining_id;
        (*this).is_inlineable = true;
        // +1 for instance node.
        let params = Signature::<ValueType>::parameter_count((*body).sig).wrapping_add(1);
        let start = TFGraph::new_node_2(
            (*this).graph,
            CommonOperatorBuilder::start(MachineGraph::common(mcgraph), params as i32),
        );
        TFGraph::set_start((*this).graph, start);
        TFGraph::set_end(
            (*this).graph,
            TFGraph::new_node_2((*this).graph, CommonOperatorBuilder::end(MachineGraph::common(mcgraph), 0)),
        );
        GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, start, start);
        // Initialize parameter nodes.
        // We have to add another +1 as the minimum parameter index is actually
        // -1, not 0...
        let params_extended = params.wrapping_add(1);
        (*this).parameters = Zone::allocate_array::<*mut Node>(zone, params_extended);
        let mut i: u32 = 0;
        while (i as usize) < params_extended {
            *(*this).parameters.offset(i as isize) = std::ptr::null_mut::<Node>();
            i = i.wrapping_add(1);
        }
        // Instance node at parameter 0.
        (*this).trusted_data_node = Self::param(this, WASM_INSTANCE_DATA_PARAMETER_INDEX, std::ptr::null::<i8>());
    }

    #[inline]
    pub unsafe fn param(this: *mut Self, index: i32, debug_name: *const i8) -> *mut Node {
        // Turbofan allows negative parameter indices.
        let array_index = index.wrapping_sub(MIN_PARAMETER_INDEX);
        if (*(*this).parameters.offset(array_index as isize)).is_null() {
            let mut param = TFGraph::new_node_operator_node(
                (*this).graph,
                CommonOperatorBuilder::parameter(MachineGraph::common((*this).mcgraph), index, debug_name),
                TFGraph::start((*this).graph),
            );
            if index > WASM_INSTANCE_DATA_PARAMETER_INDEX {
                // Add a type guard to keep type information based on the inlinee's
                // signature.
                let type_ = Signature::<ValueType>::get_param((*(*this).body).sig, (index - 1) as usize);
                let tf_type = Type::wasm_value_type(type_, (*this).module, TFGraph::zone((*this).graph));
                param = GraphAssembler::type_guard_node(&raw mut (*this).gasm.base, tf_type, param);
            }
            *(*this).parameters.offset(array_index as isize) = param;
        }
        *(*this).parameters.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn try_inlining(this: *mut Self) -> bool {
        if Signature::<ValueType>::return_count((*(*this).body).sig) > 1 {
            // Multi-return is not supported.
            return false;
        }
        // Parse locals.
        if Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) != 0 {
            // Functions with locals are not supported.
            return false;
        }
        // Parse body.
        rt::object!(SmallVector<WasmIntoJSInlinerImplValue, 4>, stack = <SmallVector<WasmIntoJSInlinerImplValue, 4>>::construct_5());
        while (*this).is_inlineable {
            let opcode = Self::read_opcode(this);
            match opcode {
                EXPR_ANY_CONVERT_EXTERN => {
                    let mut t = Self::parse_any_convert_extern(
                        this,
                        *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                    );
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_EXTERN_CONVERT_ANY => {
                    let mut t = Self::parse_extern_convert_any(
                        this,
                        *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                    );
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_REF_CAST | EXPR_REF_CAST_NULL => {
                    let mut t = Self::parse_ref_cast(
                        this,
                        *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        opcode == EXPR_REF_CAST_NULL,
                    );
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_ARRAY_LEN => {
                    let mut t = Self::parse_array_len(this, *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack));
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_ARRAY_GET | EXPR_ARRAY_GET_S | EXPR_ARRAY_GET_U => {
                    let index = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    let array = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    let mut t = Self::parse_array_get(this, array, index, opcode);
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_ARRAY_SET => {
                    let value = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    let index = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    let array = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    Self::parse_array_set(this, array, index, value);
                }
                EXPR_STRUCT_GET | EXPR_STRUCT_GET_S | EXPR_STRUCT_GET_U => {
                    let mut t = Self::parse_struct_get(
                        this,
                        *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        opcode,
                    );
                    WasmIntoJSInlinerImplValue::assign_move(
                        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack),
                        &raw mut t,
                    );
                }
                EXPR_STRUCT_SET => {
                    let value = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    let wasm_struct = *<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack);
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                    Self::parse_struct_set(this, wasm_struct, value);
                }
                EXPR_LOCAL_GET => {
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::push_back(stack, Self::parse_local_get(this));
                }
                EXPR_DROP => {
                    <SmallVector<WasmIntoJSInlinerImplValue, 4>>::pop_back(stack, 1);
                }
                EXPR_END => {
                    let return_count = <SmallVector<WasmIntoJSInlinerImplValue, 4>>::size(stack) as i32;
                    rt::object!(
                        SmallVector<*mut Node, 8>,
                        buf = <SmallVector<*mut Node, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(
                            return_count.wrapping_add(3) as usize,
                            rt::zeroed!(allocator<*mut Node>)
                        )
                    );
                    *<SmallVector<*mut Node, 8>>::index(buf, 0) = MachineGraph::int32_constant((*this).mcgraph, 0);
                    if return_count != 0 {
                        *<SmallVector<*mut Node, 8>>::index(buf, 1) =
                            (*<SmallVector<WasmIntoJSInlinerImplValue, 4>>::back(stack)).node;
                    }
                    *<SmallVector<*mut Node, 8>>::index(buf, return_count.wrapping_add(1) as usize) =
                        GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr();
                    *<SmallVector<*mut Node, 8>>::index(buf, return_count.wrapping_add(2) as usize) =
                        GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr();
                    let ret_ = TFGraph::new_node_with_input_count(
                        (*this).graph,
                        CommonOperatorBuilder::return_(MachineGraph::common((*this).mcgraph), return_count),
                        return_count.wrapping_add(3),
                        <SmallVector<*mut Node, 8>>::data(buf),
                        false,
                    );
                    WasmGraphAssembler::merge_control_to_end(&raw mut (*this).gasm, ret_);
                    return true;
                }
                _ => {
                    // Instruction not supported for inlining.
                    return false;
                }
            }
        }
        // The decoder found an instruction it couldn't inline successfully.
        false
    }

    #[inline]
    pub unsafe fn parse_any_convert_extern(
        this: *mut Self,
        input: WasmIntoJSInlinerImplValue,
    ) -> WasmIntoJSInlinerImplValue {
        let result_type = ValueType::generic(
            generic_kind::ANY,
            input.type_.base.nullability(),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let internalized = WasmGraphAssembler::wasm_any_convert_extern(&raw mut (*this).gasm, input.node);
        Self::type_node(this, internalized, result_type)
    }

    #[inline]
    pub unsafe fn parse_extern_convert_any(
        this: *mut Self,
        input: WasmIntoJSInlinerImplValue,
    ) -> WasmIntoJSInlinerImplValue {
        let result_type = ValueType::generic(
            generic_kind::EXTERN,
            input.type_.base.nullability(),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let internalized = WasmGraphAssembler::wasm_extern_convert_any(&raw mut (*this).gasm, input.node);
        Self::type_node(this, internalized, result_type)
    }

    #[inline]
    pub unsafe fn parse_local_get(this: *mut Self) -> WasmIntoJSInlinerImplValue {
        let index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        Self::type_node(
            this,
            Self::param(this, index.wrapping_add(1) as i32, std::ptr::null::<i8>()),
            Signature::<ValueType>::get_param((*(*this).body).sig, index as usize),
        )
    }

    #[inline]
    pub unsafe fn parse_struct_get(
        this: *mut Self,
        struct_val: WasmIntoJSInlinerImplValue,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImplValue {
        let struct_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let struct_type = WasmModule::struct_type((*this).module, struct_index);
        let field_index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        if !is64() && WASM_I64.eq(StructType::field(struct_type, field_index)) {
            (*this).is_inlineable = false;
            return WasmIntoJSInlinerImplValue {
                node: std::ptr::null_mut::<Node>(),
                type_: WASM_BOTTOM.base.to_value_type(),
            };
        }
        let is_signed = opcode == EXPR_STRUCT_GET_S;
        let member = WasmGraphAssembler::struct_get(
            &raw mut (*this).gasm,
            struct_val.node,
            struct_type,
            field_index as i32,
            is_signed,
            struct_val.null_check(),
        );
        Self::set_source_position(this, member);
        Self::type_node(this, member, StructType::field(struct_type, field_index).unpacked())
    }

    #[inline]
    pub unsafe fn parse_struct_set(
        this: *mut Self,
        wasm_struct: WasmIntoJSInlinerImplValue,
        value: WasmIntoJSInlinerImplValue,
    ) {
        let struct_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let struct_type = WasmModule::struct_type((*this).module, struct_index);
        let field_index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        if !is64() && WASM_I64.eq(StructType::field(struct_type, field_index)) {
            (*this).is_inlineable = false;
            return;
        }
        WasmGraphAssembler::struct_set(
            &raw mut (*this).gasm,
            wasm_struct.node,
            value.node,
            struct_type,
            field_index as i32,
            wasm_struct.null_check(),
        );
        Self::set_source_position(this, GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr());
    }

    /// TODO(14616): Implement for shared types.
    #[inline]
    pub unsafe fn parse_ref_cast(
        this: *mut Self,
        input: WasmIntoJSInlinerImplValue,
        null_succeeds: bool,
    ) -> WasmIntoJSInlinerImplValue {
        let pair { first: heap_index, second: length } = Decoder::read_i33v::<DecoderNoName, NoValidationTag>(
            this as *mut Decoder,
            (*this).base.pc,
            DecoderNoName::new(c"signed LEB33".as_ptr()),
        );
        (*this).base.pc = (*this).base.pc.offset(length as isize);
        if heap_index < 0 {
            if (heap_index & 0x7f) != ARRAY_REF_CODE as isize {
                // Abstract casts for non array type are not supported.
                (*this).is_inlineable = false;
                return WasmIntoJSInlinerImplValue {
                    node: std::ptr::null_mut::<Node>(),
                    type_: WASM_BOTTOM.base.to_value_type(),
                };
            }
            let target_type = ValueType::generic(
                generic_kind::ARRAY,
                if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            );
            let cast = WasmGraphAssembler::wasm_type_cast_abstract(
                &raw mut (*this).gasm,
                input.node,
                WasmTypeCheckConfig {
                    from: input.type_,
                    to: target_type,
                    exactness: SubtypeCheckExactness::MayBeSubtype,
                },
            );
            Self::set_source_position(this, cast);
            return Self::type_node(this, cast, target_type);
        }
        let target_type_index = ModuleTypeIndex { base: TypeIndex { index: heap_index as u32 } };
        if WasmModule::has_signature((*this).module, target_type_index) {
            (*this).is_inlineable = false;
            return WasmIntoJSInlinerImplValue {
                node: std::ptr::null_mut::<Node>(),
                type_: WASM_BOTTOM.base.to_value_type(),
            };
        }
        let target_type = ValueType::ref_maybe_null(
            WasmModule::heap_type((*this).module, target_type_index),
            if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
        );
        let rtt = TFGraph::new_node_operator_node(
            MachineGraph::graph((*this).mcgraph),
            SimplifiedOperatorBuilder::rtt_canon(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm),
                target_type.ref_index(),
            ),
            (*this).trusted_data_node,
        );
        // Technically this is incorrect: the {rtt} node doesn't hold a reference
        // to an object of type {target_type}, but to such an object's map. But
        // we only need this type annotation so {ReduceWasmTypeCast} can get to
        // the {ref_index}, we never need the type's {kind()}.
        Self::type_node(this, rtt, ValueType::ref_(target_type.heap_type()));
        let cast = WasmGraphAssembler::wasm_type_cast(
            &raw mut (*this).gasm,
            input.node,
            rtt,
            WasmTypeCheckConfig {
                from: input.type_,
                to: target_type,
                exactness: get_exactness((*this).module, target_type.heap_type()),
            },
        );
        Self::set_source_position(this, cast);
        Self::type_node(this, cast, target_type)
    }

    #[inline]
    pub unsafe fn parse_array_len(this: *mut Self, input: WasmIntoJSInlinerImplValue) -> WasmIntoJSInlinerImplValue {
        let len = WasmGraphAssembler::array_length(&raw mut (*this).gasm, input.node, input.null_check());
        Self::set_source_position(this, len);
        Self::type_node(this, len, WASM_I32.to_value_type())
    }

    #[inline]
    pub unsafe fn parse_array_get(
        this: *mut Self,
        array: WasmIntoJSInlinerImplValue,
        index: WasmIntoJSInlinerImplValue,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImplValue {
        let array_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let array_type = WasmModule::array_type((*this).module, array_index);
        if !is64() && WASM_I64.eq((*array_type).element_type()) {
            (*this).is_inlineable = false;
            return WasmIntoJSInlinerImplValue {
                node: std::ptr::null_mut::<Node>(),
                type_: WASM_BOTTOM.base.to_value_type(),
            };
        }
        let is_signed = opcode == EXPR_ARRAY_GET_S;
        // Perform bounds check.
        let length = WasmGraphAssembler::array_length(&raw mut (*this).gasm, array.node, array.null_check());
        Self::set_source_position(this, length);
        WasmGraphAssembler::trap_unless(
            &raw mut (*this).gasm,
            GraphAssembler::uint32_less_than(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Uint32T>::new(index.node),
                SloppyTNode::<Uint32T>::new(length),
            )
            .to_node_ptr(),
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS,
        );
        Self::set_source_position(this, GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr());
        // Perform array.get.
        let element =
            WasmGraphAssembler::array_get(&raw mut (*this).gasm, array.node, index.node, array_type, is_signed);
        Self::type_node(this, element, (*array_type).element_type().unpacked())
    }

    #[inline]
    pub unsafe fn parse_array_set(
        this: *mut Self,
        array: WasmIntoJSInlinerImplValue,
        index: WasmIntoJSInlinerImplValue,
        value: WasmIntoJSInlinerImplValue,
    ) {
        let array_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let array_type = WasmModule::array_type((*this).module, array_index);
        if !is64() && WASM_I64.eq((*array_type).element_type()) {
            (*this).is_inlineable = false;
            return;
        }
        // Perform bounds check.
        let length = WasmGraphAssembler::array_length(&raw mut (*this).gasm, array.node, array.null_check());
        Self::set_source_position(this, length);
        WasmGraphAssembler::trap_unless(
            &raw mut (*this).gasm,
            GraphAssembler::uint32_less_than(
                &raw mut (*this).gasm.base,
                SloppyTNode::<Uint32T>::new(index.node),
                SloppyTNode::<Uint32T>::new(length),
            )
            .to_node_ptr(),
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS,
        );
        Self::set_source_position(this, GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr());
        // Perform array.set.
        WasmGraphAssembler::array_set(&raw mut (*this).gasm, array.node, index.node, value.node, array_type);
    }

    #[inline]
    pub unsafe fn read_opcode(this: *mut Self) -> WasmOpcode {
        (*this).instruction_start = Decoder::pc(this as *const Decoder);
        let opcode = *(*this).base.pc as WasmOpcode;
        if !WasmOpcodes::is_prefix_opcode(opcode) {
            (*this).base.pc = (*this).base.pc.add(1);
            return opcode;
        }
        let pair { first: opcode_with_prefix, second: length } =
            Decoder::read_prefixed_opcode_no_validation_tag(this as *mut Decoder, (*this).base.pc);
        (*this).base.pc = (*this).base.pc.offset(length as isize);
        opcode_with_prefix
    }

    #[inline]
    pub unsafe fn type_node(this: *mut Self, node: *mut Node, type_: ValueType) -> WasmIntoJSInlinerImplValue {
        NodeProperties::set_type(node, Type::wasm_value_type(type_, (*this).module, TFGraph::zone((*this).graph)));
        WasmIntoJSInlinerImplValue { node, type_ }
    }

    #[inline]
    pub unsafe fn set_source_position(this: *mut Self, node: *mut Node) {
        if !SourcePositionTable::is_enabled((*this).source_position_table) {
            return;
        }
        let offset = rt::ptr_diff((*this).instruction_start, Decoder::start(this as *const Decoder)) as i32;
        SourcePositionTable::set_source_position(
            (*this).source_position_table,
            node,
            SourcePosition::new(offset, (*this).inlining_id),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImplVtable {
    pub destroy: unsafe fn(*mut WasmIntoJSInlinerImpl),
    pub delete: unsafe fn(*mut WasmIntoJSInlinerImpl),
    pub on_first_error: unsafe fn(*mut WasmIntoJSInlinerImpl),
}

impl rt::Destroy for WasmIntoJSInlinerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmIntoJSInlinerImpl) { WasmIntoJSInlinerImpl::destroy(this) }
}

pub static WASM_INTO_JS_INLINER_IMPL_VTABLE: rt::Const<(rt::VTable<WasmIntoJSInlinerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmIntoJSInlinerImplVtable {
            destroy: WasmIntoJSInlinerImpl::destroy,
            delete: |p0| unsafe {
                WasmIntoJSInlinerImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
        },
    },));

impl WasmIntoJSInliner {
    pub unsafe fn try_inlining(
        zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
        body: *const FunctionBody,
        bytes: ConstVector<u8>,
        source_position_table: *mut SourcePositionTable,
        inlining_id: i32,
    ) -> bool {
        rt::object!(
            inliner = WasmIntoJSInlinerImpl::construct(
                zone,
                module,
                mcgraph,
                body,
                bytes,
                source_position_table,
                inlining_id
            )
        );
        WasmIntoJSInlinerImpl::try_inlining(inliner)
    }
}
