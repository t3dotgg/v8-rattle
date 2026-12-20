// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/allocation-builder-inl.h, src/compiler/allocation-builder.h

use crate::instance_types;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{AllocationType, allocation_type};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, region_observability};
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::kMapWriteBarrier;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBase_bd90};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::objects::Object;

impl AllocationBuilder {
    // Include the non-inl header before the rest of the headers.

    /// Primitive allocation of static size.
    #[inline]
    pub unsafe fn Allocate(this: *mut Self, size: i32, allocation: AllocationType, type_: Type) {
        let _cmp = CmpGTImpl_i32_i32(size, 0);
        rt::check!(_cmp, V8_Fatal, c"size > 0");
        (*this).effect_ = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::BeginRegion(Self::common(this), region_observability::kNotObservable),
            (*this).effect_,
        );
        (*this).allocation_ = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::Allocate(Self::simplified(this), type_, allocation),
            JSGraph::ConstantNoHole(Self::jsgraph(this), size as f64),
            (*this).effect_,
            (*this).control_,
        );
        (*this).effect_ = (*this).allocation_;
    }

    /// Compound allocation of a context.
    #[inline]
    pub unsafe fn AllocateContext(this: *mut Self, variadic_part_length: i32, map: MapRef) {
        let size = Context::SizeFor(variadic_part_length);
        Self::Allocate(this, size, allocation_type::kYoung, Type::OtherInternal());
        Self::Store_ObjectRef(
            this,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        Self::Store(
            this,
            &AccessBuilder::ForContextLength(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), variadic_part_length as f64),
        );
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn CanAllocateArray(this: *mut Self, length: i32, map: MapRef, allocation: AllocationType) -> bool {
        let size: i32 = if MapRef::instance_type(&raw const map) == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::internal_SizeFor_i32_c090c(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::internal_SizeFor_i32_1c1a1(length)
        };
        size <= Heap::MaxRegularHeapObjectSize(Isolate::heap(Self::isolate(this)), allocation)
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn AllocateArray(this: *mut Self, length: i32, map: MapRef, allocation: AllocationType) {
        let size: i32 = if MapRef::instance_type(&raw const map) == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::internal_SizeFor_i32_c090c(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::internal_SizeFor_i32_1c1a1(length)
        };
        Self::Allocate(this, size, allocation, Type::OtherInternal());
        Self::Store_ObjectRef(
            this,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        Self::Store(
            this,
            &AccessBuilder::ForFixedArrayLengthLegacy(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64),
        );
    }

    /// Compound allocation of a SloppyArgumentsElements
    #[inline]
    pub unsafe fn CanAllocateSloppyArgumentElements(
        this: *mut Self,
        length: i32,
        map: MapRef,
        allocation: AllocationType,
    ) -> bool {
        let size = TaggedArrayBase_bd90::internal_SizeFor_i32_e668d(length);
        size <= Heap::MaxRegularHeapObjectSize(Isolate::heap(Self::isolate(this)), allocation)
    }

    #[inline]
    pub unsafe fn AllocateSloppyArgumentElements(
        this: *mut Self,
        length: i32,
        map: MapRef,
        allocation: AllocationType,
    ) {
        let size = TaggedArrayBase_bd90::internal_SizeFor_i32_e668d(length);
        Self::Allocate(this, size, allocation, Type::OtherInternal());
        Self::Store_ObjectRef(
            this,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        Self::Store(
            this,
            &AccessBuilder::ForFixedArrayLengthLegacy(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64),
        );
    }
}

/// A helper class to construct inline allocations on the simplified operator
/// level. This keeps track of the effect chain for initial stores on a newly
/// allocated object and also provides helpers for commonly allocated objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationBuilder {
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub allocation_: *mut Node,
    pub effect_: *mut Node,
    pub control_: *mut Node,
}

impl AllocationBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: *mut JSGraph, broker: *mut JSHeapBroker, effect: *mut Node, control: *mut Node) -> Self {
        Self {
            jsgraph_: jsgraph,
            broker_: broker,
            allocation_: std::ptr::null_mut::<Node>(),
            effect_: effect,
            control_: control,
        }
    }

    /// Primitive store into a field.
    #[inline]
    pub unsafe fn Store(this: *mut Self, access: *const FieldAccess, value: *mut Node) {
        (*this).effect_ = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreField(Self::simplified(this), access, true),
            (*this).allocation_,
            value,
            (*this).effect_,
            (*this).control_,
        );
    }

    /// Primitive store into an element.
    #[inline]
    pub unsafe fn Store_ElementAccess_ref(
        this: *mut Self,
        access: *const ElementAccess,
        index: *mut Node,
        value: *mut Node,
    ) {
        (*this).effect_ = TFGraph::NewNode_Node_ptr_6ece(
            Self::graph(this),
            SimplifiedOperatorBuilder::StoreElement(Self::simplified(this), access),
            (*this).allocation_,
            index,
            value,
            (*this).effect_,
            (*this).control_,
        );
    }

    /// Compound store of a constant into a field.
    #[inline]
    pub unsafe fn Store_ObjectRef(this: *mut Self, access: *const FieldAccess, value: ObjectRef) {
        if (*access).machine_type.op_eq(MachineType::TrustedPointer()) {
            Self::Store(
                this,
                access,
                JSGraph::TrustedHeapConstant(
                    Self::jsgraph(this),
                    HeapObjectRef::object(&ObjectRef::AsHeapObject(&raw const value)),
                ),
            );
        } else {
            Self::Store(this, access, JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), value, (*this).broker_));
        }
    }

    #[inline]
    pub unsafe fn FinishAndChange(this: *mut Self, node: *mut Node) {
        NodeProperties::SetType((*this).allocation_, NodeProperties::GetType(node));
        Node::ReplaceInput(node, 0, (*this).allocation_);
        Node::ReplaceInput(node, 1, (*this).effect_);
        Node::TrimInputCount(node, 2);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::FinishRegion(Self::common(this)));
    }

    #[inline]
    pub unsafe fn Finish(this: *mut Self) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::FinishRegion(Self::common(this)),
            (*this).allocation_,
            (*this).effect_,
        )
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph_) }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph {
        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).jsgraph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph_)
    }
}
