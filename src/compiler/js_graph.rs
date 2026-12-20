// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-graph.cc, src/compiler/js-graph.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode, TNodeNumber, UntaggedT};
use crate::src::common::globals::ArgvMode;
use crate::src::compiler::common_node_cache::CommonNodeCache;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::heap_refs::{HeapNumberRef, HeapObjectRef, HoleType, ObjectRef, OddballType, StringRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    HashTableHole, Hole, OptimizedOut, PromiseHole, PropertyCellHole, StaleRegister, TdzHole, TheHole,
    UninitializedHole,
};
use crate::src::objects::map::Map;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{is_any_hole_heap_object, is_true_object};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Implements a facade on a TFGraph, enhancing the graph with JS-specific
/// notions, including various builders for operators, canonicalized global
/// constants, and various helper methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraph {
    pub base: MachineGraph,
    pub isolate: *mut Isolate,
    pub javascript: *mut JSOperatorBuilder,
    pub simplified: *mut SimplifiedOperatorBuilder,
    pub allocate_in_young_generation_stub_constant: *mut Node,
    pub allocate_in_old_generation_stub_constant: *mut Node,
    pub wasm_allocate_in_young_generation_stub_constant: *mut Node,
    pub wasm_allocate_in_old_generation_stub_constant: *mut Node,
    pub array_constructor_stub_constant: *mut Node,
    pub bigint_map_constant: *mut Node,
    pub boolean_map_constant: *mut Node,
    pub to_number_builtin_constant: *mut Node,
    pub plain_primitive_to_number_builtin_constant: *mut Node,
    pub empty_fixed_array_constant: *mut Node,
    pub empty_string_constant: *mut Node,
    pub fixed_array_map_constant: *mut Node,
    pub property_array_map_constant: *mut Node,
    pub fixed_double_array_map_constant: *mut Node,
    pub weak_fixed_array_map_constant: *mut Node,
    pub heap_number_map_constant: *mut Node,
    pub undefined_constant: *mut Node,
    pub the_hole_constant: *mut Node,
    pub property_cell_hole_constant: *mut Node,
    pub hash_table_hole_constant: *mut Node,
    pub promise_hole_constant: *mut Node,
    pub tdz_hole_constant: *mut Node,
    pub uninitialized_constant: *mut Node,
    pub optimized_out_constant: *mut Node,
    pub stale_register_constant: *mut Node,
    pub true_constant: *mut Node,
    pub false_constant: *mut Node,
    pub null_constant: *mut Node,
    pub zero_constant: *mut Node,
    pub minus_zero_constant: *mut Node,
    pub one_constant: *mut Node,
    pub minus_one_constant: *mut Node,
    pub nan_constant: *mut Node,
    pub empty_state_values: *mut Node,
    pub single_dead_typed_state_values: *mut Node,
    pub external_object_map_constant: *mut Node,
    pub context_cell_map_constant: *mut Node,
    pub c_entry_stub1_constant: *mut Node,
    pub c_entry_stub2_constant: *mut Node,
    pub c_entry_stub3_constant: *mut Node,
    pub c_entry_stub1_with_builtin_exit_frame_constant: *mut Node,
}

impl JSGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MachineGraph::destroy(this as *mut MachineGraph); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        javascript: *mut JSOperatorBuilder,
        simplified: *mut SimplifiedOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) {
        MachineGraph::construct(this as *mut MachineGraph, graph, common, machine);
        (*this).isolate = isolate;
        (*this).javascript = javascript;
        (*this).simplified = simplified;
        (*this).allocate_in_young_generation_stub_constant = std::ptr::null_mut::<Node>();
        (*this).allocate_in_old_generation_stub_constant = std::ptr::null_mut::<Node>();
        (*this).wasm_allocate_in_young_generation_stub_constant = std::ptr::null_mut::<Node>();
        (*this).wasm_allocate_in_old_generation_stub_constant = std::ptr::null_mut::<Node>();
        (*this).array_constructor_stub_constant = std::ptr::null_mut::<Node>();
        (*this).bigint_map_constant = std::ptr::null_mut::<Node>();
        (*this).boolean_map_constant = std::ptr::null_mut::<Node>();
        (*this).to_number_builtin_constant = std::ptr::null_mut::<Node>();
        (*this).plain_primitive_to_number_builtin_constant = std::ptr::null_mut::<Node>();
        (*this).empty_fixed_array_constant = std::ptr::null_mut::<Node>();
        (*this).empty_string_constant = std::ptr::null_mut::<Node>();
        (*this).fixed_array_map_constant = std::ptr::null_mut::<Node>();
        (*this).property_array_map_constant = std::ptr::null_mut::<Node>();
        (*this).fixed_double_array_map_constant = std::ptr::null_mut::<Node>();
        (*this).weak_fixed_array_map_constant = std::ptr::null_mut::<Node>();
        (*this).heap_number_map_constant = std::ptr::null_mut::<Node>();
        (*this).undefined_constant = std::ptr::null_mut::<Node>();
        (*this).the_hole_constant = std::ptr::null_mut::<Node>();
        (*this).property_cell_hole_constant = std::ptr::null_mut::<Node>();
        (*this).hash_table_hole_constant = std::ptr::null_mut::<Node>();
        (*this).promise_hole_constant = std::ptr::null_mut::<Node>();
        (*this).tdz_hole_constant = std::ptr::null_mut::<Node>();
        (*this).uninitialized_constant = std::ptr::null_mut::<Node>();
        (*this).optimized_out_constant = std::ptr::null_mut::<Node>();
        (*this).stale_register_constant = std::ptr::null_mut::<Node>();
        (*this).true_constant = std::ptr::null_mut::<Node>();
        (*this).false_constant = std::ptr::null_mut::<Node>();
        (*this).null_constant = std::ptr::null_mut::<Node>();
        (*this).zero_constant = std::ptr::null_mut::<Node>();
        (*this).minus_zero_constant = std::ptr::null_mut::<Node>();
        (*this).one_constant = std::ptr::null_mut::<Node>();
        (*this).minus_one_constant = std::ptr::null_mut::<Node>();
        (*this).nan_constant = std::ptr::null_mut::<Node>();
        (*this).empty_state_values = std::ptr::null_mut::<Node>();
        (*this).single_dead_typed_state_values = std::ptr::null_mut::<Node>();
        (*this).external_object_map_constant = std::ptr::null_mut::<Node>();
        (*this).context_cell_map_constant = std::ptr::null_mut::<Node>();
        (*this).c_entry_stub1_constant = std::ptr::null_mut::<Node>();
        (*this).c_entry_stub2_constant = std::ptr::null_mut::<Node>();
        (*this).c_entry_stub3_constant = std::ptr::null_mut::<Node>();
        (*this).c_entry_stub1_with_builtin_exit_frame_constant = std::ptr::null_mut::<Node>();
    }

    /// Used for stubs and runtime functions with no context. (alias: SMI zero)
    #[inline]
    pub unsafe fn no_context_constant(this: *mut Self) -> TNodeNumber { Self::zero_constant(this) }

    /// Creates a HeapConstant node for either true or false.
    #[inline]
    pub unsafe fn boolean_constant(this: *mut Self, is_true: bool) -> TNode<Boolean> {
        if is_true {
            TNode::<Boolean>::from_t_node_true(Self::true_constant(this))
        } else {
            TNode::<Boolean>::from_t_node_false(Self::false_constant(this))
        }
    }

    #[inline]
    pub unsafe fn smi_constant(this: *mut Self, immediate: i32) -> *mut Node {
        Self::constant_no_hole(this, immediate as f64)
    }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { (*this).javascript }

    #[inline]
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder { (*this).simplified }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for JSGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraph) { JSGraph::destroy(this) }
}

impl JSGraph {
    /// CEntryStubs are cached depending on the result size and other flags.
    pub unsafe fn c_entry_stub_constant(
        this: *mut Self,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
    ) -> *mut Node {
        if matches!(argv_mode, ArgvMode::Stack) {
            if !builtin_exit_frame {
                let ptr: *mut *mut Node = if result_size == 1 {
                    &raw mut (*this).c_entry_stub1_constant
                } else if result_size == 2 {
                    &raw mut (*this).c_entry_stub2_constant
                } else {
                    &raw mut (*this).c_entry_stub3_constant
                };
                return if !(*ptr).is_null() {
                    *ptr
                } else {
                    *ptr = Self::heap_constant_no_hole(
                        this,
                        Handle::<HeapObject>::from_handle::<Code>(CodeFactory::c_entry(
                            Self::isolate(this),
                            result_size,
                            argv_mode,
                            builtin_exit_frame,
                            false,
                        )),
                    );
                    *ptr
                };
            }
            let ptr: *mut *mut Node = if builtin_exit_frame {
                &raw mut (*this).c_entry_stub1_with_builtin_exit_frame_constant
            } else {
                &raw mut (*this).c_entry_stub1_constant
            };
            return if !(*ptr).is_null() {
                *ptr
            } else {
                *ptr = Self::heap_constant_no_hole(
                    this,
                    Handle::<HeapObject>::from_handle::<Code>(CodeFactory::c_entry(
                        Self::isolate(this),
                        result_size,
                        argv_mode,
                        builtin_exit_frame,
                        false,
                    )),
                );
                *ptr
            };
        }
        Self::heap_constant_no_hole(
            this,
            Handle::<HeapObject>::from_handle::<Code>(CodeFactory::c_entry(
                Self::isolate(this),
                result_size,
                argv_mode,
                builtin_exit_frame,
                false,
            )),
        )
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Checks that we do not emit a Hole value, use this whenever possible.
    pub unsafe fn constant_no_hole_object_ref(
        this: *mut Self,
        mut ref_: ObjectRef,
        broker: *mut JSHeapBroker,
    ) -> *mut Node {
        // This CHECK is security critical, we should never observe a hole
        // here.  Please do not remove this! (crbug.com/1486789)
        check!(
            ObjectRef::is_smi(&raw const ref_)
                || ObjectRef::is_heap_number(&raw const ref_)
                || matches!(ObjectRef::hole_type(&raw const ref_), HoleType::None),
            c"ref.IsSmi() || ref.IsHeapNumber() || ref.HoleType() == HoleType::kNone"
        );
        if ObjectRef::is_string(&raw const ref_) {
            ref_ = StringRef::unpack_if_thin(&mut ObjectRef::as_string(&raw const ref_), broker).base.base.base;
        }
        Self::constant(this, ref_, broker)
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Use this if you really need to emit Hole values.
    pub unsafe fn constant_maybe_hole(this: *mut Self, ref_: ObjectRef, broker: *mut JSHeapBroker) -> *mut Node {
        Self::constant(this, ref_, broker)
    }

    /// Internal helper that creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    pub unsafe fn constant(this: *mut Self, ref_: ObjectRef, broker: *mut JSHeapBroker) -> *mut Node {
        if ObjectRef::is_smi(&raw const ref_) {
            return Self::constant_no_hole(this, ObjectRef::as_smi(&raw const ref_) as f64);
        }
        if ObjectRef::is_heap_number(&raw const ref_) {
            return Self::constant_no_hole(this, HeapNumberRef::value(&ObjectRef::as_heap_number(&raw const ref_)));
        }
        match ObjectRef::hole_type(&raw const ref_) {
            HoleType::None => {}
            HoleType::TheHole => return Self::the_hole_constant(this).to_node_ptr(),
            HoleType::PropertyCellHole => return Self::property_cell_hole_constant(this).to_node_ptr(),
            HoleType::HashTableHole => return Self::hash_table_hole_constant(this).to_node_ptr(),
            HoleType::PromiseHole => return Self::promise_hole_constant(this).to_node_ptr(),
            HoleType::TdzHole => return Self::tdz_hole_constant(this).to_node_ptr(),
            HoleType::OptimizedOut => return Self::optimized_out_constant(this).to_node_ptr(),
            HoleType::StaleRegister => return Self::stale_register_constant(this).to_node_ptr(),
            HoleType::UninitializedHole => return Self::uninitialized_constant(this).to_node_ptr(),
            HoleType::ExceptionHole
            | HoleType::TerminationException
            | HoleType::ArgumentsMarker
            | HoleType::SelfReferenceMarker
            | HoleType::BasicBlockCountersMarker => {
                unreachable!();
            }
        }
        let oddball_type =
            HeapObjectRef::get_heap_object_type(&ObjectRef::as_heap_object(&raw const ref_), broker).oddball_type();
        if matches!(oddball_type, OddballType::Undefined) {
            Self::undefined_constant(this).to_node_ptr()
        } else if matches!(oddball_type, OddballType::Null) {
            Self::null_constant(this).to_node_ptr()
        } else if matches!(oddball_type, OddballType::Boolean) {
            if is_true_object(ObjectRef::object(&raw const ref_).deref_object()) {
                Self::true_constant(this).to_node_ptr()
            } else {
                Self::false_constant(this).to_node_ptr()
            }
        } else {
            Self::heap_constant_no_hole(this, HeapObjectRef::object(&ObjectRef::as_heap_object(&raw const ref_)))
        }
    }

    /// Creates a Constant node that holds a mutable Heap Number.
    /// This is different from constant_no_hole, which reads the double value and
    /// creates a Constant node from it.
    pub unsafe fn constant_mutable_heap_number(
        this: *mut Self,
        ref_: HeapNumberRef,
        broker: *mut JSHeapBroker,
    ) -> *mut Node {
        Self::heap_constant_no_hole(this, HeapObjectRef::object(&ObjectRef::as_heap_object(&raw const ref_.base.base)))
    }

    /// Creates a number_constant node, usually canonicalized.
    pub unsafe fn constant_no_hole(this: *mut Self, value: f64) -> *mut Node {
        Self::constant_no_hole_float64(this, Float64::from_bits(bit_cast::<f64, usize>(&raw const value)))
    }

    pub unsafe fn constant_no_hole_float64(this: *mut Self, value: Float64) -> *mut Node {
        if value.eq(Float64::with_value(0.0)) {
            return Self::zero_constant(this).to_node_ptr();
        }
        if value.eq(Float64::with_value(1.0)) {
            return Self::one_constant(this).to_node_ptr();
        }
        // Constant double values are always real double values, never sentinel
        // values.
        if Float64::is_nan(&raw const value) {
            return Self::nan_constant(this).to_node_ptr();
        }
        // TODO(leszeks): Make number_constant store Float64 too.
        Self::number_constant(this, Float64::get_scalar(&raw const value))
    }

    /// Internal helper to canonicalize a number constant.
    pub unsafe fn number_constant(this: *mut Self, value: f64) -> *mut Node {
        let loc = CommonNodeCache::find_number_constant(&raw mut (*this).base.cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::number_constant(MachineGraph::common(this as *const MachineGraph), value),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// Checks that we don't emit hole values. Use this if possible to emit
    /// JSReceiver heap constants.
    pub unsafe fn heap_constant_no_hole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        check!(!is_any_hole_heap_object(value.deref_heap_object()), c"!IsAnyHole(*value)");
        let loc = CommonNodeCache::find_heap_constant(&raw mut (*this).base.cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::heap_constant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This can be used whenever we might need to emit a hole value or a
    /// JSReceiver. Use this cautiously only if you really need it.
    pub unsafe fn heap_constant_maybe_hole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        let loc = CommonNodeCache::find_heap_constant(&raw mut (*this).base.cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::heap_constant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This is only used to emit hole values. Use this if you are sure that you
    /// only emit a Hole value.
    pub unsafe fn heap_constant_hole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        let loc = CommonNodeCache::find_heap_constant(&raw mut (*this).base.cache, value);
        if (*loc).is_null() {
            *loc = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::heap_constant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Createas a trusted_heap_constant node.
    /// This is similar to HeapConstant, but for constants that live in trusted
    /// space (having a different cage base) and therefore shouldn't be compressed.
    pub unsafe fn trusted_heap_constant(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        // TODO(pthier): Consider also caching trusted constants. Right now they are
        // only used for RegExp data as part of RegExp literals and it should be
        // uncommon for the same literal to appear multiple times.
        TFGraph::new_node_2(
            MachineGraph::graph(this as *const MachineGraph),
            CommonOperatorBuilder::trusted_heap_constant(
                MachineGraph::common(this as *const MachineGraph),
                &raw const value,
            ),
        )
    }

    /// Adds all the cached nodes to the given list.
    pub unsafe fn get_cached_nodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        CommonNodeCache::get_cached_nodes(&raw mut (*this).base.cache, nodes);
        if !(*this).allocate_in_young_generation_stub_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).allocate_in_young_generation_stub_constant);
        }
        if !(*this).allocate_in_old_generation_stub_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).allocate_in_old_generation_stub_constant);
        }
        if !(*this).wasm_allocate_in_young_generation_stub_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(
                nodes,
                &raw const (*this).wasm_allocate_in_young_generation_stub_constant,
            );
        }
        if !(*this).wasm_allocate_in_old_generation_stub_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).wasm_allocate_in_old_generation_stub_constant);
        }
        if !(*this).array_constructor_stub_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).array_constructor_stub_constant);
        }
        if !(*this).bigint_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).bigint_map_constant);
        }
        if !(*this).boolean_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).boolean_map_constant);
        }
        if !(*this).to_number_builtin_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).to_number_builtin_constant);
        }
        if !(*this).plain_primitive_to_number_builtin_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).plain_primitive_to_number_builtin_constant);
        }
        if !(*this).empty_fixed_array_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).empty_fixed_array_constant);
        }
        if !(*this).empty_string_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).empty_string_constant);
        }
        if !(*this).fixed_array_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).fixed_array_map_constant);
        }
        if !(*this).property_array_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).property_array_map_constant);
        }
        if !(*this).fixed_double_array_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).fixed_double_array_map_constant);
        }
        if !(*this).weak_fixed_array_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).weak_fixed_array_map_constant);
        }
        if !(*this).heap_number_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).heap_number_map_constant);
        }
        if !(*this).undefined_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).undefined_constant);
        }
        if !(*this).the_hole_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).the_hole_constant);
        }
        if !(*this).property_cell_hole_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).property_cell_hole_constant);
        }
        if !(*this).hash_table_hole_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).hash_table_hole_constant);
        }
        if !(*this).promise_hole_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).promise_hole_constant);
        }
        if !(*this).tdz_hole_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).tdz_hole_constant);
        }
        if !(*this).uninitialized_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).uninitialized_constant);
        }
        if !(*this).optimized_out_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).optimized_out_constant);
        }
        if !(*this).stale_register_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).stale_register_constant);
        }
        if !(*this).true_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).true_constant);
        }
        if !(*this).false_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).false_constant);
        }
        if !(*this).null_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).null_constant);
        }
        if !(*this).zero_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).zero_constant);
        }
        if !(*this).minus_zero_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).minus_zero_constant);
        }
        if !(*this).one_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).one_constant);
        }
        if !(*this).minus_one_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).minus_one_constant);
        }
        if !(*this).nan_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).nan_constant);
        }
        if !(*this).empty_state_values.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).empty_state_values);
        }
        if !(*this).single_dead_typed_state_values.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).single_dead_typed_state_values);
        }
        if !(*this).external_object_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).external_object_map_constant);
        }
        if !(*this).context_cell_map_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).context_cell_map_constant);
        }
        if !(*this).c_entry_stub1_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).c_entry_stub1_constant);
        }
        if !(*this).c_entry_stub2_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).c_entry_stub2_constant);
        }
        if !(*this).c_entry_stub3_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(nodes, &raw const (*this).c_entry_stub3_constant);
        }
        if !(*this).c_entry_stub1_with_builtin_exit_frame_constant.is_null() {
            ZoneVector::<*mut Node>::push_back(
                nodes,
                &raw const (*this).c_entry_stub1_with_builtin_exit_frame_constant,
            );
        }
    }

    pub unsafe fn allocate_in_young_generation_stub_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).allocate_in_young_generation_stub_constant.is_null() {
            (*this).allocate_in_young_generation_stub_constant
        } else {
            (*this).allocate_in_young_generation_stub_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::AllocateInYoungGeneration,
                )),
            );
            (*this).allocate_in_young_generation_stub_constant
        })
    }

    pub unsafe fn allocate_in_old_generation_stub_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).allocate_in_old_generation_stub_constant.is_null() {
            (*this).allocate_in_old_generation_stub_constant
        } else {
            (*this).allocate_in_old_generation_stub_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::AllocateInOldGeneration,
                )),
            );
            (*this).allocate_in_old_generation_stub_constant
        })
    }

    pub unsafe fn wasm_allocate_in_young_generation_stub_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).wasm_allocate_in_young_generation_stub_constant.is_null() {
            (*this).wasm_allocate_in_young_generation_stub_constant
        } else {
            (*this).wasm_allocate_in_young_generation_stub_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::WasmAllocateInYoungGeneration,
                )),
            );
            (*this).wasm_allocate_in_young_generation_stub_constant
        })
    }

    pub unsafe fn wasm_allocate_in_old_generation_stub_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).wasm_allocate_in_old_generation_stub_constant.is_null() {
            (*this).wasm_allocate_in_old_generation_stub_constant
        } else {
            (*this).wasm_allocate_in_old_generation_stub_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::WasmAllocateInOldGeneration,
                )),
            );
            (*this).wasm_allocate_in_old_generation_stub_constant
        })
    }

    pub unsafe fn array_constructor_stub_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).array_constructor_stub_constant.is_null() {
            (*this).array_constructor_stub_constant
        } else {
            (*this).array_constructor_stub_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::ArrayConstructorImpl,
                )),
            );
            (*this).array_constructor_stub_constant
        })
    }

    pub unsafe fn bigint_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).bigint_map_constant.is_null() {
            (*this).bigint_map_constant
        } else {
            (*this).bigint_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::bigint_map::<Isolate>(Self::factory(
                    this,
                )
                    as *mut FactoryBase<Factory>)),
            );
            (*this).bigint_map_constant
        })
    }

    pub unsafe fn boolean_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).boolean_map_constant.is_null() {
            (*this).boolean_map_constant
        } else {
            (*this).boolean_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::boolean_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).boolean_map_constant
        })
    }

    pub unsafe fn to_number_builtin_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).to_number_builtin_constant.is_null() {
            (*this).to_number_builtin_constant
        } else {
            (*this).to_number_builtin_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::ToNumber,
                )),
            );
            (*this).to_number_builtin_constant
        })
    }

    pub unsafe fn plain_primitive_to_number_builtin_constant(this: *mut Self) -> TNode<Code> {
        TNode::unchecked_cast(if !(*this).plain_primitive_to_number_builtin_constant.is_null() {
            (*this).plain_primitive_to_number_builtin_constant
        } else {
            (*this).plain_primitive_to_number_builtin_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::PlainPrimitiveToNumber,
                )),
            );
            (*this).plain_primitive_to_number_builtin_constant
        })
    }

    pub unsafe fn empty_fixed_array_constant(this: *mut Self) -> TNode<FixedArray> {
        TNode::unchecked_cast(if !(*this).empty_fixed_array_constant.is_null() {
            (*this).empty_fixed_array_constant
        } else {
            (*this).empty_fixed_array_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<FixedArray>(FactoryBase::<Factory>::empty_fixed_array(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).empty_fixed_array_constant
        })
    }

    pub unsafe fn empty_string_constant(this: *mut Self) -> TNode<String> {
        TNode::unchecked_cast(if !(*this).empty_string_constant.is_null() {
            (*this).empty_string_constant
        } else {
            (*this).empty_string_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).empty_string_constant
        })
    }

    pub unsafe fn fixed_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).fixed_array_map_constant.is_null() {
            (*this).fixed_array_map_constant
        } else {
            (*this).fixed_array_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::fixed_array_map(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).fixed_array_map_constant
        })
    }

    pub unsafe fn property_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).property_array_map_constant.is_null() {
            (*this).property_array_map_constant
        } else {
            (*this).property_array_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::property_array_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).property_array_map_constant
        })
    }

    pub unsafe fn fixed_double_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).fixed_double_array_map_constant.is_null() {
            (*this).fixed_double_array_map_constant
        } else {
            (*this).fixed_double_array_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::fixed_double_array_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).fixed_double_array_map_constant
        })
    }

    pub unsafe fn weak_fixed_array_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).weak_fixed_array_map_constant.is_null() {
            (*this).weak_fixed_array_map_constant
        } else {
            (*this).weak_fixed_array_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::weak_fixed_array_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).weak_fixed_array_map_constant
        })
    }

    pub unsafe fn heap_number_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).heap_number_map_constant.is_null() {
            (*this).heap_number_map_constant
        } else {
            (*this).heap_number_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::heap_number_map(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).heap_number_map_constant
        })
    }

    pub unsafe fn undefined_constant(this: *mut Self) -> TNode<Undefined> {
        TNode::unchecked_cast(if !(*this).undefined_constant.is_null() {
            (*this).undefined_constant
        } else {
            (*this).undefined_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Self::factory(
                    this,
                )
                    as *mut FactoryBase<Factory>)),
            );
            (*this).undefined_constant
        })
    }

    pub unsafe fn the_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).the_hole_constant.is_null() {
            (*this).the_hole_constant
        } else {
            (*this).the_hole_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).the_hole_constant
        })
    }

    pub unsafe fn property_cell_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).property_cell_hole_constant.is_null() {
            (*this).property_cell_hole_constant
        } else {
            (*this).property_cell_hole_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<PropertyCellHole>(
                    FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).property_cell_hole_constant
        })
    }

    pub unsafe fn hash_table_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).hash_table_hole_constant.is_null() {
            (*this).hash_table_hole_constant
        } else {
            (*this).hash_table_hole_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<HashTableHole>(FactoryBase::<Factory>::hash_table_hole_value::<
                    Isolate,
                >(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).hash_table_hole_constant
        })
    }

    pub unsafe fn promise_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).promise_hole_constant.is_null() {
            (*this).promise_hole_constant
        } else {
            (*this).promise_hole_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<PromiseHole>(
                    FactoryBase::<Factory>::promise_hole_value::<Isolate>(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).promise_hole_constant
        })
    }

    pub unsafe fn tdz_hole_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).tdz_hole_constant.is_null() {
            (*this).tdz_hole_constant
        } else {
            (*this).tdz_hole_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<TdzHole>(FactoryBase::<Factory>::tdz_hole_value::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).tdz_hole_constant
        })
    }

    pub unsafe fn uninitialized_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).uninitialized_constant.is_null() {
            (*this).uninitialized_constant
        } else {
            (*this).uninitialized_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<UninitializedHole>(FactoryBase::<Factory>::uninitialized_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).uninitialized_constant
        })
    }

    pub unsafe fn optimized_out_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).optimized_out_constant.is_null() {
            (*this).optimized_out_constant
        } else {
            (*this).optimized_out_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<OptimizedOut>(FactoryBase::<Factory>::optimized_out::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).optimized_out_constant
        })
    }

    pub unsafe fn stale_register_constant(this: *mut Self) -> TNode<Hole> {
        TNode::unchecked_cast(if !(*this).stale_register_constant.is_null() {
            (*this).stale_register_constant
        } else {
            (*this).stale_register_constant = Self::heap_constant_hole(
                this,
                Handle::<HeapObject>::from_handle::<StaleRegister>(FactoryBase::<Factory>::stale_register::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).stale_register_constant
        })
    }

    pub unsafe fn true_constant(this: *mut Self) -> TNode<True> {
        TNode::unchecked_cast(if !(*this).true_constant.is_null() {
            (*this).true_constant
        } else {
            (*this).true_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).true_constant
        })
    }

    pub unsafe fn false_constant(this: *mut Self) -> TNode<False> {
        TNode::unchecked_cast(if !(*this).false_constant.is_null() {
            (*this).false_constant
        } else {
            (*this).false_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).false_constant
        })
    }

    pub unsafe fn null_constant(this: *mut Self) -> TNode<Null> {
        TNode::unchecked_cast(if !(*this).null_constant.is_null() {
            (*this).null_constant
        } else {
            (*this).null_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            (*this).null_constant
        })
    }

    pub unsafe fn zero_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(if !(*this).zero_constant.is_null() {
            (*this).zero_constant
        } else {
            (*this).zero_constant = Self::number_constant(this, 0.0);
            (*this).zero_constant
        })
    }

    pub unsafe fn minus_zero_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(if !(*this).minus_zero_constant.is_null() {
            (*this).minus_zero_constant
        } else {
            (*this).minus_zero_constant = Self::number_constant(this, -0.0);
            (*this).minus_zero_constant
        })
    }

    pub unsafe fn one_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(if !(*this).one_constant.is_null() {
            (*this).one_constant
        } else {
            (*this).one_constant = Self::number_constant(this, 1.0);
            (*this).one_constant
        })
    }

    pub unsafe fn minus_one_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(if !(*this).minus_one_constant.is_null() {
            (*this).minus_one_constant
        } else {
            (*this).minus_one_constant = Self::number_constant(this, -1.0);
            (*this).minus_one_constant
        })
    }

    pub unsafe fn nan_constant(this: *mut Self) -> TNodeNumber {
        TNodeNumber::unchecked_cast(if !(*this).nan_constant.is_null() {
            (*this).nan_constant
        } else {
            (*this).nan_constant = Self::number_constant(this, f64::NAN);
            (*this).nan_constant
        })
    }

    pub unsafe fn empty_state_values(this: *mut Self) -> TNode<UntaggedT> {
        TNode::unchecked_cast(if !(*this).empty_state_values.is_null() {
            (*this).empty_state_values
        } else {
            (*this).empty_state_values = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::state_values(
                    MachineGraph::common(this as *const MachineGraph),
                    0,
                    SparseInputMask::dense(),
                ),
            );
            (*this).empty_state_values
        })
    }

    pub unsafe fn single_dead_typed_state_values(this: *mut Self) -> TNode<UntaggedT> {
        TNode::unchecked_cast(if !(*this).single_dead_typed_state_values.is_null() {
            (*this).single_dead_typed_state_values
        } else {
            (*this).single_dead_typed_state_values = TFGraph::new_node_2(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::typed_state_values(
                    MachineGraph::common(this as *const MachineGraph),
                    Zone::make::<ZoneVector<MachineType>>(
                        TFGraph::zone(MachineGraph::graph(this as *const MachineGraph)),
                        ZoneVector::<MachineType>::with_size(
                            0,
                            TFGraph::zone(MachineGraph::graph(this as *const MachineGraph)),
                        ),
                    ),
                    SparseInputMask::new(SparseInputMask::END_MARKER << 1),
                ),
            );
            (*this).single_dead_typed_state_values
        })
    }

    pub unsafe fn external_object_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).external_object_map_constant.is_null() {
            (*this).external_object_map_constant
        } else {
            (*this).external_object_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::external_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).external_object_map_constant
        })
    }

    pub unsafe fn context_cell_map_constant(this: *mut Self) -> TNode<Map> {
        TNode::unchecked_cast(if !(*this).context_cell_map_constant.is_null() {
            (*this).context_cell_map_constant
        } else {
            (*this).context_cell_map_constant = Self::heap_constant_no_hole(
                this,
                Handle::<HeapObject>::from_handle::<Map>(FactoryBase::<Factory>::context_cell_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).context_cell_map_constant
        })
    }
}
