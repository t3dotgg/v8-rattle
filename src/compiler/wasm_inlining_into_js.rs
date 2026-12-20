// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-inlining-into-js.cc, src/compiler/wasm-inlining-into-js.h

use crate::include::v8_internal::Is64;
use crate::src::base::small_vector::{SmallVector_Node_ptr_8, SmallVector_Value_4};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tnode::SloppyTNode_Uint32T;
use crate::src::common::globals::kMinParameterIndex;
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
    CheckForNull, GetExactness, WasmTypeCheckConfig, kMayBeSubtype, kWithNullCheck, kWithoutNullCheck,
};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_Node_ptr_7b282;
use crate::src::copies::lib::__utility::pair::{
    get_0_WasmOpcode_u32, get_0_isize_u32, get_1_WasmOpcode_u32, get_1_isize_u32,
};
use crate::src::wasm::decoder::{Decoder, Decoder_NoName};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{
    ModuleTypeIndex, TypeIndex, ValueType, generic_kind, kNonNullable, kNullable, kWasmBottom, kWasmI32, kWasmI64,
};
use crate::src::wasm::wasm_constants::kArrayRefCode;
use crate::src::wasm::wasm_linkage::kWasmInstanceDataParameterIndex;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kExprAnyConvertExtern, kExprArrayGet, kExprArrayGetS, kExprArrayGetU, kExprArrayLen,
    kExprArraySet, kExprDrop, kExprEnd, kExprExternConvertAny, kExprLocalGet, kExprRefCast, kExprRefCastNull,
    kExprStructGet, kExprStructGetS, kExprStructGetU, kExprStructSet,
};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImpl {
    pub base: Decoder,
    pub module_: *const WasmModule,
    pub mcgraph_: *mut MachineGraph,
    pub body_: *const FunctionBody,
    pub parameters_: *mut *mut Node,
    pub graph_: *mut TFGraph,
    pub trusted_data_node_: *mut Node,
    pub gasm_: WasmGraphAssembler,
    pub source_position_table_: *mut SourcePositionTable,
    pub instruction_start_: *const u8,
    pub inlining_id_: i32,
    pub is_inlineable_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImpl_vtable {
    pub destroy: unsafe fn(*mut WasmIntoJSInlinerImpl),
    pub delete: unsafe fn(*mut WasmIntoJSInlinerImpl),
    pub onFirstError: unsafe fn(*mut WasmIntoJSInlinerImpl),
}

impl rt::Destroy for WasmIntoJSInlinerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmIntoJSInlinerImpl) { WasmIntoJSInlinerImpl::dtor(this) }
}

pub static WasmIntoJSInlinerImpl_VTABLE: rt::Const<(rt::VTable<WasmIntoJSInlinerImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmIntoJSInlinerImpl_vtable {
            destroy: WasmIntoJSInlinerImpl::dtor,
            delete: |p0| unsafe {
                WasmIntoJSInlinerImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
        },
    },));

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WasmIntoJSInlinerImpl_VTABLE.0.0.slots as *const rt::Table;
        WasmGraphAssembler::dtor(&raw mut (*this).gasm_);
        Decoder::dtor(this as *mut Decoder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInlinerImpl_Value {
    pub node: *mut Node,
    pub type_: ValueType,
}

impl WasmIntoJSInlinerImpl_Value {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn null_check(self) -> CheckForNull {
        if self.type_.base.is_nullable() { kWithNullCheck } else { kWithoutNullCheck }
    }
}

impl WasmIntoJSInlinerImpl {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
        body: *const FunctionBody,
        bytes: Vector_const_u8,
        source_position_table: *mut SourcePositionTable,
        inlining_id: i32,
    ) {
        Decoder::ctor_u8_ptr_u8_ptr_u32(this as *mut Decoder, bytes.begin(), bytes.end(), 0);
        (*this).base.vptr = &raw const WasmIntoJSInlinerImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).module_ = module;
        (*this).mcgraph_ = mcgraph;
        (*this).body_ = body;
        (*this).graph_ = MachineGraph::graph(mcgraph);
        WasmGraphAssembler::ctor(&raw mut (*this).gasm_, mcgraph, zone);
        (*this).source_position_table_ = source_position_table;
        (*this).instruction_start_ = (*this).base.pc_;
        (*this).inlining_id_ = inlining_id;
        (*this).is_inlineable_ = true;
        // +1 for instance node.
        let params: usize = FunctionSig::parameter_count((*body).sig).wrapping_add(1);
        let start = TFGraph::NewNode(
            (*this).graph_,
            CommonOperatorBuilder::Start(MachineGraph::common(mcgraph), params as i32),
        );
        TFGraph::SetStart((*this).graph_, start);
        TFGraph::SetEnd(
            (*this).graph_,
            TFGraph::NewNode((*this).graph_, CommonOperatorBuilder::End(MachineGraph::common(mcgraph), 0)),
        );
        GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, start, start);
        // Initialize parameter nodes.
        // We have to add another +1 as the minimum parameter index is actually
        // -1, not 0...
        let params_extended: usize = params.wrapping_add(1);
        (*this).parameters_ =
            Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f(zone, params_extended);
        let mut i: u32 = 0;
        while (i as usize) < params_extended {
            *(*this).parameters_.offset(i as isize) = std::ptr::null_mut::<Node>();
            i = i.wrapping_add(1);
        }
        // Instance node at parameter 0.
        (*this).trusted_data_node_ = Self::Param(this, kWasmInstanceDataParameterIndex, std::ptr::null::<i8>());
    }

    #[inline]
    pub unsafe fn Param(this: *mut Self, index: i32, debug_name: *const i8) -> *mut Node {
        let array_index: i32 = index.wrapping_sub(kMinParameterIndex);
        if (*(*this).parameters_.offset(array_index as isize)).is_null() {
            let mut param = TFGraph::NewNode_Node_ptr(
                (*this).graph_,
                CommonOperatorBuilder::Parameter(MachineGraph::common((*this).mcgraph_), index, debug_name),
                TFGraph::start((*this).graph_),
            );
            if index > kWasmInstanceDataParameterIndex {
                // Add a type guard to keep type information based on the inlinee's
                // signature.
                let type_ = FunctionSig::GetParam((*(*this).body_).sig, index.wrapping_sub(1) as usize);
                let tf_type = Type::Wasm_ValueType(type_, (*this).module_, TFGraph::zone((*this).graph_));
                param = GraphAssembler::TypeGuard(&raw mut (*this).gasm_.base, tf_type, param);
            }
            *(*this).parameters_.offset(array_index as isize) = param;
        }
        *(*this).parameters_.offset(array_index as isize)
    }

    #[inline]
    pub unsafe fn TryInlining(this: *mut Self) -> bool {
        if FunctionSig::return_count((*(*this).body_).sig) > 1 {
            return false;
        }
        // Parse locals.
        if Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) != 0 {
            // Functions with locals are not supported.
            return false;
        }
        // Parse body.
        rt::large!(stack, SmallVector_Value_4);
        SmallVector_Value_4::ctor(stack);
        let _stack = rt::guard(stack);
        while (*this).is_inlineable_ {
            let opcode = Self::ReadOpcode(this);
            match opcode {
                kExprAnyConvertExtern => {
                    let mut t_2: WasmIntoJSInlinerImpl_Value =
                        Self::ParseAnyConvertExtern(this, *SmallVector_Value_4::back(stack));
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_2);
                }
                kExprExternConvertAny => {
                    let mut t_4: WasmIntoJSInlinerImpl_Value =
                        Self::ParseExternConvertAny(this, *SmallVector_Value_4::back(stack));
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_4);
                }
                kExprRefCast | kExprRefCastNull => {
                    let mut t_6: WasmIntoJSInlinerImpl_Value = Self::ParseRefCast(
                        this,
                        *SmallVector_Value_4::back(stack),
                        opcode as i32 == kExprRefCastNull as i32,
                    );
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_6);
                }
                kExprArrayLen => {
                    let mut t_8: WasmIntoJSInlinerImpl_Value =
                        Self::ParseArrayLen(this, *SmallVector_Value_4::back(stack));
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_8);
                }
                kExprArrayGet | kExprArrayGetS | kExprArrayGetU => {
                    let index = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    let array = *SmallVector_Value_4::back(stack);
                    let mut t_10: WasmIntoJSInlinerImpl_Value = Self::ParseArrayGet(this, array, index, opcode);
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_10);
                }
                kExprArraySet => {
                    let value = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    let index = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    let array = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    Self::ParseArraySet(this, array, index, value);
                }
                kExprStructGet | kExprStructGetS | kExprStructGetU => {
                    let mut t_12: WasmIntoJSInlinerImpl_Value =
                        Self::ParseStructGet(this, *SmallVector_Value_4::back(stack), opcode);
                    WasmIntoJSInlinerImpl_Value::op_assign(SmallVector_Value_4::back(stack), &raw mut t_12);
                }
                kExprStructSet => {
                    let value = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    let wasm_struct = *SmallVector_Value_4::back(stack);
                    SmallVector_Value_4::pop_back(stack, 1);
                    Self::ParseStructSet(this, wasm_struct, value);
                }
                kExprLocalGet => {
                    SmallVector_Value_4::push_back(stack, Self::ParseLocalGet(this));
                }
                kExprDrop => {
                    SmallVector_Value_4::pop_back(stack, 1);
                }
                kExprEnd => {
                    let return_count = SmallVector_Value_4::size(stack) as i32;
                    rt::large!(buf, SmallVector_Node_ptr_8);
                    SmallVector_Node_ptr_8::ctor(
                        buf,
                        return_count.wrapping_add(3) as usize,
                        rt::zeroed!(__Cr_allocator_Node_ptr_7b282),
                    );
                    let _buf = rt::guard(buf);
                    *SmallVector_Node_ptr_8::op_index(buf, 0) = MachineGraph::Int32Constant((*this).mcgraph_, 0);
                    if return_count != 0 {
                        *SmallVector_Node_ptr_8::op_index(buf, 1) = (*SmallVector_Value_4::back(stack)).node;
                    }
                    *SmallVector_Node_ptr_8::op_index(buf, return_count.wrapping_add(1) as usize) =
                        GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr();
                    *SmallVector_Node_ptr_8::op_index(buf, return_count.wrapping_add(2) as usize) =
                        GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr();
                    let ret_ = TFGraph::NewNode_i32(
                        (*this).graph_,
                        CommonOperatorBuilder::Return(MachineGraph::common((*this).mcgraph_), return_count),
                        return_count.wrapping_add(3),
                        SmallVector_Node_ptr_8::data(buf),
                        false,
                    );
                    WasmGraphAssembler::MergeControlToEnd(&raw mut (*this).gasm_, ret_);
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
    pub unsafe fn ParseAnyConvertExtern(
        this: *mut Self,
        input: WasmIntoJSInlinerImpl_Value,
    ) -> WasmIntoJSInlinerImpl_Value {
        let result_type = ValueType::Generic(
            generic_kind::kAny,
            input.type_.base.nullability(),
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let internalized = WasmGraphAssembler::WasmAnyConvertExtern(&raw mut (*this).gasm_, input.node);
        Self::TypeNode(this, internalized, result_type)
    }

    #[inline]
    pub unsafe fn ParseExternConvertAny(
        this: *mut Self,
        input: WasmIntoJSInlinerImpl_Value,
    ) -> WasmIntoJSInlinerImpl_Value {
        let result_type = ValueType::Generic(
            generic_kind::kExtern,
            input.type_.base.nullability(),
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let internalized = WasmGraphAssembler::WasmExternConvertAny(&raw mut (*this).gasm_, input.node);
        Self::TypeNode(this, internalized, result_type)
    }

    #[inline]
    pub unsafe fn ParseLocalGet(this: *mut Self) -> WasmIntoJSInlinerImpl_Value {
        let index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        Self::TypeNode(
            this,
            Self::Param(this, index.wrapping_add(1) as i32, std::ptr::null::<i8>()),
            FunctionSig::GetParam((*(*this).body_).sig, index as usize),
        )
    }

    #[inline]
    pub unsafe fn ParseStructGet(
        this: *mut Self,
        struct_val: WasmIntoJSInlinerImpl_Value,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImpl_Value {
        let struct_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let struct_type = WasmModule::struct_type((*this).module_, struct_index);
        let field_index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        if !Is64() && kWasmI64.op_eq(StructType::field(struct_type, field_index)) {
            (*this).is_inlineable_ = false;
            return WasmIntoJSInlinerImpl_Value {
                node: std::ptr::null_mut::<Node>(),
                type_: kWasmBottom.base.to_ValueType(),
            };
        }
        let is_signed: bool = opcode as i32 == kExprStructGetS as i32;
        let member = WasmGraphAssembler::StructGet(
            &raw mut (*this).gasm_,
            struct_val.node,
            struct_type,
            field_index as i32,
            is_signed,
            struct_val.null_check(),
        );
        Self::SetSourcePosition(this, member);
        Self::TypeNode(this, member, StructType::field(struct_type, field_index).Unpacked())
    }

    #[inline]
    pub unsafe fn ParseStructSet(
        this: *mut Self,
        wasm_struct: WasmIntoJSInlinerImpl_Value,
        value: WasmIntoJSInlinerImpl_Value,
    ) {
        let struct_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let struct_type = WasmModule::struct_type((*this).module_, struct_index);
        let field_index = Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr());
        if !Is64() && kWasmI64.op_eq(StructType::field(struct_type, field_index)) {
            (*this).is_inlineable_ = false;
            return;
        }
        WasmGraphAssembler::StructSet(
            &raw mut (*this).gasm_,
            wasm_struct.node,
            value.node,
            struct_type,
            field_index as i32,
            wasm_struct.null_check(),
        );
        Self::SetSourcePosition(this, GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr());
    }

    // TODO(14616): Implement for shared types.
    #[inline]
    pub unsafe fn ParseRefCast(
        this: *mut Self,
        input: WasmIntoJSInlinerImpl_Value,
        null_succeeds: bool,
    ) -> WasmIntoJSInlinerImpl_Value {
        let mut parts = Decoder::read_i33v_NoValidationTag(
            this as *mut Decoder,
            (*this).base.pc_,
            Decoder_NoName::new(c"signed LEB33".as_ptr()),
        );
        let heap_index: *mut isize = get_0_isize_u32(&raw mut parts);
        let length: *mut u32 = get_1_isize_u32(&raw mut parts);
        (*this).base.pc_ = (*this).base.pc_.offset(*length as isize);
        if *heap_index < 0 {
            if (*heap_index & 0x7f) != kArrayRefCode as isize {
                // Abstract casts for non array type are not supported.
                (*this).is_inlineable_ = false;
                return WasmIntoJSInlinerImpl_Value {
                    node: std::ptr::null_mut::<Node>(),
                    type_: kWasmBottom.base.to_ValueType(),
                };
            }
            let target_type = ValueType::Generic(
                generic_kind::kArray,
                if null_succeeds { kNullable } else { kNonNullable },
                SharedFlag::base_new_bool_ref_758fd(false),
            );
            let cast = WasmGraphAssembler::WasmTypeCastAbstract(
                &raw mut (*this).gasm_,
                input.node,
                WasmTypeCheckConfig { from: input.type_, to: target_type, exactness: kMayBeSubtype },
            );
            Self::SetSourcePosition(this, cast);
            return Self::TypeNode(this, cast, target_type);
        }
        let target_type_index = ModuleTypeIndex { base: TypeIndex { index: *heap_index as u32 } };
        if WasmModule::has_signature((*this).module_, target_type_index) {
            (*this).is_inlineable_ = false;
            return WasmIntoJSInlinerImpl_Value {
                node: std::ptr::null_mut::<Node>(),
                type_: kWasmBottom.base.to_ValueType(),
            };
        }
        let target_type = ValueType::RefMaybeNull(
            WasmModule::heap_type((*this).module_, target_type_index),
            if null_succeeds { kNullable } else { kNonNullable },
        );
        let rtt = TFGraph::NewNode_Node_ptr(
            MachineGraph::graph((*this).mcgraph_),
            SimplifiedOperatorBuilder::RttCanon(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
                target_type.ref_index(),
            ),
            (*this).trusted_data_node_,
        );
        // Technically this is incorrect: the {rtt} node doesn't hold a reference
        // to an object of type {target_type}, but to such an object's map. But
        // we only need this type annotation so {ReduceWasmTypeCast} can get to
        // the {ref_index}, we never need the type's {kind()}.
        Self::TypeNode(this, rtt, ValueType::Ref(target_type.heap_type()));
        let cast = WasmGraphAssembler::WasmTypeCast(
            &raw mut (*this).gasm_,
            input.node,
            rtt,
            WasmTypeCheckConfig {
                from: input.type_,
                to: target_type,
                exactness: GetExactness((*this).module_, target_type.heap_type()),
            },
        );
        Self::SetSourcePosition(this, cast);
        Self::TypeNode(this, cast, target_type)
    }

    #[inline]
    pub unsafe fn ParseArrayLen(this: *mut Self, input: WasmIntoJSInlinerImpl_Value) -> WasmIntoJSInlinerImpl_Value {
        let len = WasmGraphAssembler::ArrayLength(&raw mut (*this).gasm_, input.node, input.null_check());
        Self::SetSourcePosition(this, len);
        Self::TypeNode(this, len, kWasmI32.to_ValueType())
    }

    #[inline]
    pub unsafe fn ParseArrayGet(
        this: *mut Self,
        array: WasmIntoJSInlinerImpl_Value,
        index: WasmIntoJSInlinerImpl_Value,
        opcode: WasmOpcode,
    ) -> WasmIntoJSInlinerImpl_Value {
        let array_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let array_type = WasmModule::array_type((*this).module_, array_index);
        if !Is64() && kWasmI64.op_eq((*array_type).element_type()) {
            (*this).is_inlineable_ = false;
            return WasmIntoJSInlinerImpl_Value {
                node: std::ptr::null_mut::<Node>(),
                type_: kWasmBottom.base.to_ValueType(),
            };
        }
        let is_signed: bool = opcode as i32 == kExprArrayGetS as i32;
        // Perform bounds check.
        let length = WasmGraphAssembler::ArrayLength(&raw mut (*this).gasm_, array.node, array.null_check());
        Self::SetSourcePosition(this, length);
        WasmGraphAssembler::TrapUnless(
            &raw mut (*this).gasm_,
            GraphAssembler::Uint32LessThan(
                &raw mut (*this).gasm_.base,
                SloppyTNode_Uint32T::new(index.node),
                SloppyTNode_Uint32T::new(length),
            )
            .to_Node_ptr(),
            trap_id::kTrapArrayOutOfBounds,
        );
        Self::SetSourcePosition(this, GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr());
        // Perform array.get.
        let element =
            WasmGraphAssembler::ArrayGet(&raw mut (*this).gasm_, array.node, index.node, array_type, is_signed);
        Self::TypeNode(this, element, (*array_type).element_type().Unpacked())
    }

    #[inline]
    pub unsafe fn ParseArraySet(
        this: *mut Self,
        array: WasmIntoJSInlinerImpl_Value,
        index: WasmIntoJSInlinerImpl_Value,
        value: WasmIntoJSInlinerImpl_Value,
    ) {
        let array_index = ModuleTypeIndex {
            base: TypeIndex { index: Decoder::consume_u32v(this as *mut Decoder, c"var_uint32".as_ptr()) },
        };
        let array_type = WasmModule::array_type((*this).module_, array_index);
        if !Is64() && kWasmI64.op_eq((*array_type).element_type()) {
            (*this).is_inlineable_ = false;
            return;
        }
        // Perform bounds check.
        let length = WasmGraphAssembler::ArrayLength(&raw mut (*this).gasm_, array.node, array.null_check());
        Self::SetSourcePosition(this, length);
        WasmGraphAssembler::TrapUnless(
            &raw mut (*this).gasm_,
            GraphAssembler::Uint32LessThan(
                &raw mut (*this).gasm_.base,
                SloppyTNode_Uint32T::new(index.node),
                SloppyTNode_Uint32T::new(length),
            )
            .to_Node_ptr(),
            trap_id::kTrapArrayOutOfBounds,
        );
        Self::SetSourcePosition(this, GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr());
        // Perform array.set.
        WasmGraphAssembler::ArraySet(&raw mut (*this).gasm_, array.node, index.node, value.node, array_type);
    }

    #[inline]
    pub unsafe fn ReadOpcode(this: *mut Self) -> WasmOpcode {
        (*this).instruction_start_ = Decoder::pc(this as *const Decoder);
        let opcode = *(*this).base.pc_ as WasmOpcode;
        if !WasmOpcodes::IsPrefixOpcode(opcode) {
            (*this).base.pc_ = (*this).base.pc_.add(1);
            return opcode;
        }
        let mut parts = Decoder::read_prefixed_opcode_NoValidationTag(
            this as *mut Decoder,
            (*this).base.pc_,
            Decoder_NoName::new(c"prefixed opcode".as_ptr()),
        );
        let opcode_with_prefix: *mut WasmOpcode = get_0_WasmOpcode_u32(&raw mut parts);
        let length: *mut u32 = get_1_WasmOpcode_u32(&raw mut parts);
        (*this).base.pc_ = (*this).base.pc_.offset(*length as isize);
        *opcode_with_prefix
    }

    #[inline]
    pub unsafe fn TypeNode(this: *mut Self, node: *mut Node, type_: ValueType) -> WasmIntoJSInlinerImpl_Value {
        NodeProperties::SetType(node, Type::Wasm_ValueType(type_, (*this).module_, TFGraph::zone((*this).graph_)));
        WasmIntoJSInlinerImpl_Value { node, type_ }
    }

    #[inline]
    pub unsafe fn SetSourcePosition(this: *mut Self, node: *mut Node) {
        if !SourcePositionTable::IsEnabled((*this).source_position_table_) {
            return;
        }
        let offset = rt::ptr_diff((*this).instruction_start_, Decoder::start(this as *const Decoder)) as i32;
        SourcePositionTable::SetSourcePosition(
            (*this).source_position_table_,
            node,
            SourcePosition::new(offset, (*this).inlining_id_),
        );
    }
}

impl WasmIntoJSInliner {
    pub unsafe fn TryInlining(
        zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
        body: *const FunctionBody,
        bytes: Vector_const_u8,
        source_position_table: *mut SourcePositionTable,
        inlining_id: i32,
    ) -> bool {
        rt::large!(inliner, WasmIntoJSInlinerImpl);
        WasmIntoJSInlinerImpl::ctor(inliner, zone, module, mcgraph, body, bytes, source_position_table, inlining_id);
        let _inliner = rt::guard(inliner);
        WasmIntoJSInlinerImpl::TryInlining(inliner)
    }
}

// The WasmIntoJsInliner provides support for inlining very small wasm functions
// which only contain very specific supported instructions into JS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmIntoJSInliner {
    pub _empty: u8,
}
