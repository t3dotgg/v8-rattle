// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-graph-assembler.cc, src/compiler/wasm-graph-assembler.h

use crate::instance_types;
use crate::include::v8_internal::{
    Internals, IsSharedExternalPointerType, TagRange, kExternalPointerIndexShift, kExternalPointerPayloadMask,
    kExternalPointerTableEntrySizeLog2, kExternalPointerTagMask, kExternalPointerTagShift, kHeapObjectTag,
    kSmiShiftSize, kSmiTag, kSmiTagMask, kSmiTagSize,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_function_fn_e5b47;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{ElementSizeInBytes, MachineType, machine_representation};
use crate::src::codegen::tnode::{BoolT, SloppyTNode, Uint32T, Word32T};
use crate::src::common::globals::{
    BranchHint, StubCallMode, allocation_type, branch_hint, kInt32Size, kTaggedSize, kTaggedSizeLog2, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, TrapId, branch_semantics};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_assembler::{GraphAssembler, GraphAssemblerLabel_0};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{IntMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::{ObjectAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::execution::isolate_data::IsolateData;
use crate::src::objects::fixed_array::{
    FixedArray, ProtectedFixedArray, TaggedArrayBase, TaggedArrayBase_a8fc, WeakFixedArray,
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
    kWasmExportedFunctionDataTrustedPointerTag, kWasmTrustedInstanceDataTrustedPointerTag,
};
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use crate::src::wasm::wasm_objects::{WasmArray, WasmInstanceObject, WasmStruct};
use crate::src::zone::zone::Zone;
use rt::offset_of;

pub unsafe fn GetBuiltinCallDescriptor(
    name: Builtin,
    zone: *mut Zone,
    stub_mode: StubCallMode,
    needs_frame_state: bool,
    properties: Flags<u8>,
) -> *mut CallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    // stub call mode
    Linkage::GetStubCallDescriptor(
        /* zone */ zone,
        /* descriptor */ &raw const interface_descriptor,
        /* stack parameter count */ interface_descriptor.GetStackParameterCount(),
        <Flags<u32>>::base_new_T_a7beb(/* flags */ if needs_frame_state {
            CallDescriptor::kNeedsFrameState
        } else {
            CallDescriptor::kNoFlags
        }),
        /* properties */ properties,
        stub_mode,
    )
}

pub unsafe fn ObjectAccessForGCStores(type_: ValueType) -> ObjectAccess {
    ObjectAccess::new(
        MachineType::TypeForRepresentation(type_.base.machine_representation(), !type_.base.is_packed()),
        if type_.base.is_ref() { kFullWriteBarrier } else { kNoWriteBarrier },
    )
}

impl WasmGraphAssembler {
    /// Sets {true_node} and {false_node} to their corresponding Branch outputs.
    /// Returns the Branch node. Does not change control().
    pub unsafe fn Branch(
        this: *mut Self,
        cond: *mut Node,
        true_node: *mut *mut Node,
        false_node: *mut *mut Node,
        hint: BranchHint,
    ) -> *mut Node {
        let branch = TFGraph::NewNode_Node_ptr_Control(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::Branch(
                MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                hint,
                branch_semantics::kUnspecified,
            ),
            cond,
            GraphAssembler::control(this as *const GraphAssembler),
        );
        *true_node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::IfTrue(MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler))),
            branch,
        );
        *false_node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::IfFalse(MachineGraph::common(GraphAssembler::mcgraph(
                this as *const GraphAssembler,
            ))),
            branch,
        );
        branch
    }

    /// Numeric conversions
    pub unsafe fn BuildTruncateIntPtrToInt32(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::Is64(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::TruncateInt64ToInt32(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn BuildChangeInt32ToIntPtr(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::Is64(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::ChangeInt32ToInt64(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn BuildChangeIntPtrToInt64(this: *mut Self, value: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::Is32(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            GraphAssembler::ChangeInt32ToInt64(this as *mut GraphAssembler, value)
        } else {
            value
        }
    }

    pub unsafe fn BuildChangeUint32ToUintPtr(this: *mut Self, node: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::Is32(MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler))) {
            return node;
        }
        // Fold instances of ChangeUint32ToUint64(IntConstant) directly.
        let matcher = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(node);
        if matcher.base.compiler_HasResolvedValue_const_a8ed3() {
            let value = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const matcher.base) as usize;
            return MachineGraph::IntPtrConstant(
                GraphAssembler::mcgraph(this as *const GraphAssembler),
                base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value),
            );
        }
        GraphAssembler::ChangeUint32ToUint64(this as *mut GraphAssembler, node)
    }

    pub unsafe fn BuildSmiShiftBitsConstant(this: *mut Self) -> *mut Node {
        GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, (kSmiShiftSize + kSmiTagSize) as isize)
    }

    pub unsafe fn BuildSmiShiftBitsConstant32(this: *mut Self) -> *mut Node {
        GraphAssembler::Int32Constant(this as *mut GraphAssembler, kSmiShiftSize + kSmiTagSize)
    }

    pub unsafe fn BuildChangeInt32ToSmi(this: *mut Self, value: *mut Node) -> *mut Node {
        // With pointer compression, only the lower 32 bits are used.
        GraphAssembler::ChangeUint32ToUint64(
            this as *mut GraphAssembler,
            GraphAssembler::Word32Shl(this as *mut GraphAssembler, value, Self::BuildSmiShiftBitsConstant32(this)),
        )
    }

    pub unsafe fn BuildChangeUint31ToSmi(this: *mut Self, value: *mut Node) -> *mut Node {
        GraphAssembler::Word32Shl(this as *mut GraphAssembler, value, Self::BuildSmiShiftBitsConstant32(this))
    }

    pub unsafe fn BuildChangeSmiToInt32(this: *mut Self, value: *mut Node) -> *mut Node {
        GraphAssembler::Word32Sar(this as *mut GraphAssembler, value, Self::BuildSmiShiftBitsConstant32(this))
    }

    pub unsafe fn BuildConvertUint32ToSmiWithSaturation(this: *mut Self, value: *mut Node, maxval: u32) -> *mut Node {
        let max = MachineGraph::Uint32Constant(GraphAssembler::mcgraph(this as *const GraphAssembler), maxval);
        let check = GraphAssembler::Uint32LessThanOrEqual(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(value),
            SloppyTNode::<Uint32T>::new(max),
        )
        .to_Node_ptr();
        let valsmi = Self::BuildChangeUint31ToSmi(this, value);
        let maxsmi = Self::NumberConstant(this, maxval as f64);
        let mut d = Diamond::new(
            GraphAssembler::graph(this as *const GraphAssembler),
            MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
            check,
            branch_hint::kTrue,
            branch_semantics::kUnspecified,
        );
        Diamond::Chain(&raw mut d, GraphAssembler::control(this as *const GraphAssembler).base.to_Node_ptr());
        Diamond::Phi(&raw mut d, machine_representation::kTagged, valsmi, maxsmi)
    }

    pub unsafe fn BuildChangeSmiToIntPtr(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::BuildChangeInt32ToIntPtr(
            this,
            GraphAssembler::Word32Sar(this as *mut GraphAssembler, value, Self::BuildSmiShiftBitsConstant32(this)),
        )
    }

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    // Helper functions for dealing with HeapObjects.
    // Rule of thumb: if access to a given field in an object is required in
    // at least two places, put a helper function here.

    pub unsafe fn Allocate(this: *mut Self, size: i32) -> *mut Node {
        Self::Allocate_Node_ptr(this, GraphAssembler::Int32Constant(this as *mut GraphAssembler, size))
    }

    pub unsafe fn Allocate_Node_ptr(this: *mut Self, size: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::AllocateRaw(
                    &raw mut (*this).simplified_,
                    Type::Any(),
                    allocation_type::kYoung,
                ),
                size,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn LoadFromObject_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::LoadFromObject(
                    &raw mut (*this).simplified_,
                    &ObjectAccess::new(type_, kNoWriteBarrier),
                ),
                base,
                offset,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn LoadProtectedPointerFromObject_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::LoadFromObject_Node_ptr(this, MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn LoadImmutableProtectedPointerFromObject(
        this: *mut Self,
        object: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        Self::LoadImmutableFromObject_Node_ptr(this, MachineType::ProtectedPointer(), object, offset)
    }

    pub unsafe fn LoadImmutableFromObject_Node_ptr(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::LoadImmutableFromObject(
                    &raw mut (*this).simplified_,
                    &ObjectAccess::new(type_, kNoWriteBarrier),
                ),
                base,
                offset,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn LoadImmutable_Node_ptr(
        this: *mut Self,
        rep: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                GraphAssembler::graph(this as *const GraphAssembler),
                MachineOperatorBuilder::LoadImmutable(
                    MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    rep,
                ),
                base,
                offset,
            ),
        )
    }

    pub unsafe fn LoadWasmCodePointer(this: *mut Self, code_pointer: *mut Node) -> *mut Node {
        let table_entry = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::ExternalConstant(this as *mut GraphAssembler, ExternalReference::wasm_code_pointer_table()),
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                Self::BuildChangeUint32ToUintPtr(this, code_pointer),
                GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, size_of::<WasmCodePointerTableEntry>())
                    .to_Node_ptr(),
            ),
        );
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                GraphAssembler::graph(this as *const GraphAssembler),
                MachineOperatorBuilder::Load(
                    MachineGraph::machine(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                    MachineType::UintPtr(),
                ),
                table_entry,
            ),
        )
    }

    pub unsafe fn StoreToObject_Node_ptr(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_8bc6(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StoreToObject(&raw mut (*this).simplified_, &raw const access),
                base,
                offset,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn InitializeImmutableInObject_Node_ptr(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_8bc6(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::InitializeImmutableInObject(&raw mut (*this).simplified_, &raw const access),
                base,
                offset,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn BuildDecodeSandboxedExternalPointer(
        this: *mut Self,
        handle: *mut Node,
        tag_range: TagRange,
        isolate_root: *mut Node,
    ) -> *mut Node {
        let index = GraphAssembler::Word32Shr(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::new(handle),
            SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                this as *mut GraphAssembler,
                kExternalPointerIndexShift as i32,
            )),
        )
        .to_Node_ptr();
        let offset = GraphAssembler::ChangeUint32ToUint64(
            this as *mut GraphAssembler,
            GraphAssembler::Word32Shl(
                this as *mut GraphAssembler,
                index,
                GraphAssembler::Int32Constant(this as *mut GraphAssembler, kExternalPointerTableEntrySizeLog2),
            ),
        );
        let table: *mut Node = if IsSharedExternalPointerType(tag_range) {
            let table_address = GraphAssembler::Load(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                isolate_root,
                IsolateData::shared_external_pointer_table_offset(),
            );
            GraphAssembler::Load(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                table_address,
                Internals::kExternalEntityTableBasePointerOffset,
            )
        } else {
            GraphAssembler::Load(
                this as *mut GraphAssembler,
                MachineType::Pointer(),
                isolate_root,
                IsolateData::external_pointer_table_offset()
                    .wrapping_add(Internals::kExternalEntityTableBasePointerOffset),
            )
        };
        // We don't expect to see empty fields here. If this is ever needed, consider
        // using an dedicated empty value entry for those tags instead (i.e. an entry
        // with the right tag and nullptr payload).
        let entry = GraphAssembler::Load_Node_ptr(this as *mut GraphAssembler, MachineType::Pointer(), table, offset);
        if tag_range.Size() == 1 {
            // The common and simple case: we expect exactly one tag.
            let mut actual_tag = GraphAssembler::WordAnd(
                this as *mut GraphAssembler,
                entry,
                GraphAssembler::UintPtrConstant(this as *mut GraphAssembler, kExternalPointerTagMask).to_Node_ptr(),
            );
            actual_tag = GraphAssembler::TruncateInt64ToInt32(
                this as *mut GraphAssembler,
                GraphAssembler::WordShr(
                    this as *mut GraphAssembler,
                    actual_tag,
                    GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kExternalPointerTagShift as isize),
                ),
            );
            let expected_tag = GraphAssembler::Int32Constant(this as *mut GraphAssembler, tag_range.first as i32);
            let pointer = GraphAssembler::WordAnd(
                this as *mut GraphAssembler,
                entry,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kExternalPointerPayloadMask as isize),
            );
            rt::local!(ok, GraphAssemblerLabel_0);
            GraphAssembler::MakeLabel(ok, this as *mut GraphAssembler);
            GraphAssembler::GotoIf_BranchHint(
                this as *mut GraphAssembler,
                GraphAssembler::Word32Equal(
                    this as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::new(actual_tag),
                    SloppyTNode::<Word32T>::new(expected_tag),
                )
                .to_Node_ptr(),
                ok,
                branch_hint::kTrue,
            );
            GraphAssembler::RuntimeAbort(this as *mut GraphAssembler, abort_reason::kExternalPointerTagMismatch);
            GraphAssembler::Goto(this as *mut GraphAssembler, ok); // Unreachable, but needed for graph coherency.
            GraphAssembler::Bind_0(this as *mut GraphAssembler, ok);
            pointer
        } else {
            // Not currently supported. Implement once needed.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    pub unsafe fn BuildLoadExternalPointerFromObject(
        this: *mut Self,
        object: *mut Node,
        field_offset: i32,
        tag_range: TagRange,
        isolate_root: *mut Node,
    ) -> *mut Node {
        let handle =
            Self::LoadFromObject(this, MachineType::Uint32(), object, field_offset.wrapping_sub(kHeapObjectTag));
        Self::BuildDecodeSandboxedExternalPointer(this, handle, tag_range, isolate_root)
    }

    pub unsafe fn IsSmi(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::Word32Equal(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_79adf(GraphAssembler::Word32And(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::new(object),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    this as *mut GraphAssembler,
                    kSmiTagMask as i32,
                )),
            )),
            SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(this as *mut GraphAssembler, kSmiTag)),
        )
        .to_Node_ptr()
    }

    // Maps and their contents.

    /// Maps and their contents.
    pub unsafe fn LoadMap(this: *mut Self, object: *mut Node) -> *mut Node {
        let map_word = Self::LoadImmutableFromObject(
            this,
            MachineType::TaggedPointer(),
            object,
            offset_of!(HeapObject, map_) as i32 - kHeapObjectTag,
        );
        map_word
    }

    pub unsafe fn StoreMap(this: *mut Self, heap_object: *mut Node, map: *mut Node) {
        let access = ObjectAccess::new(MachineType::TaggedPointer(), kMapWriteBarrier);
        Self::InitializeImmutableInObject(
            this,
            access,
            heap_object,
            offset_of!(HeapObject, map_) as i32 - kHeapObjectTag,
            map,
        );
    }

    pub unsafe fn LoadInstanceType(this: *mut Self, map: *mut Node) -> *mut Node {
        Self::LoadImmutableFromObject(
            this,
            MachineType::Uint16(),
            map,
            (offset_of!(Map, instance_type_) - kHeapObjectTag as usize) as i32,
        )
    }

    pub unsafe fn LoadWasmTypeInfo(this: *mut Self, map: *mut Node) -> *mut Node {
        let offset = offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32;
        Self::LoadImmutableFromObject(this, MachineType::TaggedPointer(), map, offset.wrapping_sub(kHeapObjectTag))
    }

    // FixedArrays.

    // FixedArrays.

    pub unsafe fn LoadFixedArrayElement_Node_ptr(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        let offset = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kTaggedSize as isize),
            ),
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kHeapObjectTag) as isize,
            ),
        );
        Self::LoadFromObject_Node_ptr(this, type_, fixed_array, offset)
    }

    pub unsafe fn LoadWeakFixedArrayElement(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
    ) -> *mut Node {
        let offset = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kTaggedSize as isize),
            ),
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                WeakFixedArray::OffsetOfDataStart_WeakFixedArray().wrapping_sub(kHeapObjectTag) as isize,
            ),
        );
        Self::LoadFromObject_Node_ptr(this, MachineType::AnyTagged(), fixed_array, offset)
    }

    pub unsafe fn LoadImmutableFixedArrayElement(
        this: *mut Self,
        fixed_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        let offset = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kTaggedSize as isize),
            ),
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                FixedArray::OffsetOfDataStart_FixedArray().wrapping_sub(kHeapObjectTag) as isize,
            ),
        );
        Self::LoadImmutableFromObject_Node_ptr(this, type_, fixed_array, offset)
    }

    pub unsafe fn LoadFixedArrayElement(
        this: *mut Self,
        array: *mut Node,
        index: i32,
        type_: MachineType,
    ) -> *mut Node {
        Self::LoadFromObject(
            this,
            type_,
            array,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(index)
                .wrapping_sub(kHeapObjectTag),
        )
    }

    pub unsafe fn LoadProtectedFixedArrayElement(this: *mut Self, array: *mut Node, index: i32) -> *mut Node {
        Self::LoadProtectedPointerFromObject(
            this,
            array,
            TaggedArrayBase_a8fc::internal_OffsetOfElementAt_i32_9ffee(index).wrapping_sub(kHeapObjectTag),
        )
    }

    pub unsafe fn LoadProtectedFixedArrayElement_Node_ptr(
        this: *mut Self,
        array: *mut Node,
        index_intptr: *mut Node,
    ) -> *mut Node {
        let offset = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::WordShl(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, kTaggedSizeLog2 as isize),
            ),
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray().wrapping_sub(kHeapObjectTag) as isize,
            ),
        );
        Self::LoadProtectedPointerFromObject_Node_ptr(this, array, offset)
    }

    pub unsafe fn LoadByteArrayElement(
        this: *mut Self,
        byte_array: *mut Node,
        index_intptr: *mut Node,
        type_: MachineType,
    ) -> *mut Node {
        let element_size = ElementSizeInBytes(type_.representation());
        let offset = GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, element_size as isize),
            ),
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                ByteArray::OffsetOfDataStart_ByteArray().wrapping_sub(kHeapObjectTag) as isize,
            ),
        );
        Self::LoadFromObject_Node_ptr(this, type_, byte_array, offset)
    }

    pub unsafe fn LoadTrustedPointerFromObject(
        this: *mut Self,
        object: *mut Node,
        field_offset: i32,
        tag: TagRange,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::LoadTrustedPointer(&raw mut (*this).common_, field_offset, tag),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StoreFixedArrayElement(
        this: *mut Self,
        array: *mut Node,
        index: i32,
        value: *mut Node,
        access: ObjectAccess,
    ) -> *mut Node {
        Self::StoreToObject(
            this,
            access,
            array,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(index)
                .wrapping_sub(kHeapObjectTag),
            value,
        )
    }

    // Functions, SharedFunctionInfos, FunctionData.

    // Functions, SharedFunctionInfos, FunctionData.

    pub unsafe fn LoadSharedFunctionInfo(this: *mut Self, js_function: *mut Node) -> *mut Node {
        Self::LoadImmutableFromObject(
            this,
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, shared_function_info_) - kHeapObjectTag as usize) as i32,
        )
    }

    pub unsafe fn LoadContextNoCellFromJSFunction(this: *mut Self, js_function: *mut Node) -> *mut Node {
        Self::LoadFromObject(
            this,
            MachineType::TaggedPointer(),
            js_function,
            (offset_of!(JSFunction, context_) - kHeapObjectTag as usize) as i32,
        )
    }

    pub unsafe fn LoadFunctionDataFromJSFunction(this: *mut Self, js_function: *mut Node) -> *mut Node {
        let shared = Self::LoadSharedFunctionInfo(this, js_function);
        Self::LoadTrustedPointerFromObject(
            this,
            shared,
            (offset_of!(SharedFunctionInfo, trusted_function_data_) - kHeapObjectTag as usize) as i32,
            TagRange::new(kWasmExportedFunctionDataTrustedPointerTag),
        )
    }

    // JavaScript objects.

    // JavaScript objects.

    pub unsafe fn LoadJSArrayElements(this: *mut Self, js_array: *mut Node) -> *mut Node {
        Self::LoadFromObject(
            this,
            MachineType::AnyTagged(),
            js_array,
            (offset_of!(JSObject, elements_) - kHeapObjectTag as usize) as i32,
        )
    }

    // WasmGC objects.

    // WasmGC objects.

    pub unsafe fn FieldOffset(this: *mut Self, type_: *const StructType, field_index: u32) -> *mut Node {
        GraphAssembler::IntPtrConstant(
            this as *mut GraphAssembler,
            WasmStruct::FieldOffset(type_, field_index as i32).wrapping_sub(kHeapObjectTag) as isize,
        )
    }

    pub unsafe fn WasmArrayElementOffset(this: *mut Self, index: *mut Node, type_: *const ArrayType) -> *mut Node {
        let index_intptr: *mut Node = if MachineOperatorBuilder::Is64(MachineGraph::machine(GraphAssembler::mcgraph(
            this as *const GraphAssembler,
        ))) {
            GraphAssembler::ChangeInt32ToInt64(this as *mut GraphAssembler, index)
        } else {
            index
        };
        GraphAssembler::IntAdd(
            this as *mut GraphAssembler,
            GraphAssembler::IntPtrConstant(
                this as *mut GraphAssembler,
                WasmArray::HeaderSize((*type_).base.is_shared()).wrapping_sub(kHeapObjectTag) as isize,
            ),
            GraphAssembler::IntMul(
                this as *mut GraphAssembler,
                index_intptr,
                GraphAssembler::IntPtrConstant(
                    this as *mut GraphAssembler,
                    (*type_).element_type().base.value_kind_size() as isize,
                ),
            ),
        )
    }

    pub unsafe fn IsDataRefMap(this: *mut Self, map: *mut Node) -> *mut Node {
        let instance_type = Self::LoadInstanceType(this, map);
        // We're going to test a range of WasmObject instance types with a single
        // unsigned comparison.
        let comparison_value = GraphAssembler::Int32Sub(
            this as *mut GraphAssembler,
            instance_type,
            GraphAssembler::Int32Constant(this as *mut GraphAssembler, instance_types::FIRST_WASM_OBJECT_TYPE as i32),
        );
        // Computing both conditions and OR-ing them isn't the most efficient
        // approach, but this code is deprecated anyway (only used for Wasm-into-JS
        // inlining currently, slated to be replaced by Turboshaft).
        GraphAssembler::Word32Or(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::Uint32LessThanOrEqual(
                this as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::new(comparison_value),
                SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Constant(
                    this as *mut GraphAssembler,
                    instance_types::LAST_WASM_OBJECT_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
            SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(GraphAssembler::Word32Equal(
                this as *mut GraphAssembler,
                SloppyTNode::<Word32T>::new(comparison_value),
                SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(
                    this as *mut GraphAssembler,
                    instance_types::WASM_CUSTOM_MAP_TYPE as i32 - instance_types::FIRST_WASM_OBJECT_TYPE as i32,
                )),
            )),
        )
        .to_Node_ptr()
    }

    pub unsafe fn WasmTypeCheck(
        this: *mut Self,
        object: *mut Node,
        rtt: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmTypeCheck(&raw mut (*this).simplified_, config),
                object,
                rtt,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn WasmTypeCheckAbstract(this: *mut Self, object: *mut Node, config: WasmTypeCheckConfig) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmTypeCheckAbstract(&raw mut (*this).simplified_, config),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn WasmTypeCast(
        this: *mut Self,
        object: *mut Node,
        rtt: *mut Node,
        config: WasmTypeCheckConfig,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmTypeCast(&raw mut (*this).simplified_, config),
                object,
                rtt,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn WasmTypeCastAbstract(this: *mut Self, object: *mut Node, config: WasmTypeCheckConfig) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmTypeCastAbstract(&raw mut (*this).simplified_, config),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn Null(this: *mut Self, type_: ValueType) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::Null(&raw mut (*this).simplified_, type_),
            ),
        )
    }

    pub unsafe fn IsNull(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::IsNull(&raw mut (*this).simplified_, type_),
                object,
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn IsNotNull(this: *mut Self, object: *mut Node, type_: ValueType) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::IsNotNull(&raw mut (*this).simplified_, type_),
                object,
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn AssertNotNull(this: *mut Self, object: *mut Node, type_: ValueType, trap_id: TrapId) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::AssertNotNull(&raw mut (*this).simplified_, type_, trap_id),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn WasmAnyConvertExtern(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmAnyConvertExtern(&raw mut (*this).simplified_),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn WasmExternConvertAny(this: *mut Self, object: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmExternConvertAny(&raw mut (*this).simplified_),
                object,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StructGet(
        this: *mut Self,
        object: *mut Node,
        type_: *const StructType,
        field_index: i32,
        is_signed: bool,
        null_check: CheckForNull,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmStructGet(
                    &raw mut (*this).simplified_,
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

    pub unsafe fn StructSet(
        this: *mut Self,
        object: *mut Node,
        value: *mut Node,
        type_: *const StructType,
        field_index: i32,
        null_check: CheckForNull,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmStructSet(&raw mut (*this).simplified_, type_, field_index, null_check),
                object,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn ArrayGet(
        this: *mut Self,
        array: *mut Node,
        index: *mut Node,
        type_: *const ArrayType,
        is_signed: bool,
    ) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmArrayGet(&raw mut (*this).simplified_, type_, is_signed),
                array,
                index,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn ArraySet(
        this: *mut Self,
        array: *mut Node,
        index: *mut Node,
        value: *mut Node,
        type_: *const ArrayType,
    ) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_8bc6(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmArraySet(&raw mut (*this).simplified_, type_),
                array,
                index,
                value,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn ArrayLength(this: *mut Self, array: *mut Node, null_check: CheckForNull) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmArrayLength(&raw mut (*this).simplified_, null_check),
                array,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn ArrayInitializeLength(this: *mut Self, array: *mut Node, length: *mut Node) {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::WasmArrayInitializeLength(&raw mut (*this).simplified_),
                array,
                length,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        );
    }

    pub unsafe fn LoadStringLength(this: *mut Self, string: *mut Node) -> *mut Node {
        Self::LoadImmutableFromObject(
            this,
            MachineType::Int32(),
            string,
            AccessBuilder::ForStringLength().offset.wrapping_sub(kHeapObjectTag),
        )
    }

    pub unsafe fn StringAsWtf16(this: *mut Self, string: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringAsWtf16(&raw mut (*this).simplified_),
                string,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn StringPrepareForGetCodeunit(this: *mut Self, string: *mut Node) -> *mut Node {
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                SimplifiedOperatorBuilder::StringPrepareForGetCodeunit(&raw mut (*this).simplified_),
                string,
                GraphAssembler::effect(this as *const GraphAssembler),
                GraphAssembler::control(this as *const GraphAssembler),
            ),
        )
    }

    pub unsafe fn LoadTrustedDataFromInstanceObject(this: *mut Self, instance_object: *mut Node) -> *mut Node {
        Self::LoadTrustedPointerFromObject(
            this,
            instance_object,
            (offset_of!(WasmInstanceObject, trusted_data_) - kHeapObjectTag as usize) as i32,
            TagRange::new(kWasmTrustedInstanceDataTrustedPointerTag),
        )
    }

    // Generic helpers.

    // Generic HeapObject helpers.

    pub unsafe fn HasInstanceType(this: *mut Self, heap_object: *mut Node, type_: InstanceType) -> *mut Node {
        let map = Self::LoadMap(this, heap_object);
        let instance_type = Self::LoadInstanceType(this, map);
        GraphAssembler::Word32Equal(
            this as *mut GraphAssembler,
            SloppyTNode::<Word32T>::new(instance_type),
            SloppyTNode::<Word32T>::new(GraphAssembler::Int32Constant(this as *mut GraphAssembler, type_ as i32)),
        )
        .to_Node_ptr()
    }

    pub unsafe fn HasInstanceTypeInRange(
        this: *mut Self,
        heap_object: *mut Node,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> *mut Node {
        let map = Self::LoadMap(this, heap_object);
        let instance_type = Self::LoadInstanceType(this, map);
        if lower_limit == 0 {
            return GraphAssembler::Uint32LessThanOrEqual(
                this as *mut GraphAssembler,
                SloppyTNode::<Uint32T>::new(instance_type),
                SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Constant(
                    this as *mut GraphAssembler,
                    higher_limit as i32,
                )),
            )
            .to_Node_ptr();
        }
        GraphAssembler::Uint32LessThanOrEqual(
            this as *mut GraphAssembler,
            SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Sub(
                this as *mut GraphAssembler,
                instance_type,
                GraphAssembler::Int32Constant(this as *mut GraphAssembler, lower_limit as i32),
            )),
            SloppyTNode::<Uint32T>::new(GraphAssembler::Int32Constant(
                this as *mut GraphAssembler,
                (higher_limit as i32).wrapping_sub(lower_limit as i32),
            )),
        )
        .to_Node_ptr()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGraphAssembler {
    pub base: GraphAssembler,
    pub simplified_: SimplifiedOperatorBuilder,
    pub common_: CommonOperatorBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGraphAssembler_vtable {
    pub destroy: unsafe fn(*mut WasmGraphAssembler),
    pub delete: unsafe fn(*mut WasmGraphAssembler),
    pub simplified: unsafe fn(*mut WasmGraphAssembler) -> *mut SimplifiedOperatorBuilder,
}

pub static WasmGraphAssembler_VTABLE: rt::Const<(rt::VTable<WasmGraphAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmGraphAssembler_vtable {
            destroy: WasmGraphAssembler::dtor,
            delete: |p0| unsafe {
                WasmGraphAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            simplified: WasmGraphAssembler::simplified,
        },
    },));

impl WasmGraphAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphAssembler::dtor(this as *mut GraphAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mcgraph: *mut MachineGraph, zone: *mut Zone) {
        GraphAssembler::ctor(
            this as *mut GraphAssembler,
            mcgraph,
            zone,
            branch_semantics::kMachine,
            &mut rt::scoped(__Cr_optional_function_fn_e5b47::__Cr_new_nullopt_t_77985(nullopt)).0,
            false,
        );
        (*this).base.vptr = &raw const WasmGraphAssembler_VTABLE.0.0.slots as *const rt::Table;
        SimplifiedOperatorBuilder::ctor(&raw mut (*this).simplified_, zone);
        CommonOperatorBuilder::ctor(&raw mut (*this).common_, zone);
    }

    #[inline]
    pub unsafe fn GetBuiltinPointerTarget(this: *mut Self, builtin: Builtin) -> *mut Node {
        Self::NumberConstant(this, builtin as f64)
    }

    #[inline]
    pub unsafe fn CallBuiltin_Node_ptr(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8>,
        args: *mut Node,
    ) -> *mut Node {
        Self::CallBuiltinImpl_Node_ptr(this, name, false, properties, args)
    }

    #[inline]
    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> *mut Node {
        TFGraph::NewNode(
            GraphAssembler::graph(this as *const GraphAssembler),
            CommonOperatorBuilder::NumberConstant(
                MachineGraph::common(GraphAssembler::mcgraph(this as *const GraphAssembler)),
                value,
            ),
        )
    }

    #[inline]
    pub unsafe fn SmiConstant(this: *mut Self, value: u32) -> *mut Node {
        let tagged_value = Internals::IntegralToSmi_i32(value as i32);
        if kTaggedSize == kInt32Size {
            GraphAssembler::Int32Constant(this as *mut GraphAssembler, tagged_value as i32)
        } else {
            GraphAssembler::Int64Constant(this as *mut GraphAssembler, tagged_value as isize)
        }
    }

    #[inline]
    pub unsafe fn MergeControlToEnd(this: *mut Self, control: *mut Node) {
        NodeProperties::MergeControlToEnd(
            GraphAssembler::graph(this as *const GraphAssembler),
            GraphAssembler::common(this as *const GraphAssembler),
            control,
        );
    }

    #[inline]
    pub unsafe fn LoadFromObject(this: *mut Self, type_: MachineType, base: *mut Node, offset: i32) -> *mut Node {
        Self::LoadFromObject_Node_ptr(
            this,
            type_,
            base,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn LoadProtectedPointerFromObject(this: *mut Self, object: *mut Node, offset: i32) -> *mut Node {
        Self::LoadProtectedPointerFromObject_Node_ptr(
            this,
            object,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn LoadImmutableFromObject(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: i32,
    ) -> *mut Node {
        Self::LoadImmutableFromObject_Node_ptr(
            this,
            type_,
            base,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn LoadImmutable(this: *mut Self, rep: MachineType, base: *mut Node, offset: i32) -> *mut Node {
        Self::LoadImmutable_Node_ptr(
            this,
            rep,
            base,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
        )
    }

    #[inline]
    pub unsafe fn StoreToObject(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::StoreToObject_Node_ptr(
            this,
            access,
            base,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
            value,
        )
    }

    #[inline]
    pub unsafe fn InitializeImmutableInObject(
        this: *mut Self,
        access: ObjectAccess,
        base: *mut Node,
        offset: i32,
        value: *mut Node,
    ) -> *mut Node {
        Self::InitializeImmutableInObject_Node_ptr(
            this,
            access,
            base,
            GraphAssembler::IntPtrConstant(this as *mut GraphAssembler, offset as isize),
            value,
        )
    }

    #[inline]
    pub unsafe fn TrapIf(this: *mut Self, condition: *mut Node, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::TrapIf(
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
    pub unsafe fn TrapUnless(this: *mut Self, condition: *mut Node, reason: TrapId) {
        // Initially wasm traps don't have a FrameState.
        let has_frame_state = false;
        GraphAssembler::AddNode(
            this as *mut GraphAssembler,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::TrapUnless(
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
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified_ }

    #[inline]
    pub unsafe fn CallBuiltinImpl_Node_ptr(
        this: *mut Self,
        name: Builtin,
        needs_frame_state: bool,
        properties: Flags<u8>,
        args: *mut Node,
    ) -> *mut Node {
        let call_descriptor = GetBuiltinCallDescriptor(
            name,
            GraphAssembler::temp_zone(this as *const GraphAssembler),
            stub_call_mode::kCallBuiltinPointer,
            needs_frame_state,
            properties,
        );
        let call_target = Self::GetBuiltinPointerTarget(this, name);
        GraphAssembler::Call_Node_ptr_CallDescriptor_ptr(
            this as *mut GraphAssembler,
            call_descriptor,
            call_target,
            args,
        )
        .to_Node_ptr()
    }
}
