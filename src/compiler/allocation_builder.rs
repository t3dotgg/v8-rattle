// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/allocation-builder-inl.h, src/compiler/allocation-builder.h

use crate::instance_types;
use crate::src::base::logging::check_gt;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, RegionObservability};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::hole::Hole;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union;
use rt::{Place as _, Ptr, Text as _};

/// A helper class to construct inline allocations on the simplified operator
/// level. This keeps track of the effect chain for initial stores on a newly
/// allocated object and also provides helpers for commonly allocated objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationBuilder {
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub allocation: Ptr<Node>,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
}

impl AllocationBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: Ptr<JSGraph>, broker: Ptr<JSHeapBroker>, effect: Ptr<Node>, control: Ptr<Node>) -> Self {
        Self { jsgraph, broker, allocation: Ptr::null(), effect, control }
    }

    /// Primitive store into a field.
    #[inline]
    pub unsafe fn store(&self, access: Ptr<FieldAccess>, value: Ptr<Node>) {
        self.m().effect = self.graph().new_node_with_4_nodes(
            self.simplified().store_field(access, true),
            self.allocation,
            value,
            self.effect,
            self.control,
        );
    }

    /// Primitive store into an element.
    #[inline]
    pub unsafe fn store_element_access(&self, access: Ptr<ElementAccess>, index: Ptr<Node>, value: Ptr<Node>) {
        self.m().effect = self.graph().new_node_with_5_nodes(
            self.simplified().store_element(access),
            self.allocation,
            index,
            value,
            self.effect,
            self.control,
        );
    }

    /// Compound store of a constant into a field.
    #[inline]
    pub unsafe fn store_object_ref(&self, access: Ptr<FieldAccess>, value: ObjectRef) {
        if access.machine_type.eq(MachineType::TrustedPointer()) {
            self.store(access, self.jsgraph().trusted_heap_constant(value.as_heap_object().object()));
        } else {
            self.store(access, self.jsgraph().constant_no_hole_object_ref(value, self.broker));
        }
    }

    #[inline]
    pub unsafe fn finish_and_change(&self, node: Ptr<Node>) {
        NodeProperties::set_type(self.allocation, NodeProperties::get_type(node));
        node.replace_input(0, self.allocation);
        node.replace_input(1, self.effect);
        node.trim_input_count(2);
        NodeProperties::change_op(node, self.common().finish_region());
    }

    #[inline]
    pub unsafe fn finish(&self) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.common().finish_region(), self.allocation, self.effect)
    }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph.isolate() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph.common() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph.simplified() }

    // Include the non-inl header before the rest of the headers.

    /// Primitive allocation of static size.
    #[inline]
    pub unsafe fn allocate(&self, size: i32, allocation: AllocationType, type_: Type) {
        check_gt!(size, 0, c"size > 0");
        rt::dcheck!(size <= self.isolate().heap_mut().max_regular_heap_object_size(allocation));
        self.m().effect = self
            .graph()
            .new_node_with_node(self.common().begin_region(RegionObservability::NotObservable), self.effect);
        self.m().allocation = self.graph().new_node_with_3_nodes(
            self.simplified().allocate(type_, allocation),
            self.jsgraph().constant_no_hole(size as f64),
            self.effect,
            self.control,
        );
        self.m().effect = self.allocation;
    }

    /// Compound allocation of a context.
    #[inline]
    pub unsafe fn allocate_context(&self, variadic_part_length: i32, map: MapRef) {
        // DCHECK(base::IsInRange(map.instance_type(), FIRST_CONTEXT_TYPE, LAST_CONTEXT_TYPE));
        rt::dcheck!(instance_types::NATIVE_CONTEXT_TYPE != map.instance_type());
        let size = Context::size_for(variadic_part_length);
        self.allocate(size, AllocationType::Young, Type::other_internal());
        self.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        self.store(
            Ptr::to(&mut AccessBuilder::for_context_length()),
            self.jsgraph().constant_no_hole(variadic_part_length as f64),
        );
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn can_allocate_array(&self, length: i32, map: MapRef, allocation: AllocationType) -> bool {
        rt::dcheck!(
            map.instance_type() == instance_types::FIXED_ARRAY_TYPE
                || map.instance_type() == instance_types::FIXED_DOUBLE_ARRAY_TYPE
        );
        let size: i32 = if map.instance_type() == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::size_for(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(length)
        };
        size <= self.isolate().heap_mut().max_regular_heap_object_size(allocation)
    }

    /// Compound allocation of a FixedArray.
    #[inline]
    pub unsafe fn allocate_array(&self, length: i32, map: MapRef, allocation: AllocationType) {
        rt::dcheck!(self.can_allocate_array(length, map, allocation));
        let size: i32 = if map.instance_type() == instance_types::FIXED_ARRAY_TYPE {
            <TaggedArrayBase<FixedArray, Object>>::size_for(length)
        } else {
            <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(length)
        };
        self.allocate(size, allocation, Type::other_internal());
        self.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        self.store(
            Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy()),
            self.jsgraph().constant_no_hole(length as f64),
        );
    }

    /// Compound allocation of a SloppyArgumentsElements
    #[inline]
    pub unsafe fn can_allocate_sloppy_argument_elements(
        &self,
        length: i32,
        map: MapRef,
        allocation: AllocationType,
    ) -> bool {
        let size = <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(length);
        size <= self.isolate().heap_mut().max_regular_heap_object_size(allocation)
    }

    #[inline]
    pub unsafe fn allocate_sloppy_argument_elements(&self, length: i32, map: MapRef, allocation: AllocationType) {
        rt::dcheck!(self.can_allocate_sloppy_argument_elements(length, map, allocation));
        let size = <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::size_for(length);
        self.allocate(size, allocation, Type::other_internal());
        self.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        self.store(
            Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy()),
            self.jsgraph().constant_no_hole(length as f64),
        );
    }
}
