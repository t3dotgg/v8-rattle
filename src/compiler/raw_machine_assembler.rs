// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.cc, src/compiler/raw-machine-assembler.h

use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::algorithm::copy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::next;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_3;
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_eq_3, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{AllocationType, BranchHint, SYSTEM_POINTER_SIZE, SaveFPRegsMode};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, branch_hint_of, if_value_parameters_of, phi_representation_of,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{BaseTaggedness, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::OptionalMapRef;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, MachineOperatorBuilder,
    MachineOperatorBuilderFlag, ShiftKind, StoreRepresentation, TruncateKind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::Int64Matcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockControl, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, FieldAccess, ObjectAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::src::copies::lib::algorithm::transform_node;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::is_any_compressed, src::codegen::machine_type::is_any_tagged};

/// The RawMachineAssembler produces a low-level IR graph. All nodes are wired
/// into a graph and also placed into a schedule immediately, hence subsequent
/// code generation can happen without the need for scheduling.
///
/// In order to create a schedule on-the-fly, the assembler keeps track of basic
/// blocks by having one current basic block being populated and by referencing
/// other basic blocks through the use of labels.
///
/// Also note that the generated graph is only valid together with the generated
/// schedule, using one without the other is invalid as the graph is inherently
/// non-schedulable due to missing control and effect dependencies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineAssembler {
    pub isolate: Ptr<Isolate>,
    pub graph: Ptr<TFGraph>,
    pub schedule: Ptr<Schedule>,
    pub source_positions: Ptr<SourcePositionTable>,
    pub machine: MachineOperatorBuilder,
    pub common: CommonOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub call_descriptor: Ptr<CallDescriptor>,
    /// See the dynamic_js_parameter_count() getter for an explanation of this
    /// field. If we're generating the code for a builtin that needs to obtain the
    /// parameter count at runtime, then this field will contain a node storing
    /// the actual parameter count. Otherwise it will be nullptr.
    pub dynamic_js_parameter_count: Ptr<Node>,
    pub target_parameter: Ptr<Node>,
    pub parameters: NodeVector,
    pub current_block: Ptr<BasicBlock>,
}

impl RawMachineAssembler {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph().zone() }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine.p() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.common.p() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }

    #[inline]
    pub unsafe fn call_descriptor(&self) -> Ptr<CallDescriptor> { self.call_descriptor }

    /// Constants.
    #[inline]
    pub unsafe fn pointer_constant(&self, value: Ptr<rt::c_void>) -> Ptr<Node> {
        self.int_ptr_constant(value.raw() as usize as isize)
    }

    #[inline]
    pub unsafe fn int_ptr_constant(&self, value: isize) -> Ptr<Node> {
        // TODO(dcarney): mark generated code as unserializable if value != 0.
        if SYSTEM_POINTER_SIZE == 8 { self.int64_constant(value) } else { self.int32_constant(value as i32) }
    }

    #[inline]
    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> { self.add_node(self.common().int32_constant(value)) }

    #[inline]
    pub unsafe fn stack_slot(&self, rep: MachineRepresentation, alignment: i32) -> Ptr<Node> {
        self.add_node(self.machine().stack_slot(rep, alignment))
    }

    #[inline]
    pub unsafe fn stack_slot_i32(&self, size: i32, alignment: i32) -> Ptr<Node> {
        self.add_node(self.machine().stack_slot_i32(size, alignment, false))
    }

    #[inline]
    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Node> {
        self.add_node(self.common().int64_constant(value))
    }

    #[inline]
    pub unsafe fn number_constant(&self, value: f64) -> Ptr<Node> {
        self.add_node(self.common().number_constant(value))
    }

    #[inline]
    pub unsafe fn float32_constant(&self, value: f32) -> Ptr<Node> {
        self.add_node(self.common().float32_constant(value))
    }

    #[inline]
    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Node> {
        self.add_node(self.common().float64_constant(value))
    }

    #[inline]
    pub unsafe fn heap_constant(&self, object: Handle_2<HeapObject>) -> Ptr<Node> {
        self.add_node(self.common().heap_constant(object.p()))
    }

    #[inline]
    pub unsafe fn external_constant(&self, address: ExternalReference) -> Ptr<Node> {
        self.add_node(self.common().external_constant(address.p()))
    }

    #[inline]
    pub unsafe fn relocatable_int32_constant(&self, value: i32, rmode: RelocInfoMode) -> Ptr<Node> {
        self.add_node(self.common().relocatable_int32_constant(value, rmode))
    }

    #[inline]
    pub unsafe fn relocatable_int64_constant(&self, value: isize, rmode: RelocInfoMode) -> Ptr<Node> {
        self.add_node(self.common().relocatable_int64_constant(value, rmode))
    }

    #[inline]
    pub unsafe fn projection(&self, index: i32, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.common().projection(index as usize), a)
    }

    /// Memory Operations.
    #[inline]
    pub unsafe fn load(&self, type_: MachineType, base: Ptr<Node>) -> Ptr<Node> {
        self.load_with_index(type_, base, self.int_ptr_constant(0))
    }

    #[inline]
    pub unsafe fn load_with_index(&self, type_: MachineType, base: Ptr<Node>, index: Ptr<Node>) -> Ptr<Node> {
        let op = self.machine().load(type_);
        let load = self.add_node_with_n1_with_arg(op, base, index);
        load
    }

    #[inline]
    pub unsafe fn load_immutable(&self, type_: MachineType, base: Ptr<Node>) -> Ptr<Node> {
        self.load_immutable_with_index(type_, base, self.int_ptr_constant(0))
    }

    #[inline]
    pub unsafe fn load_immutable_with_index(&self, type_: MachineType, base: Ptr<Node>, index: Ptr<Node>) -> Ptr<Node> {
        let op = self.machine().load_immutable(type_);
        self.add_node_with_n1_with_arg(op, base, index)
    }

    #[inline]
    pub unsafe fn is_map_offset_constant(&self, node: Ptr<Node>) -> bool {
        let m = Int64Matcher::new(node);
        if m.is(Ptr::to(&mut (offset_of!(HeapObject, map) as isize))) {
            return true;
        }
        // Test if `node` is a `Phi(int64_constant(0))`
        if matches!(node.opcode(), IrOpcodeValue::Phi) {
            let range = node.inputs();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let input = begin.deref();
                if !Int64Matcher::new(input).is(Ptr::to(&mut (offset_of!(HeapObject, map) as isize))) {
                    return false;
                }
                begin.inc();
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn load_from_object(&self, type_: MachineType, base: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(!false || type_.eq(MachineType::MapInHeader()));
        let access = ObjectAccess::new(type_, WriteBarrierKind::NoWriteBarrier);
        let load = self.add_node_with_n1_with_arg(self.simplified().load_from_object(access.p()), base, offset);
        load
    }

    #[inline]
    pub unsafe fn load_protected_pointer_from_object(&self, base: Ptr<Node>, offset: Ptr<Node>) -> Ptr<Node> {
        let tagged = self.load_from_object(MachineType::Int32(), base, offset);
        let trusted_cage_base = self.load_immutable_with_index(
            MachineType::Pointer(),
            self.load_root_register(),
            self.int_ptr_constant(IsolateData::trusted_cage_base_offset() as isize),
        );
        self.bitcast_word_to_tagged(self.word_or(trusted_cage_base, self.change_uint32_to_uint64(tagged)))
    }

    #[inline]
    pub unsafe fn store(
        &self,
        rep: MachineRepresentation,
        base: Ptr<Node>,
        value: Ptr<Node>,
        write_barrier: WriteBarrierKind,
    ) -> Ptr<Node> {
        self.store_node(rep, base, self.int_ptr_constant(0), value, write_barrier)
    }

    #[inline]
    pub unsafe fn store_node(
        &self,
        rep: MachineRepresentation,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        write_barrier: WriteBarrierKind,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().store(StoreRepresentation::new(rep, write_barrier)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn store_to_object(
        &self,
        rep: MachineRepresentation,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
        write_barrier: WriteBarrierKind,
    ) {
        let access = ObjectAccess::new(MachineType::TypeForRepresentation(rep, true), write_barrier);
        // DCHECK(!IsMapOffsetConstantMinusTag(offset));
        self.add_node_with_n1_with_2_args(self.simplified().store_to_object(access.p()), object, offset, value);
    }

    #[inline]
    pub unsafe fn optimized_store_field(
        &self,
        rep: MachineRepresentation,
        object: Ptr<Node>,
        offset: i32,
        value: Ptr<Node>,
        write_barrier: WriteBarrierKind,
    ) {
        // DCHECK(!IsMapOffsetConstantMinusTag(offset));
        rt::dcheck!(!matches!(rep, MachineRepresentation::TrustedPointer));
        rt::local!(t, FieldAccess);
        self.add_node_with_n1_with_arg(
            self.simplified().store_field(
                {
                    t.construct(
                        BaseTaggedness::TaggedBase,
                        offset,
                        MaybeHandle::new(),
                        OptionalMapRef::new(),
                        Type::any(),
                        MachineType::TypeForRepresentation(rep, true),
                        write_barrier,
                        c"OptimizedStoreField".p(),
                        ConstFieldInfo::none(),
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        SharedFlag::new(false),
                    );
                    t
                },
                true,
            ),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn optimized_store_trusted_pointer_field(
        &self,
        object: Ptr<Node>,
        offset: i32,
        tag: TrustedPointerTag,
        value: Ptr<Node>,
        write_barrier: WriteBarrierKind,
    ) {
        // DCHECK(!IsMapOffsetConstantMinusTag(offset));
        rt::dcheck!(matches!(
            write_barrier,
            WriteBarrierKind::NoWriteBarrier | WriteBarrierKind::TrustedPointerWriteBarrier
        ));
        rt::local!(
            access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                offset,
                MaybeHandle::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::TrustedPointer(),
                write_barrier,
                c"OptimizedStoreTrustedPointerField".p(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                tag,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        self.add_node_with_n1_with_arg(self.simplified().store_field(access, true), object, value);
    }

    #[inline]
    pub unsafe fn optimized_store_map(&self, object: Ptr<Node>, value: Ptr<Node>, write_barrier: WriteBarrierKind) {
        self.add_node_with_n1_with_arg(
            self.simplified()
                .store_field(Ptr::to(&mut AccessBuilder::for_map(write_barrier, SharedFlag::new(false))), true),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn retain(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.common().retain(), value)
    }

    #[inline]
    pub unsafe fn unaligned_load(&self, type_: MachineType, base: Ptr<Node>, index: Ptr<Node>) -> Ptr<Node> {
        let rep = type_.representation();
        // Tagged or compressed should never be unaligned
        rt::dcheck!(!(is_any_tagged(rep) || is_any_compressed(rep)));
        if self.machine().unaligned_load_supported(rep) {
            self.add_node_with_n1_with_arg(self.machine().load(type_), base, index)
        } else {
            self.add_node_with_n1_with_arg(self.machine().unaligned_load(type_), base, index)
        }
    }

    #[inline]
    pub unsafe fn unaligned_store(&self, rep: MachineRepresentation, base: Ptr<Node>, value: Ptr<Node>) -> Ptr<Node> {
        self.unaligned_store_with_value(rep, base, self.int_ptr_constant(0), value)
    }

    #[inline]
    pub unsafe fn unaligned_store_with_value(
        &self,
        rep: MachineRepresentation,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        // Tagged or compressed should never be unaligned
        rt::dcheck!(!(is_any_tagged(rep) || is_any_compressed(rep)));
        if self.machine().unaligned_store_supported(rep) {
            self.add_node_with_n1_with_2_args(
                self.machine().store(StoreRepresentation::new(rep, WriteBarrierKind::NoWriteBarrier)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_2_args(self.machine().unaligned_store(rep), base, index, value)
        }
    }

    /// Atomic memory operations.
    #[inline]
    // DCHECK_NE(rep.representation().representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_load(&self, rep: AtomicLoadParameters, base: Ptr<Node>, index: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_atomic_load(rep), base, index)
    }

    #[inline]
    pub unsafe fn atomic_load64(&self, rep: AtomicLoadParameters, base: Ptr<Node>, index: Ptr<Node>) -> Ptr<Node> {
        if self.machine().is64() {
            // This uses uint64() intentionally: atomic_load is not implemented for
            // int64(), which is fine because the machine instruction only cares
            // about words.
            self.add_node_with_n1_with_arg(self.machine().word64_atomic_load(rep), base, index)
        } else {
            self.add_node_with_n1_with_arg(self.machine().word32_atomic_pair_load(rep.order()), base, index)
        }
    }

    #[inline]
    // DCHECK(!IsMapOffsetConstantMinusTag(index));
    // DCHECK_NE(params.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_store(
        &self,
        params: AtomicStoreParameters,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.machine().word32_atomic_store(params), base, index, value)
    }

    #[inline]
    pub unsafe fn atomic_store64(
        &self,
        params: AtomicStoreParameters,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(self.machine().word64_atomic_store(params), base, index, value)
        } else {
            self.add_node_with_n1_with_3_args(
                self.machine().word32_atomic_pair_store(params.order()),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_exchange(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_exchange(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_exchange64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_exchange(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(
                self.machine().word32_atomic_pair_exchange(),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_add(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_add(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_add64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_add(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(self.machine().word32_atomic_pair_add(), base, index, value, value_high)
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_sub(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_sub(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_sub64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_sub(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(self.machine().word32_atomic_pair_sub(), base, index, value, value_high)
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_and(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_and(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_and64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_and(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(self.machine().word32_atomic_pair_and(), base, index, value, value_high)
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_or(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_or(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_or64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_or(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(self.machine().word32_atomic_pair_or(), base, index, value, value_high)
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_xor(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(
            self.machine().word32_atomic_xor(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_xor64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            self.add_node_with_n1_with_2_args(
                self.machine()
                    .word64_atomic_xor(AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal)),
                base,
                index,
                value,
            )
        } else {
            self.add_node_with_n1_with_3_args(self.machine().word32_atomic_pair_xor(), base, index, value, value_high)
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_compare_exchange(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        index: Ptr<Node>,
        old_value: Ptr<Node>,
        new_value: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_3_args(
            self.machine().word32_atomic_compare_exchange(AtomicOpParameters::new(type_, MemoryAccessKind::Normal)),
            base,
            index,
            old_value,
            new_value,
        )
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange64(
        &self,
        base: Ptr<Node>,
        index: Ptr<Node>,
        old_value: Ptr<Node>,
        old_value_high: Ptr<Node>,
        new_value: Ptr<Node>,
        new_value_high: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.machine().is64() {
            rt::dcheck!(old_value_high.is_null());
            rt::dcheck!(new_value_high.is_null());
            // This uses uint64() intentionally: atomic_compare_exchange is not
            // implemented for int64(), which is fine because the machine instruction
            // only cares about words.
            self.add_node_with_n1_with_3_args(
                self.machine().word64_atomic_compare_exchange(AtomicOpParameters::new(
                    MachineType::Uint64(),
                    MemoryAccessKind::Normal,
                )),
                base,
                index,
                old_value,
                new_value,
            )
        } else {
            self.add_node_with_n1_with_5_args(
                self.machine().word32_atomic_pair_compare_exchange(),
                base,
                index,
                old_value,
                old_value_high,
                new_value,
                new_value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn memory_barrier(&self, order: AtomicMemoryOrder) -> Ptr<Node> {
        self.add_node(self.machine().memory_barrier(order))
    }

    /// Arithmetic Operations.
    #[inline]
    pub unsafe fn word_and(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_and(), a, b)
    }

    #[inline]
    pub unsafe fn word_or(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_or(), a, b)
    }

    #[inline]
    pub unsafe fn word_xor(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_xor(), a, b)
    }

    #[inline]
    pub unsafe fn word_shl(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_shl(), a, b)
    }

    #[inline]
    pub unsafe fn word_shr(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_shr(), a, b)
    }

    #[inline]
    pub unsafe fn word_sar(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_sar(ShiftKind::Normal), a, b)
    }

    #[inline]
    pub unsafe fn word_sar_shift_out_zeros(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_sar_shift_out_zeros(), a, b)
    }

    #[inline]
    pub unsafe fn word_ror(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_ror(), a, b)
    }

    #[inline]
    pub unsafe fn word_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word_equal(), a, b)
    }

    #[inline]
    pub unsafe fn word_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.word32_binary_not(self.word_equal(a, b))
    }

    #[inline]
    pub unsafe fn word_not(&self, a: Ptr<Node>) -> Ptr<Node> {
        if self.machine().is32() { self.word32_bitwise_not(a) } else { self.word64_not(a) }
    }

    #[inline]
    pub unsafe fn word32_and(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_and(), a, b)
    }

    #[inline]
    pub unsafe fn word32_or(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_or(), a, b)
    }

    #[inline]
    pub unsafe fn word32_xor(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_xor(), a, b)
    }

    #[inline]
    pub unsafe fn word32_shl(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_shl(), a, b)
    }

    #[inline]
    pub unsafe fn word32_shr(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_shr(), a, b)
    }

    #[inline]
    pub unsafe fn word32_sar(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_sar(), a, b)
    }

    #[inline]
    pub unsafe fn word32_sar_shift_out_zeros(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_sar_shift_out_zeros(), a, b)
    }

    #[inline]
    pub unsafe fn word32_ror(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_ror(), a, b)
    }

    #[inline]
    pub unsafe fn word32_clz(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word32_clz(), a)
    }

    #[inline]
    pub unsafe fn word32_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word32_equal(), a, b)
    }

    #[inline]
    pub unsafe fn word32_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.word32_binary_not(self.word32_equal(a, b))
    }

    #[inline]
    pub unsafe fn word32_bitwise_not(&self, a: Ptr<Node>) -> Ptr<Node> { self.word32_xor(a, self.int32_constant(-1)) }

    #[inline]
    pub unsafe fn word32_binary_not(&self, a: Ptr<Node>) -> Ptr<Node> { self.word32_equal(a, self.int32_constant(0)) }

    #[inline]
    pub unsafe fn word64_and(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_and(), a, b)
    }

    #[inline]
    pub unsafe fn word64_or(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_or(), a, b)
    }

    #[inline]
    pub unsafe fn word64_xor(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_xor(), a, b)
    }

    #[inline]
    pub unsafe fn word64_shl(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_shl(), a, b)
    }

    #[inline]
    pub unsafe fn word64_shr(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_shr(), a, b)
    }

    #[inline]
    pub unsafe fn word64_sar(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_sar(), a, b)
    }

    #[inline]
    pub unsafe fn word64_clz(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word64_clz(), a)
    }

    #[inline]
    pub unsafe fn word64_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().word64_equal(), a, b)
    }

    #[inline]
    pub unsafe fn word64_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.word32_binary_not(self.word64_equal(a, b))
    }

    #[inline]
    pub unsafe fn word64_not(&self, a: Ptr<Node>) -> Ptr<Node> { self.word64_xor(a, self.int64_constant(-1)) }

    #[inline]
    pub unsafe fn int32_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_add(), a, b)
    }

    #[inline]
    pub unsafe fn int32_add_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_add_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int32_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_sub(), a, b)
    }

    #[inline]
    pub unsafe fn int32_sub_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_sub_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int32_mul(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_mul(), a, b)
    }

    #[inline]
    pub unsafe fn int32_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_mul_high(), a, b)
    }

    #[inline]
    pub unsafe fn int32_mul_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_mul_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int32_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_div(), a, b)
    }

    #[inline]
    pub unsafe fn int32_mod(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_mod(), a, b)
    }

    #[inline]
    pub unsafe fn int32_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn int32_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int32_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn uint32_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint32_div(), a, b)
    }

    #[inline]
    pub unsafe fn uint32_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint32_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn uint32_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint32_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn uint32_mod(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint32_mod(), a, b)
    }

    #[inline]
    pub unsafe fn uint32_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint32_mul_high(), a, b)
    }

    #[inline]
    pub unsafe fn int32_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.int32_less_than(b, a) }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.int32_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn uint32_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.uint32_less_than(b, a) }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.uint32_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn int32_neg(&self, a: Ptr<Node>) -> Ptr<Node> { self.int32_sub(self.int32_constant(0), a) }

    #[inline]
    pub unsafe fn int64_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_add(), a, b)
    }

    #[inline]
    pub unsafe fn int64_add_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_add_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int64_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_sub(), a, b)
    }

    #[inline]
    pub unsafe fn int64_sub_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_sub_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int64_mul(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_mul(), a, b)
    }

    #[inline]
    pub unsafe fn int64_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_mul_high(), a, b)
    }

    #[inline]
    pub unsafe fn uint64_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint64_mul_high(), a, b)
    }

    #[inline]
    pub unsafe fn int64_mul_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_mul_with_overflow(), a, b)
    }

    #[inline]
    pub unsafe fn int64_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_div(), a, b)
    }

    #[inline]
    pub unsafe fn int64_mod(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_mod(), a, b)
    }

    #[inline]
    pub unsafe fn int64_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn int64_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().int64_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn uint64_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint64_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn uint64_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().uint64_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn int64_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.int64_less_than(b, a) }

    #[inline]
    pub unsafe fn int64_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.int64_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn uint64_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.uint64_less_than(b, a) }

    #[inline]
    pub unsafe fn uint64_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.uint64_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn int32_pair_add(
        &self,
        a_low: Ptr<Node>,
        a_high: Ptr<Node>,
        b_low: Ptr<Node>,
        b_high: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_3_args(self.machine().int32_pair_add(), a_low, a_high, b_low, b_high)
    }

    #[inline]
    pub unsafe fn int32_pair_sub(
        &self,
        a_low: Ptr<Node>,
        a_high: Ptr<Node>,
        b_low: Ptr<Node>,
        b_high: Ptr<Node>,
    ) -> Ptr<Node> {
        self.add_node_with_n1_with_3_args(self.machine().int32_pair_sub(), a_low, a_high, b_low, b_high)
    }

    #[inline]
    pub unsafe fn word32_popcnt(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word32_popcnt().op(), a)
    }

    #[inline]
    pub unsafe fn word64_popcnt(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word64_popcnt().op(), a)
    }

    #[inline]
    pub unsafe fn word32_ctz(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word32_ctz().op(), a)
    }

    #[inline]
    pub unsafe fn word64_ctz(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().word64_ctz().op(), a)
    }

    #[inline]
    pub unsafe fn word32_select(&self, condition: Ptr<Node>, b: Ptr<Node>, c: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.machine().word32_select().op(), condition, b, c)
    }

    #[inline]
    pub unsafe fn word64_select(&self, condition: Ptr<Node>, b: Ptr<Node>, c: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.machine().word64_select().op(), condition, b, c)
    }

    #[inline]
    pub unsafe fn stack_pointer_greater_than(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(
            self.machine().stack_pointer_greater_than(StackCheckKind::CodeStubAssembler),
            value,
        )
    }

    #[inline]
    pub unsafe fn int_ptr_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_add(a, b) } else { self.int32_add(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_add_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_add_with_overflow(a, b) } else { self.int32_add_with_overflow(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_sub(a, b) } else { self.int32_sub(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_sub_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_sub_with_overflow(a, b) } else { self.int32_sub_with_overflow(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mul(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_mul(a, b) } else { self.int32_mul(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_mul_high(a, b) } else { self.int32_mul_high(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mul_with_overflow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_mul_with_overflow(a, b) } else { self.int32_mul_with_overflow(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_div(a, b) } else { self.int32_div(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mod(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_mod(a, b) } else { self.int32_mod(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_less_than(a, b) } else { self.int32_less_than(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_less_than_or_equal(a, b) } else { self.int32_less_than_or_equal(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.word64_equal(a, b) } else { self.word32_equal(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.word64_not_equal(a, b) } else { self.word32_not_equal(a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.int64_greater_than_or_equal(a, b)
        } else {
            self.int32_greater_than_or_equal(a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_greater_than(a, b) } else { self.int32_greater_than(a, b) }
    }

    #[inline]
    pub unsafe fn uint_ptr_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.uint64_less_than(a, b) } else { self.uint32_less_than(a, b) }
    }

    #[inline]
    pub unsafe fn uint_ptr_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.uint64_less_than_or_equal(a, b)
        } else {
            self.uint32_less_than_or_equal(a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.uint64_greater_than_or_equal(a, b)
        } else {
            self.uint32_greater_than_or_equal(a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.uint64_greater_than(a, b) } else { self.uint32_greater_than(a, b) }
    }

    #[inline]
    pub unsafe fn uint_ptr_mul_high(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.uint64_mul_high(a, b) } else { self.uint32_mul_high(a, b) }
    }

    #[inline]
    pub unsafe fn int32_abs_with_overflow(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().int32_abs_with_overflow().op(), a)
    }

    #[inline]
    pub unsafe fn int64_abs_with_overflow(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().int64_abs_with_overflow().op(), a)
    }

    #[inline]
    pub unsafe fn int_ptr_abs_with_overflow(&self, a: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.int64_abs_with_overflow(a) } else { self.int32_abs_with_overflow(a) }
    }

    #[inline]
    pub unsafe fn float32_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_add(), a, b)
    }

    #[inline]
    pub unsafe fn float32_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_sub(), a, b)
    }

    #[inline]
    pub unsafe fn float32_mul(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_mul(), a, b)
    }

    #[inline]
    pub unsafe fn float32_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_div(), a, b)
    }

    #[inline]
    pub unsafe fn float32_abs(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_abs(), a)
    }

    #[inline]
    pub unsafe fn float32_neg(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_neg(), a)
    }

    #[inline]
    pub unsafe fn float32_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_equal(), a, b)
    }

    #[inline]
    pub unsafe fn float32_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.word32_binary_not(self.float32_equal(a, b))
    }

    #[inline]
    pub unsafe fn float32_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn float32_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn float32_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.float32_less_than(b, a) }

    #[inline]
    pub unsafe fn float32_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.float32_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn float32_max(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_max(), a, b)
    }

    #[inline]
    pub unsafe fn float32_min(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float32_min(), a, b)
    }

    #[inline]
    pub unsafe fn float64_add(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_add(), a, b)
    }

    #[inline]
    pub unsafe fn float64_sub(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_sub(), a, b)
    }

    #[inline]
    pub unsafe fn float64_mul(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_mul(), a, b)
    }

    #[inline]
    pub unsafe fn float64_div(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_div(), a, b)
    }

    #[inline]
    pub unsafe fn float64_mod(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_mod(), a, b)
    }

    #[inline]
    pub unsafe fn float64_max(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_max(), a, b)
    }

    #[inline]
    pub unsafe fn float64_min(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_min(), a, b)
    }

    #[inline]
    pub unsafe fn float64_abs(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_abs(), a)
    }

    #[inline]
    pub unsafe fn float64_neg(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_neg(), a)
    }

    #[inline]
    pub unsafe fn float64_acos(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_acos(), a)
    }

    #[inline]
    pub unsafe fn float64_acosh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_acosh(), a)
    }

    #[inline]
    pub unsafe fn float64_asin(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_asin(), a)
    }

    #[inline]
    pub unsafe fn float64_asinh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_asinh(), a)
    }

    #[inline]
    pub unsafe fn float64_atan(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_atan(), a)
    }

    #[inline]
    pub unsafe fn float64_atanh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_atanh(), a)
    }

    #[inline]
    pub unsafe fn float64_atan2(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_atan2(), a, b)
    }

    #[inline]
    pub unsafe fn float64_cbrt(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_cbrt(), a)
    }

    #[inline]
    pub unsafe fn float64_cos(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_cos(), a)
    }

    #[inline]
    pub unsafe fn float64_cosh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_cosh(), a)
    }

    #[inline]
    pub unsafe fn float64_exp(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_exp(), a)
    }

    #[inline]
    pub unsafe fn float64_expm1(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_expm1(), a)
    }

    #[inline]
    pub unsafe fn float64_log(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_log(), a)
    }

    #[inline]
    pub unsafe fn float64_log1p(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_log1p(), a)
    }

    #[inline]
    pub unsafe fn float64_log10(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_log10(), a)
    }

    #[inline]
    pub unsafe fn float64_log2(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_log2(), a)
    }

    #[inline]
    pub unsafe fn float64_pow(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_pow(), a, b)
    }

    #[inline]
    pub unsafe fn float64_sin(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_sin(), a)
    }

    #[inline]
    pub unsafe fn float64_sinh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_sinh(), a)
    }

    #[inline]
    pub unsafe fn float64_sqrt(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_sqrt(), a)
    }

    #[inline]
    pub unsafe fn float64_tan(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_tan(), a)
    }

    #[inline]
    pub unsafe fn float64_tanh(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_tanh(), a)
    }

    #[inline]
    pub unsafe fn float64_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_equal(), a, b)
    }

    #[inline]
    pub unsafe fn float64_not_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.word32_binary_not(self.float64_equal(a, b))
    }

    #[inline]
    pub unsafe fn float64_less_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_less_than(), a, b)
    }

    #[inline]
    pub unsafe fn float64_less_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_less_than_or_equal(), a, b)
    }

    #[inline]
    pub unsafe fn float64_greater_than(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> { self.float64_less_than(b, a) }

    #[inline]
    pub unsafe fn float64_greater_than_or_equal(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.float64_less_than_or_equal(b, a)
    }

    #[inline]
    pub unsafe fn float32_select(&self, condition: Ptr<Node>, b: Ptr<Node>, c: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.machine().float32_select().op(), condition, b, c)
    }

    #[inline]
    pub unsafe fn float64_select(&self, condition: Ptr<Node>, b: Ptr<Node>, c: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.machine().float64_select().op(), condition, b, c)
    }

    /// Conversions.
    #[inline]
    pub unsafe fn bitcast_tagged_to_word(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_tagged_to_word(), a)
    }

    #[inline]
    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_tagged_to_word_for_tag_and_smi_bits(), a)
    }

    #[inline]
    pub unsafe fn bitcast_maybe_object_to_word(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_maybe_object_to_word(), a)
    }

    #[inline]
    pub unsafe fn bitcast_word_to_tagged(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_word_to_tagged(), a)
    }

    #[inline]
    pub unsafe fn bitcast_word_to_tagged_signed(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_word_to_tagged_signed(), a)
    }

    #[inline]
    pub unsafe fn truncate_float64_to_word32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float64_to_word32(), a)
    }

    #[inline]
    pub unsafe fn change_float32_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float32_to_float64(), a)
    }

    #[inline]
    pub unsafe fn change_float16_raw_bits_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float16_raw_bits_to_float64().placeholder(), a)
    }

    #[inline]
    pub unsafe fn change_int32_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_int32_to_float64(), a)
    }

    #[inline]
    pub unsafe fn change_int64_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_int64_to_float64(), a)
    }

    #[inline]
    pub unsafe fn change_uint32_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_uint32_to_float64(), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_int32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float64_to_int32(), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_int64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float64_to_int64(), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_uint32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float64_to_uint32(), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_uint64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_float64_to_uint64(), a)
    }

    #[inline]
    pub unsafe fn truncate_float32_to_int32(&self, a: Ptr<Node>, kind: TruncateKind) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float32_to_int32(kind), a)
    }

    #[inline]
    pub unsafe fn truncate_float32_to_uint32(&self, a: Ptr<Node>, kind: TruncateKind) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float32_to_uint32(kind), a)
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int64(&self, a: Ptr<Node>, kind: TruncateKind) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float64_to_int64(kind), a)
    }

    #[inline]
    pub unsafe fn try_truncate_float32_to_int64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().try_truncate_float32_to_int64(), a)
    }

    #[inline]
    pub unsafe fn try_truncate_float64_to_int64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().try_truncate_float64_to_int64(), a)
    }

    #[inline]
    pub unsafe fn try_truncate_float32_to_uint64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().try_truncate_float32_to_uint64(), a)
    }

    #[inline]
    pub unsafe fn try_truncate_float64_to_uint64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().try_truncate_float64_to_uint64(), a)
    }

    #[inline]
    pub unsafe fn change_int32_to_int64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_int32_to_int64(), a)
    }

    #[inline]
    pub unsafe fn change_int32_to_int_ptr(&self, a: Ptr<Node>) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 { self.change_int32_to_int64(a) } else { a }
    }

    #[inline]
    pub unsafe fn change_uint32_to_uint64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().change_uint32_to_uint64(), a)
    }

    #[inline]
    pub unsafe fn truncate_float64_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float64_to_float32(), a)
    }

    #[inline]
    pub unsafe fn truncate_float64_to_float16_raw_bits(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_float64_to_float16_raw_bits().placeholder(), a)
    }

    #[inline]
    pub unsafe fn truncate_int64_to_int32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().truncate_int64_to_int32(), a)
    }

    #[inline]
    pub unsafe fn round_float64_to_int32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_float64_to_int32(), a)
    }

    #[inline]
    pub unsafe fn round_int32_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_int32_to_float32(), a)
    }

    #[inline]
    pub unsafe fn round_int64_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_int64_to_float32(), a)
    }

    #[inline]
    pub unsafe fn round_int64_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_int64_to_float64(), a)
    }

    #[inline]
    pub unsafe fn round_uint32_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_uint32_to_float32(), a)
    }

    #[inline]
    pub unsafe fn round_uint64_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_uint64_to_float32(), a)
    }

    #[inline]
    pub unsafe fn round_uint64_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().round_uint64_to_float64(), a)
    }

    #[inline]
    pub unsafe fn bitcast_float32_to_int32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_float32_to_int32(), a)
    }

    #[inline]
    pub unsafe fn bitcast_float64_to_int64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_float64_to_int64(), a)
    }

    #[inline]
    pub unsafe fn bitcast_int32_to_float32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_int32_to_float32(), a)
    }

    #[inline]
    pub unsafe fn bitcast_int64_to_float64(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().bitcast_int64_to_float64(), a)
    }

    #[inline]
    pub unsafe fn float32_round_down(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_round_down().op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_down(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_round_down().placeholder(), a)
    }

    #[inline]
    pub unsafe fn float32_round_up(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_round_up().op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_up(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_round_up().placeholder(), a)
    }

    #[inline]
    pub unsafe fn float32_round_truncate(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_round_truncate().op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_truncate(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_round_truncate().placeholder(), a)
    }

    #[inline]
    pub unsafe fn float64_round_ties_away(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_round_ties_away().op(), a)
    }

    #[inline]
    pub unsafe fn float32_round_ties_even(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float32_round_ties_even().op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_ties_even(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_round_ties_even().placeholder(), a)
    }

    /// Float64 bit operations.
    #[inline]
    pub unsafe fn float64_extract_low_word32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_extract_low_word32(), a)
    }

    #[inline]
    pub unsafe fn float64_extract_high_word32(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_extract_high_word32(), a)
    }

    #[inline]
    pub unsafe fn float64_insert_low_word32(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_insert_low_word32(), a, b)
    }

    #[inline]
    pub unsafe fn float64_insert_high_word32(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().float64_insert_high_word32(), a, b)
    }

    #[inline]
    pub unsafe fn float64_silence_nan(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().float64_silence_nan(), a)
    }

    /// Stack operations.
    #[inline]
    pub unsafe fn load_frame_pointer(&self) -> Ptr<Node> { self.add_node(self.machine().load_frame_pointer()) }

    #[inline]
    pub unsafe fn load_parent_frame_pointer(&self) -> Ptr<Node> {
        self.add_node(self.machine().load_parent_frame_pointer())
    }

    /// SIMD operations that are needed outside of Wasm (e.g. in swisstable).
    #[inline]
    pub unsafe fn i8x16_splat(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().i8x16_splat(), a)
    }

    #[inline]
    pub unsafe fn i8x16_bit_mask(&self, a: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.machine().i8x16_bit_mask(), a)
    }

    #[inline]
    pub unsafe fn i8x16_eq(&self, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_arg(self.machine().i8x16_eq(), a, b)
    }

    #[inline]
    pub unsafe fn load_stack_pointer(&self) -> Ptr<Node> { self.add_node(self.machine().load_stack_pointer()) }

    #[inline]
    pub unsafe fn set_stack_pointer(&self, ptr: Ptr<Node>) {
        self.add_node_with_n1_operator(self.machine().set_stack_pointer(), ptr);
    }

    #[inline]
    pub unsafe fn load_root_register(&self) -> Ptr<Node> { self.add_node(self.machine().load_root_register()) }

    /// Pointer utilities.
    #[inline]
    pub unsafe fn load_from_pointer(&self, address: Ptr<rt::c_void>, type_: MachineType, offset: i32) -> Ptr<Node> {
        self.load_with_index(type_, self.pointer_constant(address), self.int32_constant(offset))
    }

    #[inline]
    pub unsafe fn store_to_pointer(
        &self,
        address: Ptr<rt::c_void>,
        rep: MachineRepresentation,
        node: Ptr<Node>,
    ) -> Ptr<Node> {
        self.store(rep, self.pointer_constant(address), node, WriteBarrierKind::NoWriteBarrier)
    }

    #[inline]
    pub unsafe fn unaligned_load_from_pointer(
        &self,
        address: Ptr<rt::c_void>,
        type_: MachineType,
        offset: i32,
    ) -> Ptr<Node> {
        self.unaligned_load(type_, self.pointer_constant(address), self.int32_constant(offset))
    }

    #[inline]
    pub unsafe fn unaligned_store_to_pointer(
        &self,
        address: Ptr<rt::c_void>,
        rep: MachineRepresentation,
        node: Ptr<Node>,
    ) -> Ptr<Node> {
        self.unaligned_store(rep, self.pointer_constant(address), node)
    }

    #[inline]
    pub unsafe fn string_constant(&self, string: Ptr<i8>) -> Ptr<Node> {
        self.heap_constant(Handle_2::from_handle(
            self.isolate().factory().internalize_utf8_string(string_view::from_value(string)),
        ))
    }

    /// Variables.
    #[inline]
    pub unsafe fn phi(&self, rep: MachineRepresentation, n1: Ptr<Node>, n2: Ptr<Node>) -> Ptr<Node> {
        self.add_node_with_n1_with_2_args(self.common().phi(rep, 2), n1, n2, self.graph().start())
    }

    #[inline]
    pub unsafe fn add_node(&self, op: Ptr<Operator>) -> Ptr<Node> { self.add_node_with_input_count(op, 0, Ptr::null()) }

    #[inline]
    pub unsafe fn add_node_with_n1_operator(&self, op: Ptr<Operator>, n1: Ptr<Node>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 1] = [n1];
        self.add_node_with_input_count(op, 1, buffer.p().cast())
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_5_args(
        &self,
        op: Ptr<Operator>,
        n1: Ptr<Node>,
        args: Ptr<Node>,
        args_2: Ptr<Node>,
        args_3: Ptr<Node>,
        args_4: Ptr<Node>,
        args_5: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 6] = [n1, args, args_2, args_3, args_4, args_5];
        self.add_node_with_input_count(op, (5usize + 1) as i32, buffer.p().cast())
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_3_args(
        &self,
        op: Ptr<Operator>,
        n1: Ptr<Node>,
        args: Ptr<Node>,
        args_2: Ptr<Node>,
        args_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 4] = [n1, args, args_2, args_3];
        self.add_node_with_input_count(op, (3usize + 1) as i32, buffer.p().cast())
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_2_args(
        &self,
        op: Ptr<Operator>,
        n1: Ptr<Node>,
        args: Ptr<Node>,
        args_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 3] = [n1, args, args_2];
        self.add_node_with_input_count(op, (2usize + 1) as i32, buffer.p().cast())
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_arg(&self, op: Ptr<Operator>, n1: Ptr<Node>, args: Ptr<Node>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 2] = [n1, args];
        self.add_node_with_input_count(op, (1usize + 1) as i32, buffer.p().cast())
    }

    #[inline]
    pub unsafe fn source_positions(&self) -> Ptr<SourcePositionTable> { self.source_positions }

    /// The parameter count of the code, as specified by the call descriptor.
    #[inline]
    pub unsafe fn parameter_count(&self) -> usize { self.call_descriptor.parameter_count() }

    /// Most of the time, the parameter count is static and known at
    /// code-generation time through the call descriptor. However, certain
    /// varargs JS  builtins can be used for different functions with different
    /// JS  parameter counts. In those (rare) cases, we need to obtain the actual
    /// parameter count of the function object through which the code is invoked
    /// to be able to determine the total argument count (including padding
    /// arguments), which is in turn required to pop all arguments from the stack
    /// in the function epilogue.
    ///
    /// If we're generating the code for one of these special builtins, this
    /// function will return a node containing the actual JS parameter count.
    /// Otherwise it will be nullptr.
    #[inline]
    pub unsafe fn dynamic_js_parameter_count(&self) -> Ptr<Node> { self.dynamic_js_parameter_count }

    #[inline]
    pub unsafe fn set_dynamic_js_parameter_count(&self, parameter_count: Ptr<Node>) {
        // Must be set at the start of the builtin before any call/GC can sweep an
        // unrooted dispatch table entry.
        rt::dcheck!(self.is_at_start());
        self.m().dynamic_js_parameter_count = parameter_count;
    }

    #[inline]
    pub unsafe fn schedule(&self) -> Ptr<Schedule> { self.schedule }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineLabel {
    pub block: Ptr<BasicBlock>,
    pub used: bool,
    pub bound: bool,
    pub deferred: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RawMachineLabelType {
    Deferred,
    NonDeferred,
}

impl RawMachineLabel {
    #[inline]
    pub unsafe fn new(type_: RawMachineLabelType) -> Self {
        Self { block: Ptr::null(), used: false, bound: false, deferred: matches!(type_, RawMachineLabelType::Deferred) }
    }
}

impl rt::Destroy for RawMachineLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineLabel) { RawMachineLabel::destroy(&*this) }
}

impl RawMachineAssembler {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        graph: Ptr<TFGraph>,
        call_descriptor: Ptr<CallDescriptor>,
        word: MachineRepresentation,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
        alignment_requirements: AlignmentRequirements,
    ) {
        self.m().isolate = isolate;
        self.m().graph = graph;
        self.m().schedule = self.zone().make_schedule(self.zone(), 0);
        self.m().source_positions = self.zone().make_source_position_table(graph);
        self.machine.construct(self.zone(), word, flags, alignment_requirements);
        self.common.construct(self.zone());
        self.simplified.construct(self.zone());
        self.m().call_descriptor = call_descriptor;
        self.m().dynamic_js_parameter_count = Ptr::null();
        self.m().target_parameter = Ptr::null();
        self.m().parameters = NodeVector::with_size_usize_zone(self.parameter_count(), self.zone());
        self.m().current_block = self.schedule().start();
        let param_count = self.parameter_count() as i32;
        // Add an extra input for the JSFunction parameter to the start node.
        graph.set_start(graph.new_node_2(self.common.start(param_count.wrapping_add(1))));
        if call_descriptor.is_js_function_call() {
            self.m().target_parameter = self.add_node_with_n1_operator(
                self.common().parameter(Linkage::JS_CALL_CLOSURE_PARAM_INDEX, Ptr::null()),
                graph.start(),
            );
        }
        let mut i: usize = 0;
        while i < self.parameter_count() {
            *self.parameters.index_mut(i).m() =
                self.add_node_with_n1_operator(self.common().parameter(i as i32, Ptr::null()), graph.start());
            i += 1;
        }
        graph.set_end(graph.new_node_2(self.common.end(0)));
        self.source_positions.add_decorator();
    }

    pub unsafe fn set_current_external_source_position(&self, file_and_line: pair<Ptr<i8>, i32>) {
        let file_id = self.isolate().lookup_or_add_externally_compiled_filename(file_and_line.first);
        let p = SourcePosition::external(file_and_line.second, file_id);
        rt::dcheck!(p.external_line() == file_and_line.second);
        self.source_positions().set_current_position(p);
    }

    pub unsafe fn get_current_external_source_position(&self) -> pair<Ptr<i8>, i32> {
        let p = self.source_positions.get_current_position();
        if !p.is_known() {
            return pair::<Ptr<i8>, i32>::with_u1_str_ptrrtcvoid(Ptr::to(&mut Ptr::null()), -1);
        }
        let file_id = p.external_file_id();
        let file_name = self.isolate().get_externally_compiled_filename(file_id);
        let line = p.external_line();
        pair::with_u1(file_name, line)
    }

    // ===========================================================================
    // The following utility methods create new nodes with specific operators and
    // place them into the current basic block. They don't perform control flow,
    // hence will not switch the current basic block.

    pub unsafe fn null_constant(&self) -> Ptr<Node> {
        self.heap_constant(Handle_2::from_handle(self.isolate().factory().null_value()))
    }

    pub unsafe fn undefined_constant(&self) -> Ptr<Node> {
        self.heap_constant(Handle_2::from_handle(self.isolate().factory().undefined_value()))
    }

    pub unsafe fn relocatable_int_ptr_constant(&self, value: isize, rmode: RelocInfoMode) -> Ptr<Node> {
        if SYSTEM_POINTER_SIZE == 8 {
            self.relocatable_int64_constant(value, rmode)
        } else {
            self.relocatable_int32_constant(value as i32, rmode)
        }
    }

    pub unsafe fn optimized_allocate(&self, size: Ptr<Node>, allocation: AllocationType) -> Ptr<Node> {
        self.add_node_with_n1_operator(self.simplified().allocate_raw(Type::any(), allocation), size)
    }

    /// Only used for tests: Finalizes the schedule and exports it to be used for
    /// code generation. Note that this RawMachineAssembler becomes invalid after
    /// export.
    pub unsafe fn export_for_test(&self) -> Ptr<Schedule> {
        // Compute the correct codegen order.
        // DCHECK(schedule->rpo_order()->empty());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- RAW SCHEDULE -------------------------------------------\n".p(), rt::va!());
            rt::object!(t = StdoutStream::construct());
            shl_3(t, self.schedule);
        }
        self.schedule.ensure_cfg_well_formedness();
        Scheduler::compute_special_rpo(self.zone(), self.schedule);
        Scheduler::generate_dominator_tree_with_schedule(self.schedule);
        self.schedule.propagate_deferred_mark();
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- EDGE SPLIT AND PROPAGATED DEFERRED SCHEDULE ------------\n".p(), rt::va!());
            rt::object!(t = StdoutStream::construct());
            shl_3(t, self.schedule);
        }
        // Invalidate RawMachineAssembler.
        self.source_positions.remove_decorator();
        let schedule = self.schedule;
        self.m().schedule = Ptr::null();
        schedule
    }

    /// Finalizes the schedule and transforms it into a graph that's suitable for
    /// it to be used for Turbofan optimization and re-scheduling. Note that this
    /// RawMachineAssembler becomes invalid after export.
    pub unsafe fn export_for_optimization(&self) -> Ptr<TFGraph> {
        // Compute the correct codegen order.
        // DCHECK(schedule->rpo_order()->empty());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- RAW SCHEDULE -------------------------------------------\n".p(), rt::va!());
            rt::object!(t = StdoutStream::construct());
            shl_3(t, self.schedule);
        }
        self.schedule.ensure_cfg_well_formedness();
        Self::optimize_control_flow(self.schedule, self.graph(), self.common());
        Scheduler::compute_special_rpo(self.zone(), self.schedule);
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- SCHEDULE BEFORE GRAPH CREATION -------------------------\n".p(), rt::va!());
            rt::object!(t = StdoutStream::construct());
            shl_3(t, self.schedule);
        }
        self.make_reschedulable();
        // Invalidate RawMachineAssembler.
        self.m().schedule = Ptr::null();
        self.graph()
    }

    pub unsafe fn optimize_control_flow(
        schedule: Ptr<Schedule>,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
    ) {
        let mut changed = true;
        while changed {
            changed = false;
            let mut i: usize = 0;
            while i < schedule.all_blocks().size() {
                'next: {
                    let block = *schedule.all_blocks().index(i);
                    if block.is_null() {
                        break 'next;
                    }
                    // Short-circuit a goto if the succeeding block is not a control-flow
                    // merge. This is not really useful on it's own since graph construction
                    // has the same effect, but combining blocks improves the pattern-match on
                    // their structure below.
                    if matches!(block.control(), BasicBlockControl::Goto) {
                        rt::dcheck!(block.successor_count() == 1);
                        let successor = block.successor_at(0);
                        if successor.predecessor_count() == 1 {
                            rt::dcheck!(successor.predecessor_at(0) == block);
                            for node in rt::values(successor.begin_mut(), successor.end_mut()) {
                                schedule.set_block_for_node(Ptr::null(), node);
                                schedule.add_node(block, node);
                            }
                            block.set_control(successor.control());
                            let control_input = successor.control_input();
                            block.set_control_input(control_input);
                            if !control_input.is_null() {
                                schedule.set_block_for_node(block, control_input);
                            }
                            if successor.deferred() {
                                block.set_deferred(true);
                            }
                            block.clear_successors();
                            schedule.move_successors(successor, block);
                            schedule.clear_block_by_id(successor.id());
                            changed = true;
                            i = i.wrapping_sub(1);
                            break 'next;
                        }
                    }
                    // Block-cloning in the simple case where a block consists only of a phi
                    // node and a branch on that phi. This just duplicates the branch block
                    // for each predecessor, replacing the phi node with the corresponding phi
                    // input.
                    if matches!(block.control(), BasicBlockControl::Branch) && block.node_count() == 1 {
                        let phi = block.node_at(0);
                        if !matches!(phi.opcode(), IrOpcodeValue::Phi) {
                            break 'next;
                        }
                        let branch = block.control_input();
                        rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
                        if NodeProperties::get_value_input(branch, 0) != phi {
                            break 'next;
                        }
                        if phi.use_count() != 1 {
                            break 'next;
                        }
                        rt::dcheck!(phi.op().value_input_count() as i128 == block.predecessor_count() as i128);
                        // Turn projection blocks into normal blocks.
                        rt::dcheck!(block.successor_count() == 2);
                        let true_block = block.successor_at(0);
                        let false_block = block.successor_at(1);
                        rt::dcheck!(matches!(true_block.node_at(0).opcode(), IrOpcodeValue::IfTrue));
                        rt::dcheck!(matches!(false_block.node_at(0).opcode(), IrOpcodeValue::IfFalse));
                        (*true_block.begin_mut()).kill();
                        true_block.remove_node(true_block.begin_mut());
                        (*false_block.begin_mut()).kill();
                        false_block.remove_node(false_block.begin_mut());
                        true_block.clear_predecessors();
                        false_block.clear_predecessors();
                        let arity = block.predecessor_count();
                        for j in 0..arity {
                            let predecessor = block.predecessor_at(j);
                            predecessor.clear_successors();
                            if block.deferred() {
                                predecessor.set_deferred(true);
                            }
                            let branch_clone = graph.clone_node(branch);
                            let phi_input = j as i32;
                            NodeProperties::replace_value_input(
                                branch_clone,
                                NodeProperties::get_value_input(phi, phi_input),
                                0,
                            );
                            let new_true_block = schedule.new_basic_block();
                            let new_false_block = schedule.new_basic_block();
                            new_true_block.add_node(graph.new_node_with_node(common.if_true(), branch_clone));
                            new_false_block.add_node(graph.new_node_with_node(common.if_false(), branch_clone));
                            schedule.add_goto(new_true_block, true_block);
                            schedule.add_goto(new_false_block, false_block);
                            rt::dcheck!(matches!(predecessor.control(), BasicBlockControl::Goto));
                            predecessor.set_control(BasicBlockControl::None);
                            schedule.add_branch(predecessor, branch_clone, new_true_block, new_false_block);
                        }
                        branch.kill();
                        schedule.clear_block_by_id(block.id());
                        changed = true;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// A post-processing pass to add effect and control edges so that the graph
    /// can be optimized and re-scheduled.
    /// TODO(turbofan): Move this to a separate class.
    pub unsafe fn make_reschedulable(&self) {
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            block_final_control = vector::<Ptr<Node>, allocator<Ptr<Node>>>::with_n(self.schedule.all_blocks.size())
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            block_final_effect = vector::<Ptr<Node>, allocator<Ptr<Node>>>::with_n(self.schedule.all_blocks.size())
        );
        rt::scoped!(vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>, loop_headers = vector::<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>::new());
        // These are hoisted outside of the loop to avoid re-allocation.
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            merge_inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            effect_phi_inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        let range = self.schedule.rpo_order_mut();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            let mut current_control = Ptr::<Node>::null();
            let mut current_effect = Ptr::<Node>::null();
            if block == self.schedule.start() {
                current_effect = self.graph().start();
                current_control = current_effect;
            } else if block == self.schedule.end() {
                let mut i: usize = 0;
                while i < block.predecessor_count() {
                    NodeProperties::merge_control_to_end(
                        self.graph(),
                        self.common(),
                        block.predecessor_at(i).control_input(),
                    );
                    i += 1;
                }
            } else if block.is_loop_header() {
                // The graph()->start() inputs are just placeholders until we computed the
                // real back-edges and re-structure the control flow so the loop has
                // exactly two predecessors.
                current_control = self.graph().new_node_with_2_nodes(
                    self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
                    self.graph().start(),
                    self.graph().start(),
                );
                current_effect = self.graph().new_node_with_3_nodes(
                    self.common().effect_phi(2),
                    self.graph().start(),
                    self.graph().start(),
                    current_control,
                );
                let terminate =
                    self.graph().new_node_with_2_nodes(self.common().terminate(), current_effect, current_control);
                NodeProperties::merge_control_to_end(self.graph(), self.common(), terminate);
                loop_headers.push_back(Ptr::to(&mut MakeReschedulableLoopHeader {
                    block,
                    loop_node: current_control,
                    effect_phi: current_effect,
                }));
            } else if block.predecessor_count() == 1 {
                let predecessor = block.predecessor_at(0);
                rt::dcheck!(predecessor.rpo_number() < block.rpo_number());
                current_effect = *block_final_effect.index_mut(predecessor.id().to_size());
                current_control = *block_final_control.index_mut(predecessor.id().to_size());
            } else {
                // Create control merge nodes and effect phis for all predecessor blocks.
                merge_inputs.clear();
                effect_phi_inputs.clear();
                let predecessor_count = block.predecessor_count() as i32;
                for i in 0..predecessor_count {
                    let predecessor = block.predecessor_at(i as usize);
                    rt::dcheck!(predecessor.rpo_number() < block.rpo_number());
                    merge_inputs.push_back_copy(*block_final_control.index_mut(predecessor.id().to_size()));
                    effect_phi_inputs.push_back_copy(*block_final_effect.index_mut(predecessor.id().to_size()));
                }
                current_control = self.graph().new_node_with_input_count(
                    self.common().merge(predecessor_count),
                    merge_inputs.size() as i32,
                    merge_inputs.data_mut(),
                    false,
                );
                effect_phi_inputs.push_back_copy(current_control);
                current_effect = self.graph().new_node_with_input_count(
                    self.common().effect_phi(predecessor_count),
                    effect_phi_inputs.size() as i32,
                    effect_phi_inputs.data_mut(),
                    false,
                );
            }
            let update_current_control_and_effect = {
                let current_effect = current_effect.p();
                let current_control = current_control.p();
                move |node: Ptr<Node>| {
                    let existing_effect_and_control =
                        IrOpcode::is_if_projection_opcode(node.opcode()) || IrOpcode::is_phi_opcode(node.opcode());
                    if node.op().effect_input_count() > 0 {
                        rt::dcheck!(1 == node.op().effect_input_count());
                        if existing_effect_and_control {
                            NodeProperties::replace_effect_input(node, *current_effect, 0);
                        } else {
                            node.append_input(self.graph().zone(), *current_effect);
                        }
                    }
                    if node.op().control_input_count() > 0 {
                        rt::dcheck!(1 == node.op().control_input_count());
                        if existing_effect_and_control {
                            NodeProperties::replace_control_input(node, *current_control, 0);
                        } else {
                            node.append_input(self.graph().zone(), *current_control);
                        }
                    }
                    if node.op().effect_output_count() > 0 {
                        rt::dcheck!(1 == node.op().effect_output_count());
                        *current_effect.m() = node;
                    }
                    if node.op().control_output_count() > 0 {
                        *current_control.m() = node;
                    }
                }
            };
            for node in rt::values(block.begin_mut(), block.end_mut()) {
                update_current_control_and_effect(node);
            }
            if block.deferred() {
                self.mark_control_deferred(current_control);
            }
            let block_terminator = block.control_input();
            if !block_terminator.is_null() {
                update_current_control_and_effect(block_terminator);
            }
            *block_final_effect.index_mut(block.id().to_size()).m() = current_effect;
            *block_final_control.index_mut(block.id().to_size()).m() = current_control;
        }
        // Fix-up loop backedges and re-structure control flow so that loop nodes have
        // exactly two control predecessors.
        for loop_header in rt::each(loop_headers.begin_mut().__i, loop_headers.end_mut().__i) {
            let block = loop_header.block;
            rt::scoped!(
                vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>,
                loop_entries = vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::new()
            );
            rt::scoped!(
                vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>,
                loop_backedges = vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::new()
            );
            let mut i: usize = 0;
            while i < block.predecessor_count() {
                let predecessor = block.predecessor_at(i);
                if block.loop_contains(predecessor) {
                    loop_backedges.push_back_copy(predecessor);
                } else {
                    // DCHECK(loop_backedges.empty());
                    loop_entries.push_back_copy(predecessor);
                }
                i += 1;
            }
            // DCHECK(!loop_entries.empty());
            // DCHECK(!loop_backedges.empty());
            let entrance_count = loop_entries.size() as i32;
            let backedge_count = loop_backedges.size() as i32;
            let control_loop_entry = self.create_node_from_predecessors(
                loop_entries.p(),
                block_final_control.p(),
                self.common().merge(entrance_count),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0),
            );
            let control_backedge = self.create_node_from_predecessors(
                loop_backedges.p(),
                block_final_control.p(),
                self.common().merge(backedge_count),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0),
            );
            let effect_loop_entry = self.create_node_from_predecessors(
                loop_entries.p(),
                block_final_effect.p(),
                self.common().effect_phi(entrance_count),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[control_loop_entry]))).0),
            );
            let effect_backedge = self.create_node_from_predecessors(
                loop_backedges.p(),
                block_final_effect.p(),
                self.common().effect_phi(backedge_count),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[control_backedge]))).0),
            );
            loop_header.loop_node.replace_input(0, control_loop_entry);
            loop_header.loop_node.replace_input(1, control_backedge);
            loop_header.effect_phi.replace_input(0, effect_loop_entry);
            loop_header.effect_phi.replace_input(1, effect_backedge);
            for node in rt::values(block.begin_mut(), block.end_mut()) {
                if matches!(node.opcode(), IrOpcodeValue::Phi) {
                    self.make_phi_binary(node, loop_entries.size() as i32, control_loop_entry, control_backedge);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeReschedulableLoopHeader {
    pub block: Ptr<BasicBlock>,
    pub loop_node: Ptr<Node>,
    pub effect_phi: Ptr<Node>,
}

impl RawMachineAssembler {
    pub unsafe fn create_node_from_predecessors(
        &self,
        predecessors: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
        sidetable: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
        op: Ptr<Operator>,
        additional_inputs: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
    ) -> Ptr<Node> {
        if predecessors.size() == 1 {
            return *sidetable.index((*predecessors.front()).id().to_size());
        }
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        inputs.reserve(predecessors.size());
        for predecessor in rt::values(predecessors.begin().__i, predecessors.end().__i) {
            inputs.push_back_copy(*sidetable.index(predecessor.id().to_size()));
        }
        for additional_input in rt::values(additional_inputs.begin().__i, additional_inputs.end().__i) {
            inputs.push_back_copy(additional_input);
        }
        self.graph().new_node_with_input_count(op, inputs.size() as i32, inputs.data_mut(), false)
    }

    pub unsafe fn make_phi_binary(
        &self,
        phi: Ptr<Node>,
        split_point: i32,
        left_control: Ptr<Node>,
        right_control: Ptr<Node>,
    ) {
        let value_count = phi.op().value_input_count();
        if value_count == 2 {
            return;
        }
        rt::dcheck!(split_point < value_count);
        rt::dcheck!(split_point > 0);
        let rep = phi_representation_of(phi.op());
        let left_input_count = split_point;
        let right_input_count = value_count.wrapping_sub(split_point);
        let left_input: Ptr<Node> = if left_input_count == 1 {
            NodeProperties::get_value_input(phi, 0)
        } else {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            inputs.reserve(left_input_count as usize);
            for i in 0..left_input_count {
                inputs.push_back_move(NodeProperties::get_value_input(phi, i));
            }
            inputs.push_back_copy(left_control);
            self.graph().new_node_with_input_count(
                self.common().phi(rep, left_input_count),
                inputs.size() as i32,
                inputs.data_mut(),
                false,
            )
        };
        let right_input: Ptr<Node> = if right_input_count == 1 {
            NodeProperties::get_value_input(phi, split_point)
        } else {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            for i in split_point..value_count {
                inputs.push_back_move(NodeProperties::get_value_input(phi, i));
            }
            inputs.push_back_copy(right_control);
            self.graph().new_node_with_input_count(
                self.common().phi(rep, right_input_count),
                inputs.size() as i32,
                inputs.data_mut(),
                false,
            )
        };
        let control = NodeProperties::get_control_input(phi, 0);
        phi.trim_input_count(3);
        phi.replace_input(0, left_input);
        phi.replace_input(1, right_input);
        phi.replace_input(2, control);
        NodeProperties::change_op(phi, self.common().phi(rep, 2));
    }

    pub unsafe fn mark_control_deferred(&self, mut control_node: Ptr<Node>) {
        let mut new_branch_hint = BranchHint::None;
        let mut responsible_branch: Ptr<Node> = Ptr::null();
        while responsible_branch.is_null() {
            match control_node.opcode() {
                IrOpcodeValue::IfException => {
                    // if_exception projections are deferred by default.
                    return;
                }
                IrOpcodeValue::IfSuccess => {
                    control_node = NodeProperties::get_control_input(control_node, 0);
                }
                IrOpcodeValue::IfValue => {
                    let parameters = *if_value_parameters_of(control_node.op());
                    if !matches!(parameters.hint(), BranchHint::False) {
                        NodeProperties::change_op(
                            control_node,
                            self.common().if_value(
                                parameters.value(),
                                parameters.comparison_order(),
                                BranchHint::False,
                            ),
                        );
                    }
                    return;
                }
                IrOpcodeValue::IfDefault => {
                    if !matches!(branch_hint_of(control_node.op()), BranchHint::False) {
                        NodeProperties::change_op(control_node, self.common().if_default(BranchHint::False));
                    }
                    return;
                }
                IrOpcodeValue::IfTrue => {
                    let branch = NodeProperties::get_control_input(control_node, 0);
                    let hint = branch_hint_of(branch.op());
                    if matches!(hint, BranchHint::True) {
                        // The other possibility is also deferred, so the responsible branch
                        // has to be before.
                        control_node = NodeProperties::get_control_input(branch, 0);
                        continue;
                    }
                    new_branch_hint = BranchHint::False;
                    responsible_branch = branch;
                }
                IrOpcodeValue::IfFalse => {
                    let branch = NodeProperties::get_control_input(control_node, 0);
                    let hint = branch_hint_of(branch.op());
                    if matches!(hint, BranchHint::False) {
                        // The other possibility is also deferred, so the responsible branch
                        // has to be before.
                        control_node = NodeProperties::get_control_input(branch, 0);
                        continue;
                    }
                    new_branch_hint = BranchHint::True;
                    responsible_branch = branch;
                }
                IrOpcodeValue::Merge => {
                    let mut i: i32 = 0;
                    while i < control_node.op().control_input_count() {
                        self.mark_control_deferred(NodeProperties::get_control_input(control_node, i));
                        i += 1;
                    }
                    return;
                }
                IrOpcodeValue::Loop => {
                    control_node = NodeProperties::get_control_input(control_node, 0);
                }
                IrOpcodeValue::Branch | IrOpcodeValue::Switch => {
                    unreachable!();
                }
                IrOpcodeValue::Start => return,
                _ => {
                    rt::dcheck!(1 == control_node.op().control_input_count());
                    control_node = NodeProperties::get_control_input(control_node, 0);
                }
            }
        }
        let hint = branch_hint_of(responsible_branch.op());
        if hint == new_branch_hint {
            return;
        }
        NodeProperties::change_op(
            responsible_branch,
            self.common().branch(new_branch_hint, BranchSemantics::Unspecified),
        );
    }

    /// Parameters.
    // DCHECK_NOT_NULL(target_parameter);
    pub unsafe fn target_parameter(&self) -> Ptr<Node> { self.target_parameter }

    // DCHECK_LT(index, parameter_count());
    pub unsafe fn parameter(&self, index: usize) -> Ptr<Node> { *self.parameters.index_mut(index) }

    // ===========================================================================
    // The following utility methods deal with control flow, hence might switch
    // the current basic block or create new basic blocks for labels.

    /// Control flow.
    pub unsafe fn goto(&self, label: Ptr<RawMachineLabel>) {
        rt::dcheck!(self.current_block != self.schedule().end());
        self.schedule().add_goto(self.current_block(), self.use_(label));
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn branch(
        &self,
        mut condition: Ptr<Node>,
        true_val: Ptr<RawMachineLabel>,
        false_val: Ptr<RawMachineLabel>,
        branch_hint: BranchHint,
    ) {
        rt::dcheck!(self.current_block != self.schedule().end());
        let mut branch =
            self.make_node(self.common().branch(branch_hint, BranchSemantics::Unspecified), 1, condition.p());
        let true_block = self.schedule().new_basic_block();
        let false_block = self.schedule().new_basic_block();
        self.schedule().add_branch(self.current_block(), branch, true_block, false_block);
        true_block.add_node(self.make_node(self.common().if_true(), 1, branch.p()));
        self.schedule().add_goto(true_block, self.use_(true_val));
        false_block.add_node(self.make_node(self.common().if_false(), 1, branch.p()));
        self.schedule().add_goto(false_block, self.use_(false_val));
        self.m().current_block = Ptr::null();
    }

    /// Add success / exception successor blocks and ends the current block ending
    /// in a potentially throwing call node.
    pub unsafe fn continuations(
        &self,
        call: Ptr<Node>,
        if_success: Ptr<RawMachineLabel>,
        if_exception: Ptr<RawMachineLabel>,
    ) {
        rt::dcheck!(!self.schedule.is_null());
        rt::dcheck!(!self.current_block.is_null());
        self.schedule().add_call(self.current_block(), call, self.use_(if_success), self.use_(if_exception));
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn switch(
        &self,
        mut index: Ptr<Node>,
        default_label: Ptr<RawMachineLabel>,
        case_values: Ptr<i32>,
        case_labels: Ptr<Ptr<RawMachineLabel>>,
        case_count: usize,
    ) {
        rt::dcheck!(self.schedule().end() != self.current_block);
        let succ_count = case_count.wrapping_add(1);
        let switch_node = self.make_node(self.common().switch(succ_count), 1, index.p());
        let succ_blocks = self.zone().allocate_array::<Ptr<BasicBlock>>(succ_count);
        for i in 0..case_count {
            let case_value = *case_values.add(i);
            let case_block = self.schedule().new_basic_block();
            let case_node =
                self.graph().new_node_with_node(self.common().if_value(case_value, 0, BranchHint::None), switch_node);
            self.schedule().add_node(case_block, case_node);
            self.schedule().add_goto(case_block, self.use_(*case_labels.add(i)));
            *succ_blocks.add(i).m() = case_block;
        }
        let default_block = self.schedule().new_basic_block();
        let default_node = self.graph().new_node_with_node(self.common().if_default(BranchHint::None), switch_node);
        self.schedule().add_node(default_block, default_node);
        self.schedule().add_goto(default_block, self.use_(default_label));
        *succ_blocks.add(case_count).m() = default_block;
        self.schedule().add_switch(self.current_block(), switch_node, succ_blocks, succ_count);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn return_(&self, value: Ptr<Node>) {
        let mut values: [Ptr<Node>; 2] = [self.int32_constant(0), value];
        let ret_ = self.make_node(self.common().return_(1), 2, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn return_with_v2(&self, v1: Ptr<Node>, v2: Ptr<Node>) {
        let mut values: [Ptr<Node>; 3] = [self.int32_constant(0), v1, v2];
        let ret_ = self.make_node(self.common().return_(2), 3, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn return_with_v2_and_v3(&self, v1: Ptr<Node>, v2: Ptr<Node>, v3: Ptr<Node>) {
        let mut values: [Ptr<Node>; 4] = [self.int32_constant(0), v1, v2, v3];
        let ret_ = self.make_node(self.common().return_(3), 4, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn return_with_v2_and_v3_and_v4(&self, v1: Ptr<Node>, v2: Ptr<Node>, v3: Ptr<Node>, v4: Ptr<Node>) {
        let mut values: [Ptr<Node>; 5] = [self.int32_constant(0), v1, v2, v3, v4];
        let ret_ = self.make_node(self.common().return_(4), 5, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn return_i32(&self, count: i32, vs: Ptr<Ptr<Node>>) {
        let values =
            rt::operator_new_array(rt::array_size::<Ptr<Node>>(count.wrapping_add(1) as usize, 0)).cast::<Ptr<Node>>();
        *values.add(0).m() = self.int32_constant(0);
        for i in 0..count {
            *values.offset((i + 1) as isize).m() = *vs.offset(i as isize);
        }
        let ret_ = self.make_node(self.common().return_(count), count.wrapping_add(1), values);
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
        if !values.is_null() {
            rt::operator_delete_array(values.cast::<rt::c_void>());
        }
    }

    pub unsafe fn pop_and_return(&self, pop: Ptr<Node>, value: Ptr<Node>) {
        // pop_and_return is supposed to be used ONLY in CSA/Torque builtins for
        // dropping ALL JS arguments that are currently located on the stack.
        // The check below ensures that there are no directly accessible stack
        // parameters from current builtin, which implies that the builtin with
        // JS calling convention (TFJ) was created with kDontAdaptArgumentsSentinel.
        // This simplifies semantics of this instruction because in case of presence
        // of directly accessible stack parameters it's impossible to distinguish
        // the following cases:
        // 1) stack parameter is included in JS arguments (and therefore it will be
        //    dropped as a part of 'pop' number of arguments),
        // 2) stack parameter is NOT included in JS arguments (and therefore it should
        //    be dropped in ADDITION to the 'pop' number of arguments).
        // Additionally, in order to simplify assembly code, pop_and_return is also
        // not allowed in builtins with stub linkage and parameters on stack.
        check_eq_3!(self.call_descriptor().parameter_slot_count(), 0, c"call_descriptor()->ParameterSlotCount() == 0");
        let mut values: [Ptr<Node>; 2] = [pop, value];
        let ret_ = self.make_node(self.common().return_(1), 2, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn pop_and_return_with_v2(&self, pop: Ptr<Node>, v1: Ptr<Node>, v2: Ptr<Node>) {
        let mut values: [Ptr<Node>; 3] = [pop, v1, v2];
        let ret_ = self.make_node(self.common().return_(2), 3, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn pop_and_return_with_v2_and_v3(&self, pop: Ptr<Node>, v1: Ptr<Node>, v2: Ptr<Node>, v3: Ptr<Node>) {
        let mut values: [Ptr<Node>; 4] = [pop, v1, v2, v3];
        let ret_ = self.make_node(self.common().return_(3), 4, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn pop_and_return_with_v2_and_v3_and_v4(
        &self,
        pop: Ptr<Node>,
        v1: Ptr<Node>,
        v2: Ptr<Node>,
        v3: Ptr<Node>,
        v4: Ptr<Node>,
    ) {
        let mut values: [Ptr<Node>; 5] = [pop, v1, v2, v3, v4];
        let ret_ = self.make_node(self.common().return_(4), 5, values.p().cast());
        self.schedule().add_return(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn abort_csa_dcheck(&self, message: Ptr<Node>) {
        self.add_node_with_n1_operator(self.machine().abort_csa_dcheck(), message);
    }

    pub unsafe fn debug_break(&self) { self.add_node(self.machine().debug_break()); }

    pub unsafe fn unreachable(&self) {
        let ret_ = self.make_node(self.common().throw(), 0, Ptr::null());
        self.schedule().add_throw(self.current_block(), ret_);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn comment(&self, msg: Ptr<string>) {
        let length = msg.length().wrapping_add(1);
        let zone_buffer = self.zone().allocate_array::<i8>(length);
        mem_copy(zone_buffer.cast(), msg.c_str().cast(), length);
        self.add_node(self.machine().comment(zone_buffer));
    }

    pub unsafe fn static_assert(&self, value: Ptr<Node>, source: Ptr<i8>) {
        self.add_node_with_n1_operator(self.common().static_assert(source), value);
    }

    /// Call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn call_n(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        rt::dcheck!(!call_descriptor.needs_frame_state());
        // +1 is for target.
        rt::dcheck!(input_count as i128 == call_descriptor.parameter_count().wrapping_add(1) as i128);
        self.add_node_with_input_count(self.common().call(call_descriptor), input_count, inputs)
    }

    /// Call a given call descriptor and the given arguments and frame-state.
    /// The call target and frame state are passed as part of the {inputs} array.
    pub unsafe fn call_n_with_frame_state(
        &self,
        call_descriptor: Ptr<CallDescriptor>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        rt::dcheck!(call_descriptor.needs_frame_state());
        // +2 is for target and frame state.
        rt::dcheck!(input_count as i128 == call_descriptor.parameter_count().wrapping_add(2) as i128);
        self.add_node_with_input_count(self.common().call(call_descriptor), input_count, inputs)
    }

    /// Tail call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn tail_call_n(&self, call_descriptor: Ptr<CallDescriptor>, input_count: i32, inputs: Ptr<Ptr<Node>>) {
        // +1 is for target.
        rt::dcheck!(input_count as i128 == call_descriptor.parameter_count().wrapping_add(1) as i128);
        let tail_call = self.make_node(self.common().tail_call(call_descriptor), input_count, inputs);
        self.schedule().add_tail_call(self.current_block(), tail_call);
        self.m().current_block = Ptr::null();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionDescriptorMode {
    HasFunctionDescriptor,
    NoFunctionDescriptor,
}

pub unsafe fn call_c_function_impl(
    rasm: Ptr<RawMachineAssembler>,
    function: Ptr<Node>,
    return_type: optional_3<MachineType>,
    args: initializer_list<pair<MachineType, Ptr<Node>>>,
    caller_saved_regs: bool,
    mode: SaveFPRegsMode,
    no_function_descriptor: FunctionDescriptorMode,
) -> Ptr<Node> {
    let builder = SignatureBuilder::<MachineSignature, MachineType>::new(
        rasm.zone(),
        if return_type.to_bool() { 1i32 } else { 0i32 } as usize,
        args.size(),
    );
    if return_type.to_bool() {
        builder.add_return(*return_type.deref_mut_2());
    }
    for arg in rt::each(args.begin(), args.end()) {
        builder.add_param(arg.first);
    }
    let caller_saved_fp_regs = caller_saved_regs && matches!(mode, SaveFPRegsMode::Save);
    let flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags);
    if caller_saved_regs {
        flags.bitor_assign(CallDescriptorFlag::CallerSavedRegisters);
    }
    if caller_saved_fp_regs {
        flags.bitor_assign(CallDescriptorFlag::CallerSavedFPRegisters);
    }
    if !matches!(no_function_descriptor, FunctionDescriptorMode::HasFunctionDescriptor) {
        flags.bitor_assign(CallDescriptorFlag::NoFunctionDescriptor);
    }
    let call_descriptor = Linkage::get_simplified_c_descriptor(
        rasm.zone(),
        builder.get(),
        flags,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    rt::object!(
        SmallVector<Ptr<Node>, 10>,
        nodes = <SmallVector<Ptr<Node>, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(
            args.size().wrapping_add(1),
            rt::zeroed!(allocator<Ptr<Node>>)
        )
    );
    *nodes.index_mut(0).m() = function;
    transform_node(args.begin(), args.end(), next(nodes.begin_mut(), 1), |arg: pair<MachineType, Ptr<Node>>| {
        arg.second
    });
    let common = rasm.common();
    rasm.add_node_with_input_count(common.call(call_descriptor), nodes.size() as i32, nodes.begin_mut())
}

impl RawMachineAssembler {
    pub unsafe fn call_c_function_with_args(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        call_c_function_impl(
            self.p(),
            function,
            return_type,
            args,
            false,
            SaveFPRegsMode::Ignore,
            FunctionDescriptorMode::HasFunctionDescriptor,
        )
    }

    pub unsafe fn call_c_function_without_function_descriptor(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        call_c_function_impl(
            self.p(),
            function,
            optional_3::from_value_2(return_type),
            args,
            false,
            SaveFPRegsMode::Ignore,
            FunctionDescriptorMode::NoFunctionDescriptor,
        )
    }

    pub unsafe fn call_c_function_with_caller_saved_registers(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        call_c_function_impl(
            self.p(),
            function,
            optional_3::from_value_2(return_type),
            args,
            true,
            mode,
            FunctionDescriptorMode::HasFunctionDescriptor,
        )
    }

    pub unsafe fn use_(&self, label: Ptr<RawMachineLabel>) -> Ptr<BasicBlock> {
        label.m().used = true;
        self.ensure_block(label)
    }

    pub unsafe fn ensure_block(&self, label: Ptr<RawMachineLabel>) -> Ptr<BasicBlock> {
        if label.block.is_null() {
            label.m().block = self.schedule().new_basic_block();
        }
        label.block
    }

    pub unsafe fn bind(&self, label: Ptr<RawMachineLabel>) {
        rt::dcheck!(self.current_block.is_null());
        rt::dcheck!(!label.bound);
        label.m().bound = true;
        self.m().current_block = self.ensure_block(label);
        self.current_block.set_deferred(label.deferred);
    }

    pub unsafe fn inside_block(&self) -> bool { !self.current_block.is_null() }

    pub unsafe fn is_at_start(&self) -> bool {
        if self.current_block != self.schedule.start() {
            return false;
        }
        for node in rt::values(self.current_block.begin_mut(), self.current_block.end_mut()) {
            if matches!(node.opcode(), IrOpcodeValue::Call)
                || matches!(node.opcode(), IrOpcodeValue::Allocate)
                || matches!(node.opcode(), IrOpcodeValue::AllocateRaw)
            {
                return false;
            }
        }
        true
    }

    // DCHECK(current_block);
    pub unsafe fn current_block(&self) -> Ptr<BasicBlock> { self.current_block }

    pub unsafe fn phi_i32(&self, rep: MachineRepresentation, input_count: i32, inputs: Ptr<Ptr<Node>>) -> Ptr<Node> {
        let buffer = self.zone().allocate_array::<Ptr<Node>>(input_count.wrapping_add(1) as usize);
        copy::<_, _, Ptr<Node>>(inputs, inputs.offset(input_count as isize), buffer);
        *buffer.offset(input_count as isize).m() = self.graph().start();
        self.add_node_with_input_count(self.common().phi(rep, input_count), input_count.wrapping_add(1), buffer)
    }

    pub unsafe fn append_phi_input(&self, phi: Ptr<Node>, new_input: Ptr<Node>) {
        let op = phi.op();
        let new_op = self.common().resize_merge_or_phi(op, phi.input_count());
        phi.insert_input(self.zone(), phi.input_count().wrapping_sub(1), new_input);
        NodeProperties::change_op(phi, new_op);
    }

    // ===========================================================================
    // The following generic node creation methods can be used for operators that
    // are not covered by the above utility methods. There should rarely be a need
    // to do that outside of testing though.

    pub unsafe fn add_node_with_input_count(
        &self,
        op: Ptr<Operator>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        rt::dcheck!(!self.schedule.is_null());
        rt::dcheck!(!self.current_block.is_null());
        let node = self.make_node(op, input_count, inputs);
        self.schedule().add_node(self.current_block(), node);
        node
    }

    pub unsafe fn make_node(&self, op: Ptr<Operator>, input_count: i32, inputs: Ptr<Ptr<Node>>) -> Ptr<Node> {
        // The raw machine assembler nodes do not have effect and control inputs,
        // so we disable checking input counts here.
        self.graph().new_node_unchecked(op, input_count, inputs, false)
    }
}

impl RawMachineLabel {
    pub unsafe fn destroy(&self) {}
}
