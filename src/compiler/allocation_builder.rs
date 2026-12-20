// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/allocation-builder-inl.h, src/compiler/allocation-builder.h

use std::ptr;
use crate::instance_types;
use crate::src::base::logging::check_gt;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, RegionObservability};
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::hole::Hole;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union;

/// A helper class to construct inline allocations on the simplified operator
/// level. This keeps track of the effect chain for initial stores on a newly
/// allocated object and also provides helpers for commonly allocated objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationBuilder {
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub allocation: *mut Node,
    pub effect: *mut Node,
    pub control: *mut Node,
}

impl AllocationBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: *mut JSGraph, broker: *mut JSHeapBroker, effect: *mut Node, control: *mut Node) -> Self {
        Self { jsgraph, broker, allocation: ptr::null_mut(), effect, control }
    }

    /// Primitive store into a field.
    #[inline]
    pub unsafe fn store(this: *mut Self, access: *const FieldAccess, value: *mut Node) {
        (*this).effect = TFGraph::new_node_with_4_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), access, true),
            (*this).allocation,
            value,
            (*this).effect,
            (*this).control,
        );
    }

    /// Primitive store into an element.
    #[inline]
    pub unsafe fn store_element_access(
        this: *mut Self,
        access: *const ElementAccess,
        index: *mut Node,
        value: *mut Node,
    ) {
        (*this).effect = TFGraph::new_node_with_5_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::store_element(Self::simplified(this), access),
            (*this).allocation,
            index,
            value,
            (*this).effect,
            (*this).control,
        );
    }

    /// Compound store of a constant into a field.
    #[inline]
    pub unsafe fn store_object_ref(this: *mut Self, access: *const FieldAccess, value: ObjectRef) {
        if (*access).machine_type.eq(MachineType::TrustedPointer()) {
            Self::store(
                this,
                access,
                JSGraph::trusted_heap_constant(
                    Self::jsgraph(this),
                    HeapObjectRef::object(&ObjectRef::as_heap_object(&raw const value)),
                ),
            );
        } else {
            Self::store(this, access, JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), value, (*this).broker));
        }
    }

    #[inline]
    pub unsafe fn finish_and_change(this: *mut Self, node: *mut Node) {
        NodeProperties::set_type((*this).allocation, NodeProperties::get_type(node));
        Node::replace_input(node, 0, (*this).allocation);
        Node::replace_input(node, 1, (*this).effect);
        Node::trim_input_count(node, 2);
        NodeProperties::change_op(node, CommonOperatorBuilder::finish_region(Self::common(this)));
    }

    #[inline]
    pub unsafe fn finish(this: *mut Self) -> *mut Node {
        TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::finish_region(Self::common(this)),
            (*this).allocation,
            (*this).effect,
        )
    }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph) }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { MachineGraph::graph((*this).jsgraph as *const MachineGraph) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).jsgraph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { JSGraph::simplified((*this).jsgraph) }

    // Include the non-inl header before the rest of the headers.

    /// Primitive allocation of static size.
    #[inline]
    pub unsafe fn allocate(this: *mut Self, size: i32, allocation: AllocationType, type_: Type) {
        check_gt!(size, 0, c"size > 0");
        rt::dcheck!(size <= Heap::max_regular_heap_object_size(Isolate::heap_mut(Self::isolate(this)), allocation));
        (*this).effect = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::begin_region(Self::common(this), RegionObservability::NotObservable),
            (*this).effect,
        );
        (*this).allocation = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::allocate(Self::simplified(this), type_, allocation),
            JSGraph::constant_no_hole(Self::jsgraph(this), size as f64),
            (*this).effect,
            (*this).control,
        );
        (*this).effect = (*this).allocation;
    }

    /// Compound allocation of a context.
    #[inline]
    pub unsafe fn allocate_context(this: *mut Self, variadic_part_length: i32, map: MapRef) {
        // DCHECK(base::IsInRange(map.instance_type(), FIRST_CONTEXT_TYPE, LAST_CONTEXT_TYPE));
        rt::dcheck!(instance_types::NATIVE_CONTEXT_TYPE != MapRef::instance_type(&raw const map));
        let size = Context::size_for(variadic_part_length);
        Self::allocate(this, size, AllocationType::Young, Type::other_internal());
        Self::store_object_ref(
            this,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map.base.base,
        );
        Self::store(
            this,
            &AccessBuilder::for_context_length(),
            JSGraph::constant_no_hole(Self::jsgraph(this), variadic_part_length as f64),
        );
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn can_allocate_array(this: *mut Self, length: i32, map: MapRef, allocation: AllocationType) -> bool {
        rt::dcheck!(
            MapRef::instance_type(&raw const map) == instance_types::FIXED_ARRAY_TYPE
                || MapRef::instance_type(&raw const map) == instance_types::FIXED_DOUBLE_ARRAY_TYPE
        );
        let size: i32 = if MapRef::instance_type(&raw const map) == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::size_for(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(length)
        };
        size <= Heap::max_regular_heap_object_size(Isolate::heap_mut(Self::isolate(this)), allocation)
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn allocate_array(this: *mut Self, length: i32, map: MapRef, allocation: AllocationType) {
        rt::dcheck!(Self::can_allocate_array(this, length, map, allocation));
        let size: i32 = if MapRef::instance_type(&raw const map) == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::size_for(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(length)
        };
        Self::allocate(this, size, allocation, Type::other_internal());
        Self::store_object_ref(
            this,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map.base.base,
        );
        Self::store(
            this,
            &AccessBuilder::for_fixed_array_length_legacy(),
            JSGraph::constant_no_hole(Self::jsgraph(this), length as f64),
        );
    }

    /// Compound allocation of a SloppyArgumentsElements
    #[inline]
    pub unsafe fn can_allocate_sloppy_argument_elements(
        this: *mut Self,
        length: i32,
        map: MapRef,
        allocation: AllocationType,
    ) -> bool {
        let size = <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(length);
        size <= Heap::max_regular_heap_object_size(Isolate::heap_mut(Self::isolate(this)), allocation)
    }

    #[inline]
    pub unsafe fn allocate_sloppy_argument_elements(
        this: *mut Self,
        length: i32,
        map: MapRef,
        allocation: AllocationType,
    ) {
        rt::dcheck!(Self::can_allocate_sloppy_argument_elements(this, length, map, allocation));
        let size = <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(length);
        Self::allocate(this, size, allocation, Type::other_internal());
        Self::store_object_ref(
            this,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map.base.base,
        );
        Self::store(
            this,
            &AccessBuilder::for_fixed_array_length_legacy(),
            JSGraph::constant_no_hole(Self::jsgraph(this), length as f64),
        );
    }
}
