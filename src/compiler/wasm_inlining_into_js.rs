// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-inlining-into-js.cc, src/compiler/wasm-inlining-into-js.h

use std::ptr;
use crate::include::v8_internal::is64;
use crate::lib::memory::allocator;
use crate::lib::utility::pair;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tnode::SloppyTNode;
use crate::src::common::globals::MIN_PARAMETER_INDEX;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness,
};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, NoValidationTag};
use crate::src::wasm::function_body_decoder::FunctionBody;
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::struct_types::StructTypeBase};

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
    pub module: Ptr<WasmModule>,
    pub mcgraph: Ptr<MachineGraph>,
    pub body: Ptr<FunctionBody>,
    pub parameters: Ptr<Ptr<Node>>,
    pub graph: Ptr<TFGraph>,
    pub trusted_data_node: Ptr<Node>,
    pub gasm: WasmGraphAssembler,
    pub source_position_table: Ptr<SourcePositionTable>,
    pub instruction_start: Ptr<u8>,
    pub inlining_id: i32,
    pub is_inlineable: bool,
}

rt::derives!(WasmIntoJSInlinerImpl, base: Decoder);

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_INTO_JS_INLINER_IMPL_VTABLE));
        self.gasm.destroy();
        Decoder::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImplValue {
    pub node: Ptr<Node>,
    pub type_: ValueType,
}

impl WasmIntoJSInlinerImplValue {
    #[inline]
    pub unsafe fn null_check(self) -> CheckForNull {
        if self.type_.is_nullable() { CheckForNull::WithNullCheck } else { CheckForNull::WithoutNullCheck }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().node = other.node;
        self.m().type_ = other.type_;
        self.p()
    }
}

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        mcgraph: Ptr<MachineGraph>,
        body: Ptr<FunctionBody>,
        bytes: Vector<u8>,
        source_position_table: Ptr<SourcePositionTable>,
        inlining_id: i32,
    ) {
        *self.p().cast::<Decoder>().m() = Decoder::with_start(bytes.begin(), bytes.end(), 0);
        self.m().vptr = Ptr::new(rt::table!(WASM_INTO_JS_INLINER_IMPL_VTABLE));
        self.m().module = module;
        self.m().mcgraph = mcgraph;
        self.m().body = body;
        self.m().graph = mcgraph.graph();
        self.gasm.construct(mcgraph, zone);
        self.m().source_position_table = source_position_table;
        self.m().instruction_start = self.pc;
        self.m().inlining_id = inlining_id;
        self.m().is_inlineable = true;
        // +1 for instance node.
        let params = body.sig.parameter_count().wrapping_add(1);
        let start = self.graph.new_node_2(mcgraph.common().start(params as i32));
        self.graph.set_start(start);
        self.graph.set_end(self.graph.new_node_2(mcgraph.common().end(0)));
        self.gasm.initialize_effect_control(start, start);
        // Initialize parameter nodes.
        // We have to add another +1 as the minimum parameter index is actually
        // -1, not 0...
        let params_extended = params.wrapping_add(1);
        self.m().parameters = zone.allocate_array::<Ptr<Node>>(params_extended);
        let mut i: u32 = 0;
        while (i as usize) < params_extended {
            *self.parameters.offset(i as isize).m() = Ptr::null();
            i = i.wrapping_add(1);
        }
        // Instance node at parameter 0.
        self.m().trusted_data_node = self.param(WASM_INSTANCE_DATA_PARAMETER_INDEX, Ptr::null());
    }

    #[inline]
    pub unsafe fn param(&self, index: i32, debug_name: Ptr<i8>) -> Ptr<Node> {
        rt::dcheck!(!self.graph.start().is_null());
        // Turbofan allows negative parameter indices.
        rt::dcheck!(index >= MIN_PARAMETER_INDEX);
        let array_index = index.wrapping_sub(MIN_PARAMETER_INDEX);
        if (*self.parameters.offset(array_index as isize)).is_null() {
            let mut param =
                self.graph.new_node_with_node(self.mcgraph.common().parameter(index, debug_name), self.graph.start());
            if index > WASM_INSTANCE_DATA_PARAMETER_INDEX {
                // Add a type guard to keep type information based on the inlinee's
                // signature.
                let type_ = self.body.sig.get_param((index - 1) as usize);
                let tf_type = Type::wasm_value_type(type_, self.module, self.graph.zone());
                param = self.gasm.type_guard_node(tf_type, param);
            }
            *self.parameters.offset(array_index as isize).m() = param;
        }
        *self.parameters.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn try_inlining(&self) -> bool {
        if self.body.sig.return_count() > 1 {
            // Multi-return is not supported.
            return false;
        }
        // Parse locals.
        if self.consume_u32v(c"var_uint32".p()) != 0 {
            // Functions with locals are not supported.
            return false;
        }
        // Parse body.
        rt::object!(SmallVector<WasmIntoJSInlinerImplValue, 4>, stack = <SmallVector<WasmIntoJSInlinerImplValue, 4>>::construct());
        while self.is_inlineable {
            let opcode = self.read_opcode();
            match opcode {
                EXPR_ANY_CONVERT_EXTERN => {
                    // DCHECK(!stack.empty());
                    let mut t = self.parse_any_convert_extern(*stack.back_mut());
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_EXTERN_CONVERT_ANY => {
                    // DCHECK(!stack.empty());
                    let mut t = self.parse_extern_convert_any(*stack.back_mut());
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_REF_CAST | EXPR_REF_CAST_NULL => {
                    // DCHECK(!stack.empty());
                    let mut t = self.parse_ref_cast(*stack.back_mut(), opcode == EXPR_REF_CAST_NULL);
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_ARRAY_LEN => {
                    // DCHECK(!stack.empty());
                    let mut t = self.parse_array_len(*stack.back_mut());
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_ARRAY_GET | EXPR_ARRAY_GET_S | EXPR_ARRAY_GET_U => {
                    // DCHECK_GE(stack.size(), 2);
                    let index = *stack.back_mut();
                    stack.pop_back(1);
                    let array = *stack.back_mut();
                    let mut t = self.parse_array_get(array, index, opcode);
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_ARRAY_SET => {
                    // DCHECK_GE(stack.size(), 3);
                    let value = *stack.back_mut();
                    stack.pop_back(1);
                    let index = *stack.back_mut();
                    stack.pop_back(1);
                    let array = *stack.back_mut();
                    stack.pop_back(1);
                    self.parse_array_set(array, index, value);
                }
                EXPR_STRUCT_GET | EXPR_STRUCT_GET_S | EXPR_STRUCT_GET_U => {
                    // DCHECK(!stack.empty());
                    let mut t = self.parse_struct_get(*stack.back_mut(), opcode);
                    stack.back_mut().assign_move(t.p());
                }
                EXPR_STRUCT_SET => {
                    // DCHECK_GE(stack.size(), 2);
                    let value = *stack.back_mut();
                    stack.pop_back(1);
                    let wasm_struct = *stack.back_mut();
                    stack.pop_back(1);
                    self.parse_struct_set(wasm_struct, value);
                }
                EXPR_LOCAL_GET => {
                    stack.push_back(self.parse_local_get());
                }
                EXPR_DROP => {
                    // DCHECK(!stack.empty());
                    stack.pop_back(1);
                }
                EXPR_END => {
                    // DCHECK_LT(stack.size(), 2);
                    let return_count = stack.size() as i32;
                    rt::object!(
                        SmallVector<Ptr<Node>, 8>,
                        buf = <SmallVector<Ptr<Node>, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(
                            return_count.wrapping_add(3) as usize,
                            rt::zeroed!(allocator<Ptr<Node>>)
                        )
                    );
                    *buf.index_mut(0).m() = self.mcgraph.int32_constant(0);
                    if return_count != 0 {
                        *buf.index_mut(1).m() = stack.back_mut().node;
                    }
                    *buf.index_mut(return_count.wrapping_add(1) as usize).m() = self.gasm.effect().to_node_ptr();
                    *buf.index_mut(return_count.wrapping_add(2) as usize).m() = self.gasm.control().to_node_ptr();
                    let ret_ = self.graph.new_node_with_input_count(
                        self.mcgraph.common().return_(return_count),
                        return_count.wrapping_add(3),
                        buf.data_mut(),
                        false,
                    );
                    self.gasm.merge_control_to_end(ret_);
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
    pub unsafe fn parse_any_convert_extern(&self, input: WasmIntoJSInlinerImplValue) -> WasmIntoJSInlinerImplValue {
        rt::dcheck!(
            input.type_.base.is_reference_to(generic_kind::EXTERN)
                || input.type_.base.is_reference_to(generic_kind::NO_EXTERN)
        );
        let result_type = ValueType::generic(generic_kind::ANY, input.type_.nullability(), SharedFlag::new(false));
        let internalized = self.gasm.wasm_any_convert_extern(input.node);
        self.type_node(internalized, result_type)
    }

    #[inline]
    pub unsafe fn parse_extern_convert_any(&self, input: WasmIntoJSInlinerImplValue) -> WasmIntoJSInlinerImplValue {
        rt::dcheck!(input.type_.base.is_ref());
        let result_type = ValueType::generic(generic_kind::EXTERN, input.type_.nullability(), SharedFlag::new(false));
        let internalized = self.gasm.wasm_extern_convert_any(input.node);
        self.type_node(internalized, result_type)
    }

    #[inline]
    pub unsafe fn parse_local_get(&self) -> WasmIntoJSInlinerImplValue {
        let index = self.consume_u32v(c"var_uint32".p());
        // DCHECK_LT(index, body.sig->parameter_count());
        self.type_node(self.param(index.wrapping_add(1) as i32, Ptr::null()), self.body.sig.get_param(index as usize))
    }

    #[inline]
    pub unsafe fn parse_struct_get(
        &self,
        struct_val: WasmIntoJSInlinerImplValue,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImplValue {
        let struct_index = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(c"var_uint32".p()) } };
        rt::dcheck!(self.module.has_struct(struct_index));
        let struct_type = self.module.struct_type(struct_index);
        let field_index = self.consume_u32v(c"var_uint32".p());
        rt::dcheck!(StructTypeBase::field_count(&*struct_type) > field_index);
        if !is64() && WASM_I64.eq(struct_type.field(field_index)) {
            self.m().is_inlineable = false;
            return WasmIntoJSInlinerImplValue { node: Ptr::null(), type_: WASM_BOTTOM.to_value_type() };
        }
        let is_signed = opcode == EXPR_STRUCT_GET_S;
        let member =
            self.gasm.struct_get(struct_val.node, struct_type, field_index as i32, is_signed, struct_val.null_check());
        self.set_source_position(member);
        self.type_node(member, struct_type.field(field_index).unpacked())
    }

    #[inline]
    pub unsafe fn parse_struct_set(&self, wasm_struct: WasmIntoJSInlinerImplValue, value: WasmIntoJSInlinerImplValue) {
        let struct_index = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(c"var_uint32".p()) } };
        rt::dcheck!(self.module.has_struct(struct_index));
        let struct_type = self.module.struct_type(struct_index);
        let field_index = self.consume_u32v(c"var_uint32".p());
        rt::dcheck!(StructTypeBase::field_count(&*struct_type) > field_index);
        if !is64() && WASM_I64.eq(struct_type.field(field_index)) {
            self.m().is_inlineable = false;
            return;
        }
        self.gasm.struct_set(wasm_struct.node, value.node, struct_type, field_index as i32, wasm_struct.null_check());
        self.set_source_position(self.gasm.effect().to_node_ptr());
    }

    /// TODO(14616): Implement for shared types.
    #[inline]
    pub unsafe fn parse_ref_cast(
        &self,
        input: WasmIntoJSInlinerImplValue,
        null_succeeds: bool,
    ) -> WasmIntoJSInlinerImplValue {
        let pair { first: heap_index, second: length } =
            self.read_i33v::<NoValidationTag, DecoderNoName>(self.pc, DecoderNoName::new(c"signed LEB33".p()));
        self.m().pc = self.pc.offset(length as isize);
        if heap_index < 0 {
            if (heap_index & 0x7f) != ARRAY_REF_CODE as isize {
                // Abstract casts for non array type are not supported.
                self.m().is_inlineable = false;
                return WasmIntoJSInlinerImplValue { node: Ptr::null(), type_: WASM_BOTTOM.to_value_type() };
            }
            let target_type = ValueType::generic(
                generic_kind::ARRAY,
                if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
                SharedFlag::new(false),
            );
            let cast = self.gasm.wasm_type_cast_abstract(
                input.node,
                WasmTypeCheckConfig {
                    from: input.type_,
                    to: target_type,
                    exactness: SubtypeCheckExactness::MayBeSubtype,
                },
            );
            self.set_source_position(cast);
            return self.type_node(cast, target_type);
        }
        let target_type_index = ModuleTypeIndex { base: TypeIndex { index: heap_index as u32 } };
        if self.module.has_signature(target_type_index) {
            self.m().is_inlineable = false;
            return WasmIntoJSInlinerImplValue { node: Ptr::null(), type_: WASM_BOTTOM.to_value_type() };
        }
        let target_type = ValueType::ref_maybe_null(
            self.module.heap_type(target_type_index),
            if null_succeeds { Nullability::Nullable } else { Nullability::NonNullable },
        );
        let rtt = self
            .mcgraph
            .graph()
            .new_node_with_node(self.gasm.simplified().rtt_canon(target_type.ref_index()), self.trusted_data_node);
        // Technically this is incorrect: the {rtt} node doesn't hold a reference
        // to an object of type {target_type}, but to such an object's map. But
        // we only need this type annotation so {ReduceWasmTypeCast} can get to
        // the {ref_index}, we never need the type's {kind()}.
        self.type_node(rtt, ValueType::ref_(target_type.heap_type()));
        let cast = self.gasm.wasm_type_cast(
            input.node,
            rtt,
            WasmTypeCheckConfig {
                from: input.type_,
                to: target_type,
                exactness: get_exactness(self.module, target_type.heap_type()),
            },
        );
        self.set_source_position(cast);
        self.type_node(cast, target_type)
    }

    #[inline]
    pub unsafe fn parse_array_len(&self, input: WasmIntoJSInlinerImplValue) -> WasmIntoJSInlinerImplValue {
        // DCHECK(wasm::is_heap_subtype_of(input.type.heap_type(), wasm::WASM_ARRAY_REF.heap_type(), module) ||
        //     wasm::is_heap_subtype_of(input.type.heap_type(), wasm::IndependentHeapType{wasm::GenericKind::kArray,
        //     wasm::Nullable, SharedFlag{true}}, module));
        let len = self.gasm.array_length(input.node, input.null_check());
        self.set_source_position(len);
        self.type_node(len, WASM_I32.to_value_type())
    }

    #[inline]
    pub unsafe fn parse_array_get(
        &self,
        array: WasmIntoJSInlinerImplValue,
        index: WasmIntoJSInlinerImplValue,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImplValue {
        let array_index = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(c"var_uint32".p()) } };
        rt::dcheck!(self.module.has_array(array_index));
        let array_type = self.module.array_type(array_index);
        if !is64() && WASM_I64.eq(array_type.element_type()) {
            self.m().is_inlineable = false;
            return WasmIntoJSInlinerImplValue { node: Ptr::null(), type_: WASM_BOTTOM.to_value_type() };
        }
        let is_signed = opcode == EXPR_ARRAY_GET_S;
        // Perform bounds check.
        let length = self.gasm.array_length(array.node, array.null_check());
        self.set_source_position(length);
        self.gasm.trap_unless(
            self.gasm.uint32_less_than(SloppyTNode::new(index.node), SloppyTNode::new(length)).to_node_ptr(),
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS,
        );
        self.set_source_position(self.gasm.effect().to_node_ptr());
        // Perform array.get.
        let element = self.gasm.array_get(array.node, index.node, array_type, is_signed);
        self.type_node(element, array_type.element_type().unpacked())
    }

    #[inline]
    pub unsafe fn parse_array_set(
        &self,
        array: WasmIntoJSInlinerImplValue,
        index: WasmIntoJSInlinerImplValue,
        value: WasmIntoJSInlinerImplValue,
    ) {
        let array_index = ModuleTypeIndex { base: TypeIndex { index: self.consume_u32v(c"var_uint32".p()) } };
        rt::dcheck!(self.module.has_array(array_index));
        let array_type = self.module.array_type(array_index);
        if !is64() && WASM_I64.eq(array_type.element_type()) {
            self.m().is_inlineable = false;
            return;
        }
        // Perform bounds check.
        let length = self.gasm.array_length(array.node, array.null_check());
        self.set_source_position(length);
        self.gasm.trap_unless(
            self.gasm.uint32_less_than(SloppyTNode::new(index.node), SloppyTNode::new(length)).to_node_ptr(),
            trap_id::TRAP_ARRAY_OUT_OF_BOUNDS,
        );
        self.set_source_position(self.gasm.effect().to_node_ptr());
        // Perform array.set.
        self.gasm.array_set(array.node, index.node, value.node, array_type);
    }

    #[inline]
    pub unsafe fn read_opcode(&self) -> WasmOpcode {
        rt::dcheck!(self.pc < self.end);
        self.m().instruction_start = self.pc();
        let opcode = *self.pc as WasmOpcode;
        if !WasmOpcodes::is_prefix_opcode(opcode) {
            self.m().pc = self.pc.add(1);
            return opcode;
        }
        let pair { first: opcode_with_prefix, second: length } = self.read_prefixed_opcode_no_validation_tag(self.pc);
        self.m().pc = self.pc.offset(length as isize);
        opcode_with_prefix
    }

    #[inline]
    pub unsafe fn type_node(&self, node: Ptr<Node>, type_: ValueType) -> WasmIntoJSInlinerImplValue {
        NodeProperties::set_type(node, Type::wasm_value_type(type_, self.module, self.graph.zone()));
        WasmIntoJSInlinerImplValue { node, type_ }
    }

    #[inline]
    pub unsafe fn set_source_position(&self, node: Ptr<Node>) {
        if !self.source_position_table.is_enabled() {
            return;
        }
        let offset = rt::ptr_diff(self.instruction_start, self.start()) as i32;
        self.source_position_table.set_source_position(node, SourcePosition::new(offset, self.inlining_id));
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
    unsafe fn destroy(this: *mut WasmIntoJSInlinerImpl) { WasmIntoJSInlinerImpl::destroy(&*this) }
}

pub static WASM_INTO_JS_INLINER_IMPL_VTABLE: rt::Const<(rt::VTable<WasmIntoJSInlinerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmIntoJSInlinerImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        },
    },));

impl WasmIntoJSInliner {
    pub unsafe fn try_inlining(
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        mcgraph: Ptr<MachineGraph>,
        body: Ptr<FunctionBody>,
        bytes: Vector<u8>,
        source_position_table: Ptr<SourcePositionTable>,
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
        inliner.try_inlining()
    }
}
