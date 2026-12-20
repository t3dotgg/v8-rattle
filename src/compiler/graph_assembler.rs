// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_fn_d0930, __policy_storage, swap,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_storage_base_function_fn_aa79f, __Cr_optional_15d95, __Cr_optional_function_fn_e5b47,
};
use crate::lib::__tree::{__Cr___tree_node_51565, __tree_const_iterator_u8_7503};
use crate::lib::__utility::empty::__empty;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_92459, __Cr_array_b7f31};
use crate::lib::set::set_u8;
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{BitField_bool_2_1, base_kShift_e82a8};
use crate::src::base::container_utils::{
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_1a108,
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608,
    base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int32T, PhiMachineRepresentationOf, PhiMachineRepresentationOf_UintPtrT, RawPtrT, SloppyTNode, TNode,
    TNode_Number, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, WordT,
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
use crate::src::copies::lib::__functional::function::swap_void;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id};
use crate::src::handles::handles::Handle;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToByteSize, ElementsKindToShiftSize, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND,
    IsDoubleElementsKind, IsRabGsabTypedArrayElementsKind,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::SetOncePointer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

// For TNode types.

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
    /// Constructs a GraphAssembler. If {schedule} is not null, the graph assembler
    /// will maintain the schedule as it updates blocks.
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
        __Cr_optional_function_fn_e5b47::__Cr_ctor_optional_function_fn_ref_b60c3(
            &raw mut (*this).node_changed_callback_,
            node_changed_callback,
        );
        (*this).inline_reducers_ = ZoneVector::<*mut Reducer>::new(zone);
        (*this).inline_reductions_blocked_ = false;
        (*this).loop_nesting_level_ = 0;
        (*this).loop_headers_ = ZoneVector::<*mut *mut Node>::new(zone);
        (*this).mark_loop_exits_ = mark_loop_exits;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const GraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_function_fn_e5b47::__Cr_dtor_f8e47(&raw mut (*this).node_changed_callback_);
    }

    /// Value creation.
    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::IntPtrConstant(Self::mcgraph(this), value))
    }

    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> TNode<UintPtrT> {
        TNode::<UintPtrT>::UncheckedCast(MachineGraph::UintPtrConstant(Self::mcgraph(this), value))
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        Self::AddClonedNode(this, MachineGraph::Int32Constant(Self::mcgraph(this), value))
    }

    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> TNode<Uint32T> {
        TNode::<Uint32T>::UncheckedCast(MachineGraph::Uint32Constant(Self::mcgraph(this), value))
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
    pub unsafe fn SmiConstant(this: *mut Self, value: i32) -> TNode<Smi> {
        TNode::<Smi>::UncheckedCast(GraphAssembler::AddClonedNode(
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
    pub unsafe fn HeapConstant(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        TNode::<HeapObject>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::HeapConstantNoHole(Self::jsgraph(this), object),
        ))
    }

    pub unsafe fn Constant(this: *mut Self, ref_: ObjectRef) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(GraphAssembler::AddClonedNode(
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
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
    pub unsafe fn AllocateInOldGenerationStubConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::AllocateInOldGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn AllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::AllocateInYoungGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn BigIntMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::BigIntMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn BooleanMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::BooleanMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ContextCellMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ContextCellMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn EmptyStringConstant(this: *mut Self) -> TNode<String_> {
        TNode::<String_>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::EmptyStringConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ExternalObjectMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ExternalObjectMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FalseConstant(this: *mut Self) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FixedArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FixedArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn FixedDoubleArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::FixedDoubleArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn HeapNumberMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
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

    pub unsafe fn NoContextConstant(this: *mut Self) -> TNode<Object> {
        TNode::<Object>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::NoContextConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn NullConstant(this: *mut Self) -> TNode<Null> {
        TNode::<Null>::UncheckedCast(GraphAssembler::AddClonedNode(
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

    pub unsafe fn PlainPrimitiveToNumberBuiltinConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::PlainPrimitiveToNumberBuiltinConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn TheHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn ToNumberBuiltinConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::ToNumberBuiltinConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn TrueConstant(this: *mut Self) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn UndefinedConstant(this: *mut Self) -> TNode<Undefined> {
        TNode::<Undefined>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WasmAllocateInOldGenerationStubConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::WasmAllocateInOldGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WasmAllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode<InstructionStream> {
        TNode::<InstructionStream>::UncheckedCast(GraphAssembler::AddClonedNode(
            this as *mut GraphAssembler,
            JSGraph::WasmAllocateInYoungGenerationStubConstant(Self::jsgraph(this)).to_Node_ptr(),
        ))
    }

    pub unsafe fn WeakFixedArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(GraphAssembler::AddClonedNode(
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

    pub unsafe fn IsAllocateInOldGenerationStub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::AllocateInOldGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsAllocateInYoungGenerationStub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::AllocateInYoungGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsBigIntMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::BigIntMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsBooleanMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::BooleanMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsContextCellMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::ContextCellMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsEmptyString(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<String_>(Self::EmptyStringConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsExternalObjectMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::ExternalObjectMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsFalse(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Boolean>(Self::FalseConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsFixedArrayMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::FixedArrayMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsFixedDoubleArrayMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::FixedDoubleArrayMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsHeapNumberMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::HeapNumberMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsMinusOne(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(Self::MinusOneConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsNaN(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(Self::NaNConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsNoContext(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(Self::ReferenceEqual(this, value, Self::NoContextConstant(this)).to_Node_ptr())
    }

    pub unsafe fn IsNull(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Null>(Self::NullConstant(this))).to_Node_ptr(),
        )
    }

    pub unsafe fn IsOne(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(Self::OneConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsPlainPrimitiveToNumberBuiltin(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::PlainPrimitiveToNumberBuiltinConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsTheHole(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Hole>(Self::TheHoleConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsToNumberBuiltin(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::ToNumberBuiltinConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsTrue(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Boolean>(Self::TrueConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsUndefined(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Undefined>(Self::UndefinedConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsWasmAllocateInOldGenerationStub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::WasmAllocateInOldGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsWasmAllocateInYoungGenerationStub(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<InstructionStream>(Self::WasmAllocateInYoungGenerationStubConstant(this)),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn IsWeakFixedArrayMap(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(this, value, TNode::<Object>::new_T::<Map>(Self::WeakFixedArrayMapConstant(this)))
                .to_Node_ptr(),
        )
    }

    pub unsafe fn IsZero(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        TNode::<Boolean>::UncheckedCast(
            Self::ReferenceEqual(
                this,
                value,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(Self::ZeroConstant(this)),
            )
            .to_Node_ptr(),
        )
    }
}

impl GraphAssembler {
    pub unsafe fn BitcastFloat32ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::BitcastFloat32ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::BitcastFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastInt32ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::BitcastInt32ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn BitcastInt64ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::BitcastInt64ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToUint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToUint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeFloat64ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeFloat64ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt32ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeInt64ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeInt64ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeUint32ToFloat64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeUint32ToFloat64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn ChangeUint32ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::ChangeUint32ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64Abs(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64ExtractHighWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64ExtractLowWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64ExtractLowWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Float64SilenceNaN(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64SilenceNaN(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn RoundFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::RoundFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn RoundInt32ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::RoundInt32ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToFloat32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TruncateFloat64ToFloat32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToWord32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToInt32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToInt32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToInt64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToInt64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToUint32(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToUint32(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn TryTruncateFloat64ToUint64(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TryTruncateFloat64ToUint64(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Word32ReverseBytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Word32ReverseBytes(Self::machine(this)),
                input,
            ),
        )
    }

    pub unsafe fn Word64ReverseBytes(this: *mut Self, input: *mut Node) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
        left: SloppyTNode<Int32T>,
        right: SloppyTNode<Int32T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Int32T>(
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
        left: SloppyTNode<Uint32T>,
        right: SloppyTNode<Uint32T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Uint32T>(
                Self::graph(this),
                MachineOperatorBuilder::Uint32LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint32LessThanOrEqual(
        this: *mut Self,
        left: SloppyTNode<Uint32T>,
        right: SloppyTNode<Uint32T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Uint32T>(
                Self::graph(this),
                MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint64LessThan(
        this: *mut Self,
        left: SloppyTNode<Uint64T>,
        right: SloppyTNode<Uint64T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Uint64T>(
                Self::graph(this),
                MachineOperatorBuilder::Uint64LessThan(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Uint64LessThanOrEqual(
        this: *mut Self,
        left: SloppyTNode<Uint64T>,
        right: SloppyTNode<Uint64T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Uint64T>(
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

    pub unsafe fn Word32And(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::AddNode_534::<Word32T>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::Word32And(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Equal(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<BoolT> {
        Self::AddNode_534::<BoolT>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Word32T>(
                Self::graph(this),
                MachineOperatorBuilder::Word32Equal(Self::machine(this)),
                left,
                right,
            ),
        )
    }

    pub unsafe fn Word32Or(this: *mut Self, left: SloppyTNode<Word32T>, right: SloppyTNode<Word32T>) -> TNode<Word32T> {
        Self::AddNode_534::<Word32T>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Word32T>(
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

    pub unsafe fn Word32Shr(
        this: *mut Self,
        left: SloppyTNode<Word32T>,
        right: SloppyTNode<Word32T>,
    ) -> TNode<Word32T> {
        Self::AddNode_534::<Word32T>(
            this,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_1db1f::<Word32T>(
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

    pub unsafe fn UintPtrLessThan(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<BoolT> {
        if kSystemPointerSize == 8 {
            Self::Uint64LessThan(
                this,
                SloppyTNode::<Uint64T>::internal_new_T_456_79adf(TNode::<Uint64T>::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode::<Uint64T>::internal_new_T_456_79adf(TNode::<Uint64T>::UncheckedCast(right.to_Node_ptr())),
            )
        } else {
            Self::Uint32LessThan(
                this,
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(TNode::<Uint32T>::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(TNode::<Uint32T>::UncheckedCast(right.to_Node_ptr())),
            )
        }
    }

    pub unsafe fn UintPtrLessThanOrEqual(
        this: *mut Self,
        left: TNode<UintPtrT>,
        right: TNode<UintPtrT>,
    ) -> TNode<BoolT> {
        if kSystemPointerSize == 8 {
            Self::Uint64LessThanOrEqual(
                this,
                SloppyTNode::<Uint64T>::internal_new_T_456_79adf(TNode::<Uint64T>::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode::<Uint64T>::internal_new_T_456_79adf(TNode::<Uint64T>::UncheckedCast(right.to_Node_ptr())),
            )
        } else {
            Self::Uint32LessThanOrEqual(
                this,
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(TNode::<Uint32T>::UncheckedCast(left.to_Node_ptr())),
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(TNode::<Uint32T>::UncheckedCast(right.to_Node_ptr())),
            )
        }
    }

    pub unsafe fn UintPtrAdd(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if kSystemPointerSize == 8 {
            TNode::<UintPtrT>::UncheckedCast(Self::Int64Add(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode::<UintPtrT>::UncheckedCast(Self::Int32Add(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn UintPtrSub(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if kSystemPointerSize == 8 {
            TNode::<UintPtrT>::UncheckedCast(Self::Int64Sub(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode::<UintPtrT>::UncheckedCast(Self::Int32Sub(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn UintPtrDiv(this: *mut Self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        if kSystemPointerSize == 8 {
            TNode::<UintPtrT>::UncheckedCast(Self::Uint64Div(this, left.to_Node_ptr(), right.to_Node_ptr()))
        } else {
            TNode::<UintPtrT>::UncheckedCast(Self::Uint32Div(this, left.to_Node_ptr(), right.to_Node_ptr()))
        }
    }

    pub unsafe fn ChangeUint32ToUintPtr(this: *mut Self, value: SloppyTNode<Uint32T>) -> TNode<UintPtrT> {
        if kSystemPointerSize == 8 {
            TNode::<UintPtrT>::UncheckedCast(Self::ChangeUint32ToUint64(this, value.base.to_Node_ptr()))
        } else {
            TNode::<UintPtrT>::UncheckedCast(value.base.to_Node_ptr())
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
        Self::Word32Equal(this, SloppyTNode::<Word32T>::new(left), SloppyTNode::<Word32T>::new(right)).to_Node_ptr()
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
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64RoundTruncate(Self::machine(this)).op(),
                value,
            ),
        )
    }

    pub unsafe fn TruncateFloat64ToInt64(this: *mut Self, value: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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

    pub unsafe fn LoadMap(this: *mut Self, object: TNode<HeapObject>) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(Self::LoadField(
            this,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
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

    pub unsafe fn LoadElementsKind(this: *mut Self, map: TNode<Map>) -> TNode<Uint32T> {
        let bit_field2 = Self::EnterMachineGraph::<Uint8T, Uint8T>(
            this,
            Self::LoadField_TNode_HeapObject::<Uint8T>(
                this,
                &AccessBuilder::ForMapBitField2(),
                TNode::<HeapObject>::new_T::<Map>(map),
            ),
            UseInfo::TruncatingWord32(),
        );
        TNode::<Uint32T>::UncheckedCast(
            GraphAssembler::Word32Shr(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::internal_new_T_456_79adf(TNode::<Word32T>::UncheckedCast(
                    bit_field2.to_Node_ptr(),
                )),
                SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                    this as *mut GraphAssembler,
                    base_kShift_e82a8 as u32,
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
    pub unsafe fn LoadMap(this: *mut Self, object: *mut Node) -> TNode<Map> {
        let map_word = Self::Load(
            this,
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map_) as i32 - kHeapObjectTag,
        );
        TNode::<Map>::UncheckedCast(map_word)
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
        object: TNode<HeapObject>,
        index: TNode_Number,
        value: TNode<Object>,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_TNode_Number_T_Effect_Control_70::<HeapObject, Object>(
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

    pub unsafe fn StringLength(this: *mut Self, string: TNode<String_>) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<String_>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
                string,
            ),
        )
    }

    pub unsafe fn ReferenceEqual(this: *mut Self, lhs: TNode<Object>, rhs: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberEqual(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberMin(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberMin(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberMax(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberMax(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberAdd(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberSubtract(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberSubtract(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberLessThan(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberLessThanOrEqual(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberShiftRightLogical(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberShiftRightLogical(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberBitwiseAnd(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn NumberBitwiseOr(this: *mut Self, lhs: TNode_Number, rhs: TNode_Number) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
            this as *mut GraphAssembler,
            TFGraph::compiler_NewNode_Operator_ptr_T_T_70_92d01::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberBitwiseOr(Self::simplified(this)),
                lhs,
                rhs,
            ),
        )
    }

    pub unsafe fn StringSubstring(
        this: *mut Self,
        string: TNode<String_>,
        from: TNode_Number,
        to: TNode_Number,
    ) -> TNode<String_> {
        GraphAssembler::AddNode_534::<String_>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_TNode_Number_T_Effect_Control_70::<
                String_,
                internal_Union_e13b5<Smi, HeapNumber>,
            >(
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

    pub unsafe fn ObjectIsCallable(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsCallable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ObjectIsSmi(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ObjectIsUndetectable(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ObjectIsUndetectable(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn BooleanNot(this: *mut Self, cond: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
        cond: TNode<Word32T>,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<Word32T>(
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
        context: TNode<Object>,
        new_value: TNode<Object>,
        index: i32,
        frame_state: FrameState,
    ) {
        GraphAssembler::AddNode_534::<Object>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object::<Object>(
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

    pub unsafe fn NumberIsFloat64Hole(this: *mut Self, value: TNode_Number) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::NumberIsFloat64Hole(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ToBoolean(this: *mut Self, value: TNode<Object>) -> TNode<Boolean> {
        GraphAssembler::AddNode_534::<Boolean>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<Object>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
                value,
            ),
        )
    }

    pub unsafe fn ConvertTaggedHoleToUndefined(this: *mut Self, value: TNode<Object>) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<Object>(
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
        array: TNode<JSArray>,
        elements: TNode<FixedArrayBase>,
        index_needed: TNode_Number,
        old_length: TNode_Number,
    ) -> TNode<FixedArrayBase> {
        let mode: GrowFastElementsMode = if IsDoubleElementsKind(kind) {
            grow_fast_elements_mode::kDoubleElements
        } else {
            grow_fast_elements_mode::kSmiOrObjectElements
        };
        GraphAssembler::AddNode_534::<FixedArrayBase>(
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

    pub unsafe fn DoubleArrayMax(this: *mut Self, array: TNode<JSArray>) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<JSArray>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::DoubleArrayMax(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn DoubleArrayMin(this: *mut Self, array: TNode<JSArray>) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_Effect_Control_70::<JSArray>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::DoubleArrayMin(Self::simplified(this)),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StringCharCodeAt(this: *mut Self, string: TNode<String_>, position: TNode_Number) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_T_Effect_Control_70::<String_, internal_Union_e13b5<Smi, HeapNumber>>(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringCharCodeAt(Self::simplified(this)),
                string,
                position,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StringFromSingleCharCode(this: *mut Self, code: TNode_Number) -> TNode<String_> {
        GraphAssembler::AddNode_534::<String_>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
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
    pub candidates_: set_u8,
}

impl rt::Destroy for ArrayBufferViewAccessBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayBufferViewAccessBuilder) { ArrayBufferViewAccessBuilder::dtor(this) }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_u8::__Cr_dtor_92975(&raw mut (*this).candidates_); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        assembler: *mut JSGraphAssembler,
        instance_type: InstanceType,
        candidates: *mut set_u8,
    ) {
        (*this).assembler_ = assembler;
        (*this).instance_type_ = instance_type;
        set_u8::ctor_T(&raw mut (*this).candidates_, candidates);
        // TODO(v8:11111): Optimize for JS_RAB_GSAB_DATA_VIEW_TYPE too.
    }

    #[inline]
    pub unsafe fn maybe_rab_gsab(this: *const Self) -> bool {
        if set_u8::__Cr_empty_const_bcfa1(&raw const (*this).candidates_) {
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
    pub unsafe fn TryComputeStaticElementShift(this: *mut Self) -> __Cr_optional_15d95<i32> {
        if (*this).instance_type_ == instance_types::JS_DATA_VIEW_TYPE {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0);
        }
        if set_u8::__Cr_empty_const_bcfa1(&raw const (*this).candidates_) {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        let shift = ElementsKindToShiftSize(*__tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(
            &set_u8::__Cr_begin_23251::<__Cr___tree_node_51565<u8>>(&raw mut (*this).candidates_),
        ));
        if !base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608(
            &raw const (*this).candidates_,
            &ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda { shift },
        ) {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(shift)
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
    pub unsafe fn TryComputeStaticElementSize(this: *mut Self) -> __Cr_optional_15d95<i32> {
        if (*this).instance_type_ == instance_types::JS_DATA_VIEW_TYPE {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(1);
        }
        if set_u8::__Cr_empty_const_bcfa1(&raw const (*this).candidates_) {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        let size = ElementsKindToByteSize(*__tree_const_iterator_u8_7503::__Cr_op_deref_const_d92db(
            &set_u8::__Cr_begin_23251::<__Cr___tree_node_51565<u8>>(&raw mut (*this).candidates_),
        ));
        if !base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d(
            &raw const (*this).candidates_,
            &ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda { size },
        ) {
            return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(size)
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
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler_;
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
        let bitfield = JSGraphAssembler::EnterMachineGraph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::LoadField_TNode_HeapObject::<Word32T>(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsBackedByRab,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::LoadField_TNode_HeapObject::<HeapObject>(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
        );
        // Compute the element size.
        let mut size_opt = Self::TryComputeStaticElementSize(this);
        let mut element_size: TNode<Uint32T> = if size_opt.__Cr_to_bool_const_b2e93() {
            GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut size_opt) as u32,
            )
        } else {
            let typed_array_map = JSGraphAssembler::LoadField_TNode_HeapObject::<Map>(
                a,
                &AccessBuilder::ForMap(kNoWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
            );
            let elements_kind = JSGraphAssembler::LoadElementsKind(a, typed_array_map);
            JSGraphAssembler::LookupByteSizeForElementsKind(a, elements_kind)
        };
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
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), a, length_tracking_bit);
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_f0f51(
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
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_311f6(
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
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_629 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        let mut size_opt = ArrayBufferViewAccessBuilder::TryComputeStaticElementSize((*this).this_);
        if size_opt.__Cr_to_bool_const_b2e93() {
            GraphAssembler::UintPtrDiv(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::UintPtrConstant(
                    (*this).a as *mut GraphAssembler,
                    *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut size_opt) as usize,
                ),
            )
        } else {
            let typed_array_map = JSGraphAssembler::LoadField_TNode_HeapObject::<Map>(
                (*this).a,
                &AccessBuilder::ForMap(kNoWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            );
            let elements_kind = JSGraphAssembler::LoadElementsKind((*this).a, typed_array_map);
            let element_size = JSGraphAssembler::LookupByteSizeForElementsKind((*this).a, elements_kind);
            GraphAssembler::UintPtrDiv(
                (*this).a as *mut GraphAssembler,
                byte_length,
                GraphAssembler::ChangeUint32ToUintPtr(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Uint32T>::internal_new_T_456_79adf(element_size),
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_678 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_678 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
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
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        let byte_length: TNode<UintPtrT> = {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::UintPtrAdd((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_8869d(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
                            unchecked_byte_length: &raw mut unchecked_byte_length,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_f1149(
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
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(*(*this).element_size),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
    pub unchecked_byte_length: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_700 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub buffer: *mut TNode<HeapObject>,
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_700 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                    JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(
                        t_1.live(),
                        {
                            __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_f982b(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                    element_size: (*this).element_size,
                                },
                            );
                            t_2.live()
                        },
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_244ec(
                            t_3.p(),
                            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::UintPtrDiv(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::ChangeUint32ToUintPtr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(*(*this).element_size),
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
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_724 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_724 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_T::<Object>(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::Get()).kJSArrayBufferViewByteLengthType,
                JSGraphAssembler::JSCallRuntime1(
                    (*this).a,
                    Runtime::kGrowableSharedArrayBufferByteLength,
                    TNode::<Object>::new_T::<HeapObject>(*(*this).buffer),
                    *(*this).context,
                    __Cr_optional_15d95::<FrameState>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoWrite),
                ),
            )
            .to_Node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::EnterMachineGraph::<internal_Union_e13b5<Smi, HeapNumber>, UintPtrT>(
            (*this).a,
            temp,
            UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                    JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(
                        t_1.live(),
                        {
                            __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_1f5e1(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                    element_size: (*this).element_size,
                                },
                            );
                            t_2.live()
                        },
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_3a19f(
                            t_3.p(),
                            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
    pub element_size: *mut TNode<Uint32T>,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        // length = floor((byte_length - byte_offset) / element_size)
        GraphAssembler::UintPtrDiv(
            (*this).a as *mut GraphAssembler,
            GraphAssembler::UintPtrSub((*this).a as *mut GraphAssembler, *(*this).byte_length, *(*this).byte_offset),
            GraphAssembler::ChangeUint32ToUintPtr(
                (*this).a as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::internal_new_T_456_79adf(*(*this).element_size),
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
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_752 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub RabTracking: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    pub GsabTracking: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_752 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_UintPtrT }>(
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_1278c(
                        t_2.p(),
                        *(*this).RabTracking,
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_d4622(
                        t_3.p(),
                        *(*this).GsabTracking,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildLength_Lambda_758 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    pub GsabFixedOrNormal: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
}

impl ArrayBufferViewAccessBuilder_BuildLength_Lambda_758 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_UintPtrT }>(
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_a258e(
                        t_2.p(),
                        *(*this).RabFixed,
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_81c6d(
                        t_3.p(),
                        *(*this).GsabFixedOrNormal,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn BuildByteLength(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
        mut context: TNode<Context>,
    ) -> TNode<UintPtrT> {
        let a = (*this).assembler_;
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
        let bitfield = JSGraphAssembler::EnterMachineGraph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::LoadField_TNode_HeapObject::<Word32T>(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let mut backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsBackedByRab,
            )),
        );
        // Load the underlying buffer.
        let mut buffer = JSGraphAssembler::LoadField_TNode_HeapObject::<HeapObject>(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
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
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), a, length_tracking_bit);
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_55538(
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
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_049d0(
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
    pub view: *mut TNode<JSArrayBufferView>,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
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
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                TNode::<Word32T>::new_T::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                    (*this).a as *mut GraphAssembler,
                    GraphAssembler::UintPtrAdd((*this).a as *mut GraphAssembler, byte_offset, unchecked_byte_length),
                    underlying_byte_length,
                )),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_c83e9(
                        t_2.p(),
                        ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814 {
                            unchecked_byte_length: &raw mut unchecked_byte_length,
                        },
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_f23eb(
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
    pub unchecked_byte_length: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> { *(*this).unchecked_byte_length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815 {
    pub a: *mut JSGraphAssembler,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub a: *mut JSGraphAssembler,
    pub view: *mut TNode<JSArrayBufferView>,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819 {
    #[inline]
    pub unsafe fn call(this: *const Self, byte_size: TNode<UintPtrT>) -> TNode<UintPtrT> {
        let mut shift_opt = ArrayBufferViewAccessBuilder::TryComputeStaticElementShift((*this).this_);
        if shift_opt.__Cr_to_bool_const_b2e93() {
            let all_bits: usize = usize::MAX;
            if *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut shift_opt) == 0 {
                return byte_size;
            }
            return TNode::<UintPtrT>::UncheckedCast(GraphAssembler::WordAnd(
                (*this).a as *mut GraphAssembler,
                byte_size.to_Node_ptr(),
                GraphAssembler::UintPtrConstant(
                    (*this).a as *mut GraphAssembler,
                    all_bits.wrapping_shl(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut shift_opt) as u32),
                )
                .to_Node_ptr(),
            ));
        }
        let typed_array_map = JSGraphAssembler::LoadField_TNode_HeapObject::<Map>(
            (*this).a,
            &AccessBuilder::ForMap(kNoWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
        );
        let elements_kind = JSGraphAssembler::LoadElementsKind((*this).a, typed_array_map);
        let element_shift = JSGraphAssembler::LookupByteShiftForElementsKind((*this).a, elements_kind);
        TNode::<UintPtrT>::UncheckedCast(GraphAssembler::WordShl(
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
    pub buffer: *mut TNode<HeapObject>,
    pub view: *mut TNode<JSArrayBufferView>,
    pub a: *mut JSGraphAssembler,
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let mut byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferByteLength(),
            *(*this).buffer,
            &UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                    JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(
                        t_1.live(),
                        {
                            __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_54228(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
                                    RoundDownToElementSize: (*this).RoundDownToElementSize,
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                },
                            );
                            t_2.live()
                        },
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_6952e(
                            t_3.p(),
                            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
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
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860 {
    pub a: *mut JSGraphAssembler,
    pub buffer: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        let temp = TNode_Number::UncheckedCast(
            GraphAssembler::TypeGuard_T::<Object>(
                (*this).a as *mut GraphAssembler,
                (*TypeCache::Get()).kJSArrayBufferViewByteLengthType,
                JSGraphAssembler::JSCallRuntime1(
                    (*this).a,
                    Runtime::kGrowableSharedArrayBufferByteLength,
                    TNode::<Object>::new_T::<HeapObject>(*(*this).buffer),
                    *(*this).context,
                    __Cr_optional_15d95::<FrameState>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoWrite),
                ),
            )
            .to_Node_ptr(),
        );
        let mut byte_length = JSGraphAssembler::EnterMachineGraph::<internal_Union_e13b5<Smi, HeapNumber>, UintPtrT>(
            (*this).a,
            temp,
            UseInfo::Word(),
        );
        let mut byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        {
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
            JSGraphAssembler::MachineSelectIf_UintPtrT(
                t_1.p(),
                (*this).a,
                GraphAssembler::Word32And(
                    (*this).a as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_length,
                        GraphAssembler::UintPtrConstant(
                            (*this).a as *mut GraphAssembler,
                            JSArrayBuffer::kMaxByteLength,
                        ),
                    )),
                    SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThanOrEqual(
                        (*this).a as *mut GraphAssembler,
                        byte_offset,
                        byte_length,
                    )),
                ),
            );
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<
                { PhiMachineRepresentationOf_UintPtrT },
            >(JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::ExpectTrue(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                    JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(
                        t_1.live(),
                        {
                            __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_e5daf(
                                t_2.p(),
                                ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
                                    RoundDownToElementSize: (*this).RoundDownToElementSize,
                                    a: (*this).a,
                                    byte_length: &raw mut byte_length,
                                    byte_offset: &raw mut byte_offset,
                                },
                            );
                            t_2.live()
                        },
                    ),
                    {
                        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_16620(
                            t_3.p(),
                            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881 { a: (*this).a },
                        );
                        t_3.live()
                    },
                ),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
    pub RoundDownToElementSize: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_819,
    pub a: *mut JSGraphAssembler,
    pub byte_length: *mut TNode<UintPtrT>,
    pub byte_offset: *mut TNode<UintPtrT>,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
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
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        GraphAssembler::UintPtrConstant((*this).a as *mut GraphAssembler, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub RabTracking: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    pub GsabTracking: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_UintPtrT }>(
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_1ea46(
                        t_2.p(),
                        *(*this).RabTracking,
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_ae89f(
                        t_3.p(),
                        *(*this).GsabTracking,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893 {
    pub a: *mut JSGraphAssembler,
    pub backed_by_rab_bit: *mut TNode<Word32T>,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    pub GsabFixedOrNormal: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
}

impl ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UintPtrT> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<UintPtrT>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<UintPtrT>>);
        JSGraphAssembler::MachineSelectIf_UintPtrT(t_1.p(), (*this).a, *(*this).backed_by_rab_bit);
        JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_UintPtrT }>(
            JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Else_function_fn_ref_544e9(
                JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_Then_function_fn_ref_64c27(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_120aa(
                        t_2.p(),
                        *(*this).RabFixed,
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_ctor_Lambda_void_Lambda_647_a37a1(
                        t_3.p(),
                        *(*this).GsabFixedOrNormal,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn BuildDetachedOrOutOfBoundsCheck(
        this: *mut Self,
        mut view: TNode<JSArrayBufferView>,
    ) -> TNode<Word32T> {
        let a = (*this).assembler_;
        // Load the underlying buffer and its bitfield.
        let mut buffer = JSGraphAssembler::LoadField_TNode_HeapObject::<HeapObject>(
            a,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
        );
        // Mask the detached bit.
        let mut detached_bit = JSGraphAssembler::ArrayBufferDetachedBit(a, buffer);
        // If we statically know we cannot have rab/gsab backed, we are done here.
        if !Self::maybe_rab_gsab(this) {
            return detached_bit;
        }
        // Otherwise, we need to generate the checks for the view's bitfield.
        let bitfield = JSGraphAssembler::EnterMachineGraph::<Word32T, Word32T>(
            a,
            JSGraphAssembler::LoadField_TNode_HeapObject::<Word32T>(
                a,
                &AccessBuilder::ForJSArrayBufferViewBitField(),
                TNode::<HeapObject>::new_T::<JSArrayBufferView>(view),
            ),
            UseInfo::TruncatingWord32(),
        );
        let mut length_tracking_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                a as *mut GraphAssembler,
                JSArrayBufferView::kIsLengthTracking,
            )),
        );
        let backed_by_rab_bit = GraphAssembler::Word32And(
            a as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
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
            rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Word32T, Word32T>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Word32T>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Word32T>>);
            JSGraphAssembler::MachineSelectIf_Word32T(t_1.p(), a, backed_by_rab_bit);
            JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf }>(
                JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Else_function_fn_ref_5da82(
                    JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Then_function_fn_ref_b8e71(t_1.live(), {
                        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_ctor_Lambda_void_Lambda_647_6128d(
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
                        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_ctor_Lambda_void_Lambda_647_6f9a9(
                            t_3.p(),
                            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
                                detached_bit: &raw mut detached_bit,
                            },
                        );
                        t_3.live()
                    },
                ),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927 {
    pub this_: *mut ArrayBufferViewAccessBuilder,
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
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
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(*(*this).detached_bit),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThan(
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
    pub view: *mut TNode<JSArrayBufferView>,
    pub buffer: *mut TNode<HeapObject>,
    pub a: *mut JSGraphAssembler,
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        let unchecked_byte_length = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteLength(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
            &UseInfo::Word(),
        );
        let byte_offset = ArrayBufferViewAccessBuilder::MachineLoadField_UintPtrT(
            (*this).this_,
            &AccessBuilder::ForJSArrayBufferViewByteOffset(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(*(*this).view),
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
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(*(*this).detached_bit),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::UintPtrLessThan(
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
    pub length_tracking_bit: *mut TNode<Word32T>,
    pub RabLengthTracking: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    pub RabFixed: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> {
        rt::temp!(t_1, JSGraphAssembler_IfBuilder1<Word32T, Word32T>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<Word32T>>);
        rt::temp!(t_3, __Cr_function_7c2b3<TNode<Word32T>>);
        JSGraphAssembler::MachineSelectIf_Word32T(t_1.p(), (*this).a, *(*this).length_tracking_bit);
        JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf }>(
            JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Else_function_fn_ref_5da82(
                JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_Then_function_fn_ref_b8e71(t_1.live(), {
                    __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_ctor_Lambda_void_Lambda_647_f42bc(
                        t_2.p(),
                        *(*this).RabLengthTracking,
                    );
                    t_2.live()
                }),
                {
                    __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_ctor_Lambda_void_Lambda_647_3eb86(
                        t_3.p(),
                        *(*this).RabFixed,
                    );
                    t_3.live()
                },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
    pub detached_bit: *mut TNode<Word32T>,
}

impl ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Word32T> { *(*this).detached_bit }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn MachineLoadField_UintPtrT(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode<HeapObject>,
        use_info: *const UseInfo,
    ) -> TNode<UintPtrT> {
        JSGraphAssembler::EnterMachineGraph::<UintPtrT, UintPtrT>(
            (*this).assembler_,
            JSGraphAssembler::LoadField_TNode_HeapObject::<UintPtrT>((*this).assembler_, access, object),
            *use_info,
        )
    }
}

impl JSGraphAssembler {
    /// Computes the byte length for a given {array_buffer_view}. If the set of
    /// possible ElementsKinds is known statically pass as
    /// {elements_kinds_candidates} to allow the assembler to generate more
    /// efficient code. Pass an empty {elements_kinds_candidates} to generate code
    /// that is generic enough to handle all ElementsKinds.
    pub unsafe fn ArrayBufferViewByteLength(
        this: *mut Self,
        array_buffer_view: TNode<JSArrayBufferView>,
        instance_type: InstanceType,
        elements_kinds_candidates: *mut set_u8,
        context: TNode<Context>,
    ) -> TNode_Number {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_u8);
            set_u8::ctor_T(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(builder, this, instance_type, t_1.live());
        }
        let _builder = rt::guard(builder);
        Self::ExitMachineGraph::<UintPtrT, internal_Union_e13b5<Smi, HeapNumber>>(
            this,
            ArrayBufferViewAccessBuilder::BuildByteLength(builder, array_buffer_view, context),
            MachineType::PointerRepresentation(),
            (*TypeCache::Get()).kJSArrayBufferByteLengthType,
        )
    }

    /// Load just the detached bit on a TypedArray or DataView. For the full
    /// detached and out-of-bounds check on TypedArrays, please use
    /// CheckIfTypedArrayWasDetachedOrOutOfBounds.
    pub unsafe fn ArrayBufferDetachedBit(this: *mut Self, buffer: TNode<HeapObject>) -> TNode<Word32T> {
        let bitfield = Self::EnterMachineGraph::<Word32T, Word32T>(
            this,
            Self::LoadField_TNode_HeapObject::<Word32T>(this, &AccessBuilder::ForJSArrayBufferBitField(), buffer),
            UseInfo::TruncatingWord32(),
        );
        GraphAssembler::Word32And(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(bitfield),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                this as *mut GraphAssembler,
                BitField_bool_2_1::base_kMask_79836,
            )),
        )
    }

    pub unsafe fn ArrayBufferViewDetachedBit(
        this: *mut Self,
        array_buffer_view: TNode<JSArrayBufferView>,
    ) -> TNode<Word32T> {
        let buffer = Self::LoadField_TNode_HeapObject::<HeapObject>(
            this,
            &AccessBuilder::ForJSArrayBufferViewBuffer(),
            TNode::<HeapObject>::new_T::<JSArrayBufferView>(array_buffer_view),
        );
        Self::ArrayBufferDetachedBit(this, buffer)
    }

    /// Computes the length for a given {typed_array}. If the set of possible
    /// ElementsKinds is known statically pass as {elements_kinds_candidates} to
    /// allow the assembler to generate more efficient code. Pass an empty
    /// {elements_kinds_candidates} to generate code that is generic enough to
    /// handle all ElementsKinds.
    pub unsafe fn TypedArrayLength(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: *mut set_u8,
        context: TNode<Context>,
    ) -> TNode_Number {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_u8);
            set_u8::ctor_T(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(builder, this, instance_types::JS_TYPED_ARRAY_TYPE, t_1.live());
        }
        let _builder = rt::guard(builder);
        Self::ExitMachineGraph::<UintPtrT, internal_Union_e13b5<Smi, HeapNumber>>(
            this,
            ArrayBufferViewAccessBuilder::BuildLength(
                builder,
                TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(typed_array),
                context,
            ),
            MachineType::PointerRepresentation(),
            (*TypeCache::Get()).kJSTypedArrayLengthType,
        )
    }

    /// Performs the full detached check. This includes fixed-length RABs whos
    /// underlying buffer has been shrunk OOB.
    pub unsafe fn CheckIfTypedArrayWasDetachedOrOutOfBounds(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
        elements_kinds_candidates: *mut set_u8,
        feedback: *const FeedbackSource,
    ) {
        rt::local!(builder, ArrayBufferViewAccessBuilder);
        {
            rt::temp!(t_1, set_u8);
            set_u8::ctor_T(t_1.p(), elements_kinds_candidates);
            ArrayBufferViewAccessBuilder::ctor(builder, this, instance_types::JS_TYPED_ARRAY_TYPE, t_1.live());
        }
        let _builder = rt::guard(builder);
        let detached_check = ArrayBufferViewAccessBuilder::BuildDetachedOrOutOfBoundsCheck(
            builder,
            TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(typed_array),
        );
        let is_not_detached = Self::ExitMachineGraph::<BoolT, Boolean>(
            this,
            GraphAssembler::Word32Equal(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::internal_new_T_456_79adf(detached_check),
                SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<Uint32T>(GraphAssembler::Uint32Constant(
                    this as *mut GraphAssembler,
                    0,
                )),
            ),
            machine_representation::kBit,
            Type::Boolean(),
        );
        Self::CheckIf(this, is_not_detached.to_Node_ptr(), deoptimize_reason::kArrayBufferWasDetached, feedback);
    }

    pub unsafe fn LookupByteShiftForElementsKind(this: *mut Self, elements_kind: TNode<Uint32T>) -> TNode<Uint32T> {
        let mut index = GraphAssembler::ChangeUint32ToUintPtr(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Sub(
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
        index = TNode::<UintPtrT>::UncheckedCast(GraphAssembler::WordAnd(
            this as *mut GraphAssembler,
            index.to_Node_ptr(),
            GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, table_size - 1).to_Node_ptr(),
        ));
        let shift_table = TNode::<RawPtrT>::UncheckedCast(GraphAssembler::ExternalConstant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts(),
        ));
        TNode::<Uint32T>::new_T::<Uint8T>(TNode::<Uint8T>::UncheckedCast(GraphAssembler::Load_Node_ptr(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            shift_table.to_Node_ptr(),
            index.to_Node_ptr(),
        )))
    }

    pub unsafe fn LookupByteSizeForElementsKind(this: *mut Self, elements_kind: TNode<Uint32T>) -> TNode<Uint32T> {
        let mut index = GraphAssembler::ChangeUint32ToUintPtr(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Sub(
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
        index = TNode::<UintPtrT>::UncheckedCast(GraphAssembler::WordAnd(
            this as *mut GraphAssembler,
            index.to_Node_ptr(),
            GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, table_size - 1).to_Node_ptr(),
        ));
        let size_table = TNode::<RawPtrT>::UncheckedCast(GraphAssembler::ExternalConstant(
            this as *mut GraphAssembler,
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes(),
        ));
        TNode::<Uint32T>::new_T::<Uint8T>(TNode::<Uint8T>::UncheckedCast(GraphAssembler::Load_Node_ptr(
            this as *mut GraphAssembler,
            MachineType::Uint8(),
            size_table.to_Node_ptr(),
            index.to_Node_ptr(),
        )))
    }

    pub unsafe fn JSCallRuntime1(
        this: *mut Self,
        mut function_id: Runtime_FunctionId,
        mut arg0: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: __Cr_optional_15d95<FrameState>,
        mut properties: Flags<u8>,
    ) -> TNode<Object> {
        rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_0852a(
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
    pub frame_state: *mut __Cr_optional_15d95<FrameState>,
    pub this_: *mut JSGraphAssembler,
    pub function_id: *mut Runtime_FunctionId,
    pub properties: *mut Flags<u8>,
    pub arg0: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
}

impl JSGraphAssembler_JSCallRuntime1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        if (*(*this).frame_state).base.base.base.base.base.__Cr_has_value_const_bef97() {
            GraphAssembler::AddNode_534::<Object>(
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
                    (*__Cr_optional_15d95::<FrameState>::__Cr_op_deref_67575((*this).frame_state))
                        .base
                        .base
                        .to_Node_ptr(),
                    GraphAssembler::effect((*this).this_ as *const GraphAssembler),
                    GraphAssembler::control((*this).this_ as *const GraphAssembler),
                ),
            )
        } else {
            GraphAssembler::AddNode_534::<Object>(
                (*this).this_ as *mut GraphAssembler,
                TFGraph::NewNode_Operator_ptr_T_T_Effect_Control_70::<Object, Context>(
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
        mut arg0: TNode<Object>,
        mut arg1: TNode<Object>,
        mut context: TNode<Context>,
        mut frame_state: FrameState,
    ) -> TNode<Object> {
        rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_8c1e7(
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
    pub arg0: *mut TNode<Object>,
    pub arg1: *mut TNode<Object>,
    pub context: *mut TNode<Context>,
    pub frame_state: *mut FrameState,
}

impl JSGraphAssembler_JSCallRuntime2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        GraphAssembler::AddNode_534::<Object>(
            (*this).this_ as *mut GraphAssembler,
            TFGraph::NewNode_TNode_Object_bfe4(
                GraphAssembler::graph((*this).this_ as *const GraphAssembler),
                JSOperatorBuilder::CallRuntime_usize(
                    JSGraphAssembler::javascript((*this).this_),
                    *(*this).function_id,
                    2,
                    <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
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

    /// This special variant doesn't connect the Unreachable node to end, and does
    /// not reset current effect/control. Intended only for special use-cases like
    /// lowering DeadValue.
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

    pub unsafe fn StackSlot(this: *mut Self, size: i32, alignment: i32, is_tagged: bool) -> TNode<RawPtrT> {
        Self::AddNode_534::<RawPtrT>(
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
        let stack_slot =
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
    pub unsafe fn PlainPrimitiveToNumber(this: *mut Self, value: TNode<Object>) -> TNode_Number {
        GraphAssembler::AddNode_534::<internal_Union_e13b5<Smi, HeapNumber>>(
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
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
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
    ) -> TNode<Object> {
        Self::Call(this, CommonOperatorBuilder::Call(Self::common(this), call_descriptor), inputs_size, inputs)
    }

    pub unsafe fn Call(
        this: *mut Self,
        op: *const Operator,
        inputs_size: i32,
        inputs: *mut *mut Node,
    ) -> TNode<Object> {
        Self::AddNode_534::<Object>(this, TFGraph::NewNode_i32(Self::graph(this), op, inputs_size, inputs, false))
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

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn BranchWithCriticalSafetyCheck(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
    ) {
        let mut hint = branch_hint::kNone;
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
        if __Cr___optional_storage_base_function_fn_aa79f::__Cr_has_value_const_c7ad7(
            &raw const (*this).node_changed_callback_.base.base.base.base.base,
        ) {
            __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_call_T_const_fdabb(
                __Cr_optional_function_fn_e5b47::__Cr_op_deref_6c06b(&raw mut (*this).node_changed_callback_),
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

    /// Adds {node} to the current position and updates assembler's current effect
    /// and control.
    pub unsafe fn AddNode(this: *mut Self, node: *mut Node) -> *mut Node {
        if !ZoneVector::<*mut Reducer>::empty(&raw const (*this).inline_reducers_)
            && !(*this).inline_reductions_blocked_
        {
            // Reducers may add new nodes to the graph using this graph assembler,
            // however they should never introduce nodes that need further reduction,
            // so block reduction
            let _scope = rt::scoped(GraphAssembler_BlockInlineReduction::new(this));
            let mut reduction = Reduction::new(std::ptr::null_mut::<Node>());
            for reducer in rt::values(
                ZoneVector::<*mut Reducer>::begin(&raw mut (*this).inline_reducers_),
                ZoneVector::<*mut Reducer>::end(&raw mut (*this).inline_reducers_),
            ) {
                reduction = Reducer::Reduce(reducer, node, std::ptr::null_mut::<ObserveNodeManager>());
                if reduction.Changed() {
                    break;
                }
            }
            if reduction.Changed() {
                let replacement = reduction.replacement();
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
        if Node::opcode(node) == IrOpcode::kTerminate {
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
        if !(*this).to_number_operator_.internal_is_set_const_6db27() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::PlainPrimitiveToNumber);
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNoFlags);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(GraphAssembler::graph(this as *const GraphAssembler)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                flags,
                <Flags<u8>>::base_new_T_a7beb(Operator::kEliminatable),
                stub_call_mode::kCallCodeObject,
            );
            <SetOncePointer<Operator>>::set(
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
pub struct GraphAssemblerHelper<const VarCount: usize> {
    pub _empty: u8,
}

impl GraphAssemblerHelper<0> {
    #[inline]
    pub unsafe fn InitNodeArray_array_MachineRepresentation_0_ref(
        reps: *const __Cr_array_8103f<u8, 1>,
    ) -> __Cr_array_92459<*mut Node> {
        __Cr_array_92459::<*mut Node> { __elems_: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData }
    }
}

impl<const VarCount: usize> GraphAssemblerHelper<VarCount> {
    #[inline]
    pub unsafe fn InitNodeArray(
        reps: *const __Cr_array_b7f31<MachineRepresentation, VarCount>,
    ) -> __Cr_array_b7f31<*mut Node, VarCount> {
        __Cr_array_b7f31::<*mut Node, VarCount> { __elems_: [std::ptr::null_mut::<Node>(); VarCount] }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerHelper_4294967295 {
    pub _empty: u8,
}

impl GraphAssemblerHelper_4294967295 {
    #[inline]
    pub unsafe fn InitNodeArray(
        ret: *mut base_SmallVector_fb147<*mut Node, 4>,
        reps: *const base_SmallVector_fb147<MachineRepresentation, 4>,
    ) {
        <base_SmallVector_fb147<*mut Node, 4>>::ctor_usize_T::<{ base_kInlineSize_b0ac7 }>(
            ret,
            <base_SmallVector_fb147<MachineRepresentation, 4>>::size(reps),
            rt::zeroed!(allocator<*mut Node>),
        );
    }
}

/// Label with statically known count of incoming branches and phis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAssemblerLabel<const VarCount: usize, T, U> {
    pub is_bound_: bool,
    pub type_: GraphAssemblerLabelType,
    pub loop_nesting_level_: i32,
    pub merged_count_: usize,
    pub effect_: *mut Node,
    pub control_: *mut Node,
    pub bindings_: T,
    pub representations_: U,
}

pub type GraphAssemblerLabel_0 = GraphAssemblerLabel<0, __Cr_array_92459<*mut Node>, __Cr_array_8103f<u8, 1>>;

pub type GraphAssemblerLabel_1 = GraphAssemblerLabel<1, __Cr_array_b7f31<*mut Node, 1>, __Cr_array_b7f31<u8, 1>>;

pub type GraphAssemblerLabel_2 = GraphAssemblerLabel<2, __Cr_array_b7f31<*mut Node, 2>, __Cr_array_b7f31<u8, 2>>;

pub type GraphAssemblerLabel_3 = GraphAssemblerLabel<3, __Cr_array_b7f31<*mut Node, 3>, __Cr_array_b7f31<u8, 3>>;

pub type GraphAssemblerDynamicLabel = GraphAssemblerLabel<
    0xffffffff,
    base_SmallVector_fb147<*mut Node, 4>,
    base_SmallVector_fb147<MachineRepresentation, 4>,
>;

impl rt::Destroy for GraphAssemblerDynamicLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerDynamicLabel) { GraphAssemblerDynamicLabel::dtor(this) }
}

impl GraphAssemblerLabel_0 {
    #[inline]
    pub unsafe fn compiler_Count_01e38(this: *mut Self) -> usize { (*this).representations_.size() }

    #[inline]
    pub unsafe fn new_array_MachineRepresentation_0(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: __Cr_array_8103f<u8, 1>,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper::<0>::InitNodeArray_array_MachineRepresentation_0_ref(&raw const reps),
            representations_: reps,
        }
    }
}

impl<const VarCount: usize>
    GraphAssemblerLabel<
        VarCount,
        __Cr_array_b7f31<*mut Node, VarCount>,
        __Cr_array_b7f31<MachineRepresentation, VarCount>,
    >
{
    #[inline]
    pub unsafe fn compiler_Count_81c3f(this: *mut Self) -> usize { (*this).representations_.__Cr_size_const_2ee19() }

    #[inline]
    pub unsafe fn PhiAt_203<T: Copy>(this: *mut Self, index: usize) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(representations_[index]));
        TNode::<T>::UncheckedCast(Self::compiler_PhiAt_usize_f98d5(this, index))
    }

    #[inline]
    pub unsafe fn new(
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: __Cr_array_b7f31<MachineRepresentation, VarCount>,
    ) -> Self {
        Self {
            is_bound_: false,
            type_,
            loop_nesting_level_: loop_nesting_level,
            merged_count_: 0,
            effect_: std::ptr::null_mut::<Node>(),
            control_: std::ptr::null_mut::<Node>(),
            bindings_: GraphAssemblerHelper::<VarCount>::InitNodeArray(&raw const reps),
            representations_: reps,
        }
    }

    pub unsafe fn compiler_PhiAt_usize_f98d5(this: *mut Self, index: usize) -> *mut Node {
        *__Cr_array_b7f31::<*mut Node, VarCount>::op_index(&raw mut (*this).bindings_, index)
    }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn compiler_Count_bf54d(this: *mut Self) -> usize {
        <base_SmallVector_fb147<MachineRepresentation, 4>>::size(&raw const (*this).representations_)
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: *mut base_SmallVector_fb147<MachineRepresentation, 4>,
    ) {
        (*this).is_bound_ = false;
        (*this).type_ = type_;
        (*this).loop_nesting_level_ = loop_nesting_level;
        (*this).merged_count_ = 0;
        GraphAssemblerHelper_4294967295::InitNodeArray(&raw mut (*this).bindings_, reps);
        <base_SmallVector_fb147<MachineRepresentation, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 4>(
            &raw mut (*this).representations_,
            reps,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<MachineRepresentation, 4>>::base_dtor_3888b(&raw mut (*this).representations_);
        <base_SmallVector_fb147<*mut Node, 4>>::base_dtor_3888b(&raw mut (*this).bindings_);
    }

    pub unsafe fn compiler_PhiAt_usize_97fde(this: *mut Self, index: usize) -> *mut Node {
        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*this).bindings_, index)
    }
}

impl<const VarCount: usize, T: Copy, U: Copy> GraphAssemblerLabel<VarCount, T, U> {
    #[inline]
    pub unsafe fn IsUsed(this: *const Self) -> bool { (*this).merged_count_ > 0 }

    #[inline]
    pub unsafe fn SetBound(this: *mut Self) { (*this).is_bound_ = true; }

    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).type_ == graph_assembler_label_type::kDeferred }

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
    /// {node_changed_callback_} should be called when a node outside the
    /// subgraph created by the graph assembler changes.
    pub node_changed_callback_: __Cr_optional_function_fn_e5b47,
    /// Inline reducers enable reductions to be performed to nodes as they are
    /// added to the graph with the graph assembler.
    pub inline_reducers_: ZoneVector<*mut Reducer>,
    pub inline_reductions_blocked_: bool,
    /// Track loop information in order to properly mark loop exits with
    /// {LoopExit,LoopExitEffect,LoopExitValue} nodes. The outermost level has
    /// a nesting level of 0. See also GraphAssembler::LoopScope.
    pub loop_nesting_level_: i32,
    pub loop_headers_: ZoneVector<*mut *mut Node>,
    /// Feature configuration. As more features are added, this should be turned
    /// into a bitfield.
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

    /// Create label.
    #[inline]
    pub unsafe fn MakeLabelFor(ret: *mut GraphAssemblerLabel_0, this: *mut Self, type_: GraphAssemblerLabelType) {
        let reps_array =
            __Cr_array_8103f::<u8, 1> { __elems_: [__empty { _empty: 0 }; 1], _of: std::marker::PhantomData };
        *ret = GraphAssemblerLabel_0::new_array_MachineRepresentation_0(type_, (*this).loop_nesting_level_, reps_array);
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
        let reps_array = __Cr_array_b7f31::<u8, 3> { __elems_: [reps, reps_3, reps_4] };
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
        let reps_array = __Cr_array_b7f31::<u8, 2> { __elems_: [reps, reps_3] };
        *ret = GraphAssemblerLabel_2::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_MachineRepresentation(
        ret: *mut GraphAssemblerLabel_1,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
    ) {
        let reps_array = __Cr_array_b7f31::<u8, 1> { __elems_: [reps] };
        *ret = GraphAssemblerLabel_1::new(type_, (*this).loop_nesting_level_, reps_array);
    }

    #[inline]
    pub unsafe fn MakeLabelFor_SmallVector_MachineRepresentation_4(
        ret: *mut GraphAssemblerDynamicLabel,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: *mut base_SmallVector_fb147<MachineRepresentation, 4>,
    ) {
        {
            rt::temp!(t_1, base_SmallVector_fb147<MachineRepresentation, 4>);
            GraphAssemblerDynamicLabel::ctor(ret, type_, (*this).loop_nesting_level_, {
                <base_SmallVector_fb147<MachineRepresentation, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 4>(
                    t_1.p(),
                    reps,
                );
                t_1.live()
            });
        }
    }

    /// Convenience wrapper for creating non-deferred labels.
    #[inline]
    pub unsafe fn MakeLabel(ret: *mut GraphAssemblerLabel_0, this: *mut Self) {
        Self::MakeLabelFor(ret, this, graph_assembler_label_type::kNonDeferred);
    }

    #[inline]
    pub unsafe fn MakeLabel_e1a6(
        ret: *mut GraphAssemblerDynamicLabel,
        this: *mut Self,
        reps: *mut base_SmallVector_fb147<MachineRepresentation, 4>,
    ) {
        {
            rt::temp!(t_1, base_SmallVector_fb147<MachineRepresentation, 4>);
            <base_SmallVector_fb147<MachineRepresentation, 4>>::ctor_SmallVector_MachineRepresentation_4_ref(
                t_1.p(),
                reps,
            );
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

    /// Convenience wrapper for creating loop labels.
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

    /// Convenience wrapper for creating deferred labels.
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
    pub unsafe fn TypeGuard_T<T: Copy>(this: *mut Self, type_: Type, value: TNode<T>) -> TNode<T> {
        TNode::<T>::UncheckedCast(Self::TypeGuard(this, type_, value.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn AddNode_534<T: Copy>(this: *mut Self, node: *mut Node) -> TNode<T> {
        TNode::<T>::UncheckedCast(Self::AddNode(this, node))
    }

    pub unsafe fn MergeState_GraphAssemblerLabel_1_ptr<T: Copy>(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode<T>,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::compiler_Count_81c3f(label);
        let mut var_array = __Cr_array_b7f31::<*mut Node, 1> { __elems_: [vars.to_Node_ptr()] };
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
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
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                                2,
                            ),
                            *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                            *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i);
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                            2,
                        ),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i))
                {
                    rt::check!(
                        NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 1>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    /// Basic control operations.
    pub unsafe fn Bind<const VarCount: usize>(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<
            VarCount,
            __Cr_array_b7f31<*mut Node, VarCount>,
            __Cr_array_b7f31<MachineRepresentation, VarCount>,
        >,
    ) {
        (*this).control_ = (*label).control_;
        (*this).effect_ = (*label).effect_;
        GraphAssemblerLabel::<
            VarCount,
            __Cr_array_b7f31<*mut Node, VarCount>,
            __Cr_array_b7f31<MachineRepresentation, VarCount>,
        >::SetBound(label);
        if (*label).merged_count_ > 1
            || GraphAssemblerLabel::<
                VarCount,
                __Cr_array_b7f31<*mut Node, VarCount>,
                __Cr_array_b7f31<MachineRepresentation, VarCount>,
            >::IsLoop(label)
        {
            Self::AddNode(this, (*label).control_);
            Self::AddNode(this, (*label).effect_);
            let mut i: usize = 0;
            while i < GraphAssemblerLabel::<
                VarCount,
                __Cr_array_b7f31<*mut Node, VarCount>,
                __Cr_array_b7f31<MachineRepresentation, VarCount>,
            >::compiler_Count_81c3f(label)
            {
                Self::AddNode(this, *__Cr_array_b7f31::<*mut Node, VarCount>::op_index(&raw mut (*label).bindings_, i));
                i += 1;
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

    pub unsafe fn BranchWithHint_GraphAssemblerLabel_1_ptr<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        Self::BranchImpl_GraphAssemblerLabel_1_ptr::<T>(
            this,
            (*this).default_branch_semantics_,
            condition,
            if_true,
            if_false,
            hint,
            vars,
        );
    }

    pub unsafe fn BranchImpl_GraphAssemblerLabel_1_ptr<T: Copy>(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_1,
        if_false: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState_GraphAssemblerLabel_1_ptr::<T>(this, if_true, vars);
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        Self::MergeState_GraphAssemblerLabel_1_ptr::<T>(this, if_false, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_GraphAssemblerLabel_1_ptr<T: Copy>(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode<T>,
    ) {
        Self::MergeState_GraphAssemblerLabel_1_ptr::<T>(this, label, vars);
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    // Control helpers.

    /// {GotoIf(c, l, h)} is equivalent to {BranchWithHint(c, l, templ, h);
    /// Bind(templ)}.
    pub unsafe fn GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState_GraphAssemblerLabel_1_ptr::<T>(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIfNot(c, l, h)} is equivalent to {BranchWithHint(c, templ, l, h);
    /// Bind(templ)}.
    /// The branch hint refers to the expected outcome of the provided condition,
    /// so {GotoIfNot(..., BranchHint::kTrue)} means "optimize for the case where
    /// the branch is *not* taken".
    pub unsafe fn GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        hint: BranchHint,
        vars: TNode<T>,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        Self::MergeState_GraphAssemblerLabel_1_ptr::<T>(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIf(c, l)} is equivalent to {Branch(c, l, templ);Bind(templ)}.
    pub unsafe fn GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_T_920<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode<T>,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        Self::GotoIf_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<T>(this, condition, label, hint, vars);
    }

    /// {GotoIfNot(c, l)} is equivalent to {Branch(c, templ, l);Bind(templ)}.
    pub unsafe fn GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_T_929<T: Copy>(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel_1,
        vars: TNode<T>,
    ) {
        let hint: BranchHint =
            if GraphAssemblerLabel_1::IsDeferred(label) { branch_hint::kTrue } else { branch_hint::kNone };
        Self::GotoIfNot_Node_ptr_GraphAssemblerLabel_1_ptr_BranchHint_T::<T>(this, condition, label, hint, vars);
    }

    #[inline]
    pub unsafe fn HasActiveBlock(this: *const Self) -> bool {
        // This is false if the current block has been terminated (e.g. by a Goto or
        // Unreachable). In that case, a new label must be bound before we can
        // continue emitting nodes.
        !Self::control(this).base.to_Node_ptr().is_null()
    }

    /// Updates current effect and control based on outputs of {node}.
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

/// Updates machinery for creating {LoopExit,LoopExitEffect,LoopExitValue}
/// nodes on loop exits (which are necessary for loop peeling).
///
/// All labels created while a LoopScope is live are considered to be inside
/// the loop.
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

/// The internal scope is only here to increment the graph assembler's
/// nesting level prior to `loop_header_label` creation below.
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

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).gasm_).loop_nesting_level_ = (*(*this).gasm_).loop_nesting_level_.wrapping_sub(1);
    }
}

impl GraphAssembler_LoopScope_9_LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level_: (*gasm).loop_nesting_level_, gasm_: gasm };
        (*gasm).loop_nesting_level_ = (*gasm).loop_nesting_level_.wrapping_add(1);
        this
    }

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
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::internal_push_back_T_ed28d(
            &raw mut (*gasm).loop_headers_,
            &mut &raw mut (*this).loop_header_label_.control_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector::<*mut *mut Node>::internal_pop_back_25ff7(&raw mut (*(*this).gasm_).loop_headers_);
        GraphAssembler_LoopScope_9_9_LoopScopeInternal::dtor(&raw mut (*this).internal_scope_);
    }

    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel_2 {
        &raw mut (*this).loop_header_label_
    }
}

impl GraphAssembler_LoopScope_9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope_ = GraphAssembler_LoopScope_9_LoopScopeInternal::new(gasm);
        (*this).gasm_ = gasm;
        GraphAssembler::MakeLoopLabel_MachineRepresentation(&raw mut (*this).loop_header_label_, gasm, 9);
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::internal_push_back_T_ed28d(
            &raw mut (*gasm).loop_headers_,
            &mut &raw mut (*this).loop_header_label_.control_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneVector::<*mut *mut Node>::internal_pop_back_25ff7(&raw mut (*(*this).gasm_).loop_headers_);
        GraphAssembler_LoopScope_9_LoopScopeInternal::dtor(&raw mut (*this).internal_scope_);
    }

    #[inline]
    pub unsafe fn loop_header_label(this: *mut Self) -> *mut GraphAssemblerLabel_1 {
        &raw mut (*this).loop_header_label_
    }
}

/// Upon destruction, restores effect and control to the state at construction.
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

impl GraphAssembler {
    pub unsafe fn MergeState(this: *mut Self, label: *mut GraphAssemblerLabel_0) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_0::compiler_Count_01e38(label);
        let mut var_array =
            __Cr_array_92459::<*mut Node> { __elems_: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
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
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *(*label).representations_.op_index_const(i),
                                2,
                            ),
                            *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
                            *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i)),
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
                *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i) =
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i);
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
                *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(Self::common(this), *(*label).representations_.op_index_const(i), 2),
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *(*label).representations_.op_index_const(i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i)) {
                    rt::check!(
                        NodeProperties::IsTyped(*__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*__Cr_array_92459::<*mut Node>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*__Cr_array_92459::<*mut Node>::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_SmallVector_Node_ptr_4(
        this: *mut Self,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut base_SmallVector_fb147<*mut Node, 4>,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerDynamicLabel::compiler_Count_bf54d(label);
        rt::local!(var_array, base_SmallVector_fb147<*mut Node, 4>);
        <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(var_array, vars);
        let _var_array = rt::guard(var_array);
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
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
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *<base_SmallVector_fb147<MachineRepresentation, 4>>::op_index_const(
                                    &raw const (*label).representations_,
                                    i,
                                ),
                                2,
                            ),
                            *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
                            *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i)),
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
                *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i) =
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i);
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
                *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *<base_SmallVector_fb147<MachineRepresentation, 4>>::op_index_const(
                                &raw const (*label).representations_,
                                i,
                            ),
                            2,
                        ),
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i),
                );
                Node::AppendInput(
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *<base_SmallVector_fb147<MachineRepresentation, 4>>::op_index_const(
                            &raw const (*label).representations_,
                            i,
                        ),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*<base_SmallVector_fb147<*mut Node, 4>>::op_index(
                    &raw mut (*label).bindings_,
                    i,
                )) {
                    rt::check!(
                        NodeProperties::IsTyped(*<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*<base_SmallVector_fb147<*mut Node, 4>>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*<base_SmallVector_fb147<*mut Node, 4>>::op_index(var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_TNode_Number_TNode_Object(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_2,
        vars: TNode_Number,
        vars_3: TNode<Object>,
    ) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_2::compiler_Count_81c3f(label);
        let mut var_array = __Cr_array_b7f31::<*mut Node, 2> { __elems_: [vars.to_Node_ptr(), vars_3.to_Node_ptr()] };
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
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
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *__Cr_array_b7f31::<u8, 2>::op_index_const(&raw const (*label).representations_, i),
                                2,
                            ),
                            *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
                            *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i)),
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
                *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i) =
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i);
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
                *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *__Cr_array_b7f31::<u8, 2>::op_index_const(&raw const (*label).representations_, i),
                            2,
                        ),
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *__Cr_array_b7f31::<u8, 2>::op_index_const(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i))
                {
                    rt::check!(
                        NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 2>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *__Cr_array_b7f31::<*mut Node, 2>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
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
        let var_count = GraphAssemblerLabel_3::compiler_Count_81c3f(label);
        let mut var_array = __Cr_array_b7f31::<*mut Node, 3> { __elems_: [vars, vars_3, vars_4] };
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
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
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *__Cr_array_b7f31::<u8, 3>::op_index_const(&raw const (*label).representations_, i),
                                2,
                            ),
                            *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
                            *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i)),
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
                *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i) =
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i);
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
                *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *__Cr_array_b7f31::<u8, 3>::op_index_const(&raw const (*label).representations_, i),
                            2,
                        ),
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *__Cr_array_b7f31::<u8, 3>::op_index_const(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i))
                {
                    rt::check!(
                        NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 3>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *__Cr_array_b7f31::<*mut Node, 3>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count_ = (*label).merged_count_.wrapping_add(1);
    }

    pub unsafe fn MergeState_Node_ptr(this: *mut Self, label: *mut GraphAssemblerLabel_1, vars: *mut Node) {
        let _restore_effect_control_scope = rt::scoped(GraphAssembler_RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count_ as i32;
        let var_count = GraphAssemblerLabel_1::compiler_Count_81c3f(label);
        let mut var_array = __Cr_array_b7f31::<*mut Node, 1> { __elems_: [vars] };
        let is_loop_exit = (*label).loop_nesting_level_ != (*this).loop_nesting_level_;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::AddNode(
                this,
                TFGraph::NewNode_Control_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back(&raw mut (*this).loop_headers_),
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i) = Self::AddNode(
                    this,
                    TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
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
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Phi(
                                Self::common(this),
                                *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                                2,
                            ),
                            *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                            *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                            (*label).control_,
                        );
                }
            } else {
                Node::ReplaceInput((*label).control_, 1, Self::control(this).base.to_Node_ptr());
                Node::ReplaceInput((*label).effect_, 1, Self::effect(this).base.to_Node_ptr());
                for i in 0..var_count {
                    Node::ReplaceInput(
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        1,
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                    );
                    // Unsupported.
                    rt::check!(
                        !NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i);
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
                *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i) =
                    TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(
                            Self::common(this),
                            *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                            2,
                        ),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                        (*label).control_,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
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
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    merged_count,
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i),
                );
                Node::AppendInput(
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control_,
                );
                NodeProperties::ChangeOp(
                    *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                    CommonOperatorBuilder::Phi(
                        Self::common(this),
                        *__Cr_array_b7f31::<u8, 1>::op_index_const(&raw const (*label).representations_, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i))
                {
                    rt::check!(
                        NodeProperties::IsTyped(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
                        V8_Fatal,
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 1>::op_index(
                        &raw mut (*label).bindings_,
                        i,
                    ));
                    let new_type = Type::Union(
                        old_type,
                        NodeProperties::GetType(*__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::SetType(
                        *__Cr_array_b7f31::<*mut Node, 1>::op_index(&raw mut (*label).bindings_, i),
                        new_type,
                    );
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
            while i < GraphAssemblerLabel_0::compiler_Count_01e38(label) {
                Self::AddNode(this, *__Cr_array_92459::<*mut Node>::op_index(&raw mut (*label).bindings_, i));
                i += 1;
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
            while i < GraphAssemblerDynamicLabel::compiler_Count_bf54d(label) {
                Self::AddNode(this, *<base_SmallVector_fb147<*mut Node, 4>>::op_index(&raw mut (*label).bindings_, i));
                i += 1;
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

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn Branch(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel_0,
        if_false: *mut GraphAssemblerLabel_0,
    ) {
        let mut hint = branch_hint::kNone;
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

    pub unsafe fn MachineBranch(
        this: *mut Self,
        condition: TNode<Word32T>,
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState(this, if_true);
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        Self::MergeState(this, if_false);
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
        vars: *mut base_SmallVector_fb147<*mut Node, 4>,
    ) {
        {
            rt::temp!(t_1, base_SmallVector_fb147<*mut Node, 4>);
            <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(t_1.p(), vars);
            Self::MergeState_SmallVector_Node_ptr_4(this, label, t_1.live());
        }
        (*this).control_ = std::ptr::null_mut::<Node>();
        (*this).effect_ = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn Goto_TNode_Number_TNode_Object(
        this: *mut Self,
        label: *mut GraphAssemblerLabel_2,
        vars: TNode_Number,
        vars_3: TNode<Object>,
    ) {
        Self::MergeState_TNode_Number_TNode_Object(this, label, vars, vars_3);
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState(this, label);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn GotoIf_SmallVector_Node_ptr_4_BranchHint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerDynamicLabel,
        hint: BranchHint,
        vars: *mut base_SmallVector_fb147<*mut Node, 4>,
    ) {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), hint, (*this).default_branch_semantics_),
            condition,
            Self::control(this),
        );
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        {
            rt::temp!(t_1, base_SmallVector_fb147<*mut Node, 4>);
            <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(t_1.p(), vars);
            Self::MergeState_SmallVector_Node_ptr_4(this, label, t_1.live());
        }
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState_Node_ptr_Node_ptr_Node_ptr(this, label, vars, vars_5, vars_6);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        Self::MergeState_Node_ptr(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        Self::MergeState(this, label);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            ),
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
        (*this).control_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch,
        );
        Self::MergeState_Node_ptr(this, label, vars);
        (*this).control_ = Self::AddNode(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            ),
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
        vars: *mut base_SmallVector_fb147<*mut Node, 4>,
    ) {
        let hint: BranchHint =
            if GraphAssemblerDynamicLabel::IsDeferred(label) { branch_hint::kFalse } else { branch_hint::kNone };
        {
            rt::temp!(t_1, base_SmallVector_fb147<*mut Node, 4>);
            <base_SmallVector_fb147<*mut Node, 4>>::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(t_1.p(), vars);
            Self::GotoIf_SmallVector_Node_ptr_4_BranchHint(this, condition, label, hint, t_1.live());
        }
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
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Context>,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::Call(Self::common(this), call_descriptor);
        Self::Call_TNode_Object_4e69(this, op, first_arg, args, args_4, args_5, args_6, args_7)
    }

    pub unsafe fn Call_Node_ptr_CallDescriptor_ptr(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::Call(Self::common(this), call_descriptor);
        Self::Call_Node_ptr(this, op, first_arg, args)
    }

    pub unsafe fn Call_TNode_Object_4e69(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Context>,
    ) -> TNode<Object> {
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
        let size = ((1usize + 5) as i32)
            .wrapping_add(Operator::EffectInputCount(op))
            .wrapping_add(Operator::ControlInputCount(op));
        Self::Call(this, op, size, &raw mut args_array as *mut *mut Node)
    }

    pub unsafe fn Call_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let mut args_array: [*mut Node; 4] =
            [first_arg, args, Self::effect(this).base.to_Node_ptr(), Self::control(this).base.to_Node_ptr()];
        let size = ((1usize + 1) as i32)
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
    pub to_number_operator_: SetOncePointer<Operator>,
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

    /// Constructs a JSGraphAssembler. If {schedule} is not null, the graph
    /// assembler will maintain the schedule as it updates blocks.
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
            rt::temp!(t_1, __Cr_optional_function_fn_e5b47);
            __Cr_optional_function_fn_e5b47::__Cr_ctor_optional_function_fn_ref_b60c3(t_1.p(), node_changed_callback);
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
        (*this).to_number_operator_ = <SetOncePointer<Operator>>::internal_new_1aefd();
        JSGraphAssembler_CatchScope::Outermost(&raw mut (*this).outermost_catch_scope_, zone);
        (*this).catch_scope_ = &raw mut (*this).outermost_catch_scope_;
        JSGraphAssembler_CatchScope::set_gasm(&raw mut (*this).outermost_catch_scope_, this);
    }

    #[inline]
    pub unsafe fn LoadField_TNode_HeapObject<T: Copy>(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode<HeapObject>,
    ) -> TNode<T> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::<T>::UncheckedCast(Self::LoadField(this, access, object.to_Node_ptr()))
    }

    #[inline]
    pub unsafe fn EnterMachineGraph<U: Copy, T: Copy>(this: *mut Self, input: TNode<U>, use_info: UseInfo) -> TNode<T> {
        GraphAssembler::AddNode_534::<T>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<U>(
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
    pub unsafe fn ExitMachineGraph<U: Copy, T: Copy>(
        this: *mut Self,
        input: TNode<U>,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> TNode<T> {
        GraphAssembler::AddNode_534::<T>(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Operator_ptr_T_70::<U>(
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
    pub unsafe fn LoadElement_Object(
        this: *mut Self,
        access: *const ElementAccess,
        object: TNode<HeapObject>,
        index: TNode_Number,
    ) -> TNode<Object> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::<Object>::UncheckedCast(Self::LoadElement(this, access, object.to_Node_ptr(), index.to_Node_ptr()))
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
}

/// A catch scope represents a single catch handler. The handler can be
/// custom catch logic within the reduction itself; or a catch handler in the
/// outside graph into which the reduction will be integrated (in this case
/// the scope is called 'outermost').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_CatchScope {
    pub gasm_: *mut JSGraphAssembler,
    pub parent_: *mut JSGraphAssembler_CatchScope,
    pub has_handler_: bool,
    pub if_exception_nodes_: ZoneVector<*mut Node>,
}

impl rt::Destroy for JSGraphAssembler_CatchScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_CatchScope) { JSGraphAssembler_CatchScope::dtor(this) }
}

impl JSGraphAssembler_CatchScope {
    /// Only used to partially construct the outermost scope.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            gasm_: std::ptr::null_mut::<JSGraphAssembler>(),
            parent_: std::ptr::null_mut::<Self>(),
            has_handler_: false,
            if_exception_nodes_: ZoneVector::<*mut Node>::new(zone),
        }
    }

    /// For all inner scopes.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, gasm: *mut JSGraphAssembler) {
        (*this).gasm_ = gasm;
        (*this).parent_ = (*gasm).catch_scope_;
        (*this).has_handler_ = true;
        (*this).if_exception_nodes_ = ZoneVector::<*mut Node>::new(zone);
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

    /// Should only be used to initialize the outermost scope (inner scopes
    /// always have a handler and are passed the gasm pointer at construction).
    #[inline]
    pub unsafe fn set_has_handler(this: *mut Self, v: bool) { (*this).has_handler_ = v; }

    #[inline]
    pub unsafe fn set_gasm(this: *mut Self, v: *mut JSGraphAssembler) { (*this).gasm_ = v; }

    #[inline]
    pub unsafe fn has_exceptional_control_flow(this: *const Self) -> bool {
        !ZoneVector::<*mut Node>::empty(&raw const (*this).if_exception_nodes_)
    }

    #[inline]
    pub unsafe fn RegisterIfExceptionNode(this: *mut Self, if_exception: *mut Node) {
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
            &raw mut (*this).if_exception_nodes_,
            &raw const if_exception,
        );
    }

    #[inline]
    pub unsafe fn MergeExceptionalPaths(
        this: *mut Self,
        exception_out: *mut TNode<Object>,
        effect_out: *mut Effect,
        control_out: *mut Control,
    ) {
        let size = ZoneVector::<*mut Node>::size(&raw const (*this).if_exception_nodes_) as i32;
        if size == 1 {
            // No merge needed.
            let e = *ZoneVector::<*mut Node>::at(&raw mut (*this).if_exception_nodes_, 0);
            *exception_out = TNode::<Object>::UncheckedCast(e);
            *effect_out = Effect::new(e);
            *control_out = Control::new(e);
        } else {
            let merge = TFGraph::NewNode_i32(
                GraphAssembler::graph((*this).gasm_ as *const GraphAssembler),
                CommonOperatorBuilder::Merge(GraphAssembler::common((*this).gasm_ as *const GraphAssembler), size),
                size,
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes_),
                false,
            );
            // These phis additionally take {merge} as an input. Temporarily add
            // it to the list.
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).if_exception_nodes_, &raw const merge);
            let size_with_merge = ZoneVector::<*mut Node>::size(&raw const (*this).if_exception_nodes_) as i32;
            let ephi = TFGraph::NewNode_i32(
                GraphAssembler::graph((*this).gasm_ as *const GraphAssembler),
                CommonOperatorBuilder::EffectPhi(GraphAssembler::common((*this).gasm_ as *const GraphAssembler), size),
                size_with_merge,
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes_),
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
                ZoneVector::<*mut Node>::data(&raw mut (*this).if_exception_nodes_),
                false,
            );
            ZoneVector::<*mut Node>::internal_pop_back_25ff7(&raw mut (*this).if_exception_nodes_);
            *exception_out = TNode::<Object>::UncheckedCast(phi);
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

    /// TODO(jgruber): Currently, it's the responsibility of the developer to note
    /// which operations may throw and appropriately wrap these in a call to
    /// MayThrow (see e.g. JSCall3 and CallRuntime2). A more methodical approach
    /// would be good.
    #[inline]
    pub unsafe fn MayThrow(this: *mut Self, body: *const __Cr_function_7c2b3<TNode<Object>>) -> TNode<Object> {
        let result = __Cr_function_7c2b3::<TNode<Object>>::call(body);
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

/// TODO(jgruber): Currently IfBuilder0 and IfBuilder1 are implemented as
/// separate classes. If, in the future, we encounter additional use cases that
/// return more than 1 value, we should merge these back into a single variadic
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder0_Boolean {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode<Boolean>,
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
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Boolean>, negate_cond: bool) -> Self {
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
            // Ensure correct usage: effect/control must not have been modified while
            // the IfBuilder0 instance is alive.
            // Unlike IfBuilder1, this supports an empty then or else body. This is
            // possible since the merge does not take any value inputs.
            if (*this).negate_cond_ {
                swap_void(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
            }
            rt::local!(if_true, GraphAssemblerLabel_0);
            if (*this).hint_ == branch_hint::kFalse {
                GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
            } else {
                GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
            }
            rt::local!(if_false, GraphAssemblerLabel_0);
            if (*this).hint_ == branch_hint::kTrue {
                GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
            } else {
                GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
            }
            rt::local!(merge, GraphAssemblerLabel_0);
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
    pub unsafe fn If(ret: *mut JSGraphAssembler_IfBuilder0_Boolean, this: *mut Self, cond: TNode<Boolean>) {
        *ret = JSGraphAssembler_IfBuilder0_Boolean::new(this, cond, false);
    }

    #[inline]
    pub unsafe fn IfNot(ret: *mut JSGraphAssembler_IfBuilder0_Boolean, this: *mut Self, cond: TNode<Boolean>) {
        *ret = JSGraphAssembler_IfBuilder0_Boolean::new(this, cond, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraphAssembler_IfBuilder1<T, Cond> {
    pub gasm_: *mut JSGraphAssembler,
    pub cond_: TNode<Cond>,
    pub negate_cond_: bool,
    pub hint_: BranchHint,
    pub then_body_: __Cr_function_7c2b3<TNode<T>>,
    pub else_body_: __Cr_function_7c2b3<TNode<T>>,
    pub _of: std::marker::PhantomData<(T, Cond)>,
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<Boolean, Word32T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<Boolean, Word32T>) {
        JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::compiler_dtor_d0769(this)
    }
}

impl JSGraphAssembler_IfBuilder1<Boolean, Word32T> {
    #[inline]
    pub unsafe fn compiler_dtor_d0769(this: *mut Self) {
        __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_dtor_1fddf(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_dtor_1fddf(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_7b5e0(
        gasm: *mut JSGraphAssembler,
        cond: TNode<Word32T>,
        negate_cond: bool,
    ) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_new_7d8fb(),
            else_body_: __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_new_7d8fb(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_22d94(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Boolean>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_op_assign_function_fn_ref_72ba0(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_de61a(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Boolean>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_op_assign_function_fn_ref_72ba0(&raw mut (*this).else_body_, body);
        this
    }
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<Object, Boolean> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<Object, Boolean>) {
        JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_dtor_f5bc7(this)
    }
}

impl<Cond: Copy> JSGraphAssembler_IfBuilder1<Object, Cond> {
    #[inline]
    pub unsafe fn compiler_dtor_f5bc7(this: *mut Self) {
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_dtor_25504(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_dtor_25504(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn compiler_new_JSGraphAssembler_ptr_T_bool_0fa75(
        gasm: *mut JSGraphAssembler,
        cond: TNode<Cond>,
        negate_cond: bool,
    ) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode<Object>>::__Cr_new_e8f03(),
            else_body_: __Cr_function_7c2b3::<TNode<Object>>::__Cr_new_e8f03(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_c9da7(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Object>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_op_assign_function_fn_ref_63a95(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_dc19d(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Object>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_op_assign_function_fn_ref_63a95(&raw mut (*this).else_body_, body);
        this
    }
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<Object, Word32T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<Object, Word32T>) {
        JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_dtor_f5bc7(this)
    }
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<String_, Boolean> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<String_, Boolean>) {
        JSGraphAssembler_IfBuilder1::<String_, Boolean>::compiler_dtor_ae26c(this)
    }
}

impl JSGraphAssembler_IfBuilder1<String_, Boolean> {
    #[inline]
    pub unsafe fn compiler_dtor_ae26c(this: *mut Self) {
        __Cr_function_7c2b3::<TNode<String_>>::__Cr_dtor_4a773(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode<String_>>::__Cr_dtor_4a773(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn new_TNode_Boolean(gasm: *mut JSGraphAssembler, cond: TNode<Boolean>, negate_cond: bool) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode<String_>>::__Cr_new_45e55(),
            else_body_: __Cr_function_7c2b3::<TNode<String_>>::__Cr_new_45e55(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_3bcb6(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<String_>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<String_>>::__Cr_op_assign_function_fn_ref_d886f(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_684f9(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<String_>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<String_>>::__Cr_op_assign_function_fn_ref_d886f(&raw mut (*this).else_body_, body);
        this
    }
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<UintPtrT, Word32T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>) {
        JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_dtor_4f0cd(this)
    }
}

impl JSGraphAssembler_IfBuilder1<UintPtrT, Word32T> {
    #[inline]
    pub unsafe fn compiler_dtor_4f0cd(this: *mut Self) {
        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_dtor_c958f(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_dtor_c958f(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_93cb1(
        gasm: *mut JSGraphAssembler,
        cond: TNode<Word32T>,
        negate_cond: bool,
    ) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_new_9c4c8(),
            else_body_: __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_new_9c4c8(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_64c27(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<UintPtrT>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_op_assign_function_fn_ref_77008(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_544e9(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<UintPtrT>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_op_assign_function_fn_ref_77008(&raw mut (*this).else_body_, body);
        this
    }
}

pub type JSGraphAssembler_IfBuilder1_Number_Boolean =
    JSGraphAssembler_IfBuilder1<internal_Union_e13b5<Smi, HeapNumber>, Boolean>;

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Number_Boolean {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Number_Boolean) {
        JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_dtor_61493(this)
    }
}

impl<Cond: Copy> JSGraphAssembler_IfBuilder1<internal_Union_e13b5<Smi, HeapNumber>, Cond> {
    #[inline]
    pub unsafe fn compiler_dtor_61493(this: *mut Self) {
        __Cr_function_7c2b3::<TNode_Number>::__Cr_dtor_18b90(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode_Number>::__Cr_dtor_18b90(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn compiler_new_JSGraphAssembler_ptr_T_bool_6471f(
        gasm: *mut JSGraphAssembler,
        cond: TNode<Cond>,
        negate_cond: bool,
    ) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode_Number>::__Cr_new_7b1c3(),
            else_body_: __Cr_function_7c2b3::<TNode_Number>::__Cr_new_7b1c3(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_83e53(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode_Number>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode_Number>::__Cr_op_assign_function_fn_ref_4b3de(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_f138f(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode_Number>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode_Number>::__Cr_op_assign_function_fn_ref_4b3de(&raw mut (*this).else_body_, body);
        this
    }
}

pub type JSGraphAssembler_IfBuilder1_Number_Word32T =
    JSGraphAssembler_IfBuilder1<internal_Union_e13b5<Smi, HeapNumber>, Word32T>;

impl rt::Destroy for JSGraphAssembler_IfBuilder1_Number_Word32T {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1_Number_Word32T) {
        JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_dtor_61493(this)
    }
}

impl rt::Destroy for JSGraphAssembler_IfBuilder1<Word32T, Word32T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraphAssembler_IfBuilder1<Word32T, Word32T>) {
        JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_dtor_2cc03(this)
    }
}

impl JSGraphAssembler_IfBuilder1<Word32T, Word32T> {
    #[inline]
    pub unsafe fn compiler_dtor_2cc03(this: *mut Self) {
        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_dtor_51add(&raw mut (*this).else_body_);
        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_dtor_51add(&raw mut (*this).then_body_);
    }

    #[inline]
    pub unsafe fn compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_483b6(
        gasm: *mut JSGraphAssembler,
        cond: TNode<Word32T>,
        negate_cond: bool,
    ) -> Self {
        Self {
            gasm_: gasm,
            cond_: cond,
            negate_cond_: negate_cond,
            hint_: branch_hint::kNone,
            then_body_: __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_new_e951e(),
            else_body_: __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_new_e951e(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn compiler_Then_function_fn_ref_b8e71(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Word32T>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_op_assign_function_fn_ref_79c80(&raw mut (*this).then_body_, body);
        this
    }

    #[inline]
    pub unsafe fn compiler_Else_function_fn_ref_5da82(
        this: *mut Self,
        body: *const __Cr_function_7c2b3<TNode<Word32T>>,
    ) -> *mut Self {
        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_op_assign_function_fn_ref_79c80(&raw mut (*this).else_body_, body);
        this
    }
}

impl<T: Copy, Cond: Copy> JSGraphAssembler_IfBuilder1<T, Cond> {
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
}

impl<T: Copy> JSGraphAssembler_IfBuilder1<T, Word32T> {
    #[inline]
    pub unsafe fn compiler_Value_74523<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond_ {
            swap::<T>(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::local!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(&raw mut merge, (*this).gasm_ as *mut GraphAssembler, N);
        GraphAssembler::MachineBranch(
            (*this).gasm_ as *mut GraphAssembler,
            (*this).cond_,
            if_true,
            if_false,
            (*this).hint_,
        );
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_true);
        let then_result = __Cr_function_7c2b3::<TNode<T>>::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<T>(
                (*this).gasm_ as *mut GraphAssembler,
                &raw mut merge,
                then_result,
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_7c2b3::<TNode<T>>::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<T>(
                (*this).gasm_ as *mut GraphAssembler,
                &raw mut merge,
                else_result,
            );
        }
        GraphAssembler::Bind::<1>((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_203::<T>(&raw mut merge, 0)
    }
}

impl<T: Copy> JSGraphAssembler_IfBuilder1<T, Boolean> {
    #[inline]
    pub unsafe fn compiler_Value_7bb47<const N: u8>(this: *mut Self) -> TNode<T> {
        if (*this).negate_cond_ {
            swap::<T>(&raw mut (*this).then_body_, &raw mut (*this).else_body_);
        }
        rt::local!(if_true, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kFalse {
            GraphAssembler::MakeDeferredLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_true, (*this).gasm_ as *mut GraphAssembler);
        }
        rt::local!(if_false, GraphAssemblerLabel_0);
        if (*this).hint_ == branch_hint::kTrue {
            GraphAssembler::MakeDeferredLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        } else {
            GraphAssembler::MakeLabel(if_false, (*this).gasm_ as *mut GraphAssembler);
        }
        let mut merge = rt::room!(GraphAssemblerLabel_1);
        GraphAssembler::MakeLabel_MachineRepresentation(&raw mut merge, (*this).gasm_ as *mut GraphAssembler, N);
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
        let then_result = __Cr_function_7c2b3::<TNode<T>>::call(&raw const (*this).then_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<T>(
                (*this).gasm_ as *mut GraphAssembler,
                &raw mut merge,
                then_result,
            );
        }
        GraphAssembler::Bind_0((*this).gasm_ as *mut GraphAssembler, if_false);
        let else_result = __Cr_function_7c2b3::<TNode<T>>::call(&raw const (*this).else_body_);
        if GraphAssembler::HasActiveBlock((*this).gasm_ as *const GraphAssembler) {
            GraphAssembler::Goto_GraphAssemblerLabel_1_ptr::<T>(
                (*this).gasm_ as *mut GraphAssembler,
                &raw mut merge,
                else_result,
            );
        }
        GraphAssembler::Bind::<1>((*this).gasm_ as *mut GraphAssembler, &raw mut merge);
        GraphAssemblerLabel_1::PhiAt_203::<T>(&raw mut merge, 0)
    }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn SelectIf_Object(
        ret: *mut JSGraphAssembler_IfBuilder1<Object, Boolean>,
        this: *mut Self,
        cond: TNode<Boolean>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1::<Object, Boolean>::compiler_new_JSGraphAssembler_ptr_T_bool_0fa75(
            this, cond, false,
        );
    }

    #[inline]
    pub unsafe fn SelectIf_String_(
        ret: *mut JSGraphAssembler_IfBuilder1<String_, Boolean>,
        this: *mut Self,
        cond: TNode<Boolean>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1::<String_, Boolean>::new_TNode_Boolean(this, cond, false);
    }

    #[inline]
    pub unsafe fn SelectIf_Number(
        ret: *mut JSGraphAssembler_IfBuilder1_Number_Boolean,
        this: *mut Self,
        cond: TNode<Boolean>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Number_Boolean::compiler_new_JSGraphAssembler_ptr_T_bool_6471f(
            this, cond, false,
        );
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Boolean(
        ret: *mut JSGraphAssembler_IfBuilder1<Boolean, Word32T>,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) {
        *ret =
            JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_7b5e0(
                this, cond, false,
            );
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Object(
        ret: *mut JSGraphAssembler_IfBuilder1<Object, Word32T>,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1::<Object, Word32T>::compiler_new_JSGraphAssembler_ptr_T_bool_0fa75(
            this, cond, false,
        );
    }

    #[inline]
    pub unsafe fn MachineSelectIf_UintPtrT(
        ret: *mut JSGraphAssembler_IfBuilder1<UintPtrT, Word32T>,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1::<UintPtrT, Word32T>::compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_93cb1(this, cond, false);
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Number(
        ret: *mut JSGraphAssembler_IfBuilder1_Number_Word32T,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) {
        *ret = JSGraphAssembler_IfBuilder1_Number_Word32T::compiler_new_JSGraphAssembler_ptr_T_bool_6471f(
            this, cond, false,
        );
    }

    #[inline]
    pub unsafe fn MachineSelectIf_Word32T(
        ret: *mut JSGraphAssembler_IfBuilder1<Word32T, Word32T>,
        this: *mut Self,
        cond: TNode<Word32T>,
    ) {
        *ret =
            JSGraphAssembler_IfBuilder1::<Word32T, Word32T>::compiler_new_JSGraphAssembler_ptr_TNode_Word32T_bool_483b6(
                this, cond, false,
            );
    }

    #[inline]
    pub unsafe fn MachineSelect_UintPtrT(
        this: *mut Self,
        cond: TNode<Word32T>,
        true_value: TNode<UintPtrT>,
        false_value: TNode<UintPtrT>,
        hint: BranchHint,
    ) -> TNode<UintPtrT> {
        TNode::<UintPtrT>::UncheckedCast(GraphAssembler::AddNode(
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
