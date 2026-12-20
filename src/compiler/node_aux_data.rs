// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::include::v8_maybe::New;
use crate::lib::utility::{make_pair_2, pair};
use crate::src::base::hashing::hash;
use crate::src::codegen::source_position::{SourcePosition, ne};
use crate::src::compiler::{control_path_state, node_origin_table};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::{ControlPathState, Ne};
use crate::src::compiler::functional_list::FunctionalList;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizerConstraint;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::utility::make_pair_usize;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMap, ZoneVector};

pub unsafe fn default_construct_bool(zone: *mut Zone) -> bool { false }

pub unsafe fn default_construct_abstract_state<T: Copy>(zone: *mut Zone) -> *const T { std::ptr::null::<T>() }

pub unsafe fn default_construct<T: Copy>(zone: *mut Zone) -> T
where
    T: New,
{
    <T as New>::new()
}

rt::forward!(*mut Zone as DefaultConstruct<bool>: default_construct(zone: Self) -> bool = default_construct_bool);

impl<T: Copy> DefaultConstruct<*const T> for *mut Zone {
    #[inline(always)]
    unsafe fn default_construct(zone: Self) -> *const T { default_construct_abstract_state::<T>(zone) }
}

rt::forward!(*mut Zone as DefaultConstruct<FunctionalList<LoopVariableOptimizerConstraint>>: default_construct(zone: Self) -> FunctionalList<LoopVariableOptimizerConstraint> = default_construct::<FunctionalList<LoopVariableOptimizerConstraint>>);
rt::forward!(*mut Zone as DefaultConstruct<OpIndex>: default_construct(zone: Self) -> OpIndex = default_construct::<OpIndex>);

pub unsafe fn zone_construct<T: Copy, const N: u32>(zone: *mut Zone) -> ControlPathState<T, N>
where
    T: control_path_state::New,
{
    ControlPathState::<T, N>::new(zone)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData<T> {
    pub zone: *mut Zone,
    pub aux_data: ZoneVector<T>,
}

impl<T: Copy> NodeAuxData<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, aux_data: ZoneVector::<T>::new(zone) } }

    #[inline]
    pub unsafe fn with_initial_size(initial_size: usize, zone: *mut Zone) -> Self
    where
        *mut Zone: DefaultConstruct<T>,
    {
        Self {
            zone,
            aux_data: ZoneVector::<T>::with_size_and_def(
                initial_size,
                <*mut Zone as DefaultConstruct<T>>::default_construct(zone),
                zone,
            ),
        }
    }

    /// Update entry. Returns true iff entry was changed.
    #[inline]
    pub unsafe fn set(this: *mut Self, node: *mut Node, data: *const T) -> bool
    where
        Self: Set<T>,
    {
        let id = Node::id(node);
        <Self as Set<T>>::set(this, id, data)
    }

    #[inline]
    pub unsafe fn get(this: *const Self, node: *mut Node) -> T
    where
        *mut Zone: DefaultConstruct<T>,
    {
        Self::get_u32(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn get_u32(this: *const Self, id: u32) -> T
    where
        *mut Zone: DefaultConstruct<T>,
    {
        if (id as usize) < ZoneVector::<T>::size(&raw const (*this).aux_data) {
            *ZoneVector::<T>::index(&raw const (*this).aux_data, id as usize)
        } else {
            <*mut Zone as DefaultConstruct<T>>::default_construct((*this).zone)
        }
    }

    pub unsafe fn begin(this: *const Self) -> NodeAuxDataConstIterator<T> {
        NodeAuxDataConstIterator::new(&raw const (*this).aux_data, 0)
    }

    pub unsafe fn end(this: *const Self) -> NodeAuxDataConstIterator<T> {
        NodeAuxDataConstIterator::new(&raw const (*this).aux_data, ZoneVector::<T>::size(&raw const (*this).aux_data))
    }
}

impl NodeAuxData<bool> {
    #[inline]
    pub unsafe fn with_initial_size_bool(initial_size: usize, zone: *mut Zone) -> Self {
        Self {
            zone,
            aux_data: ZoneVector::<bool>::with_size_and_def_2(initial_size, default_construct_bool(zone), zone),
        }
    }

    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const bool) -> bool {
        if id as usize >= ZoneVector::<bool>::size(&raw const (*this).aux_data) {
            ZoneVector::<bool>::resize_with_value_usize(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &default_construct_bool((*this).zone),
            );
        }
        if *ZoneVector::<bool>::index_mut(&raw mut (*this).aux_data, id as usize) != *data {
            *ZoneVector::<bool>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }
}

impl<T: Copy, const N: u32> NodeAuxData<ControlPathState<T, N>> {
    #[inline]
    pub unsafe fn with_initial_size_usize(initial_size: usize, zone: *mut Zone) -> Self
    where
        T: control_path_state::New,
    {
        Self {
            zone,
            aux_data: ZoneVector::<ControlPathState<T, N>>::with_size_and_def(
                initial_size,
                zone_construct::<T, N>(zone),
                zone,
            ),
        }
    }

    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const ControlPathState<T, N>) -> bool
    where
        T: control_path_state::New + Ne,
    {
        if id as usize >= ZoneVector::<ControlPathState<T, N>>::size(&raw const (*this).aux_data) {
            ZoneVector::<ControlPathState<T, N>>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &zone_construct::<T, N>((*this).zone),
            );
        }
        if ControlPathState::<T, N>::ne(
            ZoneVector::<ControlPathState<T, N>>::index_mut(&raw mut (*this).aux_data, id as usize),
            data,
        ) {
            *ZoneVector::<ControlPathState<T, N>>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_node(this: *const Self, node: *mut Node) -> ControlPathState<T, N>
    where
        T: control_path_state::New,
    {
        Self::get_u32_u32(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn get_u32_u32(this: *const Self, id: u32) -> ControlPathState<T, N>
    where
        T: control_path_state::New,
    {
        if (id as usize) < ZoneVector::<ControlPathState<T, N>>::size(&raw const (*this).aux_data) {
            *ZoneVector::<ControlPathState<T, N>>::index(&raw const (*this).aux_data, id as usize)
        } else {
            zone_construct::<T, N>((*this).zone)
        }
    }
}

impl<T: Copy> NodeAuxData<*const T> {
    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const *const T) -> bool {
        if id as usize >= ZoneVector::<*const T>::size(&raw const (*this).aux_data) {
            ZoneVector::<*const T>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &default_construct_abstract_state::<T>((*this).zone),
            );
        }
        if *ZoneVector::<*const T>::index_mut(&raw mut (*this).aux_data, id as usize) != *data {
            *ZoneVector::<*const T>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData<SourcePosition> {
    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const SourcePosition) -> bool {
        if id as usize >= ZoneVector::<SourcePosition>::size(&raw const (*this).aux_data) {
            ZoneVector::<SourcePosition>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &SourcePositionTable::unknown_source_position((*this).zone),
            );
        }
        if ne(*ZoneVector::<SourcePosition>::index_mut(&raw mut (*this).aux_data, id as usize), *data) {
            *ZoneVector::<SourcePosition>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_source_position(this: *const Self, node: *mut Node) -> SourcePosition {
        Self::get_u32_source_position(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn get_u32_source_position(this: *const Self, id: u32) -> SourcePosition {
        if (id as usize) < ZoneVector::<SourcePosition>::size(&raw const (*this).aux_data) {
            *ZoneVector::<SourcePosition>::index(&raw const (*this).aux_data, id as usize)
        } else {
            SourcePositionTable::unknown_source_position((*this).zone)
        }
    }
}

impl NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>> {
    #[inline]
    pub unsafe fn set_u32(
        this: *mut Self,
        id: u32,
        data: *const FunctionalList<LoopVariableOptimizerConstraint>,
    ) -> bool {
        if id as usize
            >= ZoneVector::<FunctionalList<LoopVariableOptimizerConstraint>>::size(&raw const (*this).aux_data)
        {
            ZoneVector::<FunctionalList<LoopVariableOptimizerConstraint>>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &default_construct::<FunctionalList<LoopVariableOptimizerConstraint>>((*this).zone),
            );
        }
        if (*ZoneVector::<FunctionalList<LoopVariableOptimizerConstraint>>::index_mut(
            &raw mut (*this).aux_data,
            id as usize,
        ))
        .ne_functional_list(*data)
        {
            *ZoneVector::<FunctionalList<LoopVariableOptimizerConstraint>>::index_mut(
                &raw mut (*this).aux_data,
                id as usize,
            ) = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData<NodeOrigin> {
    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const NodeOrigin) -> bool {
        if id as usize >= ZoneVector::<NodeOrigin>::size(&raw const (*this).aux_data) {
            ZoneVector::<NodeOrigin>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &NodeOriginTable::unknown_node_origin((*this).zone),
            );
        }
        if node_origin_table::ne(ZoneVector::<NodeOrigin>::index_mut(&raw mut (*this).aux_data, id as usize), data) {
            *ZoneVector::<NodeOrigin>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_node_origin(this: *const Self, node: *mut Node) -> NodeOrigin {
        Self::get_u32_node_origin(this, Node::id(node))
    }

    #[inline]
    pub unsafe fn get_u32_node_origin(this: *const Self, id: u32) -> NodeOrigin {
        if (id as usize) < ZoneVector::<NodeOrigin>::size(&raw const (*this).aux_data) {
            *ZoneVector::<NodeOrigin>::index(&raw const (*this).aux_data, id as usize)
        } else {
            NodeOriginTable::unknown_node_origin((*this).zone)
        }
    }
}

impl NodeAuxData<OpIndex> {
    #[inline]
    pub unsafe fn set_u32(this: *mut Self, id: u32, data: *const OpIndex) -> bool {
        if id as usize >= ZoneVector::<OpIndex>::size(&raw const (*this).aux_data) {
            ZoneVector::<OpIndex>::resize_with_value(
                &raw mut (*this).aux_data,
                id.wrapping_add(1) as usize,
                &default_construct::<OpIndex>((*this).zone),
            );
        }
        if (*ZoneVector::<OpIndex>::index_mut(&raw mut (*this).aux_data, id as usize)).ne(*data) {
            *ZoneVector::<OpIndex>::index_mut(&raw mut (*this).aux_data, id as usize) = *data;
            return true;
        }
        false
    }
}

pub trait DefaultConstruct<T>: Sized {
    unsafe fn default_construct(zone: *mut Zone) -> T;
}

pub trait Set<T>: Sized {
    unsafe fn set(this: *mut Self, id: u32, data: *const T) -> bool;
}

rt::forward!(NodeAuxData<bool> as Set<bool>: set(this: *mut Self, id: u32, data: *const bool) -> bool = NodeAuxData::<bool>::set_u32);

impl<T: Copy> Set<*const T> for NodeAuxData<*const T> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, id: u32, data: *const *const T) -> bool {
        NodeAuxData::<*const T>::set_u32(this, id, data)
    }
}

rt::forward!(NodeAuxData<SourcePosition> as Set<SourcePosition>: set(this: *mut Self, id: u32, data: *const SourcePosition) -> bool = NodeAuxData::<SourcePosition>::set_u32);

impl<T: Copy, const N: u32> Set<ControlPathState<T, N>> for NodeAuxData<ControlPathState<T, N>>
where
    T: control_path_state::New + Ne,
{
    #[inline(always)]
    unsafe fn set(this: *mut Self, id: u32, data: *const ControlPathState<T, N>) -> bool {
        NodeAuxData::<ControlPathState<T, N>>::set_u32(this, id, data)
    }
}

rt::forward!(NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>> as Set<FunctionalList<LoopVariableOptimizerConstraint>>: set(this: *mut Self, id: u32, data: *const FunctionalList<LoopVariableOptimizerConstraint>) -> bool = NodeAuxData::<FunctionalList<LoopVariableOptimizerConstraint>>::set_u32);
rt::forward!(NodeAuxData<NodeOrigin> as Set<NodeOrigin>: set(this: *mut Self, id: u32, data: *const NodeOrigin) -> bool = NodeAuxData::<NodeOrigin>::set_u32);
rt::forward!(NodeAuxData<OpIndex> as Set<OpIndex>: set(this: *mut Self, id: u32, data: *const OpIndex) -> bool = NodeAuxData::<OpIndex>::set_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxDataConstIterator<T> {
    pub data: *const ZoneVector<T>,
    pub current: usize,
}

impl<T: Copy> NodeAuxDataConstIterator<T> {
    #[inline]
    pub unsafe fn new(data: *const ZoneVector<T>, current: usize) -> Self { Self { data, current } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current && self.data == other.data }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.wrapping_add(1);
        this
    }
}

impl NodeAuxDataConstIterator<SourcePosition> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> pair<usize, SourcePosition> {
        make_pair_2::<usize, SourcePosition>(
            (*this).current,
            *ZoneVector::<SourcePosition>::index((*this).data, (*this).current),
        )
    }
}

impl NodeAuxDataConstIterator<NodeOrigin> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> pair<usize, NodeOrigin> {
        make_pair_usize((*this).current, ZoneVector::<NodeOrigin>::index((*this).data, (*this).current))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxDataMap {
    pub map: ZoneUnorderedMap<u32, i32, hash<u32>>,
}

impl NodeAuxDataMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        <ZoneUnorderedMap<u32, i32, hash<u32>>>::construct(&raw mut (*this).map, zone, 0);
    }
}
