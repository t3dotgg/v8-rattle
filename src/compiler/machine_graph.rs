// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-graph.cc, src/compiler/machine-graph.h

use crate::src::base::macros::bit_cast;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::common_node_cache::CommonNodeCache;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxDataMap;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Implements a facade on a TFGraph, enhancing the graph with machine-specific
/// notions, including a builder for common and machine operators, as well
/// as caching primitive constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineGraph {
    pub graph: Ptr<TFGraph>,
    pub common: Ptr<CommonOperatorBuilder>,
    pub machine: Ptr<MachineOperatorBuilder>,
    pub cache: CommonNodeCache,
    pub call_counts: NodeAuxDataMap,
    pub dead: Ptr<Node>,
}

impl MachineGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.call_counts.destroy();
        self.cache.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        machine: Ptr<MachineOperatorBuilder>,
    ) {
        self.m().graph = graph;
        self.m().common = common;
        self.m().machine = machine;
        self.cache.construct(self.zone());
        self.call_counts.construct(self.zone());
        self.m().dead = Ptr::null();
    }

    #[inline]
    pub unsafe fn uint32_constant(&self, value: u32) -> Ptr<Node> { self.int32_constant(bit_cast::<i32, _>(value.p())) }

    #[inline]
    pub unsafe fn uint64_constant(&self, value: usize) -> Ptr<Node> {
        self.int64_constant(bit_cast::<isize, _>(value.p()))
    }

    #[inline]
    pub unsafe fn pointer_constant(&self, value: Ptr<rt::c_void>) -> Ptr<Node> {
        self.pointer_constant_isize(value.raw() as usize as isize)
    }

    /// Global cache of the dead node.
    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> {
        if !self.dead.is_null() {
            self.dead
        } else {
            self.m().dead = self.graph.new_node_2(self.common.dead());
            self.dead
        }
    }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    /// Creates a new (unique) int32_constant node.
    pub unsafe fn unique_int32_constant(&self, value: i32) -> Ptr<Node> {
        self.graph().new_node_2(self.common().int32_constant(value))
    }

    pub unsafe fn unique_int64_constant(&self, value: isize) -> Ptr<Node> {
        self.graph().new_node_2(self.common().int64_constant(value))
    }

    /// Creates an int32_constant node, usually canonicalized.
    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> {
        let loc = self.cache.find_int32_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.unique_int32_constant(value);
        }
        *loc
    }

    /// Creates a int64_constant node, usually canonicalized.
    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Node> {
        let loc = self.cache.find_int64_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.unique_int64_constant(value);
        }
        *loc
    }

    /// Creates an Int32Constant/Int64Constant node, depending on the word size of
    /// the target machine.
    /// TODO(turbofan): Code using Int32Constant/Int64Constant to store pointer
    /// constants is probably not serializable.
    pub unsafe fn int_ptr_constant(&self, value: isize) -> Ptr<Node> {
        if self.machine().is32() { self.int32_constant(value as i32) } else { self.int64_constant(value) }
    }

    pub unsafe fn uint_ptr_constant(&self, value: usize) -> Ptr<Node> {
        if self.machine().is32() { self.uint32_constant(value as u32) } else { self.uint64_constant(value) }
    }

    pub unsafe fn unique_int_ptr_constant(&self, value: isize) -> Ptr<Node> {
        if self.machine().is32() { self.unique_int32_constant(value as i32) } else { self.unique_int64_constant(value) }
    }

    pub unsafe fn tagged_index_constant(&self, value: isize) -> Ptr<Node> {
        let value32 = value as i32;
        let loc = self.cache.find_tagged_index_constant(value32);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().tagged_index_constant(value32));
        }
        *loc
    }

    pub unsafe fn relocatable_int32_constant(&self, value: i32, rmode: RelocInfoMode) -> Ptr<Node> {
        let loc = self.cache.find_relocatable_int32_constant(value, rmode as i8);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().relocatable_int32_constant(value, rmode));
        }
        *loc
    }

    pub unsafe fn relocatable_int64_constant(&self, value: isize, rmode: RelocInfoMode) -> Ptr<Node> {
        let loc = self.cache.find_relocatable_int64_constant(value, rmode as i8);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().relocatable_int64_constant(value, rmode));
        }
        *loc
    }

    pub unsafe fn relocatable_int_ptr_constant(&self, value: isize, rmode: RelocInfoMode) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.relocatable_int64_constant(value, rmode)
        } else {
            self.relocatable_int32_constant(value as i32, rmode)
        }
    }

    pub unsafe fn relocatable_wasm_builtin_call_target(&self, builtin: Builtin) -> Ptr<Node> {
        self.relocatable_int_ptr_constant(builtin as isize, RelocInfoMode::WASM_STUB_CALL)
    }

    /// Creates a float32_constant node, usually canonicalized.
    pub unsafe fn float32_constant(&self, value: f32) -> Ptr<Node> {
        let loc = self.cache.find_float32_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().float32_constant(value));
        }
        *loc
    }

    /// Creates a float64_constant node, usually canonicalized.
    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Node> {
        self.float64_constant_float64(Float64::from_bits(bit_cast::<usize, _>(value.p())))
    }

    pub unsafe fn float64_constant_float64(&self, value: Float64) -> Ptr<Node> {
        let loc = self.cache.find_float64_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().float64_constant_float64(value));
        }
        *loc
    }

    /// Creates a pointer_constant node.
    pub unsafe fn pointer_constant_isize(&self, value: isize) -> Ptr<Node> {
        let loc = self.cache.find_pointer_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().pointer_constant(value));
        }
        *loc
    }

    /// Creates an external_constant node, usually canonicalized.
    pub unsafe fn external_constant(&self, reference: ExternalReference) -> Ptr<Node> {
        let loc = self.cache.find_external_constant(reference);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().external_constant(reference.p()));
        }
        *loc
    }

    pub unsafe fn external_constant_function_id(&self, function_id: FunctionId) -> Ptr<Node> {
        self.external_constant(ExternalReference::create_function_id(function_id))
    }
}
