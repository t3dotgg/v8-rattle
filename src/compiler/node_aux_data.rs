// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::include::v8_maybe::New;
use crate::lib::utility::{make_pair_3, pair};
use crate::src::base::hashing::hash;
use crate::src::codegen::source_position::{SourcePosition, ne};
use crate::src::compiler::{control_path_state, node_origin_table};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::ControlPathState;
use crate::src::compiler::functional_list::{Eq, FunctionalList};
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizerConstraint;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::utility::make_pair;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMap, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn default_construct_bool(zone: Ptr<Zone>) -> bool { false }

pub unsafe fn default_construct_abstract_state<T: Copy>(zone: Ptr<Zone>) -> Ptr<T> { Ptr::null() }

pub unsafe fn default_construct<T: Copy>(zone: Ptr<Zone>) -> T
where
    T: New,
{
    <T as New>::new()
}

rt::forward!(Ptr<Zone> as DefaultConstruct<bool>: default_construct(zone: Self) -> bool = default_construct_bool);

impl<T: Copy> DefaultConstruct<Ptr<T>> for Ptr<Zone> {
    #[inline(always)]
    unsafe fn default_construct(zone: Self) -> Ptr<T> { default_construct_abstract_state::<T>(zone) }
}

rt::forward!(Ptr<Zone> as DefaultConstruct<FunctionalList<LoopVariableOptimizerConstraint>>: default_construct(zone: Self) -> FunctionalList<LoopVariableOptimizerConstraint> = default_construct::<FunctionalList<LoopVariableOptimizerConstraint>>);
rt::forward!(Ptr<Zone> as DefaultConstruct<OpIndex>: default_construct(zone: Self) -> OpIndex = default_construct::<OpIndex>);

pub unsafe fn zone_construct<T: Copy, const N: u32>(zone: Ptr<Zone>) -> ControlPathState<T, N>
where
    T: control_path_state::New,
{
    ControlPathState::<T, N>::new(zone)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxData<T> {
    pub zone: Ptr<Zone>,
    pub aux_data: ZoneVector<T>,
}

impl<T: Copy> NodeAuxData<T> {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { zone, aux_data: ZoneVector::new(zone) } }

    #[inline]
    pub unsafe fn with_initial_size(initial_size: usize, zone: Ptr<Zone>) -> Self
    where
        Ptr<Zone>: DefaultConstruct<T>,
    {
        Self {
            zone,
            aux_data: ZoneVector::with_size_and_def(
                initial_size,
                <Ptr<Zone> as DefaultConstruct<T>>::default_construct(zone),
                zone,
            ),
        }
    }

    /// Update entry. Returns true iff entry was changed.
    #[inline]
    pub unsafe fn set(&self, node: Ptr<Node>, data: Ptr<T>) -> bool
    where
        Self: Set<T>,
    {
        let id = node.id();
        <Self as Set<T>>::set(self, id, data)
    }

    #[inline]
    pub unsafe fn get(&self, node: Ptr<Node>) -> T
    where
        Ptr<Zone>: DefaultConstruct<T>,
    {
        self.get_u32(node.id())
    }

    #[inline]
    pub unsafe fn get_u32(&self, id: u32) -> T
    where
        Ptr<Zone>: DefaultConstruct<T>,
    {
        if (id as usize) < self.aux_data.size() {
            *self.aux_data.index(id as usize)
        } else {
            <Ptr<Zone> as DefaultConstruct<T>>::default_construct(self.zone)
        }
    }

    pub unsafe fn begin(&self) -> NodeAuxDataConstIterator<T> { NodeAuxDataConstIterator::new(self.aux_data.p(), 0) }

    pub unsafe fn end(&self) -> NodeAuxDataConstIterator<T> {
        NodeAuxDataConstIterator::new(self.aux_data.p(), self.aux_data.size())
    }
}

impl<T: Copy, const N: u32> NodeAuxData<ControlPathState<T, N>> {
    #[inline]
    pub unsafe fn with_initial_size_2(initial_size: usize, zone: Ptr<Zone>) -> Self
    where
        T: control_path_state::New,
    {
        Self { zone, aux_data: ZoneVector::with_size_and_def(initial_size, zone_construct::<T, N>(zone), zone) }
    }

    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<ControlPathState<T, N>>) -> bool
    where
        T: control_path_state::New,
        FunctionalList<T>: Eq,
    {
        if id as usize >= self.aux_data.size() {
            self.aux_data
                .resize_with_value(id.wrapping_add(1) as usize, Ptr::to(&mut zone_construct::<T, N>(self.zone)));
        }
        if (*self.aux_data.index_mut(id as usize)).ne(data) {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_node(&self, node: Ptr<Node>) -> ControlPathState<T, N>
    where
        T: control_path_state::New,
    {
        self.get_u32_u32(node.id())
    }

    #[inline]
    pub unsafe fn get_u32_u32(&self, id: u32) -> ControlPathState<T, N>
    where
        T: control_path_state::New,
    {
        if (id as usize) < self.aux_data.size() {
            *self.aux_data.index(id as usize)
        } else {
            zone_construct::<T, N>(self.zone)
        }
    }
}

impl NodeAuxData<bool> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<bool>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data
                .resize_with_value(id.wrapping_add(1) as usize, Ptr::to(&mut default_construct_bool(self.zone)));
        }
        if *self.aux_data.index_mut(id as usize) != *data {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }
}

impl<T: Copy> NodeAuxData<Ptr<T>> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<Ptr<T>>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data.resize_with_value(
                id.wrapping_add(1) as usize,
                Ptr::to(&mut default_construct_abstract_state::<T>(self.zone)),
            );
        }
        if *self.aux_data.index_mut(id as usize) != *data {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData<SourcePosition> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<SourcePosition>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data.resize_with_value(
                id.wrapping_add(1) as usize,
                Ptr::to(&mut SourcePositionTable::unknown_source_position(self.zone)),
            );
        }
        if ne(*self.aux_data.index_mut(id as usize), *data) {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_source_position(&self, node: Ptr<Node>) -> SourcePosition {
        self.get_u32_source_position(node.id())
    }

    #[inline]
    pub unsafe fn get_u32_source_position(&self, id: u32) -> SourcePosition {
        if (id as usize) < self.aux_data.size() {
            *self.aux_data.index(id as usize)
        } else {
            SourcePositionTable::unknown_source_position(self.zone)
        }
    }
}

impl NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data.resize_with_value(
                id.wrapping_add(1) as usize,
                Ptr::to(&mut default_construct::<FunctionalList<LoopVariableOptimizerConstraint>>(self.zone)),
            );
        }
        if (*self.aux_data.index_mut(id as usize)).ne(*data) {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }
}

impl NodeAuxData<NodeOrigin> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<NodeOrigin>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data.resize_with_value(
                id.wrapping_add(1) as usize,
                Ptr::to(&mut NodeOriginTable::unknown_node_origin(self.zone)),
            );
        }
        if node_origin_table::ne(self.aux_data.index_mut(id as usize), data) {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_node_origin(&self, node: Ptr<Node>) -> NodeOrigin { self.get_u32_node_origin(node.id()) }

    #[inline]
    pub unsafe fn get_u32_node_origin(&self, id: u32) -> NodeOrigin {
        if (id as usize) < self.aux_data.size() {
            *self.aux_data.index(id as usize)
        } else {
            NodeOriginTable::unknown_node_origin(self.zone)
        }
    }
}

impl NodeAuxData<OpIndex> {
    #[inline]
    pub unsafe fn set_u32(&self, id: u32, data: Ptr<OpIndex>) -> bool {
        if id as usize >= self.aux_data.size() {
            self.aux_data
                .resize_with_value(id.wrapping_add(1) as usize, Ptr::to(&mut default_construct::<OpIndex>(self.zone)));
        }
        if (*self.aux_data.index_mut(id as usize)).ne(*data) {
            *self.aux_data.index_mut(id as usize).m() = *data;
            return true;
        }
        false
    }
}

pub trait DefaultConstruct<T>: Sized {
    unsafe fn default_construct(zone: Ptr<Zone>) -> T;
}

pub trait Set<T>: Sized {
    unsafe fn set(&self, id: u32, data: Ptr<T>) -> bool;
}

rt::forward!(NodeAuxData<bool> as Set<bool>: set(&self, id: u32, data: Ptr<bool>) -> bool = Self::set_u32);

impl<T: Copy> Set<Ptr<T>> for NodeAuxData<Ptr<T>> {
    #[inline(always)]
    unsafe fn set(&self, id: u32, data: Ptr<Ptr<T>>) -> bool { NodeAuxData::<Ptr<T>>::set_u32(self, id, data) }
}

rt::forward!(NodeAuxData<SourcePosition> as Set<SourcePosition>: set(&self, id: u32, data: Ptr<SourcePosition>) -> bool = Self::set_u32);

impl<T: Copy, const N: u32> Set<ControlPathState<T, N>> for NodeAuxData<ControlPathState<T, N>>
where
    T: control_path_state::New,
    FunctionalList<T>: Eq,
{
    #[inline(always)]
    unsafe fn set(&self, id: u32, data: Ptr<ControlPathState<T, N>>) -> bool {
        NodeAuxData::<ControlPathState<T, N>>::set_u32(self, id, data)
    }
}

rt::forward!(NodeAuxData<FunctionalList<LoopVariableOptimizerConstraint>> as Set<FunctionalList<LoopVariableOptimizerConstraint>>: set(&self, id: u32, data: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>) -> bool = Self::set_u32);
rt::forward!(NodeAuxData<NodeOrigin> as Set<NodeOrigin>: set(&self, id: u32, data: Ptr<NodeOrigin>) -> bool = Self::set_u32);
rt::forward!(NodeAuxData<OpIndex> as Set<OpIndex>: set(&self, id: u32, data: Ptr<OpIndex>) -> bool = Self::set_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxDataConstIterator<T> {
    pub data: Ptr<ZoneVector<T>>,
    pub current: usize,
}

impl<T: Copy> NodeAuxDataConstIterator<T> {
    #[inline]
    pub unsafe fn new(data: Ptr<ZoneVector<T>>, current: usize) -> Self { Self { data, current } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current && self.data == other.data }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().current = self.current.wrapping_add(1);
        self.p()
    }
}

impl NodeAuxDataConstIterator<SourcePosition> {
    #[inline]
    pub unsafe fn deref(&self) -> pair<usize, SourcePosition> {
        make_pair_3(self.current, *self.data.index(self.current))
    }
}

impl NodeAuxDataConstIterator<NodeOrigin> {
    #[inline]
    pub unsafe fn deref(&self) -> pair<usize, NodeOrigin> { make_pair(self.current, self.data.index(self.current)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeAuxDataMap {
    pub map: ZoneUnorderedMap<u32, i32, hash<u32>>,
}

impl NodeAuxDataMap {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.map.construct(zone, 0); }
}
