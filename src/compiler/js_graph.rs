// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-graph.cc, src/compiler/js-graph.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode, UntaggedT};
use crate::src::common::globals::ArgvMode;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::heap_refs::{HeapNumberRef, HoleType, ObjectRef, OddballType};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::factory::Factory;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::map::Map;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{is_any_hole_heap_object, is_true_object};
use crate::src::objects::string::String;
use crate::src::objects::union::Number;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_trusted_object_heap_object};

/// Implements a facade on a TFGraph, enhancing the graph with JS-specific
/// notions, including various builders for operators, canonicalized global
/// constants, and various helper methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraph {
    pub base: MachineGraph,
    pub isolate: Ptr<Isolate>,
    pub javascript: Ptr<JSOperatorBuilder>,
    pub simplified: Ptr<SimplifiedOperatorBuilder>,
    pub allocate_in_young_generation_stub_constant: Ptr<Node>,
    pub allocate_in_old_generation_stub_constant: Ptr<Node>,
    pub wasm_allocate_in_young_generation_stub_constant: Ptr<Node>,
    pub wasm_allocate_in_old_generation_stub_constant: Ptr<Node>,
    pub array_constructor_stub_constant: Ptr<Node>,
    pub bigint_map_constant: Ptr<Node>,
    pub boolean_map_constant: Ptr<Node>,
    pub to_number_builtin_constant: Ptr<Node>,
    pub plain_primitive_to_number_builtin_constant: Ptr<Node>,
    pub empty_fixed_array_constant: Ptr<Node>,
    pub empty_string_constant: Ptr<Node>,
    pub fixed_array_map_constant: Ptr<Node>,
    pub property_array_map_constant: Ptr<Node>,
    pub fixed_double_array_map_constant: Ptr<Node>,
    pub weak_fixed_array_map_constant: Ptr<Node>,
    pub heap_number_map_constant: Ptr<Node>,
    pub undefined_constant: Ptr<Node>,
    pub the_hole_constant: Ptr<Node>,
    pub property_cell_hole_constant: Ptr<Node>,
    pub hash_table_hole_constant: Ptr<Node>,
    pub promise_hole_constant: Ptr<Node>,
    pub tdz_hole_constant: Ptr<Node>,
    pub uninitialized_constant: Ptr<Node>,
    pub optimized_out_constant: Ptr<Node>,
    pub stale_register_constant: Ptr<Node>,
    pub true_constant: Ptr<Node>,
    pub false_constant: Ptr<Node>,
    pub null_constant: Ptr<Node>,
    pub zero_constant: Ptr<Node>,
    pub minus_zero_constant: Ptr<Node>,
    pub one_constant: Ptr<Node>,
    pub minus_one_constant: Ptr<Node>,
    pub nan_constant: Ptr<Node>,
    pub empty_state_values: Ptr<Node>,
    pub single_dead_typed_state_values: Ptr<Node>,
    pub external_object_map_constant: Ptr<Node>,
    pub context_cell_map_constant: Ptr<Node>,
    pub c_entry_stub1_constant: Ptr<Node>,
    pub c_entry_stub2_constant: Ptr<Node>,
    pub c_entry_stub3_constant: Ptr<Node>,
    pub c_entry_stub1_with_builtin_exit_frame_constant: Ptr<Node>,
}

rt::derives!(JSGraph, base: MachineGraph);

impl JSGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { MachineGraph::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        javascript: Ptr<JSOperatorBuilder>,
        simplified: Ptr<SimplifiedOperatorBuilder>,
        machine: Ptr<MachineOperatorBuilder>,
    ) {
        MachineGraph::construct(self, graph, common, machine);
        self.m().isolate = isolate;
        self.m().javascript = javascript;
        self.m().simplified = simplified;
        self.m().allocate_in_young_generation_stub_constant = Ptr::null();
        self.m().allocate_in_old_generation_stub_constant = Ptr::null();
        self.m().wasm_allocate_in_young_generation_stub_constant = Ptr::null();
        self.m().wasm_allocate_in_old_generation_stub_constant = Ptr::null();
        self.m().array_constructor_stub_constant = Ptr::null();
        self.m().bigint_map_constant = Ptr::null();
        self.m().boolean_map_constant = Ptr::null();
        self.m().to_number_builtin_constant = Ptr::null();
        self.m().plain_primitive_to_number_builtin_constant = Ptr::null();
        self.m().empty_fixed_array_constant = Ptr::null();
        self.m().empty_string_constant = Ptr::null();
        self.m().fixed_array_map_constant = Ptr::null();
        self.m().property_array_map_constant = Ptr::null();
        self.m().fixed_double_array_map_constant = Ptr::null();
        self.m().weak_fixed_array_map_constant = Ptr::null();
        self.m().heap_number_map_constant = Ptr::null();
        self.m().undefined_constant = Ptr::null();
        self.m().the_hole_constant = Ptr::null();
        self.m().property_cell_hole_constant = Ptr::null();
        self.m().hash_table_hole_constant = Ptr::null();
        self.m().promise_hole_constant = Ptr::null();
        self.m().tdz_hole_constant = Ptr::null();
        self.m().uninitialized_constant = Ptr::null();
        self.m().optimized_out_constant = Ptr::null();
        self.m().stale_register_constant = Ptr::null();
        self.m().true_constant = Ptr::null();
        self.m().false_constant = Ptr::null();
        self.m().null_constant = Ptr::null();
        self.m().zero_constant = Ptr::null();
        self.m().minus_zero_constant = Ptr::null();
        self.m().one_constant = Ptr::null();
        self.m().minus_one_constant = Ptr::null();
        self.m().nan_constant = Ptr::null();
        self.m().empty_state_values = Ptr::null();
        self.m().single_dead_typed_state_values = Ptr::null();
        self.m().external_object_map_constant = Ptr::null();
        self.m().context_cell_map_constant = Ptr::null();
        self.m().c_entry_stub1_constant = Ptr::null();
        self.m().c_entry_stub2_constant = Ptr::null();
        self.m().c_entry_stub3_constant = Ptr::null();
        self.m().c_entry_stub1_with_builtin_exit_frame_constant = Ptr::null();
    }

    /// Used for stubs and runtime functions with no context. (alias: SMI zero)
    #[inline]
    pub unsafe fn no_context_constant(&self) -> TNode<Number> { self.zero_constant() }

    /// Creates a HeapConstant node for either true or false.
    #[inline]
    pub unsafe fn boolean_constant(&self, is_true: bool) -> TNode<Boolean> {
        if is_true {
            TNode::<Boolean>::from_t_node_true(self.true_constant())
        } else {
            TNode::<Boolean>::from_t_node_false(self.false_constant())
        }
    }

    #[inline]
    // DCHECK(Smi::is_valid(immediate));
    pub unsafe fn smi_constant(&self, immediate: i32) -> Ptr<Node> { self.constant_no_hole(immediate as f64) }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.javascript }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for JSGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraph) { JSGraph::destroy(&*this) }
}

impl JSGraph {
    /// CEntryStubs are cached depending on the result size and other flags.
    pub unsafe fn c_entry_stub_constant(
        &self,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
    ) -> Ptr<Node> {
        if matches!(argv_mode, ArgvMode::Stack) {
            rt::dcheck!(result_size >= 1 && result_size <= 3);
            if !builtin_exit_frame {
                let ptr: Ptr<Ptr<Node>> = if result_size == 1 {
                    self.c_entry_stub1_constant.p()
                } else if result_size == 2 {
                    self.c_entry_stub2_constant.p()
                } else {
                    self.c_entry_stub3_constant.p()
                };
                return if !(*ptr).is_null() {
                    *ptr
                } else {
                    *ptr.m() = self.heap_constant_no_hole(Handle_2::from_handle(CodeFactory::c_entry(
                        self.isolate(),
                        result_size,
                        argv_mode,
                        builtin_exit_frame,
                        false,
                    )));
                    *ptr
                };
            }
            let ptr: Ptr<Ptr<Node>> = if builtin_exit_frame {
                self.c_entry_stub1_with_builtin_exit_frame_constant.p()
            } else {
                self.c_entry_stub1_constant.p()
            };
            return if !(*ptr).is_null() {
                *ptr
            } else {
                *ptr.m() = self.heap_constant_no_hole(Handle_2::from_handle(CodeFactory::c_entry(
                    self.isolate(),
                    result_size,
                    argv_mode,
                    builtin_exit_frame,
                    false,
                )));
                *ptr
            };
        }
        self.heap_constant_no_hole(Handle_2::from_handle(CodeFactory::c_entry(
            self.isolate(),
            result_size,
            argv_mode,
            builtin_exit_frame,
            false,
        )))
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Checks that we do not emit a Hole value, use this whenever possible.
    pub unsafe fn constant_no_hole_object_ref(&self, mut ref_: ObjectRef, broker: Ptr<JSHeapBroker>) -> Ptr<Node> {
        // This CHECK is security critical, we should never observe a hole
        // here.  Please do not remove this! (crbug.com/1486789)
        check!(
            ref_.is_smi() || ref_.is_heap_number() || matches!(ref_.hole_type(), HoleType::None),
            c"ref.IsSmi() || ref.IsHeapNumber() || ref.HoleType() == HoleType::kNone"
        );
        if ref_.is_string() {
            ref_ = Ptr::to(&mut ref_.as_string()).unpack_if_thin(broker).base.base.base;
        }
        self.constant(ref_, broker)
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Use this if you really need to emit Hole values.
    pub unsafe fn constant_maybe_hole(&self, ref_: ObjectRef, broker: Ptr<JSHeapBroker>) -> Ptr<Node> {
        self.constant(ref_, broker)
    }

    /// Internal helper that creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    pub unsafe fn constant(&self, ref_: ObjectRef, broker: Ptr<JSHeapBroker>) -> Ptr<Node> {
        if ref_.is_smi() {
            return self.constant_no_hole(ref_.as_smi() as f64);
        }
        if ref_.is_heap_number() {
            return self.constant_no_hole(ref_.as_heap_number().value());
        }
        match ref_.hole_type() {
            HoleType::None => {}
            HoleType::TheHole => return self.the_hole_constant().to_node_ptr(),
            HoleType::PropertyCellHole => return self.property_cell_hole_constant().to_node_ptr(),
            HoleType::HashTableHole => return self.hash_table_hole_constant().to_node_ptr(),
            HoleType::PromiseHole => return self.promise_hole_constant().to_node_ptr(),
            HoleType::TdzHole => return self.tdz_hole_constant().to_node_ptr(),
            HoleType::OptimizedOut => return self.optimized_out_constant().to_node_ptr(),
            HoleType::StaleRegister => return self.stale_register_constant().to_node_ptr(),
            HoleType::UninitializedHole => return self.uninitialized_constant().to_node_ptr(),
            HoleType::ExceptionHole
            | HoleType::TerminationException
            | HoleType::ArgumentsMarker
            | HoleType::SelfReferenceMarker
            | HoleType::BasicBlockCountersMarker => {
                unreachable!();
            }
        }
        let oddball_type = ref_.as_heap_object().get_heap_object_type(broker).oddball_type();
        if matches!(oddball_type, OddballType::Undefined) {
            self.undefined_constant().to_node_ptr()
        } else if matches!(oddball_type, OddballType::Null) {
            self.null_constant().to_node_ptr()
        } else if matches!(oddball_type, OddballType::Boolean) {
            if is_true_object(ref_.object().deref_object()) {
                self.true_constant().to_node_ptr()
            } else {
                self.false_constant().to_node_ptr()
            }
        } else {
            self.heap_constant_no_hole(ref_.as_heap_object().object())
        }
    }

    /// Creates a Constant node that holds a mutable Heap Number.
    /// This is different from constant_no_hole, which reads the double value and
    /// creates a Constant node from it.
    pub unsafe fn constant_mutable_heap_number(&self, ref_: HeapNumberRef, broker: Ptr<JSHeapBroker>) -> Ptr<Node> {
        self.heap_constant_no_hole(ref_.as_heap_object().object())
    }

    /// Creates a number_constant node, usually canonicalized.
    pub unsafe fn constant_no_hole(&self, value: f64) -> Ptr<Node> {
        self.constant_no_hole_float64(Float64::from_bits(bit_cast::<usize, _>(value.p())))
    }

    pub unsafe fn constant_no_hole_float64(&self, value: Float64) -> Ptr<Node> {
        if value.eq(Float64::with_value(0.0)) {
            return self.zero_constant().to_node_ptr();
        }
        if value.eq(Float64::with_value(1.0)) {
            return self.one_constant().to_node_ptr();
        }
        // Constant double values are always real double values, never sentinel
        // values.
        if value.is_nan() {
            return self.nan_constant().to_node_ptr();
        }
        // TODO(leszeks): Make number_constant store Float64 too.
        self.number_constant(value.get_scalar())
    }

    /// Internal helper to canonicalize a number constant.
    pub unsafe fn number_constant(&self, value: f64) -> Ptr<Node> {
        let loc = self.cache.find_number_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().number_constant(value));
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// Checks that we don't emit hole values. Use this if possible to emit
    /// JSReceiver heap constants.
    pub unsafe fn heap_constant_no_hole(&self, value: Handle_2<HeapObject>) -> Ptr<Node> {
        check!(!is_any_hole_heap_object(value.deref_heap_object()), c"!IsAnyHole(*value)");
        let loc = self.cache.find_heap_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().heap_constant(value.p()));
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This can be used whenever we might need to emit a hole value or a
    /// JSReceiver. Use this cautiously only if you really need it.
    pub unsafe fn heap_constant_maybe_hole(&self, value: Handle_2<HeapObject>) -> Ptr<Node> {
        let loc = self.cache.find_heap_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().heap_constant(value.p()));
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This is only used to emit hole values. Use this if you are sure that you
    /// only emit a Hole value.
    pub unsafe fn heap_constant_hole(&self, value: Handle_2<HeapObject>) -> Ptr<Node> {
        rt::dcheck!(is_any_hole_heap_object(value.deref_heap_object()));
        let loc = self.cache.find_heap_constant(value);
        if (*loc).is_null() {
            *loc.m() = self.graph().new_node_2(self.common().heap_constant(value.p()));
        }
        *loc
    }

    /// Createas a trusted_heap_constant node.
    /// This is similar to HeapConstant, but for constants that live in trusted
    /// space (having a different cage base) and therefore shouldn't be compressed.
    pub unsafe fn trusted_heap_constant(&self, value: Handle_2<HeapObject>) -> Ptr<Node> {
        rt::dcheck!(is_trusted_object_heap_object(value.deref_heap_object()));
        // TODO(pthier): Consider also caching trusted constants. Right now they are
        // only used for RegExp data as part of RegExp literals and it should be
        // uncommon for the same literal to appear multiple times.
        self.graph().new_node_2(self.common().trusted_heap_constant(value.p()))
    }

    /// Adds all the cached nodes to the given list.
    pub unsafe fn get_cached_nodes(&self, nodes: Ptr<NodeVector>) {
        self.cache.get_cached_nodes(nodes);
        if !self.allocate_in_young_generation_stub_constant.is_null() {
            nodes.push_back_copy(self.allocate_in_young_generation_stub_constant.p());
        }
        if !self.allocate_in_old_generation_stub_constant.is_null() {
            nodes.push_back_copy(self.allocate_in_old_generation_stub_constant.p());
        }
        if !self.wasm_allocate_in_young_generation_stub_constant.is_null() {
            nodes.push_back_copy(self.wasm_allocate_in_young_generation_stub_constant.p());
        }
        if !self.wasm_allocate_in_old_generation_stub_constant.is_null() {
            nodes.push_back_copy(self.wasm_allocate_in_old_generation_stub_constant.p());
        }
        if !self.array_constructor_stub_constant.is_null() {
            nodes.push_back_copy(self.array_constructor_stub_constant.p());
        }
        if !self.bigint_map_constant.is_null() {
            nodes.push_back_copy(self.bigint_map_constant.p());
        }
        if !self.boolean_map_constant.is_null() {
            nodes.push_back_copy(self.boolean_map_constant.p());
        }
        if !self.to_number_builtin_constant.is_null() {
            nodes.push_back_copy(self.to_number_builtin_constant.p());
        }
        if !self.plain_primitive_to_number_builtin_constant.is_null() {
            nodes.push_back_copy(self.plain_primitive_to_number_builtin_constant.p());
        }
        if !self.empty_fixed_array_constant.is_null() {
            nodes.push_back_copy(self.empty_fixed_array_constant.p());
        }
        if !self.empty_string_constant.is_null() {
            nodes.push_back_copy(self.empty_string_constant.p());
        }
        if !self.fixed_array_map_constant.is_null() {
            nodes.push_back_copy(self.fixed_array_map_constant.p());
        }
        if !self.property_array_map_constant.is_null() {
            nodes.push_back_copy(self.property_array_map_constant.p());
        }
        if !self.fixed_double_array_map_constant.is_null() {
            nodes.push_back_copy(self.fixed_double_array_map_constant.p());
        }
        if !self.weak_fixed_array_map_constant.is_null() {
            nodes.push_back_copy(self.weak_fixed_array_map_constant.p());
        }
        if !self.heap_number_map_constant.is_null() {
            nodes.push_back_copy(self.heap_number_map_constant.p());
        }
        if !self.undefined_constant.is_null() {
            nodes.push_back_copy(self.undefined_constant.p());
        }
        if !self.the_hole_constant.is_null() {
            nodes.push_back_copy(self.the_hole_constant.p());
        }
        if !self.property_cell_hole_constant.is_null() {
            nodes.push_back_copy(self.property_cell_hole_constant.p());
        }
        if !self.hash_table_hole_constant.is_null() {
            nodes.push_back_copy(self.hash_table_hole_constant.p());
        }
        if !self.promise_hole_constant.is_null() {
            nodes.push_back_copy(self.promise_hole_constant.p());
        }
        if !self.tdz_hole_constant.is_null() {
            nodes.push_back_copy(self.tdz_hole_constant.p());
        }
        if !self.uninitialized_constant.is_null() {
            nodes.push_back_copy(self.uninitialized_constant.p());
        }
        if !self.optimized_out_constant.is_null() {
            nodes.push_back_copy(self.optimized_out_constant.p());
        }
        if !self.stale_register_constant.is_null() {
            nodes.push_back_copy(self.stale_register_constant.p());
        }
        if !self.true_constant.is_null() {
            nodes.push_back_copy(self.true_constant.p());
        }
        if !self.false_constant.is_null() {
            nodes.push_back_copy(self.false_constant.p());
        }
        if !self.null_constant.is_null() {
            nodes.push_back_copy(self.null_constant.p());
        }
        if !self.zero_constant.is_null() {
            nodes.push_back_copy(self.zero_constant.p());
        }
        if !self.minus_zero_constant.is_null() {
            nodes.push_back_copy(self.minus_zero_constant.p());
        }
        if !self.one_constant.is_null() {
            nodes.push_back_copy(self.one_constant.p());
        }
        if !self.minus_one_constant.is_null() {
            nodes.push_back_copy(self.minus_one_constant.p());
        }
        if !self.nan_constant.is_null() {
            nodes.push_back_copy(self.nan_constant.p());
        }
        if !self.empty_state_values.is_null() {
            nodes.push_back_copy(self.empty_state_values.p());
        }
        if !self.single_dead_typed_state_values.is_null() {
            nodes.push_back_copy(self.single_dead_typed_state_values.p());
        }
        if !self.external_object_map_constant.is_null() {
            nodes.push_back_copy(self.external_object_map_constant.p());
        }
        if !self.context_cell_map_constant.is_null() {
            nodes.push_back_copy(self.context_cell_map_constant.p());
        }
        if !self.c_entry_stub1_constant.is_null() {
            nodes.push_back_copy(self.c_entry_stub1_constant.p());
        }
        if !self.c_entry_stub2_constant.is_null() {
            nodes.push_back_copy(self.c_entry_stub2_constant.p());
        }
        if !self.c_entry_stub3_constant.is_null() {
            nodes.push_back_copy(self.c_entry_stub3_constant.p());
        }
        if !self.c_entry_stub1_with_builtin_exit_frame_constant.is_null() {
            nodes.push_back_copy(self.c_entry_stub1_with_builtin_exit_frame_constant.p());
        }
    }

    pub unsafe fn allocate_in_young_generation_stub_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.allocate_in_young_generation_stub_constant.is_null() {
            self.allocate_in_young_generation_stub_constant
        } else {
            self.m().allocate_in_young_generation_stub_constant =
                self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                    self.isolate().builtins().code_handle(builtin::AllocateInYoungGeneration),
                ));
            self.allocate_in_young_generation_stub_constant
        })
    }

    pub unsafe fn allocate_in_old_generation_stub_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.allocate_in_old_generation_stub_constant.is_null() {
            self.allocate_in_old_generation_stub_constant
        } else {
            self.m().allocate_in_old_generation_stub_constant =
                self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                    self.isolate().builtins().code_handle(builtin::AllocateInOldGeneration),
                ));
            self.allocate_in_old_generation_stub_constant
        })
    }

    pub unsafe fn wasm_allocate_in_young_generation_stub_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.wasm_allocate_in_young_generation_stub_constant.is_null() {
            self.wasm_allocate_in_young_generation_stub_constant
        } else {
            self.m().wasm_allocate_in_young_generation_stub_constant =
                self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                    self.isolate().builtins().code_handle(builtin::WasmAllocateInYoungGeneration),
                ));
            self.wasm_allocate_in_young_generation_stub_constant
        })
    }

    pub unsafe fn wasm_allocate_in_old_generation_stub_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.wasm_allocate_in_old_generation_stub_constant.is_null() {
            self.wasm_allocate_in_old_generation_stub_constant
        } else {
            self.m().wasm_allocate_in_old_generation_stub_constant =
                self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                    self.isolate().builtins().code_handle(builtin::WasmAllocateInOldGeneration),
                ));
            self.wasm_allocate_in_old_generation_stub_constant
        })
    }

    pub unsafe fn array_constructor_stub_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.array_constructor_stub_constant.is_null() {
            self.array_constructor_stub_constant
        } else {
            self.m().array_constructor_stub_constant = self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                self.isolate().builtins().code_handle(builtin::ArrayConstructorImpl),
            ));
            self.array_constructor_stub_constant
        })
    }

    pub unsafe fn bigint_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.bigint_map_constant.is_null() {
            self.bigint_map_constant
        } else {
            self.m().bigint_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().bigint_map()));
            self.bigint_map_constant
        })
    }

    pub unsafe fn boolean_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.boolean_map_constant.is_null() {
            self.boolean_map_constant
        } else {
            self.m().boolean_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().boolean_map()));
            self.boolean_map_constant
        })
    }

    pub unsafe fn to_number_builtin_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.to_number_builtin_constant.is_null() {
            self.to_number_builtin_constant
        } else {
            self.m().to_number_builtin_constant = self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                self.isolate().builtins().code_handle(builtin::ToNumber),
            ));
            self.to_number_builtin_constant
        })
    }

    pub unsafe fn plain_primitive_to_number_builtin_constant(&self) -> TNode<Code> {
        TNode::unchecked_cast(if !self.plain_primitive_to_number_builtin_constant.is_null() {
            self.plain_primitive_to_number_builtin_constant
        } else {
            self.m().plain_primitive_to_number_builtin_constant =
                self.heap_constant_no_hole(Handle_2::<HeapObject>::from_handle(
                    self.isolate().builtins().code_handle(builtin::PlainPrimitiveToNumber),
                ));
            self.plain_primitive_to_number_builtin_constant
        })
    }

    pub unsafe fn empty_fixed_array_constant(&self) -> TNode<FixedArray> {
        TNode::unchecked_cast(if !self.empty_fixed_array_constant.is_null() {
            self.empty_fixed_array_constant
        } else {
            self.m().empty_fixed_array_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().empty_fixed_array()));
            self.empty_fixed_array_constant
        })
    }

    pub unsafe fn empty_string_constant(&self) -> TNode<String> {
        TNode::unchecked_cast(if !self.empty_string_constant.is_null() {
            self.empty_string_constant
        } else {
            self.m().empty_string_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().empty_string()));
            self.empty_string_constant
        })
    }

    pub unsafe fn fixed_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.fixed_array_map_constant.is_null() {
            self.fixed_array_map_constant
        } else {
            self.m().fixed_array_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().fixed_array_map()));
            self.fixed_array_map_constant
        })
    }

    pub unsafe fn property_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.property_array_map_constant.is_null() {
            self.property_array_map_constant
        } else {
            self.m().property_array_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().property_array_map()));
            self.property_array_map_constant
        })
    }

    pub unsafe fn fixed_double_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.fixed_double_array_map_constant.is_null() {
            self.fixed_double_array_map_constant
        } else {
            self.m().fixed_double_array_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().fixed_double_array_map()));
            self.fixed_double_array_map_constant
        })
    }

    pub unsafe fn weak_fixed_array_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.weak_fixed_array_map_constant.is_null() {
            self.weak_fixed_array_map_constant
        } else {
            self.m().weak_fixed_array_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().weak_fixed_array_map()));
            self.weak_fixed_array_map_constant
        })
    }

    pub unsafe fn heap_number_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.heap_number_map_constant.is_null() {
            self.heap_number_map_constant
        } else {
            self.m().heap_number_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().heap_number_map()));
            self.heap_number_map_constant
        })
    }

    pub unsafe fn undefined_constant(&self) -> TNode<Undefined> {
        TNode::unchecked_cast(if !self.undefined_constant.is_null() {
            self.undefined_constant
        } else {
            self.m().undefined_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().undefined_value()));
            self.undefined_constant
        })
    }

    pub unsafe fn the_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.the_hole_constant.is_null() {
            self.the_hole_constant
        } else {
            self.m().the_hole_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().the_hole_value()));
            self.the_hole_constant
        })
    }

    pub unsafe fn property_cell_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.property_cell_hole_constant.is_null() {
            self.property_cell_hole_constant
        } else {
            self.m().property_cell_hole_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().property_cell_hole_value()));
            self.property_cell_hole_constant
        })
    }

    pub unsafe fn hash_table_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.hash_table_hole_constant.is_null() {
            self.hash_table_hole_constant
        } else {
            self.m().hash_table_hole_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().hash_table_hole_value()));
            self.hash_table_hole_constant
        })
    }

    pub unsafe fn promise_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.promise_hole_constant.is_null() {
            self.promise_hole_constant
        } else {
            self.m().promise_hole_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().promise_hole_value()));
            self.promise_hole_constant
        })
    }

    pub unsafe fn tdz_hole_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.tdz_hole_constant.is_null() {
            self.tdz_hole_constant
        } else {
            self.m().tdz_hole_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().tdz_hole_value()));
            self.tdz_hole_constant
        })
    }

    pub unsafe fn uninitialized_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.uninitialized_constant.is_null() {
            self.uninitialized_constant
        } else {
            self.m().uninitialized_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().uninitialized_value()));
            self.uninitialized_constant
        })
    }

    pub unsafe fn optimized_out_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.optimized_out_constant.is_null() {
            self.optimized_out_constant
        } else {
            self.m().optimized_out_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().optimized_out()));
            self.optimized_out_constant
        })
    }

    pub unsafe fn stale_register_constant(&self) -> TNode<Hole> {
        TNode::unchecked_cast(if !self.stale_register_constant.is_null() {
            self.stale_register_constant
        } else {
            self.m().stale_register_constant =
                self.heap_constant_hole(Handle_2::from_handle(self.factory().stale_register()));
            self.stale_register_constant
        })
    }

    pub unsafe fn true_constant(&self) -> TNode<True> {
        TNode::unchecked_cast(if !self.true_constant.is_null() {
            self.true_constant
        } else {
            self.m().true_constant = self.heap_constant_no_hole(Handle_2::from_handle(self.factory().true_value()));
            self.true_constant
        })
    }

    pub unsafe fn false_constant(&self) -> TNode<False> {
        TNode::unchecked_cast(if !self.false_constant.is_null() {
            self.false_constant
        } else {
            self.m().false_constant = self.heap_constant_no_hole(Handle_2::from_handle(self.factory().false_value()));
            self.false_constant
        })
    }

    pub unsafe fn null_constant(&self) -> TNode<Null> {
        TNode::unchecked_cast(if !self.null_constant.is_null() {
            self.null_constant
        } else {
            self.m().null_constant = self.heap_constant_no_hole(Handle_2::from_handle(self.factory().null_value()));
            self.null_constant
        })
    }

    pub unsafe fn zero_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(if !self.zero_constant.is_null() {
            self.zero_constant
        } else {
            self.m().zero_constant = self.number_constant(0.0);
            self.zero_constant
        })
    }

    pub unsafe fn minus_zero_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(if !self.minus_zero_constant.is_null() {
            self.minus_zero_constant
        } else {
            self.m().minus_zero_constant = self.number_constant(-0.0);
            self.minus_zero_constant
        })
    }

    pub unsafe fn one_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(if !self.one_constant.is_null() {
            self.one_constant
        } else {
            self.m().one_constant = self.number_constant(1.0);
            self.one_constant
        })
    }

    pub unsafe fn minus_one_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(if !self.minus_one_constant.is_null() {
            self.minus_one_constant
        } else {
            self.m().minus_one_constant = self.number_constant(-1.0);
            self.minus_one_constant
        })
    }

    pub unsafe fn nan_constant(&self) -> TNode<Number> {
        TNode::unchecked_cast(if !self.nan_constant.is_null() {
            self.nan_constant
        } else {
            self.m().nan_constant = self.number_constant(f64::NAN);
            self.nan_constant
        })
    }

    pub unsafe fn empty_state_values(&self) -> TNode<UntaggedT> {
        TNode::unchecked_cast(if !self.empty_state_values.is_null() {
            self.empty_state_values
        } else {
            self.m().empty_state_values =
                self.graph().new_node_2(self.common().state_values(0, SparseInputMask::dense()));
            self.empty_state_values
        })
    }

    pub unsafe fn single_dead_typed_state_values(&self) -> TNode<UntaggedT> {
        TNode::unchecked_cast(if !self.single_dead_typed_state_values.is_null() {
            self.single_dead_typed_state_values
        } else {
            self.m().single_dead_typed_state_values = self.graph().new_node_2(self.common().typed_state_values(
                self.graph().zone().make(ZoneVector::<MachineType>::with_size(0, self.graph().zone())),
                SparseInputMask::new(SparseInputMask::END_MARKER << 1),
            ));
            self.single_dead_typed_state_values
        })
    }

    pub unsafe fn external_object_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.external_object_map_constant.is_null() {
            self.external_object_map_constant
        } else {
            self.m().external_object_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().external_map()));
            self.external_object_map_constant
        })
    }

    pub unsafe fn context_cell_map_constant(&self) -> TNode<Map> {
        TNode::unchecked_cast(if !self.context_cell_map_constant.is_null() {
            self.context_cell_map_constant
        } else {
            self.m().context_cell_map_constant =
                self.heap_constant_no_hole(Handle_2::from_handle(self.factory().context_cell_map()));
            self.context_cell_map_constant
        })
    }
}
