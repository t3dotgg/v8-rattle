// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::empty::__empty;
use crate::src::base::bit_field::{BitField_ElementsKind_2_6_u8, BitField_bool_2_1};
use crate::src::base::container_utils::{
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_1a108,
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608,
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_MachineRepresentation_4, SmallVector_Node_ptr_4};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::tnode::{
    PhiMachineRepresentationOf_Boolean, PhiMachineRepresentationOf_Number, PhiMachineRepresentationOf_Object,
    PhiMachineRepresentationOf_String_, PhiMachineRepresentationOf_UintPtrT, PhiMachineRepresentationOf_Word32T,
    SloppyTNode_Int32T, SloppyTNode_Uint32T, SloppyTNode_Uint64T, SloppyTNode_Word32T, TNode_BoolT, TNode_Boolean,
    TNode_Context, TNode_FixedArrayBase, TNode_HeapObject, TNode_Hole, TNode_InstructionStream, TNode_Int32T,
    TNode_JSArray, TNode_JSArrayBufferView, TNode_JSFunction, TNode_JSPromise, TNode_JSTypedArray, TNode_Map,
    TNode_Null, TNode_Number, TNode_Object, TNode_RawPtrT, TNode_ScopeInfo, TNode_Smi, TNode_String_, TNode_Uint32T,
    TNode_Uint64T, TNode_Uint8T, TNode_UintPtrT, TNode_Undefined, TNode_Word32T, WordT,
};
use crate::src::common::globals::{AllocationType, BranchHint, argv_mode, branch_hint, kSystemPointerSize, stub_call_mode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState, branch_semantics};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, StoreRepresentation, TruncateKind, shift_kind};
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, GrowFastElementsMode, SimplifiedOperatorBuilder, grow_fast_elements_mode,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::{kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_64ad2, __Cr_function_fn_67017, __Cr_function_fn_93622, __Cr_function_fn_b6da7,
    __Cr_function_fn_b8c24, __Cr_function_fn_cec7b, __Cr_function_fn_e6af2, swap_TNode_Boolean, swap_TNode_Number,
    swap_TNode_Object, swap_TNode_String_, swap_TNode_UintPtrT, swap_TNode_Word32T, swap_void,
};
use crate::src::copies::lib::__memory::allocator::__Cr_allocator_Node_ptr_7b282;
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_function_fn_aa79f, __Cr_optional_function_fn_e5b47, optional_FrameState,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_ElementsKind_60fc;
use crate::src::copies::lib::array::{
    array_MachineRepresentation_0, array_MachineRepresentation_1, array_MachineRepresentation_2,
    array_MachineRepresentation_3, array_Node_ptr_0, array_Node_ptr_1, array_Node_ptr_2, array_Node_ptr_3,
};
use crate::src::copies::lib::set::set_ElementsKind;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToByteSize, ElementsKindToShiftSize, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    IsDoubleElementsKind, IsRabGsabTypedArrayElementsKind,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{InstanceType, JS_DATA_VIEW_TYPE, JS_TYPED_ARRAY_TYPE};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::SetOncePointer_const_Operator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneVector_Node_ptr_ptr, ZoneVector_Reducer_ptr, internal_ZoneVector_Node_ptr_45226,
};
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_BlockInlineReduction {
    pub gasm_: *mut GraphAssembler,
}

impl rt::Destroy for GraphAssembler_BlockInlineReduction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssembler_BlockInlineReduction) {
        GraphAssembler_BlockInlineReduction::dtor(this)
    }
}

impl GraphAssembler_BlockInlineReduction {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { gasm_: gasm };
        (*this.gasm_).inline_reductions_blocked_ = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).gasm_).inline_reductions_blocked_ = false; }
}

impl GraphAssembler {
    pub unsafe fn ctor(
        this: *mut Self,
        mcgraph: *mut MachineGraph,
        zone: *mut Zone,
        default_branch_semantics: BranchSemantics,
        node_changed_callback: *mut __Cr_optional_function_fn_e5b47,
        mark_loop_exits: bool,
    ) {
        (*this).vptr = &raw const GraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).temp_zone_ = zone;
        (*this).mcgraph_ = mcgraph;
        (*this).default_branch_semantics_ = default_branch_semantics;
        (*this).effect_ = std::ptr::null_mut::<Node>();
        (*this).control_ = std::ptr::null_mut::<Node>();
        __Cr_optional_function_fn_e5b47::ctor(&raw mut (*this).node_changed_callback_, node_changed_callback);
        (*this).inline_reducers_ = ZoneVector_Reducer_ptr::new(zone);
        (*this).inline_reductions_blocked_ = false;
        (*this).loop_nesting_level_ = 0;
        (*this).loop_headers_ = ZoneVector_Node_ptr_ptr::new(zone);
        (*this).mark_loop_exits_ = mark_loop_exits;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const GraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_function_fn_e5b47::dtor(&raw mut (*this).node_changed_callback_);
    }

    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::IntPtrConstant(Self::mcgraph(this), value))
    }

    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(MachineGraph::UintPtrConstant(Self::mcgraph(this), value))
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::Int32Constant(Self::mcgraph(this), value))
    }

    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> TNode_Uint32T {
        TNode_Uint32T::UncheckedCast(MachineGraph::Uint32Constant(Self::mcgraph(this), value))
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::Int64Constant(Self::mcgraph(this), value))
    }

    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::Uint64Constant(Self::mcgraph(this), value))
    }

    pub unsafe fn UniqueIntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode(
                Self::graph(this),
                if MachineOperatorBuilder::Is64(Self::machine(this)) {
                    CommonOperatorBuilder::Int64Constant(Self::common(this), value)
                } else {
                    CommonOperatorBuilder::Int32Constant(Self::common(this), value as i32)
                },
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn SmiConstant(this: *mut Self, value: i32) -> TNode_Smi {
        TNode_Smi::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::SmiConstant(Self::jsgraph(this), value),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::Float64Constant(Self::mcgraph(this), value))
    }
}

impl JSGraphAssembler {
    pub unsafe fn HeapConstant(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        TNode_HeapObject::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), object),
        ))
    }

    pub unsafe fn Constant(this: *mut Self, ref_: ObjectRef) -> TNode_Object {
        TNode_Object::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), ref_, Self::broker(this)),
        ))
    }

    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> TNode_Number {
        TNode_Number::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ConstantNoHole(Self::jsgraph(this), value),
        ))
    }
}

impl GraphAssembler {
    pub unsafe fn ExternalConstant(this: *mut Self, ref_: ExternalReference) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::ExternalConstant_ExternalReference(Self::mcgraph(this), ref_))
    }

    pub unsafe fn IsolateField(this: *mut Self, id: IsolateFieldId) -> *mut Node {
        Self::ExternalConstant(this, ExternalReference::Create_IsolateFieldId(id))
    }

    pub unsafe fn Parameter(this: *mut Self, index: i32) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Parameter(Self::common(this), index, std::ptr::null::<i8>()),
                TFGraph::start(Self::graph(this)),
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn CEntryStubConstant(this: *mut Self, result_size: i32) -> *mut Node {
        GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::CEntryStubConstant(Self::jsgraph(this), result_size, argv_mode::kStack, false),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn LoadFramePointer(this: *mut Self) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode(Self::graph(this), MachineOperatorBuilder::LoadFramePointer(Self::machine(this))),
        )
    }

    pub unsafe fn LoadRootRegister(this: *mut Self) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode(Self::graph(this), MachineOperatorBuilder::LoadRootRegister(Self::machine(this))),
        )
    }

    pub unsafe fn LoadStackPointer(this: *mut Self) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Effect(
                Self::graph(this),
                MachineOperatorBuilder::LoadStackPointer(Self::machine(this)),
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn SetStackPointer(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect(
                Self::graph(this),
                MachineOperatorBuilder::SetStackPointer(Self::machine(this)),
                node,
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn LoadHeapNumberValue(this: *mut Self, heap_number: *mut Node) -> *mut Node {
        Self::Load_Node_ptr(
            this,
            MachineType::Float64(),
            heap_number,
            Self::IntPtrConstant(this, (offset_of!(HeapNumber, value_) - kHeapObjectTag as usize) as isize),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn AllocateInOldGenerationStubConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::AllocateInOldGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn AllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::AllocateInYoungGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn BigIntMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::BigIntMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn BooleanMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::BooleanMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ContextCellMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ContextCellMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn EmptyStringConstant(this: *mut Self) -> TNode_String_ {
        TNode_String_::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::EmptyStringConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ExternalObjectMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ExternalObjectMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FalseConstant(this: *mut Self) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FixedArrayMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FixedArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FixedDoubleArrayMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FixedDoubleArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn HeapNumberMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::HeapNumberMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn MinusOneConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::MinusOneConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn NaNConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn NoContextConstant(this: *mut Self) -> TNode_Object {
        TNode_Object::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::NoContextConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn NullConstant(this: *mut Self) -> TNode_Null {
        TNode_Null::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn OneConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::OneConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn PlainPrimitiveToNumberBuiltinConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::PlainPrimitiveToNumberBuiltinConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn TheHoleConstant(this: *mut Self) -> TNode_Hole {
        TNode_Hole::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ToNumberBuiltinConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ToNumberBuiltinConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn TrueConstant(this: *mut Self) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn UndefinedConstant(this: *mut Self) -> TNode_Undefined {
        TNode_Undefined::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WasmAllocateInOldGenerationStubConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::WasmAllocateInOldGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WasmAllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode_InstructionStream {
        TNode_InstructionStream::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::WasmAllocateInYoungGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WeakFixedArrayMapConstant(this: *mut Self) -> TNode_Map {
        TNode_Map::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::WeakFixedArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ZeroConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn IsAllocateInOldGenerationStub(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode_Object::new_InstructionStream(Self::AllocateInOldGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsAllocateInYoungGenerationStub(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode_Object::new_InstructionStream(Self::AllocateInYoungGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsBigIntMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::BigIntMapConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsBooleanMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::BooleanMapConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsContextCellMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::ContextCellMapConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsEmptyString(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_String_(Self::EmptyStringConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsExternalObjectMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::ExternalObjectMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsFalse(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Boolean(Self::FalseConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsFixedArrayMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::FixedArrayMapConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsFixedDoubleArrayMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::FixedDoubleArrayMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsHeapNumberMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::HeapNumberMapConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsMinusOne(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Number(Self::MinusOneConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsNaN(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Number(Self::NaNConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsNoContext(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(Self::ReferenceEqual(this, value, Self::NoContextConstant(this)).to_Node_ptr())
    }

    pub unsafe fn IsNull(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Null(Self::NullConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsOne(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Number(Self::OneConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsPlainPrimitiveToNumberBuiltin(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode_Object::new_InstructionStream(Self::PlainPrimitiveToNumberBuiltinConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsTheHole(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Hole(Self::TheHoleConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsToNumberBuiltin(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_InstructionStream(Self::ToNumberBuiltinConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsTrue(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Boolean(Self::TrueConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsUndefined(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Undefined(Self::UndefinedConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsWasmAllocateInOldGenerationStub(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode_Object::new_InstructionStream(Self::WasmAllocateInOldGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsWasmAllocateInYoungGenerationStub(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode_Object::new_InstructionStream(Self::WasmAllocateInYoungGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsWeakFixedArrayMap(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Map(Self::WeakFixedArrayMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsZero(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode_Object::new_Number(Self::ZeroConstant(this))).to_Node_ptr(),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn BitcastFloat32ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastFloat32ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastInt32ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastInt32ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastInt64ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastInt64ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToUint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt32ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::ChangeUint32ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64Abs(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64ExtractHighWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64ExtractLowWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64SilenceNaN(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64SilenceNaN(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn RoundFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::RoundFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn RoundInt32ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::RoundInt32ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToUint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToUint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Word32ReverseBytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32ReverseBytes(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Word64ReverseBytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64ReverseBytes(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64Add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Div(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64InsertHighWord32(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64InsertHighWord32(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64InsertLowWord32(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64InsertLowWord32(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64LessThan(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64LessThanOrEqual(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThanOrEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Max(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Max(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Min(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Min(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Mod(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Float64Sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int32Add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int32LessThan(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int32LessThanOrEqual(
        this: *mut Self,
        left: SloppyTNode_Int32T,
        right: SloppyTNode_Int32T,
    ) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_be81(
                Self::graph(this),
                MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int32Mul(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Mul(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int32Sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int64Add(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int64Add(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Int64Sub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int64Sub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn IntAdd(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::IntAdd(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn IntLessThan(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::IntLessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn IntMul(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::IntMul(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn IntSub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::IntSub(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint32LessThan(
        this: *mut Self,
        left: SloppyTNode_Uint32T,
        right: SloppyTNode_Uint32T,
    ) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_0b28(
                Self::graph(this),
                MachineOperatorBuilder::Uint32LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint32LessThanOrEqual(
        this: *mut Self,
        left: SloppyTNode_Uint32T,
        right: SloppyTNode_Uint32T,
    ) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_0b28(
                Self::graph(this),
                MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint64LessThan(
        this: *mut Self,
        left: SloppyTNode_Uint64T,
        right: SloppyTNode_Uint64T,
    ) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_02aa(
                Self::graph(this),
                MachineOperatorBuilder::Uint64LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint64LessThanOrEqual(
        this: *mut Self,
        left: SloppyTNode_Uint64T,
        right: SloppyTNode_Uint64T,
    ) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_02aa(
                Self::graph(this),
                MachineOperatorBuilder::Uint64LessThanOrEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn UintLessThan(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::UintLessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32And(this: *mut Self, left: SloppyTNode_Word32T, right: SloppyTNode_Word32T) -> TNode_Word32T {
        Self::AddNode_Word32T(
            this,
            TFGraph::NewNode_be11(
                Self::graph(this),
                MachineOperatorBuilder::Word32And(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Equal(this: *mut Self, left: SloppyTNode_Word32T, right: SloppyTNode_Word32T) -> TNode_BoolT {
        Self::AddNode_BoolT(
            this,
            TFGraph::NewNode_be11(
                Self::graph(this),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Or(this: *mut Self, left: SloppyTNode_Word32T, right: SloppyTNode_Word32T) -> TNode_Word32T {
        Self::AddNode_Word32T(
            this,
            TFGraph::NewNode_be11(
                Self::graph(this),
                MachineOperatorBuilder::Word32Or(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Sar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32Sar(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32SarShiftOutZeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Shl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32Shl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Shr(this: *mut Self, left: SloppyTNode_Word32T, right: SloppyTNode_Word32T) -> TNode_Word32T {
        Self::AddNode_Word32T(
            this,
            TFGraph::NewNode_be11(
                Self::graph(this),
                MachineOperatorBuilder::Word32Shr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Xor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32Xor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64And(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64And(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Equal(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Or(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Or(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Sar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Sar(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64SarShiftOutZeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Shl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Shl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Shr(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Shr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word64Xor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word64Xor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordAnd(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordAnd(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordEqual(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordOr(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordOr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordSar(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordSar(Self::machine(this), shift_kind::kNormal),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordSarShiftOutZeros(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordSarShiftOutZeros(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordShl(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordShl(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordShr(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordShr(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn WordXor(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::WordXor(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn UintPtrLessThan(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_BoolT {
        if kSystemPointerSize == 8 {
            Self::Uint64LessThan(
                this,
                SloppyTNode_Uint64T::new_Uint64T(TNode_Uint64T::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode_Uint64T::new_Uint64T(TNode_Uint64T::UncheckedCast(right.to_Node_ptr())),
            )
        } else {
            Self::Uint32LessThan(
                this,
                SloppyTNode_Uint32T::new_Uint32T(TNode_Uint32T::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode_Uint32T::new_Uint32T(TNode_Uint32T::UncheckedCast(right.to_Node_ptr())),
            )
        }
    }

    pub unsafe fn UintPtrLessThanOrEqual(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_BoolT {
        if kSystemPointerSize == 8 {
            Self::Uint64LessThanOrEqual(
                this,
                SloppyTNode_Uint64T::new_Uint64T(TNode_Uint64T::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode_Uint64T::new_Uint64T(TNode_Uint64T::UncheckedCast(right.to_Node_ptr())),
            )
        } else {
            Self::Uint32LessThanOrEqual(
                this,
                SloppyTNode_Uint32T::new_Uint32T(TNode_Uint32T::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode_Uint32T::new_Uint32T(TNode_Uint32T::UncheckedCast(right.to_Node_ptr())),
            )
        }
    }

    pub unsafe fn UintPtrAdd(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_UintPtrT {
        if kSystemPointerSize == 8 {
            TNode_UintPtrT::UncheckedCast(Self::Int64Add(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode_UintPtrT::UncheckedCast(Self::Int32Add(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn UintPtrSub(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_UintPtrT {
        if kSystemPointerSize == 8 {
            TNode_UintPtrT::UncheckedCast(Self::Int64Sub(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode_UintPtrT::UncheckedCast(Self::Int32Sub(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn UintPtrDiv(this: *mut Self, left: TNode_UintPtrT, right: TNode_UintPtrT) -> TNode_UintPtrT {
        if kSystemPointerSize == 8 {
            TNode_UintPtrT::UncheckedCast(Self::Uint64Div(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode_UintPtrT::UncheckedCast(Self::Uint32Div(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn ChangeUint32ToUintPtr(this: *mut Self, value: SloppyTNode_Uint32T) -> TNode_UintPtrT {
        if kSystemPointerSize == 8 {
            TNode_UintPtrT::UncheckedCast(Self::ChangeUint32ToUint64(this, value.base.to_Node_ptr()))
        } else {
            TNode_UintPtrT::UncheckedCast(value.base.to_Node_ptr())
        }
    }

    pub unsafe fn Int32AddWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int32AddWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int32Div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int32Div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int32Mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int32Mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int32MulWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int32MulWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int32SubWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int32SubWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int64AddWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int64AddWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int64Div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int64Div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int64Mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int64Mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int64MulWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int64MulWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Int64SubWithOverflow(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Int64SubWithOverflow(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Uint32Div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Uint32Div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Uint32Mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Uint32Mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Uint64Div(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Uint64Div(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Uint64Mod(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                MachineOperatorBuilder::Uint64Mod(Self::machine(this)),
                left,
                right,
                Self::control(this),
            ),
        )
    }

    pub unsafe fn IntPtrEqual(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::WordEqual(this, left, right)
    }

    pub unsafe fn TaggedEqual(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::Word32Equal(this, SloppyTNode_Word32T::new(left), SloppyTNode_Word32T::new(right)).to_Node_ptr()
    }

    pub unsafe fn SmiSub(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::ChangeUint32ToUint64(this, Self::Int32Sub(this, left, right))
    }

    pub unsafe fn SmiLessThan(this: *mut Self, left: *mut Node, right: *mut Node) -> *mut Node {
        Self::Int32LessThan(this, left, right)
    }

    pub unsafe fn Float64RoundDown(this: *mut Self, value: *mut Node) -> *mut Node {
        rt::check!(
            MachineOperatorBuilder::Float64RoundDown(Self::machine(this)).IsSupported(),
            V8_Fatal,
            c"machine()->Float64RoundDown().IsSupported()"
        );
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64RoundDown(Self::machine(this)).op(),
                value,
            ),
        )
    }

    pub unsafe fn Float64RoundTruncate(this: *mut Self, value: *mut Node) -> *mut Node {
        rt::check!(
            MachineOperatorBuilder::Float64RoundTruncate(Self::machine(this)).IsSupported(),
            V8_Fatal,
            c"machine()->Float64RoundTruncate().IsSupported()"
        );
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64RoundTruncate(Self::machine(this)).op(),
                value,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToInt64(this: *mut Self, value: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::TruncateFloat64ToInt64(Self::machine(this), kind),
                value,
            ),
        )
    }

    pub unsafe fn Projection(this: *mut Self, index: i32, value: *mut Node, ctrl: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Projection(Self::common(this), index as usize),
                value,
                if !ctrl.is_null() { ctrl } else { Self::control(this).base.to_Node_ptr() },
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn Allocate(this: *mut Self, allocation: AllocationType, size: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::AllocateRaw(Self::simplified(this), Type::Any(), allocation),
                size,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn LoadMap(this: *mut Self, object: TNode_HeapObject) -> TNode_Map {
        TNode_Map::UncheckedCast(Self::LoadField(
            this,
            &AccessBuilder::ForMap(kMapWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            object.to_Node_ptr(),
        ))
    }

    pub unsafe fn LoadField(this: *mut Self, access: *const FieldAccess, object: *mut Node) -> *mut Node {
        let value = GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), access),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
        value
    }

    pub unsafe fn LoadElementsKind(this: *mut Self, map: TNode_Map) -> TNode_Uint32T {
        let bit_field2 = Self::EnterMachineGraph_Uint8T_Uint8T(
            this,
            Self::LoadField_Uint8T(this, &AccessBuilder::ForMapBitField2(), TNode_HeapObject::new_Map(map)),
            UseInfo::TruncatingWord32(),
        );
        TNode_Uint32T::UncheckedCast(
            GraphAssembler::Word32Shr(
                this as *mut GraphAssembler,
                SloppyTNode_Word32T::new_Word32T(TNode_Word32T::UncheckedCast(bit_field2.to_Node_ptr())),
                SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                    this as *mut GraphAssembler,
                    BitField_ElementsKind_2_6_u8::kShift as u32,
                )),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn LoadElement(
        this: *mut Self,
        access: *const ElementAccess,
        object: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        let value = GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), access),
                object,
                index,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
        value
    }

    pub unsafe fn StoreField(
        this: *mut Self,
        access: *const FieldAccess,
        object: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StoreField(Self::simplified(this), access, true),
                object,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn ClearPendingMessage(this: *mut Self) -> *mut Node {
        let pending_message =
            GraphAssembler::IsolateField(this as *mut GraphAssembler, isolate_field_id::kPendingMessage);
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_baf7(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StoreMessage(Self::simplified(this)),
                pending_message,
                JSGraph::TheHoleConstant(Self::jsgraph(this)),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn LoadMap(this: *mut Self, object: *mut Node) -> TNode_Map {
        let map_word = Self::Load(
            this,
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map_) as i32 - kHeapObjectTag,
        );
        TNode_Map::UncheckedCast(map_word)
    }
}

impl JSGraphAssembler {
    pub unsafe fn StoreElement(
        this: *mut Self,
        access: *const ElementAccess,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_8bc6(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StoreElement(Self::simplified(this), access),
                object,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn TransitionAndStoreElement(
        this: *mut Self,
        double_map: MapRef,
        fast_map: MapRef,
        object: TNode_HeapObject,
        index: TNode_Number,
        value: TNode_Object,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_HeapObject_bdc8(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::TransitionAndStoreElement(Self::simplified(this), double_map, fast_map),
                object,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn StringLength(this: *mut Self, string: TNode_String_) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_String_(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
                string,
            ),
        )
    }

    pub unsafe fn ReferenceEqual(this: *mut Self, lhs: TNode_Object, rhs: TNode_Object) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberEqual(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberMin(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberMax(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberAdd(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberSubtract(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberLessThan(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberLessThanOrEqual(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberShiftRightLogical(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberShiftRightLogical(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberBitwiseAnd(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberBitwiseOr(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberBitwiseOr(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn StringSubstring(
        this: *mut Self,
        string: TNode_String_,
        from: TNode_Number,
        to: TNode_Number,
    ) -> TNode_String_ {
        GraphAssembler::AddNode_String_(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_String__1673(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringSubstring(Self::simplified(this)),
                string,
                from,
                to,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn ObjectIsCallable(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsCallable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ObjectIsSmi(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ObjectIsUndetectable(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsUndetectable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn BooleanNot(this: *mut Self, cond: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                cond,
            ),
        )
    }

    pub unsafe fn CheckSmi(this: *mut Self, value: *mut Node, feedback: *const FeedbackSource) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckNumberFitsInt32(
        this: *mut Self,
        value: *mut Node,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckNumberFitsInt32(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckNumber(this: *mut Self, value: *mut Node, feedback: *const FeedbackSource) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), feedback),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn CheckIf(
        this: *mut Self,
        cond: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::CheckIf(Self::simplified(this), reason, feedback),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn Assert(
        this: *mut Self,
        cond: *mut Node,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::Assert(
                    GraphAssembler::common(this as *const GraphAssembler),
                    branch_semantics::kJS,
                    condition_string,
                    file,
                    line,
                ),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn Assert_TNode_Word32T(
        this: *mut Self,
        cond: TNode_Word32T,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Word32T_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::Assert(
                    GraphAssembler::common(this as *const GraphAssembler),
                    branch_semantics::kMachine,
                    condition_string,
                    file,
                    line,
                ),
                cond,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn DetachContextCell(
        this: *mut Self,
        context: TNode_Object,
        new_value: TNode_Object,
        index: i32,
        frame_state: FrameState,
    ) {
        GraphAssembler::AddNode_Object(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_2bb8(
                GraphAssembler::graph(this as *const GraphAssembler),
                JSOperatorBuilder::DetachContextCell(Self::javascript(this), index),
                context,
                new_value,
                Self::NoContextConstant(this),
                frame_state.base.base.to_Node_ptr(),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn NumberIsFloat64Hole(this: *mut Self, value: TNode_Number) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberIsFloat64Hole(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ToBoolean(this: *mut Self, value: TNode_Object) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ConvertTaggedHoleToUndefined(this: *mut Self, value: TNode_Object) -> TNode_Object {
        GraphAssembler::AddNode_Object(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn MaybeGrowFastElements(
        this: *mut Self,
        kind: ElementsKind,
        feedback: *const FeedbackSource,
        array: TNode_JSArray,
        elements: TNode_FixedArrayBase,
        index_needed: TNode_Number,
        old_length: TNode_Number,
    ) -> TNode_FixedArrayBase {
        let mode: GrowFastElementsMode = if IsDoubleElementsKind(kind) {
            grow_fast_elements_mode::kDoubleElements
        } else {
            grow_fast_elements_mode::kSmiOrObjectElements
        };
        GraphAssembler::AddNode_FixedArrayBase(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_JSArray_b88b(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::MaybeGrowFastElements(Self::simplified(this), mode, feedback),
                array,
                elements,
                index_needed,
                old_length,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn DoubleArrayMax(this: *mut Self, array: TNode_JSArray) -> TNode_Object {
        GraphAssembler::AddNode_Object(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_JSArray_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::DoubleArrayMax(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn DoubleArrayMin(this: *mut Self, array: TNode_JSArray) -> TNode_Object {
        GraphAssembler::AddNode_Object(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_JSArray_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::DoubleArrayMin(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StringCharCodeAt(this: *mut Self, string: TNode_String_, position: TNode_Number) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_String__e3cf(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringCharCodeAt(Self::simplified(this)),
                string,
                position,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StringFromSingleCharCode(this: *mut Self, code: TNode_Number) -> TNode_String_ {
        GraphAssembler::AddNode_String_(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringFromSingleCharCode(Self::simplified(this)),
                code,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder {
    pub assembler_: *mut JSGraphAssembler,
    pub instance_type_: InstanceType,
    pub candidates_: set_ElementsKind,
}

impl rt::Destroy for ArrayBufferViewAccessBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBufferViewAccessBuilder) { ArrayBufferViewAccessBuilder::dtor(this) }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_ElementsKind::dtor(&raw mut (*this).candidates_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        assembler: *mut JSGraphAssembler,
        instance_type: InstanceType,
        candidates: *mut set_ElementsKind,
    ) {
        (*this).assembler_ = assembler;
        (*this).instance_type_ = instance_type;
        set_ElementsKind::ctor_set_ElementsKind_ref(&raw mut (*this).candidates_, candidates);
    }

    #[inline]
    pub unsafe fn maybe_rab_gsab(this: *const Self) -> bool {
        if set_ElementsKind::empty(&raw const (*this).candidates_) {
            return true;
        }
        !base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_1a108(
            &raw const (*this).candidates_,
            &ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda {
    pub _empty: u8,
}

impl ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda {
    #[inline]
    pub unsafe fn call_ElementsKind(this: *const Self, e: ElementsKind) -> bool { !IsRabGsabTypedArrayElementsKind(e) }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn TryComputeStaticElementShift(this: *mut Self) -> optional_i32 {
        if (*this).instance_type_ == JS_DATA_VIEW_TYPE {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(0);
        }
        if set_ElementsKind::empty(&raw const (*this).candidates_) {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        let shift = ElementsKindToShiftSize(*__tree_const_iterator_ElementsKind_60fc::op_deref(
            &set_ElementsKind::begin(&raw mut (*this).candidates_),
        ));
        if !base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608(
            &raw const (*this).candidates_,
            &ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda { shift },
        ) {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(shift)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda {
    pub shift: i32,
}

impl ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda {
    #[inline]
    pub unsafe fn call_ElementsKind(this: *const Self, e: ElementsKind) -> bool {
        ElementsKindToShiftSize(e) == (*this).shift
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn TryComputeStaticElementSize(this: *mut Self) -> optional_i32 {
        if (*this).instance_type_ == JS_DATA_VIEW_TYPE {
            return optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(1);
        }
        if set_ElementsKind::empty(&raw const (*this).candidates_) {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        let size = ElementsKindToByteSize(*__tree_const_iterator_ElementsKind_60fc::op_deref(
            &set_ElementsKind::begin(&raw mut (*this).candidates_),
        ));
        if !base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d(
            &raw const (*this).candidates_,
            &ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda { size },
        ) {
            return optional_i32::__Cr_new_nullopt_t_c84d6(nullopt);
        }
        optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda {
    pub size: i32,
}

impl ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda {
    #[inline]
    pub unsafe fn call_ElementsKind(this: *const Self, e: ElementsKind) -> bool {
        ElementsKindToByteSize(e) == (*this).size
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn BuildLength(
        this: *mut Self,
        mut view: TNode_JSArrayBufferView,
        mut context: TNode_Context,
    ) -> TNode_UintPtrT {
        let a: *mut JSGraphAssembler = (*this).assembler_;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut GsabFixedOrNormal =
            ArrayBufferViewAccessBuilder_BuildLength_Lambda_629 { this_: this, view: &raw mut view, a };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilder_BuildLength_Lambda_629::call(&raw const GsabFixedOrNormal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::EnterMachineGraph_Word32T_Word32T(
            a,
            JSGraphAssembler::LoadField_Word32T(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode_HeapObject::new_JSArrayBufferView(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsBackedByRab,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::LoadField_HeapObject(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode_HeapObject::new_JSArrayBufferView(view),
        );
        // Compute the element size.
        let mut element_size = TNode_Uint32T::new();
        let mut size_opt = Self::TryComputeStaticElementSize(this);
        if size_opt.__Cr_to_bool_const_7d003() {
            element_size = GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                *optional_i32::__Cr_op_deref_ddeea(&raw mut size_opt) as u32,
            );
        } else {
            let typed_array_map = JSGraphAssembler::LoadField_Map(
                a,
                &AccessBuilder::ForMap(kNoWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
                TNode_HeapObject::new_JSArrayBufferView(view),
            );
            let elements_kind = JSGraphAssembler::LoadElementsKind(a, typed_array_map);
            element_size = JSGraphAssembler::LookupByteSizeForElementsKind(a, elements_kind);
        }
        // 2) Fixed length backed by RAB (can go oob once constructed)
        let mut RabFixed = ArrayBufferViewAccessBuilder_BuildLength_Lambda_678 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            element_size: &raw mut element_size,
        };
        // 3) Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut RabTracking = ArrayBufferViewAccessBuilder_BuildLength_Lambda_700 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            element_size: &raw mut element_size,
        };
        // 4) Length-tracking backed by GSAB (BackingStore stores the length)
        let mut GsabTracking = ArrayBufferViewAccessBuilder_BuildLength_Lambda_724 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            element_size: &raw mut element_size,
        };
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), a, length_tracking_bit);
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_f0f51(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildLength_Lambda_752 {
                            a,
                            backed_by_rab_bit: &raw mut backed_by_rab_bit,
                            RabTracking: &raw mut RabTracking,
                            GsabTracking: &raw mut GsabTracking,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_311f6(
                        t_3.p(),
                        ArrayBufferViewAccessBuilder_BuildLength_Lambda_758 {
                            a,
                            backed_by_rab_bit: &raw mut backed_by_rab_bit,
                            RabFixed: &raw mut RabFixed,
                            GsabFixedOrNormal: &raw mut GsabFixedOrNormal,
                        },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_629 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_629 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let mut size_opt = ArrayBufferViewAccessBuilder::TryComputeStaticElementSize((*this).this_);
        if size_opt.__Cr_to_bool_const_7d003() {
            GraphAssembler::UintPtrDiv(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::UintPtrConstant(
                    (*this).a as *mut GraphAssembler,
                    *optional_i32::__Cr_op_deref_ddeea(&raw mut size_opt) as usize,
                ),
            )
        } else {
            let typed_array_map = JSGraphAssembler::LoadField_Map(
                (*this).a,
                &AccessBuilder::ForMap(kNoWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
                TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            );
            let elements_kind = JSGraphAssembler::LoadElementsKind((*this).a, typed_array_map);
            let element_size = JSGraphAssembler::LookupByteSizeForElementsKind((*this).a, elements_kind);
            GraphAssembler::UintPtrDiv(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::ChangeUint32ToUintPtr(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode_Uint32T::new_Uint32T(element_size),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_678 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub buffer: *mut TNode_HeapObject,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode_Uint32T,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_678 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let byte_length: TNode_UintPtrT = {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                TNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::UintPtrAdd((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_8869d(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
                            unchecked_byte_length: &raw mut unchecked_byte_length,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_f1149(
                        t_3.p(),
                        ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694 { a: (*this).a },
                    );
                    t_3.live()
                },
            ))
        };
        GraphAssembler::UintPtrDiv(
            (*this).a as *mut GraphAssembler,
            byte_length,
            GraphAssembler::ChangeUint32ToUintPtr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode_Uint32T::new_Uint32T(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
    pub unchecked_byte_length: *mut TNode_UintPtrT,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_700 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub buffer: *mut TNode_HeapObject,
    pub view: *mut TNode_JSArrayBufferView,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode_Uint32T,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_700 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let mut byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_f982b(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                    element_size: (*this).element_size,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_244ec(
                                t_3.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718 { a: (*this).a },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode_UintPtrT,
    pub byte_offset: *mut TNode_UintPtrT,
    pub element_size: *mut TNode_Uint32T,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::UintPtrDiv(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::ChangeUint32ToUintPtr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode_Uint32T::new_Uint32T(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_724 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode_HeapObject,
    pub context: *mut TNode_Context,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub element_size: *mut TNode_Uint32T,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_724 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let temp = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_Object(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::Get()).kJSArrayBufferViewByteLengthType,
                JSGraphAssembler::JSCallRuntime1(
                    (*this).a,
                    Runtime::kGrowableSharedArrayBufferByteLength,
                    TNode_Object::new_HeapObject(*(*this).buffer),
                    *(*this).context,
                    optional_FrameState::new(nullopt),
                    Flags_Property_u8::new_Property(Operator::kNoWrite),
                ),
            )
            .to_Node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::EnterMachineGraph_UintPtrT_Number((*this).a, temp, UseInfo::Word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_1f5e1(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                    element_size: (*this).element_size,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_3a19f(
                                t_3.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746 { a: (*this).a },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode_UintPtrT,
    pub byte_offset: *mut TNode_UintPtrT,
    pub element_size: *mut TNode_Uint32T,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::UintPtrDiv(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::ChangeUint32ToUintPtr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode_Uint32T::new_Uint32T(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_752 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode_Word32T,
    pub RabTracking: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    pub GsabTracking: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_752 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
        rt::large_temp!(t_2, __Cr_function_fn_b8c24);
        rt::large_temp!(t_3, __Cr_function_fn_b8c24);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_1278c(t_2.p(), *(*this).RabTracking);
                t_2.live()
            }),
            {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_d4622(t_3.p(), *(*this).GsabTracking);
                t_3.live()
            },
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_758 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode_Word32T,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    pub GsabFixedOrNormal: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_758 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
        rt::large_temp!(t_2, __Cr_function_fn_b8c24);
        rt::large_temp!(t_3, __Cr_function_fn_b8c24);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_a258e(t_2.p(), *(*this).RabFixed);
                t_2.live()
            }),
            {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_81c6d(t_3.p(), *(*this).GsabFixedOrNormal);
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn BuildByteLength(
        this: *mut Self,
        mut view: TNode_JSArrayBufferView,
        mut context: TNode_Context,
    ) -> TNode_UintPtrT {
        let a: *mut JSGraphAssembler = (*this).assembler_;
        // Case 1: Normal (backed by AB/SAB) or non-length tracking backed by GSAB
        // (can't go oob once constructed)
        let mut GsabFixedOrNormal =
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773 { this_: this, view: &raw mut view };
        // If we statically know we cannot have rab/gsab backed, we can simply
        // use load from the view.
        if !Self::maybe_rab_gsab(this) {
            return ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773::call(&raw const GsabFixedOrNormal);
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::EnterMachineGraph_Word32T_Word32T(
            a,
            JSGraphAssembler::LoadField_Word32T(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode_HeapObject::new_JSArrayBufferView(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsBackedByRab,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::LoadField_HeapObject(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode_HeapObject::new_JSArrayBufferView(view),
        );
        // Case 2: Fixed length backed by RAB (can go oob once constructed)
        let mut RabFixed = ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
        };
        let mut RoundDownToElementSize =
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819 { this_: this, a, view: &raw mut view };
        // Case 3: Length-tracking backed by RAB (JSArrayBuffer stores the length)
        let mut RabTracking = ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837 {
            this_: this,
            buffer: &raw mut buffer,
            view: &raw mut view,
            a,
            RoundDownToElementSize: &raw mut RoundDownToElementSize,
        };
        // Case 4: Length-tracking backed by GSAB (BackingStore stores the length)
        let mut GsabTracking = ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860 {
            a,
            buffer: &raw mut buffer,
            context: &raw mut context,
            this_: this,
            view: &raw mut view,
            RoundDownToElementSize: &raw mut RoundDownToElementSize,
        };
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), a, length_tracking_bit);
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_55538(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887 {
                            a,
                            backed_by_rab_bit: &raw mut backed_by_rab_bit,
                            RabTracking: &raw mut RabTracking,
                            GsabTracking: &raw mut GsabTracking,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_049d0(
                        t_3.p(),
                        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893 {
                            a,
                            backed_by_rab_bit: &raw mut backed_by_rab_bit,
                            RabFixed: &raw mut RabFixed,
                            GsabFixedOrNormal: &raw mut GsabFixedOrNormal,
                        },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub buffer: *mut TNode_HeapObject,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                TNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::UintPtrAdd((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_c83e9(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814 {
                            unchecked_byte_length: &raw mut unchecked_byte_length,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_f23eb(
                        t_3.p(),
                        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815 { a: (*this).a },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814 {
    pub unchecked_byte_length: *mut TNode_UintPtrT,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub a: *mut JSGraphAssembler,
    pub view: *mut TNode_JSArrayBufferView,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819 {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_size: TNode_UintPtrT) -> TNode_UintPtrT {
        let mut shift_opt = ArrayBufferViewAccessBuilder::TryComputeStaticElementShift((*this).this_);
        if shift_opt.__Cr_to_bool_const_7d003() {
            let all_bits: usize = usize::MAX;
            if *optional_i32::__Cr_op_deref_ddeea(&raw mut shift_opt) == 0 {
                return byte_size;
            }
            return TNode_UintPtrT::UncheckedCast(GraphAssembler::WordAnd(
                (*this).a as *mut GraphAssembler,
                byte_size.to_Node_ptr(),
                GraphAssembler::UintPtrConstant(
                    (*this).a as *mut GraphAssembler,
                    all_bits.wrapping_shl(*optional_i32::__Cr_op_deref_ddeea(&raw mut shift_opt) as u32),
                )
                .to_Node_ptr(),
            ));
        }
        let typed_array_map = JSGraphAssembler::LoadField_Map(
            (*this).a,
            &AccessBuilder::ForMap(kNoWriteBarrier, SharedFlag::base_new_bool_ref_758fd(false)),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
        );
        let elements_kind = JSGraphAssembler::LoadElementsKind((*this).a, typed_array_map);
        let element_shift = JSGraphAssembler::LookupByteShiftForElementsKind((*this).a, elements_kind);
        TNode_UintPtrT::UncheckedCast(GraphAssembler::WordShl(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::WordShr(
                (*this).a as *mut GraphAssembler,
                byte_size.to_Node_ptr(),
                element_shift.to_Node_ptr(),
            ),
            element_shift.to_Node_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub buffer: *mut TNode_HeapObject,
    pub view: *mut TNode_JSArrayBufferView,
    pub a: *mut JSGraphAssembler,
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let mut byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_54228(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
                                    RoundDownToElementSize: (*this).RoundDownToElementSize,
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_6952e(
                                t_3.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854 { a: (*this).a },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode_UintPtrT,
    pub byte_offset: *mut TNode_UintPtrT,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819::call(
            (*this).RoundDownToElementSize,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode_HeapObject,
    pub context: *mut TNode_Context,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        let temp = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_Object(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::Get()).kJSArrayBufferViewByteLengthType,
                JSGraphAssembler::JSCallRuntime1(
                    (*this).a,
                    Runtime::kGrowableSharedArrayBufferByteLength,
                    TNode_Object::new_HeapObject(*(*this).buffer),
                    *(*this).context,
                    optional_FrameState::new(nullopt),
                    Flags_Property_u8::new_Property(Operator::kNoWrite),
                ),
            )
            .to_Node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::EnterMachineGraph_UintPtrT_Number((*this).a, temp, UseInfo::Word());
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_b8c24);
            rt::large_temp!(t_3, __Cr_function_fn_b8c24);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(
                JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::ExpectTrue(
                    JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
                        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_e5daf(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
                                    RoundDownToElementSize: (*this).RoundDownToElementSize,
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                },
                            );
                            t_2.live()
                        }),
                        {
                            __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_16620(
                                t_3.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881 { a: (*this).a },
                            );
                            t_3.live()
                        },
                    ),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode_UintPtrT,
    pub byte_offset: *mut TNode_UintPtrT,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819::call(
            (*this).RoundDownToElementSize,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode_Word32T,
    pub RabTracking: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    pub GsabTracking: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
        rt::large_temp!(t_2, __Cr_function_fn_b8c24);
        rt::large_temp!(t_3, __Cr_function_fn_b8c24);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_1ea46(t_2.p(), *(*this).RabTracking);
                t_2.live()
            }),
            {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_ae89f(t_3.p(), *(*this).GsabTracking);
                t_3.live()
            },
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode_Word32T,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    pub GsabFixedOrNormal: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_UintPtrT {
        rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_UintPtrT_Word32T);
        rt::large_temp!(t_2, __Cr_function_fn_b8c24);
        rt::large_temp!(t_3, __Cr_function_fn_b8c24);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Value(JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Else(
            JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::Then(t_1.live(), {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_120aa(t_2.p(), *(*this).RabFixed);
                t_2.live()
            }),
            {
                __Cr_function_fn_b8c24::__Cr_ctor_Lambda_void_Lambda_647_a37a1(t_3.p(), *(*this).GsabFixedOrNormal);
                t_3.live()
            },
        ))
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn BuildDetachedOrOutOfBoundsCheck(this: *mut Self, mut view: TNode_JSArrayBufferView) -> TNode_Word32T {
        let a: *mut JSGraphAssembler = (*this).assembler_;
        // Load the underlying buffer and its bitfield.
        let mut buffer = JSGraphAssembler::LoadField_HeapObject(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode_HeapObject::new_JSArrayBufferView(view),
        );
        // Mask the detached bit.
        let mut detached_bit = JSGraphAssembler::ArrayBufferDetachedBit(a, buffer);
        // If we statically know we cannot have rab/gsab backed, we are done here.
        if !Self::maybe_rab_gsab(this) {
            return detached_bit;
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::EnterMachineGraph_Word32T_Word32T(
            a,
            JSGraphAssembler::LoadField_Word32T(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode_HeapObject::new_JSArrayBufferView(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let mut length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsBackedByRab,
            )),
        );
        let mut RabLengthTracking = ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        let mut RabFixed = ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939 {
            this_: this,
            view: &raw mut view,
            buffer: &raw mut buffer,
            a,
            detached_bit: &raw mut detached_bit,
        };
        // Dispatch depending on rab/gsab and length tracking.
        {
            rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_Word32T_Word32T);
            rt::large_temp!(t_2, __Cr_function_fn_cec7b);
            rt::large_temp!(t_3, __Cr_function_fn_cec7b);
            JSGraphAssembler::MachineSelectIf_Word32T(t_1.p(), a, backed_by_rab_bit);
            JSGraphAssembler_IfBuilder1_Word32T_Word32T::Value(JSGraphAssembler_IfBuilder1_Word32T_Word32T::Else(
                JSGraphAssembler_IfBuilder1_Word32T_Word32T::Then(t_1.live(), {
                    __Cr_function_fn_cec7b::__Cr_ctor_Lambda_void_Lambda_647_6128d(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958 {
                            a,
                            length_tracking_bit: &raw mut length_tracking_bit,
                            RabLengthTracking: &raw mut RabLengthTracking,
                            RabFixed: &raw mut RabFixed,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_fn_cec7b::__Cr_ctor_Lambda_void_Lambda_647_6f9a9(
                        t_3.p(),
                        ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
                            detached_bit: &raw mut detached_bit,
                        },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub buffer: *mut TNode_HeapObject,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode_Word32T,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Word32T {
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        GraphAssembler::Word32Or(
            (*this).a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(*(*this).detached_bit),
            SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThan(
                (*this).a as *mut GraphAssembler,
                underlying_byte_length,
                byte_offset,
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode_JSArrayBufferView,
    pub buffer: *mut TNode_HeapObject,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode_Word32T,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Word32T {
        let unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode_HeapObject::new_JSArrayBufferView(*(*this).view),
            &UseInfo::Word(),
        );
        let underlying_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        GraphAssembler::Word32Or(
            (*this).a as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(*(*this).detached_bit),
            SloppyTNode_Word32T::new_BoolT(GraphAssembler::UintPtrLessThan(
                (*this).a as *mut GraphAssembler,
                underlying_byte_length,
                GraphAssembler::UintPtrAdd((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958 {
    pub a: *mut JSGraphAssembler,
    pub length_tracking_bit: *mut TNode_Word32T,
    pub RabLengthTracking: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Word32T {
        rt::large_temp!(t_1, JSGraphAssembler_IfBuilder1_Word32T_Word32T);
        rt::large_temp!(t_2, __Cr_function_fn_cec7b);
        rt::large_temp!(t_3, __Cr_function_fn_cec7b);
        JSGraphAssembler::MachineSelectIf_Word32T(t_1.p(), (*this).a, *(*this).length_tracking_bit);
        JSGraphAssembler_IfBuilder1_Word32T_Word32T::Value(JSGraphAssembler_IfBuilder1_Word32T_Word32T::Else(
            JSGraphAssembler_IfBuilder1_Word32T_Word32T::Then(t_1.live(), {
                __Cr_function_fn_cec7b::__Cr_ctor_Lambda_void_Lambda_647_f42bc(t_2.p(), *(*this).RabLengthTracking);
                t_2.live()
            }),
            {
                __Cr_function_fn_cec7b::__Cr_ctor_Lambda_void_Lambda_647_3eb86(t_3.p(), *(*this).RabFixed);
                t_3.live()
            },
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
    pub detached_bit: *mut TNode_Word32T,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Word32T { *(*this).detached_bit }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn MachineLoadField_UintPtrT(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
        use_info: *const UseInfo,
    ) -> TNode_UintPtrT {
        JSGraphAssembler::EnterMachineGraph_UintPtrT_UintPtrT(
            (*this).assembler_,
            JSGraphAssembler::LoadField_UintPtrT((*this).assembler_, access, object),
            *use_info,
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn ArrayBufferViewByteLength(
        this: *mut Self,
        array_buffer_view: TNode_JSArrayBufferView,
        instance_type: InstanceType,
        elements_kinds_candidates: *mut set_ElementsKind,
        context: TNode_Context,
    ) -> TNode_Number {
        let mut builder = rt::room!(ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_ElementsKind);
            set_ElementsKind::ctor_set_ElementsKind_ref(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(&raw mut builder, this, instance_type, t_1.live());
        }
        let _builder = rt::guard(&raw mut builder);
        Self::ExitMachineGraph_Number_UintPtrT(
            this,
            ArrayBufferViewAccessBuilder::BuildByteLength(&raw mut builder, array_buffer_view, context),
            MachineType::PointerRepresentation(),
            (*TypeCache::Get()).kJSArrayBufferByteLengthType,
        )
    }

    pub unsafe fn ArrayBufferDetachedBit(this: *mut Self, buffer: TNode_HeapObject) -> TNode_Word32T {
        let bitfield = Self::EnterMachineGraph_Word32T_Word32T(
            this,
            Self::LoadField_Word32T(this, &AccessBuilder::ForJSArrayBufferBitField(), buffer),
            UseInfo::TruncatingWord32(),
        );
        GraphAssembler::Word32And(
            this as *mut GraphAssembler,
            SloppyTNode_Word32T::new_Word32T(bitfield),
            SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(
                this as *mut GraphAssembler,
                BitField_bool_2_1::kMask,
            )),
        )
    }

    pub unsafe fn ArrayBufferViewDetachedBit(
        this: *mut Self,
        array_buffer_view: TNode_JSArrayBufferView,
    ) -> TNode_Word32T {
        let buffer = Self::LoadField_HeapObject(
            this,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode_HeapObject::new_JSArrayBufferView(array_buffer_view),
        );
        Self::ArrayBufferDetachedBit(this, buffer)
    }

    pub unsafe fn TypedArrayLength(
        this: *mut Self,
        typed_array: TNode_JSTypedArray,
        elements_kinds_candidates: *mut set_ElementsKind,
        context: TNode_Context,
    ) -> TNode_Number {
        let mut builder = rt::room!(ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_ElementsKind);
            set_ElementsKind::ctor_set_ElementsKind_ref(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(&raw mut builder, this, JS_TYPED_ARRAY_TYPE, t_1.live());
        }
        let _builder = rt::guard(&raw mut builder);
        Self::ExitMachineGraph_Number_UintPtrT(
            this,
            ArrayBufferViewAccessBuilder::BuildLength(
                &raw mut builder,
                TNode_JSArrayBufferView::new_JSTypedArray(typed_array),
                context,
            ),
            MachineType::PointerRepresentation(),
            (*TypeCache::Get()).kJSTypedArrayLengthType,
        )
    }

    pub unsafe fn CheckIfTypedArrayWasDetachedOrOutOfBounds(
        this: *mut Self,
        typed_array: TNode_JSTypedArray,
        elements_kinds_candidates: *mut set_ElementsKind,
        feedback: *const FeedbackSource,
    ) {
        let mut builder = rt::room!(ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_ElementsKind);
            set_ElementsKind::ctor_set_ElementsKind_ref(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(&raw mut builder, this, JS_TYPED_ARRAY_TYPE, t_1.live());
        }
        let _builder = rt::guard(&raw mut builder);
        let detached_check = ArrayBufferViewAccessBuilder::BuildDetachedOrOutOfBoundsCheck(
            &raw mut builder,
            TNode_JSArrayBufferView::new_JSTypedArray(typed_array),
        );
        let is_not_detached = Self::ExitMachineGraph_Boolean_BoolT(
            this,
            GraphAssembler::Word32Equal(
                this as *mut GraphAssembler,
                SloppyTNode_Word32T::new_Word32T(detached_check),
                SloppyTNode_Word32T::new_Uint32T(GraphAssembler::Uint32Constant(this as *mut GraphAssembler, 0)),
            ),
            machine_representation::kBit,
            Type::Boolean(),
        );
        Self::CheckIf(this, is_not_detached.to_Node_ptr(), deoptimize_reason::kArrayBufferWasDetached, feedback);
    }

    pub unsafe fn LookupByteShiftForElementsKind(this: *mut Self, elements_kind: TNode_Uint32T) -> TNode_Uint32T {
        let mut index = GraphAssembler::ChangeUint32ToUintPtr(
            this as *mut GraphAssembler,
            SloppyTNode_Uint32T::new(GraphAssembler::Int32Sub(
                this as *mut GraphAssembler,
                elements_kind.to_Node_ptr(),
                GraphAssembler::Uint32Constant(
                    this as *mut GraphAssembler,
                    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32,
                )
                .to_Node_ptr(),
            )),
        );
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode_UintPtrT::UncheckedCast(GraphAssembler::WordAnd(
            this as *mut GraphAssembler,
            index.to_Node_ptr(),
            GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, table_size.wrapping_sub(1)).to_Node_ptr(),
        ));
        let shift_table = TNode_RawPtrT::UncheckedCast(GraphAssembler::ExternalConstant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts(),
        ));
        TNode_Uint32T::new_Uint8T(TNode_Uint8T::UncheckedCast(GraphAssembler::Load_Node_ptr(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            shift_table.to_Node_ptr(),
            index.to_Node_ptr(),
        )))
    }

    pub unsafe fn LookupByteSizeForElementsKind(this: *mut Self, elements_kind: TNode_Uint32T) -> TNode_Uint32T {
        let mut index = GraphAssembler::ChangeUint32ToUintPtr(
            this as *mut GraphAssembler,
            SloppyTNode_Uint32T::new(GraphAssembler::Int32Sub(
                this as *mut GraphAssembler,
                elements_kind.to_Node_ptr(),
                GraphAssembler::Uint32Constant(
                    this as *mut GraphAssembler,
                    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as u32,
                )
                .to_Node_ptr(),
            )),
        );
        // Make sure we don't read out of bounds in case the elements_kind value is
        // not trusted.
        let table_size: usize = 32;
        index = TNode_UintPtrT::UncheckedCast(GraphAssembler::WordAnd(
            this as *mut GraphAssembler,
            index.to_Node_ptr(),
            GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, table_size.wrapping_sub(1)).to_Node_ptr(),
        ));
        let size_table = TNode_RawPtrT::UncheckedCast(GraphAssembler::ExternalConstant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes(),
        ));
        TNode_Uint32T::new_Uint8T(TNode_Uint8T::UncheckedCast(GraphAssembler::Load_Node_ptr(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            size_table.to_Node_ptr(),
            index.to_Node_ptr(),
        )))
    }

    pub unsafe fn JSCallRuntime1(
        this: *mut Self,
        mut function_id: Runtime_FunctionId,
        mut arg0: TNode_Object,
        mut context: TNode_Context,
        mut frame_state: optional_FrameState,
        mut properties: Flags_Property_u8,
    ) -> TNode_Object {
        rt::large_temp!(t_1, __Cr_function_fn_64ad2);
        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_0852a(
            t_1.p(),
            JSGraphAssembler_JSCallRuntime1_Lambda {
                frame_state: &raw mut frame_state,
                this_: this,
                function_id: &raw mut function_id,
                properties: &raw mut properties,
                arg0: &raw mut arg0,
                context: &raw mut context,
            },
        );
        Self::MayThrow(this, t_1.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_JSCallRuntime1_Lambda {
    pub frame_state: *mut optional_FrameState,
    pub this_: *mut JSGraphAssembler,
    pub function_id: *mut Runtime_FunctionId,
    pub properties: *mut Flags_Property_u8,
    pub arg0: *mut TNode_Object,
    pub context: *mut TNode_Context,
}

impl JSGraphAssembler_JSCallRuntime1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        if (*(*this).frame_state).base.base.base.base.base.has_value() {
            GraphAssembler::AddNode_Object(
                (*this).this_ as *mut GraphAssembler,
                TFGraph::NewNode_TNode_Object_5ec1(
                    GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                    JSOperatorBuilder::CallRuntime_usize(
                        JSGraphAssembler::javascript((*this).this_),
                        *(*this).function_id,
                        1,
                        *(*this).properties,
                    ),
                    *(*this).arg0,
                    *(*this).context,
                    (*optional_FrameState::op_deref((*this).frame_state)).base.base.to_Node_ptr(),
                    GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                    GraphAssembler::control((*this).this_ as *const GraphAssembler),
                ),
            )
        } else {
            GraphAssembler::AddNode_Object(
                (*this).this_ as *mut GraphAssembler,
                TFGraph::NewNode_TNode_Object_3aa2(
                    GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                    JSOperatorBuilder::CallRuntime_usize(
                        JSGraphAssembler::javascript((*this).this_),
                        *(*this).function_id,
                        1,
                        *(*this).properties,
                    ),
                    *(*this).arg0,
                    *(*this).context,
                    GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                    GraphAssembler::control((*this).this_ as *const GraphAssembler),
                ),
            )
        }
    }
}

impl JSGraphAssembler {
    pub unsafe fn JSCallRuntime2(
        this: *mut Self,
        mut function_id: Runtime_FunctionId,
        mut arg0: TNode_Object,
        mut arg1: TNode_Object,
        mut context: TNode_Context,
        mut frame_state: FrameState,
    ) -> TNode_Object {
        rt::large_temp!(t_1, __Cr_function_fn_64ad2);
        __Cr_function_fn_64ad2::__Cr_ctor_Lambda_void_Lambda_647_8c1e7(
            t_1.p(),
            JSGraphAssembler_JSCallRuntime2_Lambda {
                this_: this,
                function_id: &raw mut function_id,
                arg0: &raw mut arg0,
                arg1: &raw mut arg1,
                context: &raw mut context,
                frame_state: &raw mut frame_state,
            },
        );
        Self::MayThrow(this, t_1.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_JSCallRuntime2_Lambda {
    pub this_: *mut JSGraphAssembler,
    pub function_id: *mut Runtime_FunctionId,
    pub arg0: *mut TNode_Object,
    pub arg1: *mut TNode_Object,
    pub context: *mut TNode_Context,
    pub frame_state: *mut FrameState,
}

impl JSGraphAssembler_JSCallRuntime2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Object {
        GraphAssembler::AddNode_Object(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_bfe4(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::CallRuntime_usize(
                    JSGraphAssembler::javascript((*this).this_),
                    *(*this).function_id,
                    2,
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                ),
                *(*this).arg0,
                *(*this).arg1,
                *(*this).context,
                *(*this).frame_state,
                GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                GraphAssembler::control((*this).this_ as *const GraphAssembler),
            ),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn TypeGuard(this: *mut Self, type_: Type, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), type_),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Checkpoint(this: *mut Self, frame_state: FrameState) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_FrameState_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::Checkpoint(Self::common(this)),
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn DebugBreak(this: *mut Self) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::DebugBreak(Self::machine(this)),
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Unreachable(this: *mut Self) -> *mut Node {
        let result = Self::UnreachableWithoutConnectToEnd(this);
        Self::ConnectUnreachableToEnd(this);
        Self::InitializeEffectControl(this, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
        result
    }

    pub unsafe fn UnreachableWithoutConnectToEnd(this: *mut Self) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::Unreachable(Self::common(this)),
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn StackSlot(this: *mut Self, size: i32, alignment: i32, is_tagged: bool) -> TNode_RawPtrT {
        Self::AddNode_RawPtrT(
            this,
            TFGraph::NewNode(
                Self::graph(this),
                MachineOperatorBuilder::StackSlot_i32(Self::machine(this), size, alignment, is_tagged),
            ),
        )
    }

    pub unsafe fn AdaptLocalArgument(this: *mut Self, argument: *mut Node) -> *mut Node {
        // With indirect locals, the argument has to be stored on the stack and the
        // slot address is passed.
        let stack_slot: *mut Node =
            Self::StackSlot(this, size_of::<usize>() as i32, align_of::<usize>() as i32, true).to_Node_ptr();
        Self::Store(
            this,
            StoreRepresentation::new(MachineType::PointerRepresentation(), kNoWriteBarrier),
            stack_slot,
            0,
            Self::BitcastTaggedToWord(this, argument),
        );
        stack_slot
    }

    pub unsafe fn Store_Node_ptr(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                MachineOperatorBuilder::Store(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Store(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::Store_Node_ptr(this, rep, object, Self::IntPtrConstant(this, offset as isize), value)
    }

    pub unsafe fn Load_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::Load(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Load(this: *mut Self, type_: MachineType, object: *mut Node, offset: i32) -> *mut Node {
        Self::Load_Node_ptr(this, type_, object, Self::IntPtrConstant(this, offset as isize))
    }

    pub unsafe fn StoreUnaligned(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        let op: *const Operator = if rep == machine_representation::kWord8
            || MachineOperatorBuilder::UnalignedStoreSupported(Self::machine(this), rep)
        {
            MachineOperatorBuilder::Store(Self::machine(this), StoreRepresentation::new(rep, kNoWriteBarrier))
        } else {
            MachineOperatorBuilder::UnalignedStore(Self::machine(this), rep)
        };
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                op,
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn LoadUnaligned(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        let op: *const Operator = if type_.representation() == machine_representation::kWord8
            || MachineOperatorBuilder::UnalignedLoadSupported(Self::machine(this), type_.representation())
        {
            MachineOperatorBuilder::Load(Self::machine(this), type_)
        } else {
            MachineOperatorBuilder::UnalignedLoad(Self::machine(this), type_)
        };
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                op,
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn TrappingStore(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                MachineOperatorBuilder::TrappingStore(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn TrappingLoad(this: *mut Self, type_: MachineType, object: *mut Node, offset: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::TrappingLoad(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn LoadTrapOnNull(
        this: *mut Self,
        type_: MachineType,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::LoadTrapOnNull(Self::machine(this), type_),
                object,
                offset,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn StoreTrapOnNull(
        this: *mut Self,
        rep: StoreRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                MachineOperatorBuilder::StoreTrapOnNull(Self::machine(this), rep),
                object,
                offset,
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Retain(this: *mut Self, buffer: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect(
                Self::graph(this),
                CommonOperatorBuilder::Retain(Self::common(this)),
                buffer,
                Self::effect(this),
            ),
        )
    }

    pub unsafe fn IntPtrAdd(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                if MachineOperatorBuilder::Is64(Self::machine(this)) {
                    MachineOperatorBuilder::Int64Add(Self::machine(this))
                } else {
                    MachineOperatorBuilder::Int32Add(Self::machine(this))
                },
                a,
                b,
            ),
        )
    }

    pub unsafe fn IntPtrSub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                if MachineOperatorBuilder::Is64(Self::machine(this)) {
                    MachineOperatorBuilder::Int64Sub(Self::machine(this))
                } else {
                    MachineOperatorBuilder::Int32Sub(Self::machine(this))
                },
                a,
                b,
            ),
        )
    }
}

impl JSGraphAssembler {
    pub unsafe fn PlainPrimitiveToNumber(this: *mut Self, value: TNode_Object) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_12d6(
                GraphAssembler::graph(this as *const GraphAssembler),
                Self::PlainPrimitiveToNumberOperator(this),
                Self::PlainPrimitiveToNumberBuiltinConstant(this),
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
            ),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn BitcastWordToTaggedSigned(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastWordToTaggedSigned(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn BitcastWordToTagged(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::BitcastWordToTagged(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn BitcastTaggedToWord(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::BitcastTaggedToWord(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn BitcastTaggedToWordForTagAndSmiBits(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::BitcastTaggedToWordForTagAndSmiBits(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn BitcastMaybeObjectToWord(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                MachineOperatorBuilder::BitcastMaybeObjectToWord(Self::machine(this)),
                value,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn DeoptimizeIf(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
        condition: *mut Node,
        frame_state: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::DeoptimizeIf(Self::common(this), reason, feedback),
                condition,
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn DeoptimizeIfNot(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
        condition: *mut Node,
        frame_state: *mut Node,
    ) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::DeoptimizeUnless(Self::common(this), reason, feedback),
                condition,
                frame_state,
                Self::effect(this),
                Self::control(this),
            ),
        )
    }

    pub unsafe fn Call_CallDescriptor_ptr(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) -> TNode_Object {
        Self::Call(this, CommonOperatorBuilder::Call(Self::common(this), call_descriptor), inputs_size, inputs)
    }

    pub unsafe fn Call(this: *mut Self, op: *const Operator, inputs_size: i32, inputs: *mut *mut Node) -> TNode_Object {
        Self::AddNode_Object(this, TFGraph::NewNode_i32(Self::graph(this), op, inputs_size, inputs, false))
    }

    pub unsafe fn TailCall(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) {
        let node = Self::AddNode(
            this,
            TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::TailCall(Self::common(this), call_descriptor),
                inputs_size,
                inputs,
                false,
            ),
        );
        // Unlike ConnectUnreachableToEnd, the TailCall node terminates a block; to
        // keep it live, it *must* be connected to End (also in Turboprop schedules).
        NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), node);
        // Setting effect, control to nullptr effectively terminates the current block
        // by disallowing the addition of new nodes until a new label has been bound.
        Self::InitializeEffectControl(this, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
    }

    pub unsafe fn BranchWithCriticalSafetyCheck(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
    ) {
        let mut hint: BranchHint = branch_hint::kNone;
        if GraphAssemblerLabel_0::IsDeferred(if_true) != GraphAssemblerLabel_0::IsDeferred(if_false) {
            hint = if GraphAssemblerLabel_0::IsDeferred(if_false) { branch_hint::kTrue } else { branch_hint::kFalse };
        }
        Self::BranchImpl(this, (*this).default_branch_semantics_, condition, if_true, if_false, hint);
    }

    pub unsafe fn RuntimeAbort(this: *mut Self, reason: AbortReason) {
        // We used to insert a RuntimeAbort operation here, but that code was broken.
        // As it's currently not much used (and about to be replaced by turboshaft),
        // we now just insert a DebugBreak here.
        Self::DebugBreak(this);
    }

    pub unsafe fn ConnectUnreachableToEnd(this: *mut Self) {
        let throw_node = TFGraph::NewNode_Effect_Control(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            Self::effect(this),
            Self::control(this),
        );
        NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), throw_node);
        if __Cr___optional_storage_base_function_fn_aa79f::has_value(
            &raw const (*this).node_changed_callback_.base.base.base.base.base,
        ) {
            __Cr_function_fn_93622::call(
                __Cr_optional_function_fn_e5b47::op_deref(&raw mut (*this).node_changed_callback_),
                TFGraph::end(Self::graph(this)),
            );
        }
        (*this).control_ = MachineGraph::Dead(Self::mcgraph(this));
        (*this).effect_ = (*this).control_;
    }

    #[inline(always)]
    pub unsafe fn AddClonedNode(this: *mut Self, node: *mut Node) -> *mut Node {
        Self::UpdateEffectControlWith(this, node);
        node
    }

    pub unsafe fn AddNode(this: *mut Self, node: *mut Node) -> *mut Node {
        if !ZoneVector_Reducer_ptr::empty(&raw const (*this).inline_reducers_) && !(*this).inline_reductions_blocked_ {
            // Reducers may add new nodes to the graph using this graph assembler,
            // however they should never introduce nodes that need further reduction,
            // so block reduction
            let _scope = rt::scoped(GraphAssembler_BlockInlineReduction::new(this));
            let mut reduction = Reduction::new(std::ptr::null_mut::<Node>());
            for reducer in rt::values(
                ZoneVector_Reducer_ptr::begin(&raw mut (*this).inline_reducers_),
                ZoneVector_Reducer_ptr::end(&raw mut (*this).inline_reducers_),
            ) {
                reduction = Reducer::Reduce(reducer, node, std::ptr::null_mut::<ObserveNodeManager>());
                if reduction.Changed() {
                    break;
                }
            }
            if reduction.Changed() {
                let replacement: *mut Node = reduction.replacement();
                if replacement != node {
                    // Replace all uses of node and kill the node to make sure we don't
                    // leave dangling dead uses.
                    NodeProperties::ReplaceUses(
                        node,
                        replacement,
                        Self::effect(this).base.to_Node_ptr(),
                        Self::control(this).base.to_Node_ptr(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::Kill(node);
                    return replacement;
                }
            }
        }
        if Node::opcode(node) as i32 == IrOpcode::kTerminate as i32 {
            return node;
        }
        Self::UpdateEffectControlWith(this, node);
        node
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).effect_ = std::ptr::null_mut::<Node>();
        (*this).control_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn InitializeEffectControl(this: *mut Self, effect: *mut Node, control: *mut Node) {
        (*this).effect_ = effect;
        (*this).control_ = control;
    }
}

impl JSGraphAssembler {
    pub unsafe fn PlainPrimitiveToNumberOperator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_operator_.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::PlainPrimitiveToNumber);
            let flags = base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                flags,
                Flags_Property_u8::new_Property(Operator::kEliminatable),
                stub_call_mode::kCallCodeObject,
            );
            SetOncePointer_const_Operator::set(
                &raw mut (*this).to_number_operator_,
                CommonOperatorBuilder::Call(GraphAssembler::common(this as *const GraphAssembler), call_descriptor),
            );
        }
        (*this).to_number_operator_.get()
    }
}

pub type GraphAssemblerLabelType = i32;
pub mod graph_assembler_label_type {
    pub const kDeferred: i32 = 0;
    pub const kNonDeferred: i32 = 1;
    pub const kLoop: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_3 {
    pub _empty: u8,
}

impl GraphAssemblerHelper_0 {
    #[inline]
    pub unsafe fn InitNodeArray(reps: *const array_MachineRepresentation_0) -> array_Node_ptr_0 {
        array_Node_ptr_0 { __elems_: [__empty { _empty: 0 }; 8] }
    }
}

impl GraphAssemblerHelper_1 {
    #[inline]
    pub unsafe fn InitNodeArray(reps: *const array_MachineRepresentation_1) -> array_Node_ptr_1 {
        array_Node_ptr_1 { __elems_: [std::ptr::null_mut::<Node>(); 1] }
    }
}

impl GraphAssemblerHelper_2 {
    #[inline]
    pub unsafe fn InitNodeArray(reps: *const array_MachineRepresentation_2) -> array_Node_ptr_2 {
        array_Node_ptr_2 { __elems_: [std::ptr::null_mut::<Node>(); 2] }
    }
}

impl GraphAssemblerHelper_3 {
    #[inline]
    pub unsafe fn InitNodeArray(reps: *const array_MachineRepresentation_3) -> array_Node_ptr_3 {
        array_Node_ptr_3 { __elems_: [std::ptr::null_mut::<Node>(); 3] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_4294967295 {
    pub _empty: u8,
}

impl GraphAssemblerHelper_4294967295 {
    #[inline]
    pub unsafe fn InitNodeArray(ret: *mut SmallVector_Node_ptr_4, reps: *const SmallVector_MachineRepresentation_4) {
        SmallVector_Node_ptr_4::ctor_usize(
            ret,
            SmallVector_MachineRepresentation_4::size(reps),
            rt::zeroed!(__Cr_allocator_Node_ptr_7b282),
        );
    }
}

// Label with statically known count of incoming branches and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel_0 {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: array_Node_ptr_0,
    pub representations_: array_MachineRepresentation_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel_1 {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: array_Node_ptr_1,
    pub representations_: array_MachineRepresentation_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel_2 {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: array_Node_ptr_2,
    pub representations_: array_MachineRepresentation_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel_3 {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: array_Node_ptr_3,
    pub representations_: array_MachineRepresentation_3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerDynamicLabel {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: SmallVector_Node_ptr_4,
    pub representations_: SmallVector_MachineRepresentation_4,
}

impl rt::Destroy for GraphAssemblerDynamicLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerDynamicLabel) { GraphAssemblerDynamicLabel::dtor(this) }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn Count(this: *mut Self) -> usize { (*this).representations_.size() }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn Count(this: *mut Self) -> usize { (*this).representations_.size() }
}

impl GraphAssemblerLabel_2 {
    #[inline]
    pub unsafe fn Count(this: *mut Self) -> usize { (*this).representations_.size() }
}

impl GraphAssemblerLabel_3 {
    #[inline]
    pub unsafe fn Count(this: *mut Self) -> usize { (*this).representations_.size() }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn Count(this: *mut Self) -> usize {
        SmallVector_MachineRepresentation_4::size(&raw const (*this).representations_)
    }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn PhiAt_Boolean(this: *mut Self, index: usize) -> TNode_Boolean {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Boolean::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_Object(this: *mut Self, index: usize) -> TNode_Object {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Object::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_String_(this: *mut Self, index: usize) -> TNode_String_ {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_String_::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_UintPtrT(this: *mut Self, index: usize) -> TNode_UintPtrT {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_UintPtrT::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_Number(this: *mut Self, index: usize) -> TNode_Number {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Number::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_Word32T(this: *mut Self, index: usize) -> TNode_Word32T {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Word32T::UncheckedCast(Self::PhiAt(this, index))
    }
}

impl GraphAssemblerLabel_2 {
    #[inline]
    pub unsafe fn PhiAt_Object(this: *mut Self, index: usize) -> TNode_Object {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Object::UncheckedCast(Self::PhiAt(this, index))
    }

    #[inline]
    pub unsafe fn PhiAt_Number(this: *mut Self, index: usize) -> TNode_Number {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode_Number::UncheckedCast(Self::PhiAt(this, index))
    }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).merged_count_ > 0 }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).merged_count_ > 0 }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).merged_count_ > 0 }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn new(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: array_MachineRepresentation_0,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper_0::InitNodeArray(&raw const reps),
            representations_: reps,
        }
    }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn new(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: array_MachineRepresentation_1,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper_1::InitNodeArray(&raw const reps),
            representations_: reps,
        }
    }
}

impl GraphAssemblerLabel_2 {
    #[inline]
    pub unsafe fn new(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: array_MachineRepresentation_2,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper_2::InitNodeArray(&raw const reps),
            representations_: reps,
        }
    }
}

impl GraphAssemblerLabel_3 {
    #[inline]
    pub unsafe fn new(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: array_MachineRepresentation_3,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper_3::InitNodeArray(&raw const reps),
            representations_: reps,
        }
    }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: *mut SmallVector_MachineRepresentation_4,
    ) {
        (*this).is_bound_ = false;
        (*this).type_ = type_;
        (*this).loop_nesting_level_ = loop_nesting_level;
        (*this).merged_count_ = 0;
        GraphAssemblerHelper_4294967295::InitNodeArray(&raw mut (*this).bindings_, reps);
        SmallVector_MachineRepresentation_4::base_ctor_SmallVector_MachineRepresentation_4_ref_89188(
            &raw mut (*this).representations_,
            reps,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_MachineRepresentation_4::dtor(&raw mut (*this).representations_);
        SmallVector_Node_ptr_4::dtor(&raw mut (*this).bindings_);
    }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }
}

impl GraphAssemblerLabel_2 {
    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }
}

impl GraphAssemblerLabel_3 {
    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kDeferred }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kDeferred }
}

impl GraphAssemblerLabel_3 {
    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kDeferred }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kDeferred }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kLoop }
}

impl GraphAssemblerLabel_1 {
    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kLoop }
}

impl GraphAssemblerLabel_2 {
    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kLoop }
}

impl GraphAssemblerLabel_3 {
    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kLoop }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kLoop }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_vtable {
    pub destroy: unsafe fn(*mut GraphAssembler),
    pub delete: unsafe fn(*mut GraphAssembler),
    pub simplified: unsafe fn(*mut GraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler {
    pub vptr: *const rt::Table,
    pub temp_zone_: *mut Zone,
    pub mcgraph_: *mut MachineGraph,
    pub default_branch_semantics_: BranchSemantics,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    // {node_changed_callback_} should be called when a node outside the
    // subgraph created by the graph assembler changes.
    pub node_changed_callback_: __Cr_optional_function_fn_e5b47,
    // Inline reducers enable reductions to be performed to nodes as they are
    // added to the graph with the graph assembler.
    pub inline_reducers_: ZoneVector_Reducer_ptr,
    pub inline_reductions_blocked_: bool,
    // Track loop information in order to properly mark loop exits with
    // {LoopExit,LoopExitEffect,LoopExitValue} nodes. The outermost level has
    // a nesting level of 0. See also GraphAssembler::LoopScope.
    pub loop_nesting_level_: i32,
    pub loop_headers_: ZoneVector_Node_ptr_ptr,
    // Feature configuration. As more features are added, this should be turned
    // into a bitfield.
    pub mark_loop_exits_: bool,
}

pub static GraphAssembler_VTABLE: rt::Const<(rt::VTable<GraphAssembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphAssembler_vtable {
        destroy: GraphAssembler::dtor,
        delete: |p0| unsafe {
            GraphAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: GraphAssembler::simplified,
    },
},));

impl GraphAssembler {
    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // Create label.
    #[inline]
    pub unsafe fn MakeLabelFor(ret: *mut GraphAssemblerLabel_0, this: *mut Self, type_: GraphAssemblerLabelType) {
        let reps_array = array_MachineRepresentation_0 { __elems_: [__empty { _empty: 0 }; 1] };
        *ret = GraphAssemblerLabel_0::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_fea7(
        ret: *mut GraphAssemblerLabel_3,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_3: MachineRepresentation,
        reps_4: MachineRepresentation,
    ) {
        let reps_array = array_MachineRepresentation_3 { __elems_: [reps, reps_3, reps_4] };
        *ret = GraphAssemblerLabel_3::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_1d24(
        ret: *mut GraphAssemblerLabel_2,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        let reps_array = array_MachineRepresentation_2 { __elems_: [reps, reps_3] };
        *ret = GraphAssemblerLabel_2::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_MachineRepresentation(
        ret: *mut GraphAssemblerLabel_1,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
    ) {
        let reps_array = array_MachineRepresentation_1 { __elems_: [reps] };
        *ret = GraphAssemblerLabel_1::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_SmallVector_MachineRepresentation_4(
        ret: *mut GraphAssemblerDynamicLabel,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: *mut SmallVector_MachineRepresentation_4,
    ) {
        {
            rt::temp!(t_1, SmallVector_MachineRepresentation_4);
            GraphAssemblerDynamicLabel::ctor(ret, type_, (*this).loop_nesting_level_, {
                SmallVector_MachineRepresentation_4::base_ctor_SmallVector_MachineRepresentation_4_ref_89188(
                    t_1.p(),
                    reps,
                );
                t_1.live()
            });
        }
    }

    // Convenience wrapper for creating non-deferred labels.
    #[inline]
    pub unsafe fn MakeLabel(ret: *mut GraphAssemblerLabel_0, this: *mut Self) {
        Self::MakeLabelFor(ret, this, graph_assembler_label_type::kNonDeferred);
    }

    #[inline]
    pub unsafe fn MakeLabel_e1a6(
        ret: *mut GraphAssemblerDynamicLabel,
        this: *mut Self,
        reps: *mut SmallVector_MachineRepresentation_4,
    ) {
        {
            rt::temp!(t_1, SmallVector_MachineRepresentation_4);
            SmallVector_MachineRepresentation_4::base_ctor_SmallVector_MachineRepresentation_4_ref_b0e53(t_1.p(), reps);
            Self::MakeLabelFor_SmallVector_MachineRepresentation_4(
                ret,
                this,
                graph_assembler_label_type::kNonDeferred,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn MakeLabel_1c40(
        ret: *mut GraphAssemblerLabel_3,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::MakeLabelFor_fea7(ret, this, graph_assembler_label_type::kNonDeferred, reps, reps_2, reps_3);
    }

    #[inline]
    pub unsafe fn MakeLabel_6903(
        ret: *mut GraphAssemblerLabel_2,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::MakeLabelFor_1d24(ret, this, graph_assembler_label_type::kNonDeferred, reps, reps_2);
    }

    #[inline]
    pub unsafe fn MakeLabel_MachineRepresentation(
        ret: *mut GraphAssemblerLabel_1,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::MakeLabelFor_MachineRepresentation(ret, this, graph_assembler_label_type::kNonDeferred, reps);
    }

    // Convenience wrapper for creating loop labels.
    #[inline]
    pub unsafe fn MakeLoopLabel_bda6(
        ret: *mut GraphAssemblerLabel_3,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::MakeLabelFor_fea7(ret, this, graph_assembler_label_type::kLoop, reps, reps_2, reps_3);
    }

    #[inline]
    pub unsafe fn MakeLoopLabel_e61e(
        ret: *mut GraphAssemblerLabel_2,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::MakeLabelFor_1d24(ret, this, graph_assembler_label_type::kLoop, reps, reps_2);
    }

    #[inline]
    pub unsafe fn MakeLoopLabel_MachineRepresentation(
        ret: *mut GraphAssemblerLabel_1,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::MakeLabelFor_MachineRepresentation(ret, this, graph_assembler_label_type::kLoop, reps);
    }

    // Convenience wrapper for creating deferred labels.
    #[inline]
    pub unsafe fn MakeDeferredLabel(ret: *mut GraphAssemblerLabel_0, this: *mut Self) {
        Self::MakeLabelFor(ret, this, graph_assembler_label_type::kDeferred);
    }

    #[inline]
    pub unsafe fn MakeDeferredLabel_MachineRepresentation(
        ret: *mut GraphAssemblerLabel_1,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::MakeLabelFor_MachineRepresentation(ret, this, graph_assembler_label_type::kDeferred, reps);
    }

    #[inline]
    pub unsafe fn TypeGuard_Object(this: *mut Self, type_: Type, value: TNode_Object) -> TNode_Object {
        TNode_Object::UncheckedCast(Self::TypeGuard(this, type_, value.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn TypeGuard_Number(this: *mut Self, type_: Type, value: TNode_Number) -> TNode_Number {
        TNode_Number::UncheckedCast(Self::TypeGuard(this, type_, value.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn HasActiveBlock(this: *const Self) -> bool {
        // This is false if the current block has been terminated (e.g. by a Goto or
        // Unreachable). In that case, a new label must be bound before we can
        // continue emitting nodes.
        !Self::control(this).base.to_Node_ptr().is_null()
    }

    #[inline(always)]
    pub unsafe fn UpdateEffectControlWith(this: *mut Self, node: *mut Node) {
        if Operator::EffectOutputCount(Node::op(node)) > 0 {
            (*this).effect_ = node;
        }
        if Operator::ControlOutputCount(Node::op(node)) > 0 {
            (*this).control_ = node;
        }
    }

    #[inline]
    pub unsafe fn AddNode_BoolT(this: *mut Self, node: *mut Node) -> TNode_BoolT {
        TNode_BoolT::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Boolean(this: *mut Self, node: *mut Node) -> TNode_Boolean {
        TNode_Boolean::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Context(this: *mut Self, node: *mut Node) -> TNode_Context {
        TNode_Context::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_FixedArrayBase(this: *mut Self, node: *mut Node) -> TNode_FixedArrayBase {
        TNode_FixedArrayBase::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Int32T(this: *mut Self, node: *mut Node) -> TNode_Int32T {
        TNode_Int32T::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_JSArray(this: *mut Self, node: *mut Node) -> TNode_JSArray {
        TNode_JSArray::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_JSFunction(this: *mut Self, node: *mut Node) -> TNode_JSFunction {
        TNode_JSFunction::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_JSPromise(this: *mut Self, node: *mut Node) -> TNode_JSPromise {
        TNode_JSPromise::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Object(this: *mut Self, node: *mut Node) -> TNode_Object {
        TNode_Object::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_RawPtrT(this: *mut Self, node: *mut Node) -> TNode_RawPtrT {
        TNode_RawPtrT::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Smi(this: *mut Self, node: *mut Node) -> TNode_Smi {
        TNode_Smi::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_String_(this: *mut Self, node: *mut Node) -> TNode_String_ {
        TNode_String_::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Uint8T(this: *mut Self, node: *mut Node) -> TNode_Uint8T {
        TNode_Uint8T::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_UintPtrT(this: *mut Self, node: *mut Node) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Number(this: *mut Self, node: *mut Node) -> TNode_Number {
        TNode_Number::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn AddNode_Word32T(this: *mut Self, node: *mut Node) -> TNode_Word32T {
        TNode_Word32T::UncheckedCast(Self::AddNode(this, node))
    }

    #[inline]
    pub unsafe fn control(this: *const Self) -> Control { Control::new((*this).control_) }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> Effect { Effect::new((*this).effect_) }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph_ }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph_) }

    #[inline]
    pub unsafe fn temp_zone(this: *const Self) -> *mut Zone { (*this).temp_zone_ }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { MachineGraph::common(Self::mcgraph(this)) }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::mcgraph(this))
    }
}

// Updates machinery for creating {LoopExit,LoopExitEffect,LoopExitValue}
// nodes on loop exits (which are necessary for loop peeling).
//
// All labels created while a LoopScope is live are considered to be inside
// the loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_LoopScope_9_9 {
    pub internal_scope_: GraphAssembler_LoopScope_9_9_LoopScopeInternal,
    pub gasm_: *mut GraphAssembler,
    pub loop_header_label_: GraphAssemblerLabel_2,
}

impl rt::Destroy for GraphAssembler_LoopScope_9_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssembler_LoopScope_9_9) { GraphAssembler_LoopScope_9_9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_LoopScope_9 {
    pub internal_scope_: GraphAssembler_LoopScope_9_LoopScopeInternal,
    pub gasm_: *mut GraphAssembler,
    pub loop_header_label_: GraphAssemblerLabel_1,
}

impl rt::Destroy for GraphAssembler_LoopScope_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssembler_LoopScope_9) { GraphAssembler_LoopScope_9::dtor(this) }
}

// The internal scope is only here to increment the graph assembler's
// nesting level prior to `loop_header_label` creation below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_LoopScope_9_9_LoopScopeInternal {
    pub previous_loop_nesting_level_: i32,
    pub gasm_: *mut GraphAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_LoopScope_9_LoopScopeInternal {
    pub previous_loop_nesting_level_: i32,
    pub gasm_: *mut GraphAssembler,
}

impl GraphAssembler_LoopScope_9_9_LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level_: (*gasm).loop_nesting_level_, gasm_: gasm };
        (*gasm).loop_nesting_level_ = (*gasm).loop_nesting_level_.wrapping_add(1);
        this
    }
}

impl GraphAssembler_LoopScope_9_LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level_: (*gasm).loop_nesting_level_, gasm_: gasm };
        (*gasm).loop_nesting_level_ = (*gasm).loop_nesting_level_.wrapping_add(1);
        this
    }
}

impl GraphAssembler_LoopScope_9_9_LoopScopeInternal {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).gasm_).loop_nesting_level_ = (*(*this).gasm_).loop_nesting_level_.wrapping_sub(1);
    }
}

impl GraphAssembler_LoopScope_9_LoopScopeInternal {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).gasm_).loop_nesting_level_ = (*(*this).gasm_).loop_nesting_level_.wrapping_sub(1);
    }
}

impl GraphAssembler_LoopScope_9_9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope_ = GraphAssembler_LoopScope_9_9_LoopScopeInternal::new(gasm);
        (*this).gasm_ = gasm;
        GraphAssembler::MakeLoopLabel_e61e(&raw mut (*this).loop_header_label_, gasm, 9, 9);
        ZoneVector_Node_ptr_ptr::push_back(
            &raw mut (*gasm).loop_headers_,
            &mut &raw mut (*this).loop_header_label_.control_,
        );
    }
}

impl GraphAssembler_LoopScope_9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope_ = GraphAssembler_LoopScope_9_LoopScopeInternal::new(gasm);
        (*this).gasm_ = gasm;
        GraphAssembler::MakeLoopLabel_MachineRepresentation(&raw mut (*this).loop_header_label_, gasm, 9);
        ZoneVector_Node_ptr_ptr::push_back(
            &raw mut (*gasm).loop_headers_,
            &mut &raw mut (*this).loop_header_label_.control_,
        );
    }
}

impl GraphAssembler_LoopScope_9_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector_Node_ptr_ptr::pop_back(&raw mut (*(*this).gasm_).loop_headers_);
        GraphAssembler_LoopScope_9_9_LoopScopeInternal::dtor(&raw mut (*this).internal_scope_);
    }
}

impl GraphAssembler_LoopScope_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector_Node_ptr_ptr::pop_back(&raw mut (*(*this).gasm_).loop_headers_);
        GraphAssembler_LoopScope_9_LoopScopeInternal::dtor(&raw mut (*this).internal_scope_);
    }
}

impl GraphAssembler_LoopScope_9_9 {
    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel_2 {
        &raw mut (*this).loop_header_label_
    }
}

impl GraphAssembler_LoopScope_9 {
    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel_1 {
        &raw mut (*this).loop_header_label_
    }
}

// Upon destruction, restores effect and control to the state at construction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssembler_RestoreEffectControlScope {
    pub gasm_: *mut GraphAssembler,
    pub effect_: Effect,
    pub control_: Control,
}

impl rt::Destroy for GraphAssembler_RestoreEffectControlScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssembler_RestoreEffectControlScope) {
        GraphAssembler_RestoreEffectControlScope::dtor(this)
    }
}

impl GraphAssembler_RestoreEffectControlScope {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        Self { gasm_: gasm, effect_: GraphAssembler::effect(gasm), control_: GraphAssembler::control(gasm) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).gasm_).effect_ = (*this).effect_.base.to_Node_ptr();
        (*(*this).gasm_).control_ = (*this).control_.base.to_Node_ptr();
    }
}

impl GraphAssemblerLabel_1 {
    pub unsafe fn PhiAt(this: *mut Self, index: usize) -> *mut Node {
        *array_Node_ptr_1::op_index(&raw mut (*this).bindings_, index)
    }
}

impl GraphAssemblerLabel_2 {
    pub unsafe fn PhiAt(this: *mut Self, index: usize) -> *mut Node {
        *array_Node_ptr_2::op_index(&raw mut (*this).bindings_, index)
    }
}

impl GraphAssemblerLabel_3 {
    pub unsafe fn PhiAt(this: *mut Self, index: usize) -> *mut Node {
        *array_Node_ptr_3::op_index(&raw mut (*this).bindings_, index)
    }
}

impl GraphAssemblerDynamicLabel {
    pub unsafe fn PhiAt(this: *mut Self, index: usize) -> *mut Node {
        *SmallVector_Node_ptr_4::op_index(&raw mut (*this).bindings_, index)
    }
}

impl GraphAssembler {
    pub unsafe fn MergeState(this: *mut Self, label: *mut GraphAssemblerLabel_0) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_0::Count(label);
        let mut var_array = array_Node_ptr_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_0::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_0::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_0::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(Self::common(this), *(*label).representations_.op_index(i), 2),
                            *array_Node_ptr_0::op_index(&raw mut var_array, i),
                            *array_Node_ptr_0::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_0::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_0::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_0::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(Self::common(this), *(*label).representations_.op_index(i), 2),
                        *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_0::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_0::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *(*label).representations_.op_index(i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_0::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_0::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_SmallVector_Node_ptr_4(
        this: *mut Self,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector_Node_ptr_4,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerDynamicLabel::Count(label);
        rt::large!(var_array, SmallVector_Node_ptr_4);
        SmallVector_Node_ptr_4::ctor_SmallVector_Node_ptr_4_ref(var_array, vars);
        let _var_array = rt::guard(var_array);
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *SmallVector_Node_ptr_4::op_index(var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *SmallVector_Node_ptr_4::op_index(var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerDynamicLabel::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *SmallVector_MachineRepresentation_4::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *SmallVector_Node_ptr_4::op_index(var_array, i),
                            *SmallVector_Node_ptr_4::op_index(var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *SmallVector_Node_ptr_4::op_index(var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*SmallVector_Node_ptr_4::op_index(var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i) =
                    *SmallVector_Node_ptr_4::op_index(var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *SmallVector_MachineRepresentation_4::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                        *SmallVector_Node_ptr_4::op_index(var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *SmallVector_Node_ptr_4::op_index(var_array, i),
                );
                Node::AppendInput(
                    *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *SmallVector_MachineRepresentation_4::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*SmallVector_Node_ptr_4::op_index(var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::GetType(*SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*SmallVector_Node_ptr_4::op_index(var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_BoolT(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_BoolT) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Boolean(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Boolean) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Object(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Object) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_String_(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_String_) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_UintPtrT(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_UintPtrT) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Undefined(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Undefined,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Number_TNode_Object(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_2,
        vars: TNode_Number,
        vars_3: TNode_Object,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_2::Count(label);
        let mut var_array = array_Node_ptr_2 { __elems_: [vars.to_Node_ptr(), vars_3.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_2::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_2::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_2::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_2::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_2::op_index(&raw mut var_array, i),
                            *array_Node_ptr_2::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_2::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_2::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_2::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_2::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_2::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_2::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_2::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_2::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_2::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Number(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Number) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Word32T(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Word32T) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_3,
        vars: *mut Node,
        vars_3: *mut Node,
        vars_4: *mut Node,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_3::Count(label);
        let mut var_array = array_Node_ptr_3 { __elems_: [vars, vars_3, vars_4] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_3::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_3::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_3::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_3::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_3::op_index(&raw mut var_array, i),
                            *array_Node_ptr_3::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_3::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_3::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_3::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_3::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_3::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_3::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_3::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_3::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_3::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_Node_ptr(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: *mut Node) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::Count(label);
        let mut var_array = array_Node_ptr_1 { __elems_: [vars] };
        let is_loop_exit: bool = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector_Node_ptr_ptr::back(&raw mut (*this).loop_headers_),
                ),
            );
            Self::AddNode(
                this,
                TFGraph::NewNode_Effect_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel_1::IsLoop(label) {
            if merged_count == 0 {
                (*label).control_ = TFGraph::NewNode_Control_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Loop(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect_ = TFGraph::NewNode_Effect_Effect_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control_,
                );
                let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Terminate(Self::common(this)),
                    (*label).effect_,
                    (*label).control_,
                );
                NodeProperties::MergeControlToEnd(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                                2,
                            ),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            *array_Node_ptr_1::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                    );
                    rt::check!(
                        !NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"!NodeProperties::IsTyped(var_array[i])"
                    );
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control_ = Self::control(this).base.to_Node_ptr();
            (*label).effect_ = Self::effect(this).base.to_Node_ptr();
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    *array_Node_ptr_1::op_index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control_ = TFGraph::NewNode_Node_ptr_Control(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                (*label).control_,
                Self::control(this),
            );
            (*label).effect_ = TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                (*label).effect_,
                Self::effect(this),
                (*label).control_,
            );
            for i in 0..var_count {
                *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                            2,
                        ),
                        *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                        *array_Node_ptr_1::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            Node::AppendInput(
                (*label).control_,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_Node_ptr(),
            );
            NodeProperties::ChangeOp(
                (*label).control_,
                CommonOperatorBuilder::Merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::ReplaceInput((*label).effect_, merged_count, Self::effect(this).base.to_Node_ptr());
            Node::AppendInput((*label).effect_, TFGraph::zone(Self::graph(this)), (*label).control_);
            NodeProperties::ChangeOp(
                (*label).effect_,
                CommonOperatorBuilder::EffectPhi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::ReplaceInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *array_Node_ptr_1::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *array_MachineRepresentation_1::op_index(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*array_Node_ptr_1::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(*array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i), new_type);
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn Bind_0(this: *mut Self, label: *mut GraphAssemblerLabel_0) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerLabel_0::SetBound(label);
        if (*label).merged_count_ > 1 || GraphAssemblerLabel_0::IsLoop(label) {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerLabel_0::Count(label) {
                Self::AddNode(this, *array_Node_ptr_0::op_index(&raw mut (*label).bindings_, i));
                i = i.wrapping_add(1);
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control_ = Self::AddNode(
                this,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn Bind_1(this: *mut Self, label: *mut GraphAssemblerLabel_1) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerLabel_1::SetBound(label);
        if (*label).merged_count_ > 1 || GraphAssemblerLabel_1::IsLoop(label) {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerLabel_1::Count(label) {
                Self::AddNode(this, *array_Node_ptr_1::op_index(&raw mut (*label).bindings_, i));
                i = i.wrapping_add(1);
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control_ = Self::AddNode(
                this,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn Bind_2(this: *mut Self, label: *mut GraphAssemblerLabel_2) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerLabel_2::SetBound(label);
        if (*label).merged_count_ > 1 || GraphAssemblerLabel_2::IsLoop(label) {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerLabel_2::Count(label) {
                Self::AddNode(this, *array_Node_ptr_2::op_index(&raw mut (*label).bindings_, i));
                i = i.wrapping_add(1);
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control_ = Self::AddNode(
                this,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn Bind_3(this: *mut Self, label: *mut GraphAssemblerLabel_3) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerLabel_3::SetBound(label);
        if (*label).merged_count_ > 1 || GraphAssemblerLabel_3::IsLoop(label) {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerLabel_3::Count(label) {
                Self::AddNode(this, *array_Node_ptr_3::op_index(&raw mut (*label).bindings_, i));
                i = i.wrapping_add(1);
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control_ = Self::AddNode(
                this,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn Bind_4294967295(this: *mut Self, label: *mut GraphAssemblerDynamicLabel) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerDynamicLabel::SetBound(label);
        if (*label).merged_count_ > 1 || GraphAssemblerDynamicLabel::IsLoop(label) {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerDynamicLabel::Count(label) {
                Self::AddNode(this, *SmallVector_Node_ptr_4::op_index(&raw mut (*label).bindings_, i));
                i = i.wrapping_add(1);
            }
        } else {
            // If the basic block does not have a control node, insert a dummy
            // Merge node, so that other passes have a control node to start from.
            (*this).control_ = Self::AddNode(
                this,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 1),
                    Self::control(this),
                ),
            );
        }
    }

    pub unsafe fn Branch(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
    ) {
        let mut hint: BranchHint = branch_hint::kNone;
        if GraphAssemblerLabel_0::IsDeferred(if_true) != GraphAssemblerLabel_0::IsDeferred(if_false) {
            hint = if GraphAssemblerLabel_0::IsDeferred(if_false) { branch_hint::kTrue } else { branch_hint::kFalse };
        }
        Self::BranchImpl(this, (*this).default_branch_semantics_, condition, if_true, if_false, hint);
    }

    pub unsafe fn BranchWithHint(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
        hint: BranchHint,
    ) {
        Self::BranchImpl(this, (*this).default_branch_semantics_, condition, if_true, if_false, hint);
    }

    pub unsafe fn BranchWithHint_TNode_Object(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Object,
    ) {
        Self::BranchImpl_TNode_Object(
            this,
            (*this).default_branch_semantics_,
            condition,
            if_true,
            if_false,
            hint,
            vars,
        );
    }

    pub unsafe fn BranchWithHint_TNode_Number(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Number,
    ) {
        Self::BranchImpl_TNode_Number(
            this,
            (*this).default_branch_semantics_,
            condition,
            if_true,
            if_false,
            hint,
            vars,
        );
    }

    pub unsafe fn MachineBranch(
        this: *mut Self,
        condition: TNode_Word32T,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
        hint: BranchHint,
    ) {
        Self::BranchImpl(this, branch_semantics::kMachine, condition.to_Node_ptr(), if_true, if_false, hint);
    }

    pub unsafe fn BranchImpl(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState(this, if_true);
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState(this, if_false);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn BranchImpl_TNode_Object(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Object,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_TNode_Object(this, if_true, vars);
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_TNode_Object(this, if_false, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn BranchImpl_TNode_Number(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Number,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_TNode_Number(this, if_true, vars);
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_TNode_Number(this, if_false, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto(this: *mut Self, label: *mut GraphAssemblerLabel_0) {
        Self::MergeState(this, label);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_SmallVector_Node_ptr_4(
        this: *mut Self,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector_Node_ptr_4,
    ) {
        {
            rt::large_temp!(t_1, SmallVector_Node_ptr_4);
            SmallVector_Node_ptr_4::ctor_SmallVector_Node_ptr_4_ref(t_1.p(), vars);
            Self::MergeState_SmallVector_Node_ptr_4(this, label, t_1.live());
        }
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_BoolT(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_BoolT) {
        Self::MergeState_TNode_BoolT(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Boolean(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Boolean) {
        Self::MergeState_TNode_Boolean(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Object(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Object) {
        Self::MergeState_TNode_Object(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_String_(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_String_) {
        Self::MergeState_TNode_String_(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_UintPtrT(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_UintPtrT) {
        Self::MergeState_TNode_UintPtrT(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Undefined(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Undefined) {
        Self::MergeState_TNode_Undefined(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Number_TNode_Object(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_2,
        vars: TNode_Number,
        vars_3: TNode_Object,
    ) {
        Self::MergeState_TNode_Number_TNode_Object(this, label, vars, vars_3);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Number(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Number) {
        Self::MergeState_TNode_Number(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Word32T(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: TNode_Word32T) {
        Self::MergeState_TNode_Word32T(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_3,
        vars: *mut Node,
        vars_3: *mut Node,
        vars_4: *mut Node,
    ) {
        Self::MergeState_Node_ptr_Node_ptr_Node_ptr(this, label, vars, vars_3, vars_4);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_Node_ptr(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: *mut Node) {
        Self::MergeState_Node_ptr(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn GotoIf_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState(this, label);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_SmallVector_Node_ptr_4_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerDynamicLabel,
        hint: BranchHint,
        vars: *mut SmallVector_Node_ptr_4,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        {
            rt::large_temp!(t_1, SmallVector_Node_ptr_4);
            SmallVector_Node_ptr_4::ctor_SmallVector_Node_ptr_4_ref(t_1.p(), vars);
            Self::MergeState_SmallVector_Node_ptr_4(this, label, t_1.live());
        }
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_TNode_Boolean_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Boolean,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_TNode_Boolean(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_TNode_Object_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Object,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_TNode_Object(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_TNode_Undefined_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Undefined,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_TNode_Undefined(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_Node_ptr_Node_ptr_Node_ptr_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_3,
        hint: BranchHint,
        vars: *mut Node,
        vars_5: *mut Node,
        vars_6: *mut Node,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_Node_ptr_Node_ptr_Node_ptr(this, label, vars, vars_5, vars_6);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf_Node_ptr_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: *mut Node,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch);
        Self::MergeState_Node_ptr(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIfNot_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState(this, label);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIfNot_TNode_Boolean_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Boolean,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_TNode_Boolean(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIfNot_TNode_Undefined_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Undefined,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_TNode_Undefined(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIfNot_TNode_Number_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode_Number,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_TNode_Number(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIfNot_Node_ptr_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: *mut Node,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ =
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfFalse(Self::common(this)), branch);
        Self::MergeState_Node_ptr(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr(Self::graph(this), CommonOperatorBuilder::IfTrue(Self::common(this)), branch),
        );
    }

    pub unsafe fn GotoIf(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel_0) {
        let hint: BranchHint =
            if GraphAssemblerLabel_0::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_BranchHint(this, condition, label, hint);
    }

    pub unsafe fn GotoIf_SmallVector_Node_ptr_4(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector_Node_ptr_4,
    ) {
        let hint: BranchHint =
            if GraphAssemblerDynamicLabel::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        {
            rt::large_temp!(t_1, SmallVector_Node_ptr_4);
            SmallVector_Node_ptr_4::ctor_SmallVector_Node_ptr_4_ref(t_1.p(), vars);
            Self::GotoIf_SmallVector_Node_ptr_4_BranchHint(this, condition, label, hint, t_1.live());
        }
    }

    pub unsafe fn GotoIf_TNode_Boolean(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Boolean,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_TNode_Boolean_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIf_TNode_Object(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Object,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_TNode_Object_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIf_TNode_Undefined(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Undefined,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_TNode_Undefined_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIf_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_3,
        vars: *mut Node,
        vars_4: *mut Node,
        vars_5: *mut Node,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_3::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_Node_ptr_Node_ptr_Node_ptr_BranchHint(this, condition, label, hint, vars, vars_4, vars_5);
    }

    pub unsafe fn GotoIf_Node_ptr(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: *mut Node,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_Node_ptr_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIfNot(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel_0) {
        let hint: BranchHint =
            if GraphAssemblerLabel_0::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_BranchHint(this, condition, label, hint);
    }

    pub unsafe fn GotoIfNot_TNode_Boolean(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Boolean,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_TNode_Boolean_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIfNot_TNode_Undefined(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Undefined,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_TNode_Undefined_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIfNot_TNode_Number(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode_Number,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_TNode_Number_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn GotoIfNot_Node_ptr(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: *mut Node,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_Node_ptr_BranchHint(this, condition, label, hint, vars);
    }

    pub unsafe fn Call_TNode_Object_c5a5(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Context,
    ) -> TNode_Object {
        let op = CommonOperatorBuilder::Call(Self::common(this), call_descriptor);
        Self::Call_TNode_Object_4e69(this, op, first_arg, args, args_4, args_5, args_6, args_7)
    }

    pub unsafe fn Call_Node_ptr_CallDescriptor_ptr(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode_Object {
        let op = CommonOperatorBuilder::Call(Self::common(this), call_descriptor);
        Self::Call_Node_ptr(this, op, first_arg, args)
    }

    pub unsafe fn Call_TNode_Object_4e69(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Context,
    ) -> TNode_Object {
        let mut args_array: [*mut Node; 8] = [
            first_arg,
            args.to_Node_ptr(),
            args_4.to_Node_ptr(),
            args_5.to_Node_ptr(),
            args_6.to_Node_ptr(),
            args_7.to_Node_ptr(),
            Self::effect(this).base.to_Node_ptr(),
            Self::control(this).base.to_Node_ptr(),
        ];
        let size: i32 = (1usize.wrapping_add(5) as i32)
            .wrapping_add(Operator::EffectInputCount(op))
            .wrapping_add(Operator::ControlInputCount(op));
        Self::Call(this, op, size, &raw mut args_array as *mut *mut Node)
    }

    pub unsafe fn Call_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode_Object {
        let mut args_array: [*mut Node; 4] =
            [first_arg, args, Self::effect(this).base.to_Node_ptr(), Self::control(this).base.to_Node_ptr()];
        let size: i32 = (1usize.wrapping_add(1) as i32)
            .wrapping_add(Operator::EffectInputCount(op))
            .wrapping_add(Operator::ControlInputCount(op));
        Self::Call(this, op, size, &raw mut args_array as *mut *mut Node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler {
    pub base: GraphAssembler,
    pub broker_: *mut JSHeapBroker,
    pub jsgraph_: *mut JSGraph,
    pub to_number_operator_: SetOncePointer_const_Operator,
    pub outermost_catch_scope_: JSGraphAssembler_CatchScope,
    pub outermost_handler_: *mut Node,
    pub catch_scope_: *mut JSGraphAssembler_CatchScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_vtable {
    pub destroy: unsafe fn(*mut JSGraphAssembler),
    pub delete: unsafe fn(*mut JSGraphAssembler),
    pub simplified: unsafe fn(*mut JSGraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

impl rt::Destroy for JSGraphAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler) { JSGraphAssembler::dtor(this) }
}

pub static JSGraphAssembler_VTABLE: rt::Const<(rt::VTable<JSGraphAssembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSGraphAssembler_vtable {
        destroy: JSGraphAssembler::dtor,
        delete: |p0| unsafe {
            JSGraphAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        simplified: JSGraphAssembler::simplified,
    },
},));

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JSGraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        JSGraphAssembler_CatchScope::dtor(&raw mut (*this).outermost_catch_scope_);
        GraphAssembler::dtor(this as *mut GraphAssembler);
    }

    // Constructs a JSGraphAssembler. If {schedule} is not null, the graph
    // assembler will maintain the schedule as it updates blocks.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
        branch_semantics: BranchSemantics,
        node_changed_callback: *mut __Cr_optional_function_fn_e5b47,
        mark_loop_exits: bool,
    ) {
        {
            rt::large_temp!(t_1, __Cr_optional_function_fn_e5b47);
            __Cr_optional_function_fn_e5b47::ctor(t_1.p(), node_changed_callback);
            GraphAssembler::ctor(
                this as *mut GraphAssembler,
                jsgraph as *mut MachineGraph,
                zone,
                branch_semantics,
                t_1.live(),
                mark_loop_exits,
            );
        }
        (*this).base.vptr = &raw const JSGraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).broker_ = broker;
        (*this).jsgraph_ = jsgraph;
        (*this).to_number_operator_ = SetOncePointer_const_Operator::new();
        JSGraphAssembler_CatchScope::Outermost(&raw mut (*this).outermost_catch_scope_, zone);
        (*this).catch_scope_ = &raw mut (*this).outermost_catch_scope_;
        JSGraphAssembler_CatchScope::set_gasm(&raw mut (*this).outermost_catch_scope_, this);
    }

    #[inline]
    pub unsafe fn LoadField_Context(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Context {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Context::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_FixedArrayBase(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_FixedArrayBase {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_FixedArrayBase::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_HeapObject(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_HeapObject {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_HeapObject::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Int32T(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Int32T {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Int32T::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Map(this: *mut Self, access: *const FieldAccess, object: TNode_HeapObject) -> TNode_Map {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Map::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Object(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Object {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Object::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_ScopeInfo(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_ScopeInfo {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_ScopeInfo::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Smi(this: *mut Self, access: *const FieldAccess, object: TNode_HeapObject) -> TNode_Smi {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Smi::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Uint8T(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Uint8T {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Uint8T::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_UintPtrT(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_UintPtrT {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_UintPtrT::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Number(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Number {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Number::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadField_Word32T(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode_HeapObject,
    ) -> TNode_Word32T {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Word32T::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn LoadElement_Object(
        this: *mut Self,
        access: *const ElementAccess,
        object: TNode_HeapObject,
        index: TNode_Number,
    ) -> TNode_Object {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode_Object::UncheckedCast(Self::LoadElement(this, access, object.to_Node_ptr(), index.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    #[inline]
    pub unsafe fn EnterMachineGraph_BoolT_Boolean(
        this: *mut Self,
        input: TNode_Boolean,
        use_info: UseInfo,
    ) -> TNode_BoolT {
        GraphAssembler::AddNode_BoolT(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Boolean(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_Int32T_Smi(this: *mut Self, input: TNode_Smi, use_info: UseInfo) -> TNode_Int32T {
        GraphAssembler::AddNode_Int32T(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Smi(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_Uint8T_Uint8T(
        this: *mut Self,
        input: TNode_Uint8T,
        use_info: UseInfo,
    ) -> TNode_Uint8T {
        GraphAssembler::AddNode_Uint8T(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Uint8T(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_UintPtrT_UintPtrT(
        this: *mut Self,
        input: TNode_UintPtrT,
        use_info: UseInfo,
    ) -> TNode_UintPtrT {
        GraphAssembler::AddNode_UintPtrT(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_UintPtrT(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_UintPtrT_Number(
        this: *mut Self,
        input: TNode_Number,
        use_info: UseInfo,
    ) -> TNode_UintPtrT {
        GraphAssembler::AddNode_UintPtrT(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Number(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn EnterMachineGraph_Word32T_Word32T(
        this: *mut Self,
        input: TNode_Word32T,
        use_info: UseInfo,
    ) -> TNode_Word32T {
        GraphAssembler::AddNode_Word32T(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Word32T(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::EnterMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    use_info,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn ExitMachineGraph_Boolean_BoolT(
        this: *mut Self,
        input: TNode_BoolT,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_BoolT(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::ExitMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn ExitMachineGraph_Boolean_Word32T(
        this: *mut Self,
        input: TNode_Word32T,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode_Boolean {
        GraphAssembler::AddNode_Boolean(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Word32T(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::ExitMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }

    #[inline]
    pub unsafe fn ExitMachineGraph_Number_UintPtrT(
        this: *mut Self,
        input: TNode_UintPtrT,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode_Number {
        GraphAssembler::AddNode_Number(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_UintPtrT(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::ExitMachineGraph(
                    GraphAssembler::common(this as *const GraphAssembler),
                    output_representation,
                    output_type,
                ),
                input,
            ),
        )
    }
}

// A catch scope represents a single catch handler. The handler can be
// custom catch logic within the reduction itself; or a catch handler in the
// outside graph into which the reduction will be integrated (in this case
// the scope is called 'outermost').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_CatchScope {
    pub gasm_: *mut JSGraphAssembler,
    pub parent_: *mut JSGraphAssembler_CatchScope,
    pub has_handler_: bool,
    pub if_exception_nodes_: internal_ZoneVector_Node_ptr_45226,
}

impl rt::Destroy for JSGraphAssembler_CatchScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_CatchScope) { JSGraphAssembler_CatchScope::dtor(this) }
}

impl JSGraphAssembler_CatchScope {
    // Only used to partially construct the outermost scope.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            gasm_: std::ptr::null_mut::<JSGraphAssembler>(),
            parent_: std::ptr::null_mut::<Self>(),
            has_handler_: false,
            if_exception_nodes_: internal_ZoneVector_Node_ptr_45226::new(zone),
        }
    }

    // For all inner scopes.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, gasm: *mut JSGraphAssembler) {
        (*this).gasm_ = gasm;
        (*this).parent_ = (*gasm).catch_scope_;
        (*this).has_handler_ = true;
        (*this).if_exception_nodes_ = internal_ZoneVector_Node_ptr_45226::new(zone);
        (*(*this).gasm_).catch_scope_ = this;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).gasm_).catch_scope_ = (*this).parent_; }

    #[inline]
    pub unsafe fn Outermost(ret: *mut Self, zone: *mut Zone) { *ret = Self::new(zone); }

    #[inline]
    pub unsafe fn Inner(ret: *mut Self, zone: *mut Zone, gasm: *mut JSGraphAssembler) { Self::ctor(ret, zone, gasm); }

    #[inline]
    pub unsafe fn has_handler(this: *const Self) -> bool { (*this).has_handler_ }

    // Should only be used to initialize the outermost scope (inner scopes
    // always have a handler and are passed the gasm pointer at construction).
    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, v: bool) { (*this).has_handler_ = v; }

    #[inline]
    pub unsafe fn set_gasm(this: *mut Self, v: *mut JSGraphAssembler) { (*this).gasm_ = v; }

    #[inline]
    pub unsafe fn has_exceptional_control_flow(this: *const Self) -> bool {
        !internal_ZoneVector_Node_ptr_45226::empty(&raw const (*this).if_exception_nodes_)
    }

    #[inline]
    pub unsafe fn RegisterIfExceptionNode(this: *mut Self, if_exception: *mut Node) {
        internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
            &raw mut (*this).if_exception_nodes_,
            &raw const if_exception,
        );
    }

    #[inline]
    pub unsafe fn MergeExceptionalPaths(
        this: *mut Self,
        exception_out: *mut TNode_Object,
        effect_out: *mut Effect,
        control_out: *mut Control,
    ) {
        let size = internal_ZoneVector_Node_ptr_45226::size(&raw const (*this).if_exception_nodes_) as i32;
        if size == 1 {
            // No merge needed.
            let e = *internal_ZoneVector_Node_ptr_45226::at(&raw mut (*this).if_exception_nodes_, 0);
            *exception_out = TNode_Object::UncheckedCast(e);
            *effect_out = Effect::new(e);
            *control_out = Control::new(e);
        } else {
            let merge = TFGraph::NewNode_i32(
                GraphAssembler::graph((*this).gasm_ as *const GraphAssembler),
                CommonOperatorBuilder::Merge(GraphAssembler::common((*this).gasm_ as *const GraphAssembler), size),
                size,
                internal_ZoneVector_Node_ptr_45226::data(&raw mut (*this).if_exception_nodes_),
                false,
            );
            // These phis additionally take {merge} as an input. Temporarily add
            // it to the list.
            internal_ZoneVector_Node_ptr_45226::internal_push_back_Node_ptr_ref_deb3f(
                &raw mut (*this).if_exception_nodes_,
                &raw const merge,
            );
            let size_with_merge =
                internal_ZoneVector_Node_ptr_45226::size(&raw const (*this).if_exception_nodes_) as i32;
            let ephi = TFGraph::NewNode_i32(
                GraphAssembler::graph((*this).gasm_ as *const GraphAssembler),
                CommonOperatorBuilder::EffectPhi(GraphAssembler::common((*this).gasm_ as *const GraphAssembler), size),
                size_with_merge,
                internal_ZoneVector_Node_ptr_45226::data(&raw mut (*this).if_exception_nodes_),
                false,
            );
            let phi = TFGraph::NewNode_i32(
                GraphAssembler::graph((*this).gasm_ as *const GraphAssembler),
                CommonOperatorBuilder::Phi(
                    GraphAssembler::common((*this).gasm_ as *const GraphAssembler),
                    machine_representation::kTagged,
                    size,
                ),
                size_with_merge,
                internal_ZoneVector_Node_ptr_45226::data(&raw mut (*this).if_exception_nodes_),
                false,
            );
            internal_ZoneVector_Node_ptr_45226::pop_back(&raw mut (*this).if_exception_nodes_);
            *exception_out = TNode_Object::UncheckedCast(phi);
            *effect_out = Effect::new(ephi);
            *control_out = Control::new(merge);
        }
    }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn catch_scope(this: *const Self) -> *mut JSGraphAssembler_CatchScope { (*this).catch_scope_ }

    #[inline]
    pub unsafe fn outermost_handler(this: *const Self) -> *mut Node { (*this).outermost_handler_ }

    // TODO(jgruber): Currently, it's the responsibility of the developer to note
    // which operations may throw and appropriately wrap these in a call to
    // MayThrow (see e.g. JSCall3 and CallRuntime2). A more methodical approach
    // would be good.
    #[inline]
    pub unsafe fn MayThrow(this: *mut Self, body: *const __Cr_function_fn_64ad2) -> TNode_Object {
        let result = __Cr_function_fn_64ad2::call(body);
        if JSGraphAssembler_CatchScope::has_handler(Self::catch_scope(this)) {
            // The IfException node is later merged into the outer graph.
            // Note: AddNode is intentionally not called since effect and control
            // should not be updated.
            let if_exception = TFGraph::NewNode_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::IfException(GraphAssembler::common(this as *const GraphAssembler)),
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            );
            JSGraphAssembler_CatchScope::RegisterIfExceptionNode(Self::catch_scope(this), if_exception);
            // Control resumes here.
            GraphAssembler::AddNode(
                this as *mut GraphAssembler,
                TFGraph::NewNode_Control(
                    GraphAssembler::graph(this as *const GraphAssembler),
                    CommonOperatorBuilder::IfSuccess(GraphAssembler::common(this as *const GraphAssembler)),
                    GraphAssembler::control(this as *const GraphAssembler),
                ),
            );
        }
        result
    }
}

// TODO(jgruber): Currently IfBuilder0 and IfBuilder1 are implemented as
// separate classes. If, in the future, we encounter additional use cases that
// return more than 1 value, we should merge these back into a single variadic
// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder0_Boolean {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Boolean,
    pub negate_cond_: bool,
    pub initial_effect_: Effect,
    pub initial_control_: Control,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_d0930,
    pub else_body_: __Cr_function_fn_d0930,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder0_Boolean {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder0_Boolean) {
        JSGraphAssembler_IfBuilder0_Boolean::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder0_Boolean {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Boolean, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            initial_effect_: GraphAssembler::effect(gasm as *const GraphAssembler),
            initial_control_: GraphAssembler::control(gasm as *const GraphAssembler),
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_d0930::new(),
            else_body_: __Cr_function_fn_d0930::new(),
        }
    }

    #[inline]
    pub unsafe fn ExpectTrue(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kTrue;
        this
    }

    #[inline]
    pub unsafe fn ExpectFalse(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kFalse;
        this
    }

    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_d0930) -> *mut Self {
        __Cr_function_fn_d0930::__Cr_op_assign_function_fn_ref_4f41a(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_d0930) -> *mut Self {
        __Cr_function_fn_d0930::__Cr_op_assign_function_fn_ref_4f41a(&raw mut (*this).else_body_, body);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            if (*this).negate_cond_ {
                swap_void(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
            }
            rt::large!(if_true, GraphAssemblerLabel_0);
            if (*this).hint_ == branch_hint::kFalse {
                GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
            } else {
                GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
            }
            rt::large!(if_false, GraphAssemblerLabel_0);
            if (*this).hint_ == branch_hint::kTrue {
                GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
            } else {
                GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
            }
            rt::large!(merge, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(merge, (*this).gasm_ as *mut GraphAssembler);
            if (*this).hint_ != branch_hint::kNone {
                GraphAssembler::BranchWithHint(
                    (*this).gasm_ as *mut GraphAssembler,
                    (*this).cond_.to_Node_ptr(),
                    if_true,
                    if_false,
                    (*this).hint_,
                );
            } else {
                GraphAssembler::Branch(
                    (*this).gasm_ as *mut GraphAssembler,
                    (*this).cond_.to_Node_ptr(),
                    if_true,
                    if_false,
                );
            }
            GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
            if __Cr_function_fn_d0930::to_bool(&raw const (*this).then_body_) {
                __Cr_function_fn_d0930::call(&raw const (*this).then_body_);
            }
            if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
                GraphAssembler::Goto((*this).gasm_ as *mut GraphAssembler, merge);
            }
            GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
            if __Cr_function_fn_d0930::to_bool(&raw const (*this).else_body_) {
                __Cr_function_fn_d0930::call(&raw const (*this).else_body_);
            }
            if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
                GraphAssembler::Goto((*this).gasm_ as *mut GraphAssembler, merge);
            }
            GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, merge);
        }
        __Cr_function_fn_d0930::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).then_body_);
    }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn If(ret: *mut JSGraphAssembler_IfBuilder0_Boolean, this: *mut Self, cond: TNode_Boolean) {
        *ret = JSGraphAssembler_IfBuilder0_Boolean::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn IfNot(ret: *mut JSGraphAssembler_IfBuilder0_Boolean, this: *mut Self, cond: TNode_Boolean) {
        *ret = JSGraphAssembler_IfBuilder0_Boolean::new(this, cond, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Word32T,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_e6af2,
    pub else_body_: __Cr_function_fn_e6af2,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Boolean_Word32T) {
        JSGraphAssembler_IfBuilder1_Boolean_Word32T::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_e6af2::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_e6af2::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Object_Boolean {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Boolean,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_64ad2,
    pub else_body_: __Cr_function_fn_64ad2,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Object_Boolean) {
        JSGraphAssembler_IfBuilder1_Object_Boolean::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_64ad2::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_64ad2::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Object_Word32T {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Word32T,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_64ad2,
    pub else_body_: __Cr_function_fn_64ad2,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Object_Word32T) {
        JSGraphAssembler_IfBuilder1_Object_Word32T::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_64ad2::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_64ad2::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_String__Boolean {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Boolean,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_b6da7,
    pub else_body_: __Cr_function_fn_b6da7,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_String__Boolean) {
        JSGraphAssembler_IfBuilder1_String__Boolean::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_b6da7::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_b6da7::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Word32T,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_b8c24,
    pub else_body_: __Cr_function_fn_b8c24,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_UintPtrT_Word32T) {
        JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_b8c24::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_b8c24::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Number_Boolean {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Boolean,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_67017,
    pub else_body_: __Cr_function_fn_67017,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Number_Boolean) {
        JSGraphAssembler_IfBuilder1_Number_Boolean::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_67017::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_67017::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Number_Word32T {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Word32T,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_67017,
    pub else_body_: __Cr_function_fn_67017,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Number_Word32T) {
        JSGraphAssembler_IfBuilder1_Number_Word32T::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_67017::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_67017::dtor(&raw mut (*this).then_body_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode_Word32T,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_fn_cec7b,
    pub else_body_: __Cr_function_fn_cec7b,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Word32T_Word32T) {
        JSGraphAssembler_IfBuilder1_Word32T_Word32T::dtor(this)
    }
}

impl JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_cec7b::dtor(&raw mut (*this).else_body_);
        __Cr_function_fn_cec7b::dtor(&raw mut (*this).then_body_);
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Word32T, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_e6af2::new(),
            else_body_: __Cr_function_fn_e6af2::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Boolean, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_64ad2::new(),
            else_body_: __Cr_function_fn_64ad2::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Word32T, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_64ad2::new(),
            else_body_: __Cr_function_fn_64ad2::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Boolean, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_b6da7::new(),
            else_body_: __Cr_function_fn_b6da7::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Word32T, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_b8c24::new(),
            else_body_: __Cr_function_fn_b8c24::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Boolean, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_67017::new(),
            else_body_: __Cr_function_fn_67017::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Word32T, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_67017::new(),
            else_body_: __Cr_function_fn_67017::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode_Word32T, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_fn_cec7b::new(),
            else_body_: __Cr_function_fn_cec7b::new(),
        }
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn ExpectTrue(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kTrue;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn ExpectTrue(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kTrue;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn ExpectTrue(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kTrue;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn ExpectTrue(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kTrue;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn ExpectFalse(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kFalse;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn ExpectFalse(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kFalse;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn ExpectFalse(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kFalse;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn ExpectFalse(this: *mut Self) -> *mut Self {
        (*this).hint_ = branch_hint::kFalse;
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_e6af2) -> *mut Self {
        __Cr_function_fn_e6af2::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_64ad2) -> *mut Self {
        __Cr_function_fn_64ad2::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_64ad2) -> *mut Self {
        __Cr_function_fn_64ad2::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_b6da7) -> *mut Self {
        __Cr_function_fn_b6da7::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_b8c24) -> *mut Self {
        __Cr_function_fn_b8c24::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_67017) -> *mut Self {
        __Cr_function_fn_67017::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_67017) -> *mut Self {
        __Cr_function_fn_67017::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline]
    pub unsafe fn Then(this: *mut Self, body: *const __Cr_function_fn_cec7b) -> *mut Self {
        __Cr_function_fn_cec7b::op_assign(&raw mut (*this).then_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_e6af2) -> *mut Self {
        __Cr_function_fn_e6af2::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_64ad2) -> *mut Self {
        __Cr_function_fn_64ad2::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_64ad2) -> *mut Self {
        __Cr_function_fn_64ad2::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_b6da7) -> *mut Self {
        __Cr_function_fn_b6da7::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_b8c24) -> *mut Self {
        __Cr_function_fn_b8c24::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_67017) -> *mut Self {
        __Cr_function_fn_67017::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_67017) -> *mut Self {
        __Cr_function_fn_67017::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline]
    pub unsafe fn Else(this: *mut Self, body: *const __Cr_function_fn_cec7b) -> *mut Self {
        __Cr_function_fn_cec7b::op_assign(&raw mut (*this).else_body_, body);
        this
    }
}

impl JSGraphAssembler_IfBuilder1_Boolean_Word32T {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Boolean {
        if (*this).negate_cond_ {
            swap_TNode_Boolean(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Boolean,
        );
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_e6af2::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Boolean((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_e6af2::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Boolean((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Boolean(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Boolean {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Object {
        if (*this).negate_cond_ {
            swap_TNode_Object(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Object,
        );
        if (*this).hint_ != branch_hint::kNone {
            GraphAssembler::BranchWithHint(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
                (*this).hint_,
            );
        } else {
            GraphAssembler::Branch(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_64ad2::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Object((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_64ad2::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Object((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Object(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_Object_Word32T {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Object {
        if (*this).negate_cond_ {
            swap_TNode_Object(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Object,
        );
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_64ad2::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Object((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_64ad2::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Object((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Object(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_String__Boolean {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_String_ {
        if (*this).negate_cond_ {
            swap_TNode_String_(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_String_,
        );
        if (*this).hint_ != branch_hint::kNone {
            GraphAssembler::BranchWithHint(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
                (*this).hint_,
            );
        } else {
            GraphAssembler::Branch(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_b6da7::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_String_((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_b6da7::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_String_((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_String_(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_UintPtrT_Word32T {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_UintPtrT {
        if (*this).negate_cond_ {
            swap_TNode_UintPtrT(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_UintPtrT,
        );
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_b8c24::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_UintPtrT((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_b8c24::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_UintPtrT((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_UintPtrT(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Number {
        if (*this).negate_cond_ {
            swap_TNode_Number(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Number,
        );
        if (*this).hint_ != branch_hint::kNone {
            GraphAssembler::BranchWithHint(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
                (*this).hint_,
            );
        } else {
            GraphAssembler::Branch(
                (*this).gasm_ as *mut GraphAssembler,
                (*this).cond_.to_Node_ptr(),
                if_true,
                if_false,
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_67017::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Number((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_67017::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Number((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Number(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Number {
        if (*this).negate_cond_ {
            swap_TNode_Number(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Number,
        );
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_67017::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Number((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_67017::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Number((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Number(&raw mut merge, 0)
    }
}

impl JSGraphAssembler_IfBuilder1_Word32T_Word32T {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> TNode_Word32T {
        if (*this).negate_cond_ {
            swap_TNode_Word32T(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::large!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::large!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(
            &raw mut merge,
            (*this).gasm_ as *mut GraphAssembler,
            PhiMachineRepresentationOf_Word32T,
        );
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_fn_cec7b::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Word32T((*this).gasm_ as *mut GraphAssembler, &raw mut merge, then_result);
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_fn_cec7b::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_TNode_Word32T((*this).gasm_ as *mut GraphAssembler, &raw mut merge, else_result);
        }
        GraphAssembler::Bind_1((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_Word32T(&raw mut merge, 0)
    }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn SelectIf_Object(
        ret: *mut JSGraphAssembler_IfBuilder1_Object_Boolean,
        this: *mut Self,
        cond: TNode_Boolean,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Object_Boolean::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn SelectIf_String_(
        ret: *mut JSGraphAssembler_IfBuilder1_String__Boolean,
        this: *mut Self,
        cond: TNode_Boolean,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_String__Boolean::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn SelectIf_Number(
        ret: *mut JSGraphAssembler_IfBuilder1_Number_Boolean,
        this: *mut Self,
        cond: TNode_Boolean,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Number_Boolean::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Boolean(
        ret: *mut JSGraphAssembler_IfBuilder1_Boolean_Word32T,
        this: *mut Self,
        cond: TNode_Word32T,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Boolean_Word32T::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Object(
        ret: *mut JSGraphAssembler_IfBuilder1_Object_Word32T,
        this: *mut Self,
        cond: TNode_Word32T,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Object_Word32T::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_UintPtrT(
        ret: *mut JSGraphAssembler_IfBuilder1_UintPtrT_Word32T,
        this: *mut Self,
        cond: TNode_Word32T,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_UintPtrT_Word32T::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Number(
        ret: *mut JSGraphAssembler_IfBuilder1_Number_Word32T,
        this: *mut Self,
        cond: TNode_Word32T,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Number_Word32T::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Word32T(
        ret: *mut JSGraphAssembler_IfBuilder1_Word32T_Word32T,
        this: *mut Self,
        cond: TNode_Word32T,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Word32T_Word32T::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelect_UintPtrT(
        this: *mut Self,
        cond: TNode_Word32T,
        true_value: TNode_UintPtrT,
        false_value: TNode_UintPtrT,
        hint: BranchHint,
    ) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Word32T_92a2(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::Select(
                    GraphAssembler::common(this as *const GraphAssembler),
                    WordT::kMachineRepresentation,
                    hint,
                    branch_semantics::kMachine,
                ),
                cond,
                true_value,
                false_value,
            ),
        ))
    }
}
