// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-graph-assembler.cc, src/compiler/wasm-graph-assembler.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK,
    EXTERNAL_POINTER_TABLE_ENTRY_SIZE_LOG2, EXTERNAL_POINTER_TAG_MASK, EXTERNAL_POINTER_TAG_SHIFT, HEAP_OBJECT_TAG,
    Internals, SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE, is_shared_external_pointer_type,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseFnFunction_21, optional};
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
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{Uint32Matcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{ObjectAccess, SimplifiedOperatorBuilder};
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
use rt::{Place as _, Ptr, Text as _};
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

rt::derives!(WasmGraphAssembler, base: GraphAssembler);

impl WasmGraphAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { GraphAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, mcgraph: Ptr<MachineGraph>, zone: Ptr<Zone>) {
        GraphAssembler::construct(self, mcgraph, zone, BranchSemantics::Machine, Ptr::to(&mut rt::scoped(optional::<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>::from_nullopt_t(NULLOPT)).0), false);
        self.m().vptr = Ptr::new(rt::table!(WASM_GRAPH_ASSEMBLER_VTABLE));
        self.simplified.construct(zone);
        self.common.construct(zone);
    }

    #[inline]
    pub unsafe fn get_builtin_pointer_target(&self, builtin: Builtin) -> Ptr<Node> {
        self.number_constant(builtin as f64)
    }

    #[inline]
    pub unsafe fn call_builtin(
        &self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: Ptr<Node>,
    ) -> Ptr<Node> {
        self.call_builtin_impl(name, false, properties, args)
    }

    #[inline]
    pub unsafe fn number_constant(&self, value: f64) -> Ptr<Node> {
        self.graph().new_node_2(self.mcgraph().common().number_constant(value))
    }

    #[inline]
    pub unsafe fn smi_constant(&self, value: u32) -> Ptr<Node> {
        let tagged_value = Internals::integral_to_smi_i32(value as i32);
        if TAGGED_SIZE == INT32_SIZE {
            self.int32_constant(tagged_value as i32)
        } else {
            self.int64_constant(tagged_value as isize)
        }
    }

    #[inline]
    pub unsafe fn merge_control_to_end(&self, control: Ptr<Node>) {
        NodeProperties::merge_control_to_end(self.graph(), self.common(), control);
    }

    #[inline]
    pub unsafe fn load_from_object(&self, type_: MachineType, base: Ptr<Node>, offset: i32) -> Ptr<Node> {
        self.load_from_object_node(type_, base, self.int_ptr_constant(offset as isize))
    }

    #[inline]
    pub unsafe fn load_protected_pointer_from_object(&self, object: Ptr<Node>, offset: i32) -> Ptr<Node> {
        self.load_protected_pointer_from_object_node(object, self.int_ptr_constant(offset as isize))
    }

    #[inline]
    pub unsafe fn load_immutable_from_object(&self, type_: MachineType, base: Ptr<Node>, offset: i32) -> Ptr<Node> {
        self.load_immutable_from_object_node(type_, base, self.int_ptr_constant(offset as isize))
    }

    #[inline]
    pub unsafe fn load_immutable(&self, rep: MachineType, base: Ptr<Node>, offset: i32) -> Ptr<Node> {
        self.load_immutable_node(rep, base, self.int_ptr_constant(offset as isize))
    }

    #[inline]
    pub unsafe fn store_to_object(
        &self,
        access: ObjectAccess,
        base: Ptr<Node>,
        offset: i32,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.store_to_object_node(access, base, self.int_ptr_constant(offset as isize), value)
    }

    #[inline]
    pub unsafe fn initialize_immutable_in_object(
        &self,
        access: ObjectAccess,
        base: Ptr<Node>,
        offset: i32,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.initialize_immutable_in_object_node(access, base, self.int_ptr_constant(offset as isize), value)
    }

    #[inline]
    pub unsafe fn trap_if(&self, condition: Ptr<Node>, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        self.add_node(self.graph().new_node_effect_node_control(
            self.mcgraph().common().trap_if(reason, has_frame_state),
            condition,
            self.effect(),
            self.control(),
        ));
    }

    #[inline]
    pub unsafe fn trap_unless(&self, condition: Ptr<Node>, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        self.add_node(self.graph().new_node_effect_node_control(
            self.mcgraph().common().trap_unless(reason, has_frame_state),
            condition,
            self.effect(),
            self.control(),
        ));
    }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }

    #[inline]
    pub unsafe fn call_builtin_impl(
        &self,
        name: Builtin,
        needs_frame_state: bool,
        properties: Flags<OperatorProperty, u8>,
        args: Ptr<Node>,
    ) -> Ptr<Node> {
        let call_descriptor = get_builtin_call_descriptor(
            name,
            self.temp_zone(),
            StubCallMode::CallBuiltinPointer,
            needs_frame_state,
            properties,
        );
        let call_target = self.get_builtin_pointer_target(name);
        self.call_node(call_descriptor, call_target, args).to_node_ptr()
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            simplified: |p0| unsafe {
                let p_ = (*p0).simplified();
                p_.raw()
            },
        },
    },));

pub unsafe fn get_builtin_call_descriptor(
    name: Builtin,
    zone: Ptr<Zone>,
    stub_mode: StubCallMode,
    needs_frame_state: bool,
    properties: Flags<OperatorProperty, u8>,
) -> Ptr<CallDescriptor> {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    // stub call mode
    Linkage::get_stub_call_descriptor(
        /* zone */ zone,
        /* descriptor */ interface_descriptor.p(),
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
        MachineType::TypeForRepresentation(type_.machine_representation(), !type_.is_packed()),
        if type_.is_ref() { WriteBarrierKind::FullWriteBarrier } else { WriteBarrierKind::NoWriteBarrier },
    )
}

impl WasmGraphAssembler {
    /// Sets {true_node} and {false_node} to their corresponding Branch outputs.
    /// Returns the Branch node. Does not change control().
    pub unsafe fn branch(
        &self,
        cond: Ptr<Node>,
        true_node: Ptr<Ptr<Node>>,
        false_node: Ptr<Ptr<Node>>,
        hint: BranchHint,
    ) -> Ptr<Node> {
        rt::dcheck!(!cond.is_null());
        let branch = self.graph().new_node_control_node(
            self.mcgraph().common().branch(hint, BranchSemantics::Unspecified),
            cond,
            self.control(),
        );
        *true_node.m() = self.graph().new_node_with_node(self.mcgraph().common().if_true(), branch);
        *false_node.m() = self.graph().new_node_with_node(self.mcgraph().common().if_false(), branch);
        branch
    }

    /// Numeric conversions
    pub unsafe fn build_truncate_int_ptr_to_int32(&self, value: Ptr<Node>) -> Ptr<Node> {
        if self.mcgraph().machine().is64() { self.truncate_int64_to_int32(value) } else { value }
    }

    pub unsafe fn build_change_int32_to_int_ptr(&self, value: Ptr<Node>) -> Ptr<Node> {
        if self.mcgraph().machine().is64() { self.change_int32_to_int64(value) } else { value }
    }

    pub unsafe fn build_change_int_ptr_to_int64(&self, value: Ptr<Node>) -> Ptr<Node> {
        if self.mcgraph().machine().is32() { self.change_int32_to_int64(value) } else { value }
    }

    pub unsafe fn build_change_uint32_to_uint_ptr(&self, node: Ptr<Node>) -> Ptr<Node> {
        if self.mcgraph().machine().is32() {
            return node;
        }
        // Fold instances of ChangeUint32ToUint64(IntConstant) directly.
        let matcher = Uint32Matcher::new(node);
        if matcher.base.has_resolved_value_2() {
            let value =
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&matcher) as usize;
            return self.mcgraph().int_ptr_constant(bit_cast::<isize, _>(value.p()));
        }
        self.change_uint32_to_uint64(node)
    }

    pub unsafe fn build_smi_shift_bits_constant(&self) -> Ptr<Node> {
        self.int_ptr_constant((SMI_SHIFT_SIZE + SMI_TAG_SIZE) as isize)
    }

    pub unsafe fn build_smi_shift_bits_constant32(&self) -> Ptr<Node> {
        self.int32_constant(SMI_SHIFT_SIZE + SMI_TAG_SIZE)
    }

    pub unsafe fn build_change_int32_to_smi(&self, value: Ptr<Node>) -> Ptr<Node> {
        // With pointer compression, only the lower 32 bits are used.
        self.change_uint32_to_uint64(self.word32_shl(value, self.build_smi_shift_bits_constant32()))
    }

    pub unsafe fn build_change_uint31_to_smi(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.word32_shl(value, self.build_smi_shift_bits_constant32())
    }

    pub unsafe fn build_change_smi_to_int32(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.word32_sar(value, self.build_smi_shift_bits_constant32())
    }

    pub unsafe fn build_convert_uint32_to_smi_with_saturation(&self, value: Ptr<Node>, maxval: u32) -> Ptr<Node> {
        rt::dcheck!(Smi::is_valid_u32(maxval));
        let max = self.mcgraph().uint32_constant(maxval);
        let check = self.uint32_less_than_or_equal(SloppyTNode::new(value), SloppyTNode::new(max)).to_node_ptr();
        let valsmi = self.build_change_uint31_to_smi(value);
        let maxsmi = self.number_constant(maxval as f64);
        let d =
            Diamond::new(self.graph(), self.mcgraph().common(), check, BranchHint::True, BranchSemantics::Unspecified);
        d.chain_node(self.control().to_node_ptr());
        d.phi(MachineRepresentation::Tagged, valsmi, maxsmi)
    }

    pub unsafe fn build_change_smi_to_int_ptr(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.build_change_int32_to_int_ptr(self.word32_sar(value, self.build_smi_shift_bits_constant32()))
    }

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    pub unsafe fn allocate(&self, size: i32) -> Ptr<Node> { self.allocate_node(self.int32_constant(size)) }

    pub unsafe fn allocate_node(&self, size: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.allocate_raw(Type::any(), AllocationType::Young),
            size,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_from_object_node(&self, type_: MachineType, base: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.load_from_object(Ptr::to(&mut ObjectAccess::new(type_, WriteBarrierKind::NoWriteBarrier))),
            base,
            offset,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_protected_pointer_from_object_node(&self, object: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.load_from_object_node(MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn load_immutable_protected_pointer_from_object(
        &self,
        object: Ptr<Node>,
        offset: Ptr<Node>,
    ) -> Ptr<Node> {
        self.load_immutable_from_object_node(MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn load_immutable_from_object_node(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        offset: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(
            self.graph().new_node_node_effect(
                self.simplified.load_immutable_from_object(Ptr::to(&mut ObjectAccess::new(
                    type_,
                    WriteBarrierKind::NoWriteBarrier,
                ))),
                base,
                offset,
                self.effect(),
                self.control(),
            ),
        )
    }

    pub unsafe fn load_immutable_node(&self, rep: MachineType, base: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_with_2_nodes(self.mcgraph().machine().load_immutable(rep), base, offset))
    }

    pub unsafe fn load_wasm_code_pointer(&self, code_pointer: Ptr<Node>) -> Ptr<Node> {
        let table_entry = self.int_add(
            self.external_constant(ExternalReference::wasm_code_pointer_table()),
            self.int_mul(
                self.build_change_uint32_to_uint_ptr(code_pointer),
                self.uint_ptr_constant(size_of::<WasmCodePointerTableEntry>()).to_node_ptr(),
            ),
        );
        self.add_node(
            self.graph().new_node_with_node(self.mcgraph().machine().load(MachineType::UintPtr()), table_entry),
        )
    }

    pub unsafe fn store_to_object_node(
        &self,
        access: ObjectAccess,
        base: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.simplified.store_to_object(access.p()),
            base,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn initialize_immutable_in_object_node(
        &self,
        access: ObjectAccess,
        base: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.simplified.initialize_immutable_in_object(access.p()),
            base,
            offset,
            value,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn build_decode_sandboxed_external_pointer(
        &self,
        handle: Ptr<Node>,
        tag_range: CppHeapPointerTagRange,
        isolate_root: Ptr<Node>,
    ) -> Ptr<Node> {
        let index = self
            .word32_shr(
                SloppyTNode::new(handle),
                SloppyTNode::new(self.int32_constant(EXTERNAL_POINTER_INDEX_SHIFT as i32)),
            )
            .to_node_ptr();
        let offset = self.change_uint32_to_uint64(
            self.word32_shl(index, self.int32_constant(EXTERNAL_POINTER_TABLE_ENTRY_SIZE_LOG2)),
        );
        let table: Ptr<Node> = if is_shared_external_pointer_type(tag_range) {
            let table_address = self.load_i32(
                MachineType::Pointer(),
                isolate_root,
                IsolateData::shared_external_pointer_table_offset(),
            );
            self.load_i32(MachineType::Pointer(), table_address, Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET)
        } else {
            self.load_i32(
                MachineType::Pointer(),
                isolate_root,
                IsolateData::external_pointer_table_offset() + Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            )
        };
        // We don't expect to see empty fields here. If this is ever needed, consider
        // using an dedicated empty value entry for those tags instead (i.e. an entry
        // with the right tag and nullptr payload).
        rt::dcheck!(!external_pointer_can_be_empty(tag_range));
        let entry = self.load(MachineType::Pointer(), table, offset);
        if tag_range.size() == 1 {
            // The common and simple case: we expect exactly one tag.
            let mut actual_tag = self.word_and(entry, self.uint_ptr_constant(EXTERNAL_POINTER_TAG_MASK).to_node_ptr());
            actual_tag = self.truncate_int64_to_int32(
                self.word_shr(actual_tag, self.int_ptr_constant(EXTERNAL_POINTER_TAG_SHIFT as isize)),
            );
            let expected_tag = self.int32_constant(tag_range.first as i32);
            let pointer = self.word_and(entry, self.int_ptr_constant(EXTERNAL_POINTER_PAYLOAD_MASK as isize));
            rt::local!(GraphAssemblerLabel0, ok = self.make_label());
            self.goto_if_with_hint_2(
                self.word32_equal(SloppyTNode::new(actual_tag), SloppyTNode::new(expected_tag)).to_node_ptr(),
                ok,
                BranchHint::True,
            );
            self.runtime_abort(AbortReason::ExternalPointerTagMismatch);
            self.goto_graph_assembler_label(ok); // Unreachable, but needed for graph coherency.
            self.bind_0(ok);
            pointer
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!()
        }
    }

    pub unsafe fn build_load_external_pointer_from_object(
        &self,
        object: Ptr<Node>,
        field_offset: i32,
        tag_range: CppHeapPointerTagRange,
        isolate_root: Ptr<Node>,
    ) -> Ptr<Node> {
        // DCHECK(!tag_range.is_empty());
        let handle = self.load_from_object(MachineType::Uint32(), object, field_offset.wrapping_sub(HEAP_OBJECT_TAG));
        self.build_decode_sandboxed_external_pointer(handle, tag_range, isolate_root)
    }

    pub unsafe fn is_smi(&self, object: Ptr<Node>) -> Ptr<Node> {
        self.word32_equal(
            SloppyTNode::from_t_node(
                self.word32_and(SloppyTNode::new(object), SloppyTNode::new(self.int32_constant(SMI_TAG_MASK as i32))),
            ),
            SloppyTNode::new(self.int32_constant(SMI_TAG)),
        )
        .to_node_ptr()
    }

    // Maps and their contents.

    /// Maps and their contents.
    pub unsafe fn load_map(&self, object: Ptr<Node>) -> Ptr<Node> {
        let map_word = self.load_immutable_from_object(
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG,
        );
        map_word
    }

    pub unsafe fn store_map(&self, heap_object: Ptr<Node>, map: Ptr<Node>) {
        let access = ObjectAccess::new(MachineType::TaggedPointer(), WriteBarrierKind::MapWriteBarrier);
        self.initialize_immutable_in_object(
            access,
            heap_object,
            offset_of!(HeapObject, map) as i32 - HEAP_OBJECT_TAG,
            map,
        );
    }

    pub unsafe fn load_instance_type(&self, map: Ptr<Node>) -> Ptr<Node> {
        self.load_immutable_from_object(
            MachineType::Uint16(),
            map,
            (offset_of!(Map, instance_type) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_wasm_type_info(&self, map: Ptr<Node>) -> Ptr<Node> {
        let offset = offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32;
        self.load_immutable_from_object(MachineType::TaggedPointer(), map, offset.wrapping_sub(HEAP_OBJECT_TAG))
    }

    // FixedArrays.

    // FixedArrays.

    pub unsafe fn load_fixed_array_element(
        &self,
        fixed_array: Ptr<Node>,
        index_intptr: Ptr<Node>,
        type_: MachineType,
    ) -> Ptr<Node> {
        rt::dcheck!(is_subtype(type_.representation(), MachineRepresentation::Tagged));
        let offset =
            self.int_add(
                self.int_mul(index_intptr, self.int_ptr_constant(TAGGED_SIZE as isize)),
                self.int_ptr_constant(
                    FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize
                ),
            );
        self.load_from_object_node(type_, fixed_array, offset)
    }

    pub unsafe fn load_weak_fixed_array_element(&self, fixed_array: Ptr<Node>, index_intptr: Ptr<Node>) -> Ptr<Node> {
        let offset = self.int_add(
            self.int_mul(index_intptr, self.int_ptr_constant(TAGGED_SIZE as isize)),
            self.int_ptr_constant(
                WeakFixedArray::offset_of_data_start_weak_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
        );
        self.load_from_object_node(MachineType::AnyTagged(), fixed_array, offset)
    }

    pub unsafe fn load_immutable_fixed_array_element(
        &self,
        fixed_array: Ptr<Node>,
        index_intptr: Ptr<Node>,
        type_: MachineType,
    ) -> Ptr<Node> {
        let offset =
            self.int_add(
                self.int_mul(index_intptr, self.int_ptr_constant(TAGGED_SIZE as isize)),
                self.int_ptr_constant(
                    FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG) as isize
                ),
            );
        self.load_immutable_from_object_node(type_, fixed_array, offset)
    }

    pub unsafe fn load_fixed_array_element_i32(&self, array: Ptr<Node>, index: i32, type_: MachineType) -> Ptr<Node> {
        self.load_from_object(
            type_,
            array,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_protected_fixed_array_element(&self, array: Ptr<Node>, index: i32) -> Ptr<Node> {
        self.load_protected_pointer_from_object(
            array,
            TaggedArrayBaseProtectedFixedArray::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_protected_fixed_array_element_node(
        &self,
        array: Ptr<Node>,
        index_intptr: Ptr<Node>,
    ) -> Ptr<Node> {
        let offset = self.int_add(
            self.word_shl(index_intptr, self.int_ptr_constant(TAGGED_SIZE_LOG2 as isize)),
            self.int_ptr_constant(ProtectedFixedArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize),
        );
        self.load_protected_pointer_from_object_node(array, offset)
    }

    pub unsafe fn load_byte_array_element(
        &self,
        byte_array: Ptr<Node>,
        index_intptr: Ptr<Node>,
        type_: MachineType,
    ) -> Ptr<Node> {
        let element_size = element_size_in_bytes(type_.representation());
        let offset = self.int_add(
            self.int_mul(index_intptr, self.int_ptr_constant(element_size as isize)),
            self.int_ptr_constant(ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize),
        );
        self.load_from_object_node(type_, byte_array, offset)
    }

    pub unsafe fn load_trusted_pointer_from_object(
        &self,
        object: Ptr<Node>,
        field_offset: i32,
        tag: CppHeapPointerTagRange,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.common.load_trusted_pointer(field_offset, tag),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn store_fixed_array_element(
        &self,
        array: Ptr<Node>,
        index: i32,
        value: Ptr<Node>,
        access: ObjectAccess,
    ) -> Ptr<Node> {
        self.store_to_object(
            access,
            array,
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index).wrapping_sub(HEAP_OBJECT_TAG),
            value,
        )
    }

    // Functions, SharedFunctionInfos, FunctionData.

    // Functions, SharedFunctionInfos, FunctionData.

    pub unsafe fn load_shared_function_info(&self, js_function: Ptr<Node>) -> Ptr<Node> {
        self.load_immutable_from_object(
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, shared_function_info) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_context_no_cell_from_js_function(&self, js_function: Ptr<Node>) -> Ptr<Node> {
        self.load_from_object(
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, context) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn load_function_data_from_js_function(&self, js_function: Ptr<Node>) -> Ptr<Node> {
        let shared = self.load_shared_function_info(js_function);
        self.load_trusted_pointer_from_object(
            shared,
            (offset_of!(SharedFunctionInfo, trusted_function_data) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            CppHeapPointerTagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
        )
    }

    // JavaScript objects.

    // JavaScript objects.

    pub unsafe fn load_js_array_elements(&self, js_array: Ptr<Node>) -> Ptr<Node> {
        self.load_from_object(
            MachineType::AnyTagged(),
            js_array,
            (offset_of!(JSObject, elements) as i32).wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    // wasm_gc objects.

    // wasm_gc objects.

    pub unsafe fn field_offset(&self, type_: Ptr<StructType>, field_index: u32) -> Ptr<Node> {
        self.int_ptr_constant(WasmStruct::field_offset(type_, field_index as i32).wrapping_sub(HEAP_OBJECT_TAG) as isize)
    }

    pub unsafe fn wasm_array_element_offset(&self, index: Ptr<Node>, type_: Ptr<ArrayType>) -> Ptr<Node> {
        let index_intptr: Ptr<Node> =
            if self.mcgraph().machine().is64() { self.change_int32_to_int64(index) } else { index };
        self.int_add(
            self.int_ptr_constant(
                WasmArray::header_size_with_is_shared(type_.is_shared()).wrapping_sub(HEAP_OBJECT_TAG) as isize,
            ),
            self.int_mul(index_intptr, self.int_ptr_constant(type_.element_type().value_kind_size() as isize)),
        )
    }

    pub unsafe fn is_data_ref_map(&self, map: Ptr<Node>) -> Ptr<Node> {
        let instance_type = self.load_instance_type(map);
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value =
            self.int32_sub(instance_type, self.int32_constant(instance_types::FIRST_WASM_OBJECT_TYPE as i32));
        // Computing both conditions and OR-ing them isn't the most efficient
        // approach, but this code is deprecated anyway (only used for Wasm-into-JS
        // inlining currently, slated to be replaced by Turboshaft).
        self.word32_or(
            SloppyTNode::from_t_node_2(self.uint32_less_than_or_equal(
                SloppyTNode::new(comparison_value),
                SloppyTNode::new(self.int32_constant(
                    instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
            SloppyTNode::from_t_node_2(self.word32_equal(
                SloppyTNode::new(comparison_value),
                SloppyTNode::new(self.int32_constant(
                    instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
        )
        .to_node_ptr()
    }

    pub unsafe fn wasm_type_check(&self, object: Ptr<Node>, rtt: Ptr<Node>, config: WasmTypeCheckConfig) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.wasm_type_check(config),
            object,
            rtt,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn wasm_type_check_abstract(&self, object: Ptr<Node>, config: WasmTypeCheckConfig) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_type_check_abstract(config),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn wasm_type_cast(&self, object: Ptr<Node>, rtt: Ptr<Node>, config: WasmTypeCheckConfig) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.wasm_type_cast(config),
            object,
            rtt,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn wasm_type_cast_abstract(&self, object: Ptr<Node>, config: WasmTypeCheckConfig) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_type_cast_abstract(config),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn null(&self, type_: ValueType) -> Ptr<Node> {
        self.add_node(self.graph().new_node_2(self.simplified.null(type_)))
    }

    pub unsafe fn is_null(&self, object: Ptr<Node>, type_: ValueType) -> Ptr<Node> {
        self.add_node(self.graph().new_node_control_node(self.simplified.is_null(type_), object, self.control()))
    }

    pub unsafe fn is_not_null(&self, object: Ptr<Node>, type_: ValueType) -> Ptr<Node> {
        self.add_node(self.graph().new_node_control_node(self.simplified.is_not_null(type_), object, self.control()))
    }

    pub unsafe fn assert_not_null(&self, object: Ptr<Node>, type_: ValueType, trap_id: TrapId) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.assert_not_null(type_, trap_id),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn wasm_any_convert_extern(&self, object: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_any_convert_extern(),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn wasm_extern_convert_any(&self, object: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_extern_convert_any(),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn struct_get(
        &self,
        object: Ptr<Node>,
        type_: Ptr<StructType>,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_struct_get(type_, field_index, is_signed, null_check),
            object,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn struct_set(
        &self,
        object: Ptr<Node>,
        value: Ptr<Node>,
        type_: Ptr<StructType>,
        field_index: i32,
        null_check: CheckForNull,
    ) {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.wasm_struct_set(type_, field_index, null_check),
            object,
            value,
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn array_get(
        &self,
        array: Ptr<Node>,
        index: Ptr<Node>,
        type_: Ptr<ArrayType>,
        is_signed: bool,
    ) -> Ptr<Node> {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.wasm_array_get(type_, is_signed),
            array,
            index,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn array_set(&self, array: Ptr<Node>, index: Ptr<Node>, value: Ptr<Node>, type_: Ptr<ArrayType>) {
        self.add_node(self.graph().new_node_node_node_effect_2(
            self.simplified.wasm_array_set(type_),
            array,
            index,
            value,
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn array_length(&self, array: Ptr<Node>, null_check: CheckForNull) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.wasm_array_length(null_check),
            array,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn array_initialize_length(&self, array: Ptr<Node>, length: Ptr<Node>) {
        self.add_node(self.graph().new_node_node_effect(
            self.simplified.wasm_array_initialize_length(),
            array,
            length,
            self.effect(),
            self.control(),
        ));
    }

    pub unsafe fn load_string_length(&self, string: Ptr<Node>) -> Ptr<Node> {
        self.load_immutable_from_object(
            MachineType::Int32(),
            string,
            AccessBuilder::for_string_length().offset.wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    pub unsafe fn string_as_wtf16(&self, string: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.string_as_wtf16(),
            string,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn string_prepare_for_get_codeunit(&self, string: Ptr<Node>) -> Ptr<Node> {
        self.add_node(self.graph().new_node_effect_node_control(
            self.simplified.string_prepare_for_get_codeunit(),
            string,
            self.effect(),
            self.control(),
        ))
    }

    pub unsafe fn load_trusted_data_from_instance_object(&self, instance_object: Ptr<Node>) -> Ptr<Node> {
        self.load_trusted_pointer_from_object(
            instance_object,
            (offset_of!(WasmInstanceObject, trusted_data) as i32).wrapping_sub(HEAP_OBJECT_TAG),
            CppHeapPointerTagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
        )
    }

    // Generic helpers.

    // Generic HeapObject helpers.

    pub unsafe fn has_instance_type(&self, heap_object: Ptr<Node>, type_: InstanceType) -> Ptr<Node> {
        let map = self.load_map(heap_object);
        let instance_type = self.load_instance_type(map);
        self.word32_equal(SloppyTNode::new(instance_type), SloppyTNode::new(self.int32_constant(type_ as i32)))
            .to_node_ptr()
    }

    pub unsafe fn has_instance_type_in_range(
        &self,
        heap_object: Ptr<Node>,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> Ptr<Node> {
        rt::dcheck!(lower_limit < higher_limit);
        let map = self.load_map(heap_object);
        let instance_type = self.load_instance_type(map);
        if lower_limit == 0 {
            return self
                .uint32_less_than_or_equal(
                    SloppyTNode::new(instance_type),
                    SloppyTNode::new(self.int32_constant(higher_limit as i32)),
                )
                .to_node_ptr();
        }
        self.uint32_less_than_or_equal(
            SloppyTNode::new(self.int32_sub(instance_type, self.int32_constant(lower_limit as i32))),
            SloppyTNode::new(self.int32_constant(higher_limit as i32 - lower_limit as i32)),
        )
        .to_node_ptr()
    }
}
