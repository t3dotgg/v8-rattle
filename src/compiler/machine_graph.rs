// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-graph.cc, src/compiler/machine-graph.h

use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfo_Mode};
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler::common_node_cache::CommonNodeCache;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxDataMap_i32_m1;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;

impl MachineGraph {
    /// Creates a new (unique) Int32Constant node.
    pub unsafe fn UniqueInt32Constant(this: *mut Self, value: i32) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Int32Constant(Self::common(this), value))
    }

    pub unsafe fn UniqueInt64Constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Int64Constant(Self::common(this), value))
    }

    /// Creates an Int32Constant node, usually canonicalized.
    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        let loc = CommonNodeCache::FindInt32Constant(&raw mut (*this).cache_, value);
        if (*loc).is_null() {
            *loc = Self::UniqueInt32Constant(this, value);
        }
        *loc
    }

    /// Creates a Int64Constant node, usually canonicalized.
    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *mut Node {
        let loc = CommonNodeCache::FindInt64Constant(&raw mut (*this).cache_, value);
        if (*loc).is_null() {
            *loc = Self::UniqueInt64Constant(this, value);
        }
        *loc
    }

    /// Creates an Int32Constant/Int64Constant node, depending on the word size of
    /// the target machine.
    /// TODO(turbofan): Code using Int32Constant/Int64Constant to store pointer
    /// constants is probably not serializable.
    pub unsafe fn IntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        if MachineOperatorBuilder::Is32(Self::machine(this)) {
            Self::Int32Constant(this, value as i32)
        } else {
            Self::Int64Constant(this, value)
        }
    }

    pub unsafe fn UintPtrConstant(this: *mut Self, value: usize) -> *mut Node {
        if MachineOperatorBuilder::Is32(Self::machine(this)) {
            Self::Uint32Constant(this, value as u32)
        } else {
            Self::Uint64Constant(this, value)
        }
    }

    pub unsafe fn UniqueIntPtrConstant(this: *mut Self, value: isize) -> *mut Node {
        if MachineOperatorBuilder::Is32(Self::machine(this)) {
            Self::UniqueInt32Constant(this, value as i32)
        } else {
            Self::UniqueInt64Constant(this, value)
        }
    }

    pub unsafe fn TaggedIndexConstant(this: *mut Self, value: isize) -> *mut Node {
        let value32 = value as i32;
        let loc = CommonNodeCache::FindTaggedIndexConstant(&raw mut (*this).cache_, value32);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::TaggedIndexConstant(Self::common(this), value32),
            );
        }
        *loc
    }

    pub unsafe fn RelocatableInt32Constant(this: *mut Self, value: i32, rmode: RelocInfo_Mode) -> *mut Node {
        let loc = CommonNodeCache::FindRelocatableInt32Constant(&raw mut (*this).cache_, value, rmode);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::RelocatableInt32Constant(Self::common(this), value, rmode),
            );
        }
        *loc
    }

    pub unsafe fn RelocatableInt64Constant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *mut Node {
        let loc = CommonNodeCache::FindRelocatableInt64Constant(&raw mut (*this).cache_, value, rmode);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::RelocatableInt64Constant(Self::common(this), value, rmode),
            );
        }
        *loc
    }

    pub unsafe fn RelocatableIntPtrConstant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *mut Node {
        if kSystemPointerSize == 8 {
            Self::RelocatableInt64Constant(this, value, rmode)
        } else {
            Self::RelocatableInt32Constant(this, value as i32, rmode)
        }
    }

    pub unsafe fn RelocatableWasmBuiltinCallTarget(this: *mut Self, builtin: Builtin) -> *mut Node {
        Self::RelocatableIntPtrConstant(this, builtin as isize, RelocInfo::WASM_STUB_CALL)
    }

    /// Creates a Float32Constant node, usually canonicalized.
    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> *mut Node {
        let loc = CommonNodeCache::FindFloat32Constant(&raw mut (*this).cache_, value);
        if (*loc).is_null() {
            *loc =
                TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Float32Constant(Self::common(this), value));
        }
        *loc
    }

    /// Creates a Float64Constant node, usually canonicalized.
    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *mut Node {
        Self::Float64Constant_Float64(
            this,
            Float64::FromBits(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value)),
        )
    }

    pub unsafe fn Float64Constant_Float64(this: *mut Self, value: Float64) -> *mut Node {
        let loc = CommonNodeCache::FindFloat64Constant(&raw mut (*this).cache_, value);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::Float64Constant_Float64(Self::common(this), value),
            );
        }
        *loc
    }

    /// Creates a PointerConstant node.
    pub unsafe fn PointerConstant(this: *mut Self, value: isize) -> *mut Node {
        let loc = CommonNodeCache::FindPointerConstant(&raw mut (*this).cache_, value);
        if (*loc).is_null() {
            *loc =
                TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::PointerConstant(Self::common(this), value));
        }
        *loc
    }

    /// Creates an ExternalConstant node, usually canonicalized.
    pub unsafe fn ExternalConstant_ExternalReference(this: *mut Self, reference: ExternalReference) -> *mut Node {
        let loc = CommonNodeCache::FindExternalConstant(&raw mut (*this).cache_, reference);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::ExternalConstant(Self::common(this), &raw const reference),
            );
        }
        *loc
    }

    pub unsafe fn ExternalConstant(this: *mut Self, function_id: Runtime_FunctionId) -> *mut Node {
        Self::ExternalConstant_ExternalReference(this, ExternalReference::Create(function_id))
    }
}

/// Implements a facade on a TFGraph, enhancing the graph with machine-specific
/// notions, including a builder for common and machine operators, as well
/// as caching primitive constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineGraph {
    pub graph_: *mut TFGraph,
    pub common_: *mut CommonOperatorBuilder,
    pub machine_: *mut MachineOperatorBuilder,
    pub cache_: CommonNodeCache,
    pub call_counts_: NodeAuxDataMap_i32_m1,
    pub Dead_: *mut Node,
}

impl MachineGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NodeAuxDataMap_i32_m1::dtor(&raw mut (*this).call_counts_);
        CommonNodeCache::dtor(&raw mut (*this).cache_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) {
        (*this).graph_ = graph;
        (*this).common_ = common;
        (*this).machine_ = machine;
        CommonNodeCache::ctor(&raw mut (*this).cache_, Self::zone(this));
        NodeAuxDataMap_i32_m1::ctor(&raw mut (*this).call_counts_, Self::zone(this));
        (*this).Dead_ = std::ptr::null_mut::<Node>();
    }

    #[inline]
    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> *mut Node {
        Self::Int32Constant(this, base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> *mut Node {
        Self::Int64Constant(this, base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn PointerConstant_void(this: *mut Self, value: *mut rt::c_void) -> *mut Node {
        Self::PointerConstant(this, value as usize as isize)
    }

    /// Global cache of the dead node.
    #[inline]
    pub unsafe fn Dead(this: *mut Self) -> *mut Node {
        if !(*this).Dead_.is_null() {
            (*this).Dead_
        } else {
            (*this).Dead_ = TFGraph::NewNode((*this).graph_, CommonOperatorBuilder::Dead((*this).common_));
            (*this).Dead_
        }
    }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { (*this).common_ }

    #[inline]
    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder { (*this).machine_ }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }
}
