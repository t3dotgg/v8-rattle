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

/// Implements a facade on a TFGraph, enhancing the graph with machine-specific
/// notions, including a builder for common and machine operators, as well
/// as caching primitive constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineGraph {
    pub graph: *mut TFGraph,
    pub common: *mut CommonOperatorBuilder,
    pub machine: *mut MachineOperatorBuilder,
    pub cache: CommonNodeCache,
    pub call_counts: NodeAuxDataMap,
    pub dead: *mut Node,
}

impl MachineGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NodeAuxDataMap::destroy(&raw mut (*this).call_counts);
        CommonNodeCache::destroy(&raw mut (*this).cache);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) {
        (*this).graph = graph;
        (*this).common = common;
        (*this).machine = machine;
        CommonNodeCache::construct(&raw mut (*this).cache, Self::zone(this));
        NodeAuxDataMap::construct(&raw mut (*this).call_counts, Self::zone(this));
        (*this).dead = std::ptr::null_mut::<Node>();
    }

    #[inline]
    pub unsafe fn uint32_constant(this: *mut Self, value: u32) -> *mut Node {
        Self::int32_constant(this, bit_cast::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn uint64_constant(this: *mut Self, value: usize) -> *mut Node {
        Self::int64_constant(this, bit_cast::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn pointer_constant(this: *mut Self, value: *mut rt::c_void) -> *mut Node {
        Self::pointer_constant_isize(this, value as usize as isize)
    }

    /// Global cache of the dead node.
    #[inline]
    pub unsafe fn dead(this: *mut Self) -> *mut Node {
        if !(*this).dead.is_null() {
            (*this).dead
        } else {
            (*this).dead = TFGraph::new_node_2((*this).graph, CommonOperatorBuilder::dead((*this).common));
            (*this).dead
        }
    }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    /// Creates a new (unique) int32_constant node.
    pub unsafe fn unique_int32_constant(this: *mut Self, value: i32) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::int32_constant(Self::common(this), value))
    }

    pub unsafe fn unique_int64_constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::int64_constant(Self::common(this), value))
    }

    /// Creates an int32_constant node, usually canonicalized.
    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        let loc = CommonNodeCache::find_int32_constant(&raw mut (*this).cache, value);
        if (*loc).is_null() {
            *loc = Self::unique_int32_constant(this, value);
        }
        *loc
    }

    /// Creates a int64_constant node, usually canonicalized.
    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *mut Node {
        let loc = CommonNodeCache::find_int64_constant(&raw mut (*this).cache, value);
        if (*loc).is_null() {
            *loc = Self::unique_int64_constant(this, value);
        }
        *loc
    }

    /// Creates an Int32Constant/Int64Constant node, depending on the word size of
    /// the target machine.
    /// TODO(turbofan): Code using Int32Constant/Int64Constant to store pointer
    /// constants is probably not serializable.
    pub unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> *mut Node {
        if MachineOperatorBuilder::is32(Self::machine(this)) {
            Self::int32_constant(this, value as i32)
        } else {
            Self::int64_constant(this, value)
        }
    }

    pub unsafe fn uint_ptr_constant(this: *mut Self, value: usize) -> *mut Node {
        if MachineOperatorBuilder::is32(Self::machine(this)) {
            Self::uint32_constant(this, value as u32)
        } else {
            Self::uint64_constant(this, value)
        }
    }

    pub unsafe fn unique_int_ptr_constant(this: *mut Self, value: isize) -> *mut Node {
        if MachineOperatorBuilder::is32(Self::machine(this)) {
            Self::unique_int32_constant(this, value as i32)
        } else {
            Self::unique_int64_constant(this, value)
        }
    }

    pub unsafe fn tagged_index_constant(this: *mut Self, value: isize) -> *mut Node {
        let value32 = value as i32;
        let loc = CommonNodeCache::find_tagged_index_constant(&raw mut (*this).cache, value32);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::tagged_index_constant(Self::common(this), value32),
            );
        }
        *loc
    }

    pub unsafe fn relocatable_int32_constant(this: *mut Self, value: i32, rmode: RelocInfoMode) -> *mut Node {
        let loc = CommonNodeCache::find_relocatable_int32_constant(&raw mut (*this).cache, value, rmode as i8);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::relocatable_int32_constant(Self::common(this), value, rmode),
            );
        }
        *loc
    }

    pub unsafe fn relocatable_int64_constant(this: *mut Self, value: isize, rmode: RelocInfoMode) -> *mut Node {
        let loc = CommonNodeCache::find_relocatable_int64_constant(&raw mut (*this).cache, value, rmode as i8);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::relocatable_int64_constant(Self::common(this), value, rmode),
            );
        }
        *loc
    }

    pub unsafe fn relocatable_int_ptr_constant(this: *mut Self, value: isize, rmode: RelocInfoMode) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::relocatable_int64_constant(this, value, rmode)
        } else {
            Self::relocatable_int32_constant(this, value as i32, rmode)
        }
    }

    pub unsafe fn relocatable_wasm_builtin_call_target(this: *mut Self, builtin: Builtin) -> *mut Node {
        Self::relocatable_int_ptr_constant(this, builtin as isize, RelocInfoMode::WASM_STUB_CALL)
    }

    /// Creates a float32_constant node, usually canonicalized.
    pub unsafe fn float32_constant(this: *mut Self, value: f32) -> *mut Node {
        let loc = CommonNodeCache::find_float32_constant(&raw mut (*this).cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::float32_constant(Self::common(this), value),
            );
        }
        *loc
    }

    /// Creates a float64_constant node, usually canonicalized.
    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *mut Node {
        Self::float64_constant_float64(this, Float64::from_bits(bit_cast::<f64, usize>(&raw const value)))
    }

    pub unsafe fn float64_constant_float64(this: *mut Self, value: Float64) -> *mut Node {
        let loc = CommonNodeCache::find_float64_constant(&raw mut (*this).cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::float64_constant_float64(Self::common(this), value),
            );
        }
        *loc
    }

    /// Creates a pointer_constant node.
    pub unsafe fn pointer_constant_isize(this: *mut Self, value: isize) -> *mut Node {
        let loc = CommonNodeCache::find_pointer_constant(&raw mut (*this).cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::pointer_constant(Self::common(this), value),
            );
        }
        *loc
    }

    /// Creates an ExternalConstant node, usually canonicalized.
    pub unsafe fn external_constant(this: *mut Self, reference: ExternalReference) -> *mut Node {
        let loc = CommonNodeCache::find_external_constant(&raw mut (*this).cache, reference);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::external_constant(Self::common(this), &raw const reference),
            );
        }
        *loc
    }

    pub unsafe fn external_constant_function_id(this: *mut Self, function_id: FunctionId) -> *mut Node {
        Self::external_constant(this, ExternalReference::create_function_id(function_id))
    }
}
