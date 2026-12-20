// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-graph-assembler.cc, src/compiler/wasm-graph-assembler.h

use crate::instance_types;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK,
    EXTERNAL_POINTER_TABLE_ENTRY_SIZE_LOG2, EXTERNAL_POINTER_TAG_MASK, EXTERNAL_POINTER_TAG_SHIFT, HEAP_OBJECT_TAG,
    Internals, SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE, is_shared_external_pointer_type,
};
use crate::lib::optional::NULLOPT;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_in_bytes};
use crate::src::codegen::tnode::SloppyTNode;
use crate::src::common::globals::{AllocationType, BranchHint, INT32_SIZE, StubCallMode, TAGGED_SIZE, TAGGED_SIZE_LOG2};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, TrapId};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel0};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{Uint32Matcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{ObjectAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::objects::fixed_array::{
    FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBaseProtectedFixedArray, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::trusted_pointer_tag::{
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG, WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use crate::src::wasm::wasm_objects::{WasmArray, WasmInstanceObject, WasmStruct};
use crate::src::zone::zone::Zone;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{OptionalMoveBaseFnFunction_21, optional_2};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::external_pointer_can_be_empty, src::codegen::machine_type::is_subtype, src::objects::smi::Smi,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGraphAssembler {
    pub base: GraphAssembler,
    pub simplified: SimplifiedOperatorBuilder,
    pub common: CommonOperatorBuilder,
}

impl WasmGraphAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphAssembler::destroy(this as *mut GraphAssembler); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(this: *mut Self, mcgraph: *mut MachineGraph, zone: *mut Zone) {
        GraphAssembler::construct(this as *mut GraphAssembler, mcgraph, zone, BranchSemantics::Machine, &mut rt::scoped(optional_2::<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>::from_nullopt_t(NULLOPT)).0, false);
        (*this).base.vptr = rt::table!(WASM_GRAPH_ASSEMBLER_VTABLE);
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
    }

    #[inline]
    pub unsafe fn get_builtin_pointer_target(this: *mut Self, builtin: Builtin) -> *mut Node {
        Self::number_constant(this, builtin as f64)
    }

    #[inline]
    pub unsafe fn call_builtin(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: *mut Node,
    ) -> *mut Node {
        Self::call_builtin_impl(this, name, false, properties, args)
    }

    #[inline]
    pub unsafe fn number_constant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::new_node_2(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::number_constant(
                MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                value,
            ),
        )
    }

    #[inline]
    pub unsafe fn smi_constant(this: *mut Self, value: u32) -> *mut Node {
        let tagged_value = Internals::integral_to_smi_i32(value as i32);
        if TAGGED_SIZE == INT32_SIZE {
            GraphAssembler::int32_constant(this as *mut GraphAssembler, tagged_value as i32)
        } else {
            GraphAssembler::int64_constant(this as *mut GraphAssembler, tagged_value as isize)
        }
    }

    #[inline]
    pub unsafe fn merge_control_to_end(this: *mut Self, control: *mut Node) {
        NodeProperties::merge_control_to_end(
            GraphAssembler::graph(this as *const GraphAssembler),
            GraphAssembler::common(this as *const GraphAssembler),
            control,
        );
    }

    #[inline]
    pub unsafe fn load_from_object(this: *mut Self, type_: MachineType, base: *mut Node, offset: i32) -> *mut Node {
        Self::load_from_object_node(
            this,
            type_,
            base,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn load_protected_pointer_from_object(this: *mut Self, object: *mut Node, offset: i32) -> *mut Node {
        Self::load_protected_pointer_from_object_node(
            this,
            object,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn load_immutable_from_object(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: i32,
    ) -> *mut Node {
        Self::load_immutable_from_object_node(
            this,
            type_,
            base,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, rep: MachineType, base: *mut Node, offset: i32) -> *mut Node {
        Self::load_immutable_node(
            this,
            rep,
            base,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn store_to_object(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::store_to_object_node(
            this,
            access,
            base,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
            value,
        )
    }

    #[inline]
    pub unsafe fn initialize_immutable_in_object(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::initialize_immutable_in_object_node(
            this,
            access,
            base,
            GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, offset as isize),
            value,
        )
    }

    #[inline]
    pub unsafe fn trap_if(this: *mut Self, condition: *mut Node, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::trap_if(
                    MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    reason,
                    has_frame_state,
                ),
                condition,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    #[inline]
    pub unsafe fn trap_unless(this: *mut Self, condition: *mut Node, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::trap_unless(
                    MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    reason,
                    has_frame_state,
                ),
                condition,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }

    #[inline]
    pub unsafe fn call_builtin_impl(
        this: *mut Self,
        name: Builtin,
        needs_frame_state: bool,
        properties: Flags<OperatorProperty, u8>,
        args: *mut Node,
    ) -> *mut Node {
        let call_descriptor = get_builtin_call_descriptor(
            name,
            GraphAssembler::temp_zone(this as *const GraphAssembler),
            StubCallMode::CallBuiltinPointer,
            needs_frame_state,
            properties,
        );
        let call_target = Self::get_builtin_pointer_target(this, name);
        GraphAssembler::call_node(this as *mut GraphAssembler, call_descriptor, call_target, args).to_node_ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGraphAssemblerVtable {
    pub destroy: unsafe fn(*mut WasmGraphAssembler),
    pub delete: unsafe fn(*mut WasmGraphAssembler),
    pub simplified: unsafe fn(*mut WasmGraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

pub static WASM_GRAPH_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<WasmGraphAssemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmGraphAssemblerVtable {
            destroy: WasmGraphAssembler::destroy,
            delete: |p0| unsafe {
                WasmGraphAssembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: WasmGraphAssembler::simplified,
        },
    },));

pub unsafe fn get_builtin_call_descriptor(
    name: Builtin,
    zone: *mut Zone,
    stub_mode: StubCallMode,
    needs_frame_state: bool,
    properties: Flags<OperatorProperty, u8>,
) -> *mut CallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    // stub call mode
    Linkage::get_stub_call_descriptor(
        /* zone */ zone,
        /* descriptor */ &raw const interface_descriptor,
        /* stack parameter count */ interface_descriptor.get_stack_parameter_count(),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(/* flags */ if needs_frame_state {
            CallDescriptorFlag::NeedsFrameState
        } else {
            CallDescriptorFlag::NoFlags
        }),
        /* properties */ properties,
        stub_mode,
    )
}

pub unsafe fn object_access_for_gc_stores(type_: ValueType) -> ObjectAccess {
    ObjectAccess::new(
        MachineType::TypeForRepresentation(type_.base.machine_representation(), !type_.base.is_packed()),
        if type_.base.is_ref() { WriteBarrierKind::FullWriteBarrier } else { WriteBarrierKind::NoWriteBarrier },
    )
}

impl WasmGraphAssembler {
    /// Sets {true_node} and {false_node} to their corresponding Branch outputs.
    /// Returns the Branch node. Does not change control().
    pub unsafe fn branch(
        this: *mut Self,
        cond: *mut Node,
        true_node: *mut *mut Node,
        false_node: *mut *mut Node,
        hint: BranchHint,
    ) -> *mut Node {
        rt::dcheck!(!cond.is_null());
        let branch = TFGraph::new_node_control_node(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::branch(
                MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                hint,
                BranchSemantics::Unspecified,
            ),
            cond,
            GraphAssembler::control(this as *const GraphAssembler),
        );
        *true_node = TFGraph::new_node_with_node(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::if_true(MachineGraph::common(GraphAssembler::mcgraph(
                this as *const GraphAssembler,
            ))),
            branch,
        );
        *false_node = TFGraph::new_node_with_node(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::if_false(MachineGraph::common(GraphAssembler::mcgraph(
                this as *const GraphAssembler,
            ))),
            branch,
        );
        branch
    }

    /// Numeric conversions
    pub unsafe fn build_truncate_int_ptr_to_int32(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::is64(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::truncate_int64_to_int32(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn build_change_int32_to_int_ptr(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::is64(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::change_int32_to_int64(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn build_change_int_ptr_to_int64(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::is32(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::change_int32_to_int64(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn build_change_uint32_to_uint_ptr(this: *mut Self, node: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::is32(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            return node;
        }
        // Fold instances of ChangeUint32ToUint64(IntConstant) directly.
        let matcher = Uint32Matcher::new(node);
        if matcher.base.has_resolved_value_2() {
            let value = *ValueMatcher::resolved_value_2(&raw const matcher.base) as usize;
            return MachineGraph::int_ptr_constant(
                GraphAssembler::mcgraph(this as *const GraphAssembler),
                bit_cast::<isize, _>(&raw const value),
            );
        }
        GraphAssembler::change_uint32_to_uint64(this as *mut GraphAssembler, node)
    }

    pub unsafe fn build_smi_shift_bits_constant(this: *mut Self) -> *mut Node {
        GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, (SMI_SHIFT_SIZE + SMI_TAG_SIZE) as isize)
    }

    pub unsafe fn build_smi_shift_bits_constant32(this: *mut Self) -> *mut Node {
        GraphAssembler::int32_constant(this as *mut GraphAssembler, SMI_SHIFT_SIZE + SMI_TAG_SIZE)
    }

    pub unsafe fn build_change_int32_to_smi(this: *mut Self, value: *mut Node) -> *mut Node {
        // With pointer compression, only the lower 32 bits are used.
        GraphAssembler::change_uint32_to_uint64(
            this as *mut GraphAssembler,
            GraphAssembler::word32_shl(this as *mut GraphAssembler, value, Self::build_smi_shift_bits_constant32(this)),
        )
    }

    pub unsafe fn build_change_uint31_to_smi(this: *mut Self, value: *mut Node) -> *mut Node {
        GraphAssembler::word32_shl(this as *mut GraphAssembler, value, Self::build_smi_shift_bits_constant32(this))
    }

    pub unsafe fn build_change_smi_to_int32(this: *mut Self, value: *mut Node) -> *mut Node {
        GraphAssembler::word32_sar(this as *mut GraphAssembler, value, Self::build_smi_shift_bits_constant32(this))
    }

    pub unsafe fn build_convert_uint32_to_smi_with_saturation(
        this: *mut Self,
        value: *mut Node,
        maxval: u32,
    ) -> *mut Node {
        rt::dcheck!(Smi::is_valid_u32(maxval));
        let max = MachineGraph::uint32_constant(GraphAssembler::mcgraph(this as *const GraphAssembler), maxval);
        let check = GraphAssembler::uint32_less_than_or_equal(
            this as *mut GraphAssembler,
            SloppyTNode::new(value),
            SloppyTNode::new(max),
        )
        .to_node_ptr();
        let valsmi = Self::build_change_uint31_to_smi(this, value);
        let maxsmi = Self::number_constant(this, maxval as f64);
        let mut d = Diamond::new(
            GraphAssembler::graph(this as *const GraphAssembler),
            MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
            check,
            BranchHint::True,
            BranchSemantics::Unspecified,
        );
        Diamond::chain_node(&raw mut d, GraphAssembler::control(this as *const GraphAssembler).base.to_node_ptr());
        Diamond::phi(&raw mut d, MachineRepresentation::Tagged, valsmi, maxsmi)
    }

    pub unsafe fn build_change_smi_to_int_ptr(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::build_change_int32_to_int_ptr(
            this,
            GraphAssembler::word32_sar(this as *mut GraphAssembler, value, Self::build_smi_shift_bits_constant32(this)),
        )
    }

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    pub unsafe fn allocate(this: *mut Self, size: i32) -> *mut Node {
        Self::allocate_node(this, GraphAssembler::int32_constant(this as *mut GraphAssembler, size))
    }

    pub unsafe fn allocate_node(this: *mut Self, size: *mut Node) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::allocate_raw(
                    &raw mut (*this).simplified,
                    Type::any(),
                    AllocationType::Young,
                ),
                size,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn load_from_object_node(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::load_from_object(
                    &raw mut (*this).simplified,
                    &ObjectAccess::new(type_, WriteBarrierKind::NoWriteBarrier),
                ),
                base,
                offset,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn load_protected_pointer_from_object_node(
        this: *mut Self,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::load_from_object_node(this, MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn load_immutable_protected_pointer_from_object(
        this: *mut Self,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::load_immutable_from_object_node(this, MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn load_immutable_from_object_node(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::load_immutable_from_object(
                    &raw mut (*this).simplified,
                    &ObjectAccess::new(type_, WriteBarrierKind::NoWriteBarrier),
                ),
                base,
                offset,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn load_immutable_node(
        this: *mut Self,
        rep: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_with_2_nodes(
                GraphAssembler::graph(this as *const GraphAssembler),
                MachineOperatorBuilder::load_immutable(
                    MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    rep,
                ),
                base,
                offset,
            ),
        )
    }

    pub unsafe fn load_wasm_code_pointer(this: *mut Self, code_pointer: *mut Node) -> *mut Node {
        let table_entry = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::external_constant(
                this as *mut GraphAssembler,
                ExternalReference::wasm_code_pointer_table(),
            ),
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                Self::build_change_uint32_to_uint_ptr(this, code_pointer),
                GraphAssembler::uint_ptr_constant(this as *mut GraphAssembler, size_of::<WasmCodePointerTableEntry>())
                    .to_node_ptr(),
            ),
        );
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_with_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                MachineOperatorBuilder::load(
                    MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    MachineType::UintPtr(),
                ),
                table_entry,
            ),
        )
    }

    pub unsafe fn store_to_object_node(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_node_effect_2(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::store_to_object(&raw mut (*this).simplified, &raw const access),
                base,
                offset,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn initialize_immutable_in_object_node(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_node_effect_2(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::initialize_immutable_in_object(
                    &raw mut (*this).simplified,
                    &raw const access,
                ),
                base,
                offset,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn build_decode_sandboxed_external_pointer(
        this: *mut Self,
        handle: *mut Node,
        tag_range: CppHeapPointerTagRange,
        isolate_root: *mut Node,
    ) -> *mut Node {
        let index = GraphAssembler::word32_shr(
            this as *mut GraphAssembler,
            SloppyTNode::new(handle),
            SloppyTNode::new(GraphAssembler::int32_constant(
                this as *mut GraphAssembler,
                EXTERNAL_POINTER_INDEX_SHIFT as i32,
            )),
        )
        .to_node_ptr();
        let offset = GraphAssembler::change_uint32_to_uint64(
            this as *mut GraphAssembler,
            GraphAssembler::word32_shl(
                this as *mut GraphAssembler,
                index,
                GraphAssembler::int32_constant(this as *mut GraphAssembler, EXTERNAL_POINTER_TABLE_ENTRY_SIZE_LOG2),
            ),
        );
        let table: *mut Node = if is_shared_external_pointer_type(tag_range) {
            let table_address = GraphAssembler::load_i32(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                isolate_root,
                IsolateData::shared_external_pointer_table_offset(),
            );
            GraphAssembler::load_i32(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                table_address,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            )
        } else {
            GraphAssembler::load_i32(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                isolate_root,
                IsolateData::external_pointer_table_offset() + Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            )
        };
        // We don't expect to see empty fields here. If this is ever needed, consider
        // using an dedicated empty value entry for those tags instead (i.e. an entry
        // with the right tag and nullptr payload).
        rt::dcheck!(!external_pointer_can_be_empty(tag_range));
        let entry = GraphAssembler::load(this as *mut GraphAssembler, MachineType::Pointer(), table, offset);
        if tag_range.size() == 1 {
            // The common and simple case: we expect exactly one tag.
            let mut actual_tag = GraphAssembler::word_and(
                this as *mut GraphAssembler,
                entry,
                GraphAssembler::uint_ptr_constant(this as *mut GraphAssembler, EXTERNAL_POINTER_TAG_MASK).to_node_ptr(),
            );
            actual_tag = GraphAssembler::truncate_int64_to_int32(
                this as *mut GraphAssembler,
                GraphAssembler::word_shr(
                    this as *mut GraphAssembler,
                    actual_tag,
                    GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, EXTERNAL_POINTER_TAG_SHIFT as isize),
                ),
            );
            let expected_tag = GraphAssembler::int32_constant(this as *mut GraphAssembler, tag_range.first as i32);
            let pointer = GraphAssembler::word_and(
                this as *mut GraphAssembler,
                entry,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, EXTERNAL_POINTER_PAYLOAD_MASK as isize),
            );
            rt::local!(GraphAssemblerLabel0, ok = GraphAssembler::make_label(this as *mut GraphAssembler));
            GraphAssembler::goto_if_with_hint_branch_hint(
                this as *mut GraphAssembler,
                GraphAssembler::word32_equal(
                    this as *mut GraphAssembler,
                    SloppyTNode::new(actual_tag),
                    SloppyTNode::new(expected_tag),
                )
                .to_node_ptr(),
                ok,
                BranchHint::True,
            );
            GraphAssembler::runtime_abort(this as *mut GraphAssembler, AbortReason::ExternalPointerTagMismatch);
            GraphAssembler::goto_graph_assembler_label(this as *mut GraphAssembler, ok); // Unreachable, but needed for graph coherency.
            GraphAssembler::bind(this as *mut GraphAssembler, ok);
            pointer
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!()
        }
    }

    pub unsafe fn build_load_external_pointer_from_object(
        this: *mut Self,
        object: *mut Node,
        field_offset: i32,
        tag_range: CppHeapPointerTagRange,
        isolate_root: *mut Node,
    ) -> *mut Node {
        // DCHECK(!tag_range.IsEmpty());
        let handle =
            Self::load_from_object(this, MachineType::Uint32(), object, field_offset.wrapping_sub(HEAP_OBJECT_TAG));
        Self::build_decode_sandboxed_external_pointer(this, handle, tag_range, isolate_root)
    }

    pub unsafe fn is_smi(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::word32_equal(
            this as *mut GraphAssembler,
            SloppyTNode::from_t_node(GraphAssembler::word32_and(
                this as *mut GraphAssembler,
                SloppyTNode::new(object),
                SloppyTNode::new(GraphAssembler::int32_constant(this as *mut GraphAssembler, SMI_TAG_MASK as i32)),
            )),
            SloppyTNode::new(GraphAssembler::int32_constant(this as *mut GraphAssembler, SMI_TAG)),
        )
        .to_node_ptr()
    }

    // Maps and their contents.

    /// Maps and their contents.
    pub unsafe fn load_map(this: *mut Self, object: *mut Node) -> *mut Node {
        let map_word = Self::load_immutable_from_object(
            this,
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG,
        );
        map_word
    }

    pub unsafe fn store_map(this: *mut Self, heap_object: *mut Node, map: *mut Node) {
        let access = ObjectAccess::new(MachineType::TaggedPointer(), WriteBarrierKind::MapWriteBarrier);
        Self::initialize_immutable_in_object(
            this,
            access,
            heap_object,
            offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG,
            map,
        );
    }

    pub unsafe fn load_instance_type(this: *mut Self, map: *mut Node) -> *mut Node {
        Self::load_immutable_from_object(
            this,
            MachineType::Uint16(),
            map,
            (offset_of!(Map, instance_type) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_wasm_type_info(this: *mut Self, map: *mut Node) -> *mut Node {
        let offset = offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32;
        Self::load_immutable_from_object(this, MachineType::TaggedPointer(), map, offset.wrapping_sub(HEAP_OBJECT_TAG))
    }

    // FixedArrays.

    // FixedArrays.

    pub unsafe fn load_fixed_array_element(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        rt::dcheck!(is_subtype(type_.representation(), MachineRepresentation::Tagged));
        let offset = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, TAGGED_SIZE as isize),
            ),
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        Self::load_from_object_node(this, type_, fixed_array, offset)
    }

    pub unsafe fn load_weak_fixed_array_element(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
    ) -> *mut Node {
        let offset = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, TAGGED_SIZE as isize),
            ),
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                WeakFixedArray::offset_of_data_start_weak_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        Self::load_from_object_node(this, MachineType::AnyTagged(), fixed_array, offset)
    }

    pub unsafe fn load_immutable_fixed_array_element(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        let offset = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, TAGGED_SIZE as isize),
            ),
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        Self::load_immutable_from_object_node(this, type_, fixed_array, offset)
    }

    pub unsafe fn load_fixed_array_element_i32(
        this: *mut Self,
        array: *mut Node,
        index: i32,
        type_: MachineType,
    ) -> *mut Node {
        Self::load_from_object(
            this,
            type_,
            array,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_protected_fixed_array_element(this: *mut Self, array: *mut Node, index: i32) -> *mut Node {
        Self::load_protected_pointer_from_object(
            this,
            array,
            TaggedArrayBaseProtectedFixedArray::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_protected_fixed_array_element_node(
        this: *mut Self,
        array: *mut Node,
        index_intptr: *mut Node,
    ) -> *mut Node {
        let offset = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::word_shl(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, TAGGED_SIZE_LOG2 as isize),
            ),
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                ProtectedFixedArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        Self::load_protected_pointer_from_object_node(this, array, offset)
    }

    pub unsafe fn load_byte_array_element(
        this: *mut Self,
        byte_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        let element_size = element_size_in_bytes(type_.representation());
        let offset = GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(this as *mut GraphAssembler, element_size as isize),
            ),
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        Self::load_from_object_node(this, type_, byte_array, offset)
    }

    pub unsafe fn load_trusted_pointer_from_object(
        this: *mut Self,
        object: *mut Node,
        field_offset: i32,
        tag: CppHeapPointerTagRange,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::load_trusted_pointer(&raw mut (*this).common, field_offset, tag),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn store_fixed_array_element(
        this: *mut Self,
        array: *mut Node,
        index: i32,
        value: *mut Node,
        access: ObjectAccess,
    ) -> *mut Node {
        Self::store_to_object(
            this,
            access,
            array,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
            value,
        )
    }

    // Functions, SharedFunctionInfos, FunctionData.

    // Functions, SharedFunctionInfos, FunctionData.

    pub unsafe fn load_shared_function_info(this: *mut Self, js_function: *mut Node) -> *mut Node {
        Self::load_immutable_from_object(
            this,
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, shared_function_info) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_context_no_cell_from_js_function(this: *mut Self, js_function: *mut Node) -> *mut Node {
        Self::load_from_object(
            this,
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, context) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_function_data_from_js_function(this: *mut Self, js_function: *mut Node) -> *mut Node {
        let shared = Self::load_shared_function_info(this, js_function);
        Self::load_trusted_pointer_from_object(
            this,
            shared,
            (offset_of!(SharedFunctionInfo, trusted_function_data) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
        )
    }

    // JavaScript objects.

    // JavaScript objects.

    pub unsafe fn load_js_array_elements(this: *mut Self, js_array: *mut Node) -> *mut Node {
        Self::load_from_object(
            this,
            MachineType::AnyTagged(),
            js_array,
            (offset_of!(JSObject, elements) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    // wasm_gc objects.

    // wasm_gc objects.

    pub unsafe fn field_offset(this: *mut Self, type_: *const StructType, field_index: u32) -> *mut Node {
        GraphAssembler::int_ptr_constant(
            this as *mut GraphAssembler,
            WasmStruct::field_offset(type_, field_index as i32).wrapping_sub(HEAP_OBJECT_TAG) as isize,
        )
    }

    pub unsafe fn wasm_array_element_offset(this: *mut Self, index: *mut Node, type_: *const ArrayType) -> *mut Node {
        let index_intptr: *mut Node = if MachineOperatorBuilder::is64(MachineGraph::machine(GraphAssembler::mcgraph(
            this as *const GraphAssembler,
        ))) {
            GraphAssembler::change_int32_to_int64(this as *mut GraphAssembler, index)
        } else {
            index
        };
        GraphAssembler::int_add(
            this as *mut GraphAssembler,
            GraphAssembler::int_ptr_constant(
                this as *mut GraphAssembler,
                WasmArray::header_size_with_is_shared((*type_).base.is_shared()).wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
            GraphAssembler::int_mul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::int_ptr_constant(
                    this as *mut GraphAssembler,
                    (*type_).element_type().base.value_kind_size() as isize,
                ),
            ),
        )
    }

    pub unsafe fn is_data_ref_map(this: *mut Self, map: *mut Node) -> *mut Node {
        let instance_type = Self::load_instance_type(this, map);
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = GraphAssembler::int32_sub(
            this as *mut GraphAssembler,
            instance_type,
            GraphAssembler::int32_constant(this as *mut GraphAssembler, instance_types::FIRST_WASM_OBJECT_TYPE as i32),
        );
        // Computing both conditions and OR-ing them isn't the most efficient
        // approach, but this code is deprecated anyway (only used for Wasm-into-JS
        // inlining currently, slated to be replaced by Turboshaft).
        GraphAssembler::word32_or(
            this as *mut GraphAssembler,
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_less_than_or_equal(
                this as *mut GraphAssembler,
                SloppyTNode::new(comparison_value),
                SloppyTNode::new(GraphAssembler::int32_constant(
                    this as *mut GraphAssembler,
                    instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
            SloppyTNode::from_t_node_2(GraphAssembler::word32_equal(
                this as *mut GraphAssembler,
                SloppyTNode::new(comparison_value),
                SloppyTNode::new(GraphAssembler::int32_constant(
                    this as *mut GraphAssembler,
                    instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
        )
        .to_node_ptr()
    }

    pub unsafe fn wasm_type_check(
        this: *mut Self,
        object: *mut Node,
        rtt: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_type_check(&raw mut (*this).simplified, config),
                object,
                rtt,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn wasm_type_check_abstract(
        this: *mut Self,
        object: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_type_check_abstract(&raw mut (*this).simplified, config),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn wasm_type_cast(
        this: *mut Self,
        object: *mut Node,
        rtt: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_type_cast(&raw mut (*this).simplified, config),
                object,
                rtt,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn wasm_type_cast_abstract(
        this: *mut Self,
        object: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_type_cast_abstract(&raw mut (*this).simplified, config),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn null(this: *mut Self, type_: ValueType) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_2(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::null(&raw mut (*this).simplified, type_),
            ),
        )
    }

    pub unsafe fn is_null(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_control_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::is_null(&raw mut (*this).simplified, type_),
                object,
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn is_not_null(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_control_node(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::is_not_null(&raw mut (*this).simplified, type_),
                object,
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn assert_not_null(this: *mut Self, object: *mut Node, type_: ValueType, trap_id: TrapId) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::assert_not_null(&raw mut (*this).simplified, type_, trap_id),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn wasm_any_convert_extern(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_any_convert_extern(&raw mut (*this).simplified),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn wasm_extern_convert_any(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_extern_convert_any(&raw mut (*this).simplified),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn struct_get(
        this: *mut Self,
        object: *mut Node,
        type_: *const StructType,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_struct_get(
                    &raw mut (*this).simplified,
                    type_,
                    field_index,
                    is_signed,
                    null_check,
                ),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn struct_set(
        this: *mut Self,
        object: *mut Node,
        value: *mut Node,
        type_: *const StructType,
        field_index: i32,
        null_check: CheckForNull,
    ) {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_struct_set(&raw mut (*this).simplified, type_, field_index, null_check),
                object,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn array_get(
        this: *mut Self,
        array: *mut Node,
        index: *mut Node,
        type_: *const ArrayType,
        is_signed: bool,
    ) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_array_get(&raw mut (*this).simplified, type_, is_signed),
                array,
                index,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn array_set(
        this: *mut Self,
        array: *mut Node,
        index: *mut Node,
        value: *mut Node,
        type_: *const ArrayType,
    ) {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_node_effect_2(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_array_set(&raw mut (*this).simplified, type_),
                array,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn array_length(this: *mut Self, array: *mut Node, null_check: CheckForNull) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_array_length(&raw mut (*this).simplified, null_check),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn array_initialize_length(this: *mut Self, array: *mut Node, length: *mut Node) {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_node_effect(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::wasm_array_initialize_length(&raw mut (*this).simplified),
                array,
                length,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn load_string_length(this: *mut Self, string: *mut Node) -> *mut Node {
        Self::load_immutable_from_object(
            this,
            MachineType::Int32(),
            string,
            AccessBuilder::for_string_length().offset.wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn string_as_wtf16(this: *mut Self, string: *mut Node) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_as_wtf16(&raw mut (*this).simplified),
                string,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn string_prepare_for_get_codeunit(this: *mut Self, string: *mut Node) -> *mut Node {
        GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_effect_node_control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::string_prepare_for_get_codeunit(&raw mut (*this).simplified),
                string,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn load_trusted_data_from_instance_object(this: *mut Self, instance_object: *mut Node) -> *mut Node {
        Self::load_trusted_pointer_from_object(
            this,
            instance_object,
            (offset_of!(WasmInstanceObject, trusted_data) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
        )
    }

    // Generic helpers.

    // Generic HeapObject helpers.

    pub unsafe fn has_instance_type(this: *mut Self, heap_object: *mut Node, type_: InstanceType) -> *mut Node {
        let map = Self::load_map(this, heap_object);
        let instance_type = Self::load_instance_type(this, map);
        GraphAssembler::word32_equal(
            this as *mut GraphAssembler,
            SloppyTNode::new(instance_type),
            SloppyTNode::new(GraphAssembler::int32_constant(this as *mut GraphAssembler, type_ as i32)),
        )
        .to_node_ptr()
    }

    pub unsafe fn has_instance_type_in_range(
        this: *mut Self,
        heap_object: *mut Node,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> *mut Node {
        rt::dcheck!(lower_limit < higher_limit);
        let map = Self::load_map(this, heap_object);
        let instance_type = Self::load_instance_type(this, map);
        if lower_limit == 0 {
            return GraphAssembler::uint32_less_than_or_equal(
                this as *mut GraphAssembler,
                SloppyTNode::new(instance_type),
                SloppyTNode::new(GraphAssembler::int32_constant(this as *mut GraphAssembler, higher_limit as i32)),
            )
            .to_node_ptr();
        }
        GraphAssembler::uint32_less_than_or_equal(
            this as *mut GraphAssembler,
            SloppyTNode::new(GraphAssembler::int32_sub(
                this as *mut GraphAssembler,
                instance_type,
                GraphAssembler::int32_constant(this as *mut GraphAssembler, lower_limit as i32),
            )),
            SloppyTNode::new(GraphAssembler::int32_constant(
                this as *mut GraphAssembler,
                higher_limit as i32 - lower_limit as i32,
            )),
        )
        .to_node_ptr()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler/wasm_graph_assembler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
