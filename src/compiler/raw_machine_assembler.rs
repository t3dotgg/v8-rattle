// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.cc, src/compiler/raw-machine-assembler.h

use std::ptr;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::algorithm::copy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::next;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{cmp_eq_impl_i32_lhs, unreachable, v8_fatal};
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
use crate::src::compiler::node::{InputsConstIterator, Node};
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
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::sandbox::trusted_pointer_tag::{TRUSTED_POINTER_NULL_TAG, TrustedPointerTag};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use rt::offset_of;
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
    pub isolate: *mut Isolate,
    pub graph: *mut TFGraph,
    pub schedule: *mut Schedule,
    pub source_positions: *mut SourcePositionTable,
    pub machine: MachineOperatorBuilder,
    pub common: CommonOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub call_descriptor: *mut CallDescriptor,
    /// See the dynamic_js_parameter_count() getter for an explanation of this
    /// field. If we're generating the code for a builtin that needs to obtain the
    /// parameter count at runtime, then this field will contain a node storing
    /// the actual parameter count. Otherwise it will be nullptr.
    pub dynamic_js_parameter_count: *mut Node,
    pub target_parameter: *mut Node,
    pub parameters: NodeVector,
    pub current_block: *mut BasicBlock,
}

impl RawMachineAssembler {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { &raw mut (*this).common }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder { &raw mut (*this).simplified }

    #[inline]
    pub unsafe fn call_descriptor(this: *const Self) -> *mut CallDescriptor { (*this).call_descriptor }

    /// Constants.
    #[inline]
    pub unsafe fn pointer_constant(this: *mut Self, value: *mut rt::c_void) -> *mut Node {
        Self::int_ptr_constant(this, value as usize as isize)
    }

    #[inline]
    pub unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> *mut Node {
        // TODO(dcarney): mark generated code as unserializable if value != 0.
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_constant(this, value)
        } else {
            Self::int32_constant(this, value as i32)
        }
    }

    #[inline]
    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::int32_constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn stack_slot(this: *mut Self, rep: MachineRepresentation, alignment: i32) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::stack_slot(Self::machine(this), rep, alignment))
    }

    #[inline]
    pub unsafe fn stack_slot_i32(this: *mut Self, size: i32, alignment: i32) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::stack_slot_i32(Self::machine(this), size, alignment, false))
    }

    #[inline]
    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::int64_constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn number_constant(this: *mut Self, value: f64) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::number_constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn float32_constant(this: *mut Self, value: f32) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::float32_constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::float64_constant(Self::common(this), value))
    }

    #[inline]
    pub unsafe fn heap_constant(this: *mut Self, object: Handle<HeapObject>) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::heap_constant(Self::common(this), &raw const object))
    }

    #[inline]
    pub unsafe fn external_constant(this: *mut Self, address: ExternalReference) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::external_constant(Self::common(this), &raw const address))
    }

    #[inline]
    pub unsafe fn relocatable_int32_constant(this: *mut Self, value: i32, rmode: RelocInfoMode) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::relocatable_int32_constant(Self::common(this), value, rmode))
    }

    #[inline]
    pub unsafe fn relocatable_int64_constant(this: *mut Self, value: isize, rmode: RelocInfoMode) -> *mut Node {
        Self::add_node(this, CommonOperatorBuilder::relocatable_int64_constant(Self::common(this), value, rmode))
    }

    #[inline]
    pub unsafe fn projection(this: *mut Self, index: i32, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, CommonOperatorBuilder::projection(Self::common(this), index as usize), a)
    }

    /// Memory Operations.
    #[inline]
    pub unsafe fn load(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        Self::load_with_index(this, type_, base, Self::int_ptr_constant(this, 0))
    }

    #[inline]
    pub unsafe fn load_with_index(this: *mut Self, type_: MachineType, base: *mut Node, index: *mut Node) -> *mut Node {
        let op = MachineOperatorBuilder::load(Self::machine(this), type_);
        let load = Self::add_node_with_n1_with_arg(this, op, base, index);
        load
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, type_: MachineType, base: *mut Node) -> *mut Node {
        Self::load_immutable_with_index(this, type_, base, Self::int_ptr_constant(this, 0))
    }

    #[inline]
    pub unsafe fn load_immutable_with_index(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        let op = MachineOperatorBuilder::load_immutable(Self::machine(this), type_);
        Self::add_node_with_n1_with_arg(this, op, base, index)
    }

    #[inline]
    pub unsafe fn is_map_offset_constant(this: *mut Self, node: *mut Node) -> bool {
        let m = Int64Matcher::new(node);
        if Int64Matcher::is(&raw const m, &(offset_of!(HeapObject, map) as isize)) {
            return true;
        }
        // Test if `node` is a `Phi(int64_constant(0))`
        if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
            let range = Node::inputs(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let input = begin.deref();
                if !Int64Matcher::is(&Int64Matcher::new(input), &(offset_of!(HeapObject, map) as isize)) {
                    return false;
                }
                InputsConstIterator::inc(&raw mut begin);
            }
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn load_from_object(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        offset: *mut Node,
    ) -> *mut Node {
        rt::dcheck!(!false || type_.eq(MachineType::MapInHeader()));
        let access = ObjectAccess::new(type_, WriteBarrierKind::NoWriteBarrier);
        let load = Self::add_node_with_n1_with_arg(
            this,
            SimplifiedOperatorBuilder::load_from_object(Self::simplified(this), &raw const access),
            base,
            offset,
        );
        load
    }

    #[inline]
    pub unsafe fn load_protected_pointer_from_object(this: *mut Self, base: *mut Node, offset: *mut Node) -> *mut Node {
        let tagged = Self::load_from_object(this, MachineType::Int32(), base, offset);
        let trusted_cage_base = Self::load_immutable_with_index(
            this,
            MachineType::Pointer(),
            Self::load_root_register(this),
            Self::int_ptr_constant(this, IsolateData::trusted_cage_base_offset() as isize),
        );
        Self::bitcast_word_to_tagged(
            this,
            Self::word_or(this, trusted_cage_base, Self::change_uint32_to_uint64(this, tagged)),
        )
    }

    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) -> *mut Node {
        Self::store_node(this, rep, base, Self::int_ptr_constant(this, 0), value, write_barrier)
    }

    #[inline]
    pub unsafe fn store_node(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::store(Self::machine(this), StoreRepresentation::new(rep, write_barrier)),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn store_to_object(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        let access = ObjectAccess::new(MachineType::TypeForRepresentation(rep, true), write_barrier);
        // DCHECK(!IsMapOffsetConstantMinusTag(offset));
        Self::add_node_with_n1_with_2_args(
            this,
            SimplifiedOperatorBuilder::store_to_object(Self::simplified(this), &raw const access),
            object,
            offset,
            value,
        );
    }

    #[inline]
    pub unsafe fn optimized_store_field(
        this: *mut Self,
        rep: MachineRepresentation,
        object: *mut Node,
        offset: i32,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        // DCHECK(!IsMapOffsetConstantMinusTag(offset));
        rt::dcheck!(!matches!(rep, MachineRepresentation::TrustedPointer));
        {
            rt::local!(t, FieldAccess);
            Self::add_node_with_n1_with_arg(
                this,
                SimplifiedOperatorBuilder::store_field(
                    Self::simplified(this),
                    {
                        FieldAccess::construct(
                            t,
                            BaseTaggedness::TaggedBase,
                            offset,
                            MaybeHandle::new(),
                            OptionalMapRef::new(),
                            Type::any(),
                            MachineType::TypeForRepresentation(rep, true),
                            write_barrier,
                            c"OptimizedStoreField".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn optimized_store_trusted_pointer_field(
        this: *mut Self,
        object: *mut Node,
        offset: i32,
        tag: TrustedPointerTag,
        value: *mut Node,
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
                MaybeHandle::<Name>::new(),
                OptionalMapRef::new(),
                Type::any(),
                MachineType::TrustedPointer(),
                write_barrier,
                c"OptimizedStoreTrustedPointerField".as_ptr(),
                ConstFieldInfo::none(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                tag,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        Self::add_node_with_n1_with_arg(
            this,
            SimplifiedOperatorBuilder::store_field(Self::simplified(this), access, true),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn optimized_store_map(
        this: *mut Self,
        object: *mut Node,
        value: *mut Node,
        write_barrier: WriteBarrierKind,
    ) {
        Self::add_node_with_n1_with_arg(
            this,
            SimplifiedOperatorBuilder::store_field(
                Self::simplified(this),
                &AccessBuilder::for_map(write_barrier, SharedFlag::new(false)),
                true,
            ),
            object,
            value,
        );
    }

    #[inline]
    pub unsafe fn retain(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, CommonOperatorBuilder::retain(Self::common(this)), value)
    }

    #[inline]
    pub unsafe fn unaligned_load(this: *mut Self, type_: MachineType, base: *mut Node, index: *mut Node) -> *mut Node {
        let rep = type_.representation();
        // Tagged or compressed should never be unaligned
        rt::dcheck!(!(is_any_tagged(rep) || is_any_compressed(rep)));
        if MachineOperatorBuilder::unaligned_load_supported(Self::machine(this), rep) {
            Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::load(Self::machine(this), type_), base, index)
        } else {
            Self::add_node_with_n1_with_arg(
                this,
                MachineOperatorBuilder::unaligned_load(Self::machine(this), type_),
                base,
                index,
            )
        }
    }

    #[inline]
    pub unsafe fn unaligned_store(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::unaligned_store_with_value(this, rep, base, Self::int_ptr_constant(this, 0), value)
    }

    #[inline]
    pub unsafe fn unaligned_store_with_value(
        this: *mut Self,
        rep: MachineRepresentation,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        // Tagged or compressed should never be unaligned
        rt::dcheck!(!(is_any_tagged(rep) || is_any_compressed(rep)));
        if MachineOperatorBuilder::unaligned_store_supported(Self::machine(this), rep) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::store(
                    Self::machine(this),
                    StoreRepresentation::new(rep, WriteBarrierKind::NoWriteBarrier),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::unaligned_store(Self::machine(this), rep),
                base,
                index,
                value,
            )
        }
    }

    /// Atomic memory operations.
    #[inline]
    // DCHECK_NE(rep.representation().representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_load(
        this: *mut Self,
        rep: AtomicLoadParameters,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::word32_atomic_load(Self::machine(this), rep),
            base,
            index,
        )
    }

    #[inline]
    pub unsafe fn atomic_load64(
        this: *mut Self,
        rep: AtomicLoadParameters,
        base: *mut Node,
        index: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            // This uses uint64() intentionally: atomic_load is not implemented for
            // int64(), which is fine because the machine instruction only cares
            // about words.
            Self::add_node_with_n1_with_arg(
                this,
                MachineOperatorBuilder::word64_atomic_load(Self::machine(this), rep),
                base,
                index,
            )
        } else {
            Self::add_node_with_n1_with_arg(
                this,
                MachineOperatorBuilder::word32_atomic_pair_load(Self::machine(this), rep.order()),
                base,
                index,
            )
        }
    }

    #[inline]
    // DCHECK(!IsMapOffsetConstantMinusTag(index));
    // DCHECK_NE(params.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_store(
        this: *mut Self,
        params: AtomicStoreParameters,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_store(Self::machine(this), params),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_store64(
        this: *mut Self,
        params: AtomicStoreParameters,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_store(Self::machine(this), params),
                base,
                index,
                value,
            )
        } else {
            rt::dcheck!(
                !matches!(params.representation(), MachineRepresentation::TaggedPointer)
                    && !matches!(params.representation(), MachineRepresentation::TaggedSigned)
                    && !matches!(params.representation(), MachineRepresentation::Tagged)
            );
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_store(Self::machine(this), params.order()),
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
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_exchange(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_exchange64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_exchange(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_exchange(Self::machine(this)),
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
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_add(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_add64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_add(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_add(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_sub(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_sub(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_sub64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_sub(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_sub(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_and(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_and(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_and64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_and(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_and(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_or(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_or(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_or64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_or(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_or(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    // DCHECK_NE(type.representation(), MachineRepresentation::Word64);
    pub unsafe fn atomic_xor(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_atomic_xor(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            value,
        )
    }

    #[inline]
    pub unsafe fn atomic_xor64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        value: *mut Node,
        value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            Self::add_node_with_n1_with_2_args(
                this,
                MachineOperatorBuilder::word64_atomic_xor(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                value,
            )
        } else {
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_xor(Self::machine(this)),
                base,
                index,
                value,
                value_high,
            )
        }
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange(
        this: *mut Self,
        type_: MachineType,
        base: *mut Node,
        index: *mut Node,
        old_value: *mut Node,
        new_value: *mut Node,
    ) -> *mut Node {
        rt::dcheck!(!matches!(type_.representation(), MachineRepresentation::Word64));
        Self::add_node_with_n1_with_3_args(
            this,
            MachineOperatorBuilder::word32_atomic_compare_exchange(
                Self::machine(this),
                AtomicOpParameters::new(type_, MemoryAccessKind::Normal),
            ),
            base,
            index,
            old_value,
            new_value,
        )
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange64(
        this: *mut Self,
        base: *mut Node,
        index: *mut Node,
        old_value: *mut Node,
        old_value_high: *mut Node,
        new_value: *mut Node,
        new_value_high: *mut Node,
    ) -> *mut Node {
        if MachineOperatorBuilder::is64(Self::machine(this)) {
            rt::dcheck!(old_value_high.is_null());
            rt::dcheck!(new_value_high.is_null());
            // This uses uint64() intentionally: atomic_compare_exchange is not
            // implemented for int64(), which is fine because the machine instruction
            // only cares about words.
            Self::add_node_with_n1_with_3_args(
                this,
                MachineOperatorBuilder::word64_atomic_compare_exchange(
                    Self::machine(this),
                    AtomicOpParameters::new(MachineType::Uint64(), MemoryAccessKind::Normal),
                ),
                base,
                index,
                old_value,
                new_value,
            )
        } else {
            Self::add_node_with_n1_with_5_args(
                this,
                MachineOperatorBuilder::word32_atomic_pair_compare_exchange(Self::machine(this)),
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
    pub unsafe fn memory_barrier(this: *mut Self, order: AtomicMemoryOrder) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::memory_barrier(Self::machine(this), order))
    }

    /// Arithmetic Operations.
    #[inline]
    pub unsafe fn word_and(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_and(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_or(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_or(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_xor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_xor(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_shl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_shl(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_shr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_shr(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_sar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::word_sar(Self::machine(this), ShiftKind::Normal),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn word_sar_shift_out_zeros(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::word_sar_shift_out_zeros(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn word_ror(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_ror(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word_equal(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::word32_binary_not(this, Self::word_equal(this, a, b))
    }

    #[inline]
    pub unsafe fn word_not(this: *mut Self, a: *mut Node) -> *mut Node {
        if MachineOperatorBuilder::is32(Self::machine(this)) {
            Self::word32_bitwise_not(this, a)
        } else {
            Self::word64_not(this, a)
        }
    }

    #[inline]
    pub unsafe fn word32_and(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_and(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_or(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_or(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_xor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_xor(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_shl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_shl(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_shr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_shr(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_sar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_sar(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_sar_shift_out_zeros(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn word32_ror(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_ror(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_clz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word32_clz(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn word32_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word32_equal(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word32_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::word32_binary_not(this, Self::word32_equal(this, a, b))
    }

    #[inline]
    pub unsafe fn word32_bitwise_not(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::word32_xor(this, a, Self::int32_constant(this, -1))
    }

    #[inline]
    pub unsafe fn word32_binary_not(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::word32_equal(this, a, Self::int32_constant(this, 0))
    }

    #[inline]
    pub unsafe fn word64_and(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_and(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_or(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_or(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_xor(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_xor(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_shl(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_shl(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_shr(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_shr(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_sar(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_sar(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_clz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word64_clz(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn word64_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::word64_equal(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn word64_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::word32_binary_not(this, Self::word64_equal(this, a, b))
    }

    #[inline]
    pub unsafe fn word64_not(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::word64_xor(this, a, Self::int64_constant(this, -1))
    }

    #[inline]
    pub unsafe fn int32_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_add(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_add_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int32_add_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int32_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_sub(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_sub_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int32_sub_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int32_mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_mul(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_mul_high(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_mul_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int32_mul_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int32_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_div(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_mod(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int32_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn uint32_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint32_div(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn uint32_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint32_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn uint32_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn uint32_mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint32_mod(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn uint32_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint32_mul_high(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int32_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::int32_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn int32_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::int32_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn uint32_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::uint32_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn uint32_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::uint32_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn int32_neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::int32_sub(this, Self::int32_constant(this, 0), a)
    }

    #[inline]
    pub unsafe fn int64_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_add(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_add_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int64_add_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int64_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_sub(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_sub_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int64_sub_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int64_mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_mul(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_mul_high(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn uint64_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint64_mul_high(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_mul_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int64_mul_with_overflow(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int64_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_div(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_mod(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::int64_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn int64_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::int64_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn uint64_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::uint64_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn uint64_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::uint64_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn int64_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::int64_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn int64_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::int64_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn uint64_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::uint64_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn uint64_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::uint64_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn int32_pair_add(
        this: *mut Self,
        a_low: *mut Node,
        a_high: *mut Node,
        b_low: *mut Node,
        b_high: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_3_args(
            this,
            MachineOperatorBuilder::int32_pair_add(Self::machine(this)),
            a_low,
            a_high,
            b_low,
            b_high,
        )
    }

    #[inline]
    pub unsafe fn int32_pair_sub(
        this: *mut Self,
        a_low: *mut Node,
        a_high: *mut Node,
        b_low: *mut Node,
        b_high: *mut Node,
    ) -> *mut Node {
        Self::add_node_with_n1_with_3_args(
            this,
            MachineOperatorBuilder::int32_pair_sub(Self::machine(this)),
            a_low,
            a_high,
            b_low,
            b_high,
        )
    }

    #[inline]
    pub unsafe fn word32_popcnt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word32_popcnt(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn word64_popcnt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word64_popcnt(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn word32_ctz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word32_ctz(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn word64_ctz(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::word64_ctz(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn word32_select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word32_select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn word64_select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::word64_select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn stack_pointer_greater_than(this: *mut Self, value: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::stack_pointer_greater_than(Self::machine(this), StackCheckKind::CodeStubAssembler),
            value,
        )
    }

    #[inline]
    pub unsafe fn int_ptr_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_add(this, a, b) } else { Self::int32_add(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_add_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_add_with_overflow(this, a, b)
        } else {
            Self::int32_add_with_overflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_sub(this, a, b) } else { Self::int32_sub(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_sub_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_sub_with_overflow(this, a, b)
        } else {
            Self::int32_sub_with_overflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_mul(this, a, b) } else { Self::int32_mul(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_mul_high(this, a, b) } else { Self::int32_mul_high(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mul_with_overflow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_mul_with_overflow(this, a, b)
        } else {
            Self::int32_mul_with_overflow(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_div(this, a, b) } else { Self::int32_div(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_mod(this, a, b) } else { Self::int32_mod(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::int64_less_than(this, a, b) } else { Self::int32_less_than(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_less_than_or_equal(this, a, b)
        } else {
            Self::int32_less_than_or_equal(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::word64_equal(this, a, b) } else { Self::word32_equal(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::word64_not_equal(this, a, b) } else { Self::word32_not_equal(this, a, b) }
    }

    #[inline]
    pub unsafe fn int_ptr_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_greater_than_or_equal(this, a, b)
        } else {
            Self::int32_greater_than_or_equal(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn int_ptr_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_greater_than(this, a, b)
        } else {
            Self::int32_greater_than(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::uint64_less_than(this, a, b) } else { Self::uint32_less_than(this, a, b) }
    }

    #[inline]
    pub unsafe fn uint_ptr_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::uint64_less_than_or_equal(this, a, b)
        } else {
            Self::uint32_less_than_or_equal(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::uint64_greater_than_or_equal(this, a, b)
        } else {
            Self::uint32_greater_than_or_equal(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::uint64_greater_than(this, a, b)
        } else {
            Self::uint32_greater_than(this, a, b)
        }
    }

    #[inline]
    pub unsafe fn uint_ptr_mul_high(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::uint64_mul_high(this, a, b) } else { Self::uint32_mul_high(this, a, b) }
    }

    #[inline]
    pub unsafe fn int32_abs_with_overflow(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::int32_abs_with_overflow(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn int64_abs_with_overflow(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::int64_abs_with_overflow(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn int_ptr_abs_with_overflow(this: *mut Self, a: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::int64_abs_with_overflow(this, a)
        } else {
            Self::int32_abs_with_overflow(this, a)
        }
    }

    #[inline]
    pub unsafe fn float32_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_add(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_sub(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_mul(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_div(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_abs(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float32_abs(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float32_neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float32_neg(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float32_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_equal(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::word32_binary_not(this, Self::float32_equal(this, a, b))
    }

    #[inline]
    pub unsafe fn float32_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::float32_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn float32_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::float32_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn float32_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::float32_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn float32_max(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_max(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float32_min(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float32_min(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_add(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_add(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_sub(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_sub(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_mul(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_mul(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_div(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_div(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_mod(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_mod(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_max(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_max(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_min(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_min(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_abs(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_abs(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_neg(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_neg(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_acos(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_acos(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_acosh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_acosh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_asin(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_asin(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_asinh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_asinh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_atan(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_atan(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_atanh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_atanh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_atan2(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_atan2(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_cbrt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_cbrt(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_cos(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_cos(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_cosh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_cosh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_exp(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_exp(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_expm1(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_expm1(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_log(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_log(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_log1p(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_log1p(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_log10(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_log10(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_log2(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_log2(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_pow(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_pow(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_sin(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_sin(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_sinh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_sinh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_sqrt(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_sqrt(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_tan(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_tan(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_tanh(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_tanh(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float64_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_equal(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_not_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::word32_binary_not(this, Self::float64_equal(this, a, b))
    }

    #[inline]
    pub unsafe fn float64_less_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::float64_less_than(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn float64_less_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::float64_less_than_or_equal(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn float64_greater_than(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::float64_less_than(this, b, a)
    }

    #[inline]
    pub unsafe fn float64_greater_than_or_equal(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::float64_less_than_or_equal(this, b, a)
    }

    #[inline]
    pub unsafe fn float32_select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::float32_select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    #[inline]
    pub unsafe fn float64_select(this: *mut Self, condition: *mut Node, b: *mut Node, c: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            MachineOperatorBuilder::float64_select(Self::machine(this)).op(),
            condition,
            b,
            c,
        )
    }

    /// Conversions.
    #[inline]
    pub unsafe fn bitcast_tagged_to_word(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_tagged_to_word(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::bitcast_tagged_to_word_for_tag_and_smi_bits(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn bitcast_maybe_object_to_word(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::bitcast_maybe_object_to_word(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn bitcast_word_to_tagged(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_word_to_tagged(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_word_to_tagged_signed(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::bitcast_word_to_tagged_signed(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn truncate_float64_to_word32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn change_float32_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_float32_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_float16_raw_bits_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::change_float16_raw_bits_to_float64(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn change_int32_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_int64_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_int64_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_uint32_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_int32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_float64_to_int32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_int64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_float64_to_int64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_uint32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_float64_to_uint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_float64_to_uint64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn truncate_float32_to_int32(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float32_to_int32(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn truncate_float32_to_uint32(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float32_to_uint32(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn truncate_float64_to_int64(this: *mut Self, a: *mut Node, kind: TruncateKind) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float64_to_int64(Self::machine(this), kind),
            a,
        )
    }

    #[inline]
    pub unsafe fn try_truncate_float32_to_int64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::try_truncate_float32_to_int64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn try_truncate_float64_to_int64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::try_truncate_float64_to_int64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn try_truncate_float32_to_uint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::try_truncate_float32_to_uint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn try_truncate_float64_to_uint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::try_truncate_float64_to_uint64(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn change_int32_to_int64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_int32_to_int64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn change_int32_to_int_ptr(this: *mut Self, a: *mut Node) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 { Self::change_int32_to_int64(this, a) } else { a }
    }

    #[inline]
    pub unsafe fn change_uint32_to_uint64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::change_uint32_to_uint64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn truncate_float64_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float64_to_float32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn truncate_float64_to_float16_raw_bits(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::truncate_float64_to_float16_raw_bits(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn truncate_int64_to_int32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_float64_to_int32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_float64_to_int32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_int32_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_int32_to_float32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_int64_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_int64_to_float32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_int64_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_int64_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_uint32_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_uint32_to_float32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_uint64_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_uint64_to_float32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn round_uint64_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::round_uint64_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_float32_to_int32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_float32_to_int32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_float64_to_int64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_float64_to_int64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_int32_to_float32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_int32_to_float32(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn bitcast_int64_to_float64(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::bitcast_int64_to_float64(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn float32_round_down(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float32_round_down(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_down(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_round_down(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float32_round_up(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float32_round_up(Self::machine(this)).op(), a)
    }

    #[inline]
    pub unsafe fn float64_round_up(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_round_up(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float32_round_truncate(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float32_round_truncate(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float64_round_truncate(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_round_truncate(Self::machine(this)).placeholder(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float64_round_ties_away(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_round_ties_away(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float32_round_ties_even(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float32_round_ties_even(Self::machine(this)).op(),
            a,
        )
    }

    #[inline]
    pub unsafe fn float64_round_ties_even(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_round_ties_even(Self::machine(this)).placeholder(),
            a,
        )
    }

    /// Float64 bit operations.
    #[inline]
    pub unsafe fn float64_extract_low_word32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_extract_low_word32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn float64_extract_high_word32(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            MachineOperatorBuilder::float64_extract_high_word32(Self::machine(this)),
            a,
        )
    }

    #[inline]
    pub unsafe fn float64_insert_low_word32(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::float64_insert_low_word32(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn float64_insert_high_word32(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(
            this,
            MachineOperatorBuilder::float64_insert_high_word32(Self::machine(this)),
            a,
            b,
        )
    }

    #[inline]
    pub unsafe fn float64_silence_nan(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::float64_silence_nan(Self::machine(this)), a)
    }

    /// Stack operations.
    #[inline]
    pub unsafe fn load_frame_pointer(this: *mut Self) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::load_frame_pointer(Self::machine(this)))
    }

    #[inline]
    pub unsafe fn load_parent_frame_pointer(this: *mut Self) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::load_parent_frame_pointer(Self::machine(this)))
    }

    /// SIMD operations that are needed outside of Wasm (e.g. in swisstable).
    #[inline]
    pub unsafe fn i8x16_splat(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::i8x16_splat(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn i8x16_bit_mask(this: *mut Self, a: *mut Node) -> *mut Node {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::i8x16_bit_mask(Self::machine(this)), a)
    }

    #[inline]
    pub unsafe fn i8x16_eq(this: *mut Self, a: *mut Node, b: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_arg(this, MachineOperatorBuilder::i8x16_eq(Self::machine(this)), a, b)
    }

    #[inline]
    pub unsafe fn load_stack_pointer(this: *mut Self) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::load_stack_pointer(Self::machine(this)))
    }

    #[inline]
    pub unsafe fn set_stack_pointer(this: *mut Self, ptr: *mut Node) {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::set_stack_pointer(Self::machine(this)), ptr);
    }

    #[inline]
    pub unsafe fn load_root_register(this: *mut Self) -> *mut Node {
        Self::add_node(this, MachineOperatorBuilder::load_root_register(Self::machine(this)))
    }

    /// Pointer utilities.
    #[inline]
    pub unsafe fn load_from_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> *mut Node {
        Self::load_with_index(this, type_, Self::pointer_constant(this, address), Self::int32_constant(this, offset))
    }

    #[inline]
    pub unsafe fn store_to_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        node: *mut Node,
    ) -> *mut Node {
        Self::store(this, rep, Self::pointer_constant(this, address), node, WriteBarrierKind::NoWriteBarrier)
    }

    #[inline]
    pub unsafe fn unaligned_load_from_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        type_: MachineType,
        offset: i32,
    ) -> *mut Node {
        Self::unaligned_load(this, type_, Self::pointer_constant(this, address), Self::int32_constant(this, offset))
    }

    #[inline]
    pub unsafe fn unaligned_store_to_pointer(
        this: *mut Self,
        address: *mut rt::c_void,
        rep: MachineRepresentation,
        node: *mut Node,
    ) -> *mut Node {
        Self::unaligned_store(this, rep, Self::pointer_constant(this, address), node)
    }

    #[inline]
    pub unsafe fn string_constant(this: *mut Self, string: *const i8) -> *mut Node {
        Self::heap_constant(
            this,
            Handle::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(Self::isolate(this)),
                string_view::from_value(string),
            )),
        )
    }

    /// Variables.
    #[inline]
    pub unsafe fn phi(this: *mut Self, rep: MachineRepresentation, n1: *mut Node, n2: *mut Node) -> *mut Node {
        Self::add_node_with_n1_with_2_args(
            this,
            CommonOperatorBuilder::phi(Self::common(this), rep, 2),
            n1,
            n2,
            TFGraph::start(Self::graph(this)),
        )
    }

    #[inline]
    pub unsafe fn add_node(this: *mut Self, op: *const Operator) -> *mut Node {
        Self::add_node_with_input_count(this, op, 0, ptr::null())
    }

    #[inline]
    pub unsafe fn add_node_with_n1_operator(this: *mut Self, op: *const Operator, n1: *mut Node) -> *mut Node {
        let mut buffer: [*mut Node; 1] = [n1];
        Self::add_node_with_input_count(this, op, 1, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_5_args(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_2: *mut Node,
        args_3: *mut Node,
        args_4: *mut Node,
        args_5: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 6] = [n1, args, args_2, args_3, args_4, args_5];
        Self::add_node_with_input_count(this, op, (5usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_3_args(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_2: *mut Node,
        args_3: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 4] = [n1, args, args_2, args_3];
        Self::add_node_with_input_count(this, op, (3usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_2_args(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
        args_2: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n1, args, args_2];
        Self::add_node_with_input_count(this, op, (2usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn add_node_with_n1_with_arg(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n1, args];
        Self::add_node_with_input_count(this, op, (1usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut SourcePositionTable { (*this).source_positions }

    /// The parameter count of the code, as specified by the call descriptor.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> usize {
        CallDescriptor::parameter_count((*this).call_descriptor)
    }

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
    pub unsafe fn dynamic_js_parameter_count(this: *mut Self) -> *mut Node { (*this).dynamic_js_parameter_count }

    #[inline]
    pub unsafe fn set_dynamic_js_parameter_count(this: *mut Self, parameter_count: *mut Node) {
        // Must be set at the start of the builtin before any call/GC can sweep an
        // unrooted dispatch table entry.
        rt::dcheck!(Self::is_at_start(this));
        (*this).dynamic_js_parameter_count = parameter_count;
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut Schedule { (*this).schedule }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMachineLabel {
    pub block: *mut BasicBlock,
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
        Self {
            block: ptr::null_mut(),
            used: false,
            bound: false,
            deferred: matches!(type_, RawMachineLabelType::Deferred),
        }
    }
}

impl rt::Destroy for RawMachineLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut RawMachineLabel) { RawMachineLabel::destroy(this) }
}

impl RawMachineAssembler {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        call_descriptor: *mut CallDescriptor,
        word: MachineRepresentation,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
        alignment_requirements: AlignmentRequirements,
    ) {
        (*this).isolate = isolate;
        (*this).graph = graph;
        (*this).schedule = Zone::make_schedule(Self::zone(this), Self::zone(this), 0);
        (*this).source_positions = Zone::make_tf_graph::<SourcePositionTable>(Self::zone(this), graph);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            Self::zone(this),
            word,
            flags,
            alignment_requirements,
        );
        CommonOperatorBuilder::construct(&raw mut (*this).common, Self::zone(this));
        SimplifiedOperatorBuilder::construct(&raw mut (*this).simplified, Self::zone(this));
        (*this).call_descriptor = call_descriptor;
        (*this).dynamic_js_parameter_count = ptr::null_mut();
        (*this).target_parameter = ptr::null_mut();
        (*this).parameters = NodeVector::with_size_usize_zone(Self::parameter_count(this), Self::zone(this));
        (*this).current_block = Schedule::start(Self::schedule(this));
        let param_count = Self::parameter_count(this) as i32;
        // Add an extra input for the JSFunction parameter to the start node.
        TFGraph::set_start(
            graph,
            TFGraph::new_node_2(
                graph,
                CommonOperatorBuilder::start(&raw mut (*this).common, param_count.wrapping_add(1)),
            ),
        );
        if CallDescriptor::is_js_function_call(call_descriptor) {
            (*this).target_parameter = Self::add_node_with_n1_operator(
                this,
                CommonOperatorBuilder::parameter(Self::common(this), Linkage::JS_CALL_CLOSURE_PARAM_INDEX, ptr::null()),
                TFGraph::start(graph),
            );
        }
        let mut i: usize = 0;
        while i < Self::parameter_count(this) {
            *NodeVector::index_mut(&raw mut (*this).parameters, i) = Self::add_node_with_n1_operator(
                this,
                CommonOperatorBuilder::parameter(Self::common(this), i as i32, ptr::null()),
                TFGraph::start(graph),
            );
            i += 1;
        }
        TFGraph::set_end(graph, TFGraph::new_node_2(graph, CommonOperatorBuilder::end(&raw mut (*this).common, 0)));
        SourcePositionTable::add_decorator((*this).source_positions);
    }

    pub unsafe fn set_current_external_source_position(this: *mut Self, file_and_line: pair<*const i8, i32>) {
        let file_id = Isolate::lookup_or_add_externally_compiled_filename(Self::isolate(this), file_and_line.first);
        let p = SourcePosition::external(file_and_line.second, file_id);
        rt::dcheck!(p.external_line() == file_and_line.second);
        SourcePositionTable::set_current_position(Self::source_positions(this), p);
    }

    pub unsafe fn get_current_external_source_position(this: *const Self) -> pair<*const i8, i32> {
        let p = SourcePositionTable::get_current_position((*this).source_positions);
        if !p.is_known() {
            return pair::<*const i8, i32>::with_u1_mutrtcvoid_i32(&mut ptr::null_mut::<rt::c_void>(), -1);
        }
        let file_id = p.external_file_id();
        let file_name = Isolate::get_externally_compiled_filename(Self::isolate(this), file_id);
        let line = p.external_line();
        pair::with_u1(file_name, line)
    }

    // ===========================================================================
    // The following utility methods create new nodes with specific operators and
    // place them into the current basic block. They don't perform control flow,
    // hence will not switch the current basic block.

    pub unsafe fn null_constant(this: *mut Self) -> *mut Node {
        Self::heap_constant(
            this,
            Handle::from_handle(FactoryBase::<Factory>::null_value(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )),
        )
    }

    pub unsafe fn undefined_constant(this: *mut Self) -> *mut Node {
        Self::heap_constant(
            this,
            Handle::from_handle(FactoryBase::<Factory>::undefined_value(
                Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
            )),
        )
    }

    pub unsafe fn relocatable_int_ptr_constant(this: *mut Self, value: isize, rmode: RelocInfoMode) -> *mut Node {
        if SYSTEM_POINTER_SIZE == 8 {
            Self::relocatable_int64_constant(this, value, rmode)
        } else {
            Self::relocatable_int32_constant(this, value as i32, rmode)
        }
    }

    pub unsafe fn optimized_allocate(this: *mut Self, size: *mut Node, allocation: AllocationType) -> *mut Node {
        Self::add_node_with_n1_operator(
            this,
            SimplifiedOperatorBuilder::allocate_raw(Self::simplified(this), Type::any(), allocation),
            size,
        )
    }

    /// Only used for tests: Finalizes the schedule and exports it to be used for
    /// code generation. Note that this RawMachineAssembler becomes invalid after
    /// export.
    pub unsafe fn export_for_test(this: *mut Self) -> *mut Schedule {
        // Compute the correct codegen order.
        // DCHECK(schedule->rpo_order()->empty());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- RAW SCHEDULE -------------------------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const Schedule>(t.live(), (*this).schedule);
            }
        }
        Schedule::ensure_cfg_well_formedness((*this).schedule);
        Scheduler::compute_special_rpo(Self::zone(this), (*this).schedule);
        Scheduler::generate_dominator_tree_with_schedule((*this).schedule);
        Schedule::propagate_deferred_mark((*this).schedule);
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- EDGE SPLIT AND PROPAGATED DEFERRED SCHEDULE ------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const Schedule>(t.live(), (*this).schedule);
            }
        }
        // Invalidate RawMachineAssembler.
        SourcePositionTable::remove_decorator((*this).source_positions);
        let schedule = (*this).schedule;
        (*this).schedule = ptr::null_mut();
        schedule
    }

    /// Finalizes the schedule and transforms it into a graph that's suitable for
    /// it to be used for Turbofan optimization and re-scheduling. Note that this
    /// RawMachineAssembler becomes invalid after export.
    pub unsafe fn export_for_optimization(this: *mut Self) -> *mut TFGraph {
        // Compute the correct codegen order.
        // DCHECK(schedule->rpo_order()->empty());
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- RAW SCHEDULE -------------------------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const Schedule>(t.live(), (*this).schedule);
            }
        }
        Schedule::ensure_cfg_well_formedness((*this).schedule);
        Self::optimize_control_flow((*this).schedule, Self::graph(this), Self::common(this));
        Scheduler::compute_special_rpo(Self::zone(this), (*this).schedule);
        if V8_FLAGS.trace_turbo_scheduler.to_value() {
            printf(c"--- SCHEDULE BEFORE GRAPH CREATION -------------------------\n".as_ptr(), rt::va!());
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const Schedule>(t.live(), (*this).schedule);
            }
        }
        Self::make_reschedulable(this);
        // Invalidate RawMachineAssembler.
        (*this).schedule = ptr::null_mut();
        Self::graph(this)
    }

    pub unsafe fn optimize_control_flow(
        schedule: *mut Schedule,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
    ) {
        let mut changed = true;
        while changed {
            changed = false;
            let mut i: usize = 0;
            while i < BasicBlockVector::size(Schedule::all_blocks(schedule)) {
                'next: {
                    let block = *BasicBlockVector::index(Schedule::all_blocks(schedule), i);
                    if block.is_null() {
                        break 'next;
                    }
                    // Short-circuit a goto if the succeeding block is not a control-flow
                    // merge. This is not really useful on it's own since graph construction
                    // has the same effect, but combining blocks improves the pattern-match on
                    // their structure below.
                    if matches!(BasicBlock::control(block), BasicBlockControl::Goto) {
                        rt::dcheck!(BasicBlock::successor_count(block) == 1);
                        let successor = BasicBlock::successor_at(block, 0);
                        if BasicBlock::predecessor_count(successor) == 1 {
                            rt::dcheck!(BasicBlock::predecessor_at(successor, 0) == block);
                            for node in rt::values(BasicBlock::begin_mut(successor), BasicBlock::end_mut(successor)) {
                                Schedule::set_block_for_node(schedule, ptr::null_mut(), node);
                                Schedule::add_node(schedule, block, node);
                            }
                            BasicBlock::set_control(block, BasicBlock::control(successor));
                            let control_input = BasicBlock::control_input(successor);
                            BasicBlock::set_control_input(block, control_input);
                            if !control_input.is_null() {
                                Schedule::set_block_for_node(schedule, block, control_input);
                            }
                            if BasicBlock::deferred(successor) {
                                BasicBlock::set_deferred(block, true);
                            }
                            BasicBlock::clear_successors(block);
                            Schedule::move_successors(schedule, successor, block);
                            Schedule::clear_block_by_id(schedule, BasicBlock::id(successor));
                            changed = true;
                            i = i.wrapping_sub(1);
                            break 'next;
                        }
                    }
                    // Block-cloning in the simple case where a block consists only of a phi
                    // node and a branch on that phi. This just duplicates the branch block
                    // for each predecessor, replacing the phi node with the corresponding phi
                    // input.
                    if matches!(BasicBlock::control(block), BasicBlockControl::Branch)
                        && BasicBlock::node_count(block) == 1
                    {
                        let phi = BasicBlock::node_at(block, 0);
                        if !matches!(Node::opcode(phi), IrOpcodeValue::Phi) {
                            break 'next;
                        }
                        let branch = BasicBlock::control_input(block);
                        rt::dcheck!(matches!(Node::opcode(branch), IrOpcodeValue::Branch));
                        if NodeProperties::get_value_input(branch, 0) != phi {
                            break 'next;
                        }
                        if Node::use_count(phi) != 1 {
                            break 'next;
                        }
                        rt::dcheck!(
                            Operator::value_input_count(Node::op(phi)) as i128
                                == BasicBlock::predecessor_count(block) as i128
                        );
                        // Turn projection blocks into normal blocks.
                        rt::dcheck!(BasicBlock::successor_count(block) == 2);
                        let true_block = BasicBlock::successor_at(block, 0);
                        let false_block = BasicBlock::successor_at(block, 1);
                        rt::dcheck!(matches!(Node::opcode(BasicBlock::node_at(true_block, 0)), IrOpcodeValue::IfTrue));
                        rt::dcheck!(matches!(
                            Node::opcode(BasicBlock::node_at(false_block, 0)),
                            IrOpcodeValue::IfFalse
                        ));
                        Node::kill(*BasicBlock::begin_mut(true_block));
                        BasicBlock::remove_node(true_block, BasicBlock::begin_mut(true_block));
                        Node::kill(*BasicBlock::begin_mut(false_block));
                        BasicBlock::remove_node(false_block, BasicBlock::begin_mut(false_block));
                        BasicBlock::clear_predecessors(true_block);
                        BasicBlock::clear_predecessors(false_block);
                        let arity = BasicBlock::predecessor_count(block);
                        for j in 0..arity {
                            let predecessor = BasicBlock::predecessor_at(block, j);
                            BasicBlock::clear_successors(predecessor);
                            if BasicBlock::deferred(block) {
                                BasicBlock::set_deferred(predecessor, true);
                            }
                            let branch_clone = TFGraph::clone_node(graph, branch);
                            let phi_input = j as i32;
                            NodeProperties::replace_value_input(
                                branch_clone,
                                NodeProperties::get_value_input(phi, phi_input),
                                0,
                            );
                            let new_true_block = Schedule::new_basic_block(schedule);
                            let new_false_block = Schedule::new_basic_block(schedule);
                            BasicBlock::add_node(
                                new_true_block,
                                TFGraph::new_node_with_node(
                                    graph,
                                    CommonOperatorBuilder::if_true(common),
                                    branch_clone,
                                ),
                            );
                            BasicBlock::add_node(
                                new_false_block,
                                TFGraph::new_node_with_node(
                                    graph,
                                    CommonOperatorBuilder::if_false(common),
                                    branch_clone,
                                ),
                            );
                            Schedule::add_goto(schedule, new_true_block, true_block);
                            Schedule::add_goto(schedule, new_false_block, false_block);
                            rt::dcheck!(matches!(BasicBlock::control(predecessor), BasicBlockControl::Goto));
                            BasicBlock::set_control(predecessor, BasicBlockControl::None);
                            Schedule::add_branch(schedule, predecessor, branch_clone, new_true_block, new_false_block);
                        }
                        Node::kill(branch);
                        Schedule::clear_block_by_id(schedule, BasicBlock::id(block));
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
    pub unsafe fn make_reschedulable(this: *mut Self) {
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            block_final_control = vector::<*mut Node, allocator<*mut Node>>::with_n(BasicBlockVector::size(
                &raw const (*(*this).schedule).all_blocks
            ))
        );
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            block_final_effect = vector::<*mut Node, allocator<*mut Node>>::with_n(BasicBlockVector::size(
                &raw const (*(*this).schedule).all_blocks
            ))
        );
        rt::scoped!(vector<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>, loop_headers = vector::<MakeReschedulableLoopHeader, allocator<MakeReschedulableLoopHeader>>::new());
        // These are hoisted outside of the loop to avoid re-allocation.
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            merge_inputs = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            effect_phi_inputs = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        let range = Schedule::rpo_order_mut((*this).schedule);
        for block in rt::values(BasicBlockVector::begin_mut(range), BasicBlockVector::end_mut(range)) {
            let mut current_control = ptr::null_mut::<Node>();
            let mut current_effect = ptr::null_mut::<Node>();
            if block == Schedule::start((*this).schedule) {
                current_effect = TFGraph::start(Self::graph(this));
                current_control = current_effect;
            } else if block == Schedule::end((*this).schedule) {
                let mut i: usize = 0;
                while i < BasicBlock::predecessor_count(block) {
                    NodeProperties::merge_control_to_end(
                        Self::graph(this),
                        Self::common(this),
                        BasicBlock::control_input(BasicBlock::predecessor_at(block, i)),
                    );
                    i += 1;
                }
            } else if BasicBlock::is_loop_header(block) {
                // The graph()->start() inputs are just placeholders until we computed the
                // real back-edges and re-structure the control flow so the loop has
                // exactly two predecessors.
                current_control = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    TFGraph::start(Self::graph(this)),
                    TFGraph::start(Self::graph(this)),
                );
                current_effect = TFGraph::new_node_with_3_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    TFGraph::start(Self::graph(this)),
                    TFGraph::start(Self::graph(this)),
                    current_control,
                );
                let terminate = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    current_effect,
                    current_control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                vector::push_back_move_3(
                    &raw mut loop_headers,
                    &mut MakeReschedulableLoopHeader { block, loop_node: current_control, effect_phi: current_effect },
                );
            } else if BasicBlock::predecessor_count(block) == 1 {
                let predecessor = BasicBlock::predecessor_at(block, 0);
                rt::dcheck!(BasicBlock::rpo_number(predecessor) < BasicBlock::rpo_number(block));
                current_effect = *vector::index_mut(&raw mut block_final_effect, BasicBlock::id(predecessor).to_size());
                current_control =
                    *vector::index_mut(&raw mut block_final_control, BasicBlock::id(predecessor).to_size());
            } else {
                // Create control merge nodes and effect phis for all predecessor blocks.
                vector::clear(&raw mut merge_inputs);
                vector::clear(&raw mut effect_phi_inputs);
                let predecessor_count = BasicBlock::predecessor_count(block) as i32;
                for i in 0..predecessor_count {
                    let predecessor = BasicBlock::predecessor_at(block, i as usize);
                    rt::dcheck!(BasicBlock::rpo_number(predecessor) < BasicBlock::rpo_number(block));
                    vector::push_back_copy(
                        &raw mut merge_inputs,
                        *vector::index_mut(&raw mut block_final_control, BasicBlock::id(predecessor).to_size()),
                    );
                    vector::push_back_copy(
                        &raw mut effect_phi_inputs,
                        *vector::index_mut(&raw mut block_final_effect, BasicBlock::id(predecessor).to_size()),
                    );
                }
                current_control = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), predecessor_count),
                    vector::size(&raw const merge_inputs) as i32,
                    vector::data_mut(&raw mut merge_inputs),
                    false,
                );
                vector::push_back_copy(&raw mut effect_phi_inputs, current_control);
                current_effect = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), predecessor_count),
                    vector::size(&raw const effect_phi_inputs) as i32,
                    vector::data_mut(&raw mut effect_phi_inputs),
                    false,
                );
            }
            let update_current_control_and_effect = {
                let current_effect = &raw mut current_effect;
                let current_control = &raw mut current_control;
                move |node: *mut Node| {
                    let existing_effect_and_control = IrOpcode::is_if_projection_opcode(Node::opcode(node))
                        || IrOpcode::is_phi_opcode(Node::opcode(node));
                    if Operator::effect_input_count(Node::op(node)) > 0 {
                        rt::dcheck!(1 == Operator::effect_input_count(Node::op(node)));
                        if existing_effect_and_control {
                            NodeProperties::replace_effect_input(node, *current_effect, 0);
                        } else {
                            Node::append_input(node, TFGraph::zone(Self::graph(this)), *current_effect);
                        }
                    }
                    if Operator::control_input_count(Node::op(node)) > 0 {
                        rt::dcheck!(1 == Operator::control_input_count(Node::op(node)));
                        if existing_effect_and_control {
                            NodeProperties::replace_control_input(node, *current_control, 0);
                        } else {
                            Node::append_input(node, TFGraph::zone(Self::graph(this)), *current_control);
                        }
                    }
                    if Operator::effect_output_count(Node::op(node)) > 0 {
                        rt::dcheck!(1 == Operator::effect_output_count(Node::op(node)));
                        *current_effect = node;
                    }
                    if Operator::control_output_count(Node::op(node)) > 0 {
                        *current_control = node;
                    }
                }
            };
            for node in rt::values(BasicBlock::begin_mut(block), BasicBlock::end_mut(block)) {
                update_current_control_and_effect(node);
            }
            if BasicBlock::deferred(block) {
                Self::mark_control_deferred(this, current_control);
            }
            let block_terminator = BasicBlock::control_input(block);
            if !block_terminator.is_null() {
                update_current_control_and_effect(block_terminator);
            }
            *vector::index_mut(&raw mut block_final_effect, BasicBlock::id(block).to_size()) = current_effect;
            *vector::index_mut(&raw mut block_final_control, BasicBlock::id(block).to_size()) = current_control;
        }
        // Fix-up loop backedges and re-structure control flow so that loop nodes have
        // exactly two control predecessors.
        for loop_header in
            rt::each(vector::begin_mut(&raw mut loop_headers).__i, vector::end_mut(&raw mut loop_headers).__i)
        {
            let block = (*loop_header).block;
            rt::scoped!(
                vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
                loop_entries = vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::new()
            );
            rt::scoped!(
                vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
                loop_backedges = vector::<*mut BasicBlock, allocator<*mut BasicBlock>>::new()
            );
            let mut i: usize = 0;
            while i < BasicBlock::predecessor_count(block) {
                let predecessor = BasicBlock::predecessor_at(block, i);
                if BasicBlock::loop_contains(block, predecessor) {
                    vector::push_back_copy(&raw mut loop_backedges, predecessor);
                } else {
                    // DCHECK(loop_backedges.empty());
                    vector::push_back_copy(&raw mut loop_entries, predecessor);
                }
                i += 1;
            }
            // DCHECK(!loop_entries.empty());
            // DCHECK(!loop_backedges.empty());
            let entrance_count = vector::size(&raw const loop_entries) as i32;
            let backedge_count = vector::size(&raw const loop_backedges) as i32;
            let control_loop_entry = Self::create_node_from_predecessors(
                this,
                &raw const loop_entries,
                &raw const block_final_control,
                CommonOperatorBuilder::merge(Self::common(this), entrance_count),
                &rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0,
            );
            let control_backedge = Self::create_node_from_predecessors(
                this,
                &raw const loop_backedges,
                &raw const block_final_control,
                CommonOperatorBuilder::merge(Self::common(this), backedge_count),
                &rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0,
            );
            let effect_loop_entry = Self::create_node_from_predecessors(
                this,
                &raw const loop_entries,
                &raw const block_final_effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), entrance_count),
                &rt::scoped(vector::from_initializer_list(initializer_list::of(&[control_loop_entry]))).0,
            );
            let effect_backedge = Self::create_node_from_predecessors(
                this,
                &raw const loop_backedges,
                &raw const block_final_effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), backedge_count),
                &rt::scoped(vector::from_initializer_list(initializer_list::of(&[control_backedge]))).0,
            );
            Node::replace_input((*loop_header).loop_node, 0, control_loop_entry);
            Node::replace_input((*loop_header).loop_node, 1, control_backedge);
            Node::replace_input((*loop_header).effect_phi, 0, effect_loop_entry);
            Node::replace_input((*loop_header).effect_phi, 1, effect_backedge);
            for node in rt::values(BasicBlock::begin_mut(block), BasicBlock::end_mut(block)) {
                if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                    Self::make_phi_binary(
                        this,
                        node,
                        vector::size(&raw const loop_entries) as i32,
                        control_loop_entry,
                        control_backedge,
                    );
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeReschedulableLoopHeader {
    pub block: *mut BasicBlock,
    pub loop_node: *mut Node,
    pub effect_phi: *mut Node,
}

impl RawMachineAssembler {
    pub unsafe fn create_node_from_predecessors(
        this: *mut Self,
        predecessors: *const vector<*mut BasicBlock, allocator<*mut BasicBlock>>,
        sidetable: *const vector<*mut Node, allocator<*mut Node>>,
        op: *const Operator,
        additional_inputs: *const vector<*mut Node, allocator<*mut Node>>,
    ) -> *mut Node {
        if vector::size(predecessors) == 1 {
            return *vector::index(sidetable, BasicBlock::id(*vector::front(predecessors)).to_size());
        }
        rt::scoped!(vector<*mut Node, allocator<*mut Node>>, inputs = vector::<*mut Node, allocator<*mut Node>>::new());
        vector::reserve(&raw mut inputs, vector::size(predecessors));
        for predecessor in rt::values(vector::begin(predecessors).__i, vector::end(predecessors).__i) {
            vector::push_back_copy(&raw mut inputs, *vector::index(sidetable, BasicBlock::id(predecessor).to_size()));
        }
        for additional_input in rt::values(vector::begin(additional_inputs).__i, vector::end(additional_inputs).__i) {
            vector::push_back_copy(&raw mut inputs, additional_input);
        }
        TFGraph::new_node_with_input_count(
            Self::graph(this),
            op,
            vector::size(&raw const inputs) as i32,
            vector::data_mut(&raw mut inputs),
            false,
        )
    }

    pub unsafe fn make_phi_binary(
        this: *mut Self,
        phi: *mut Node,
        split_point: i32,
        left_control: *mut Node,
        right_control: *mut Node,
    ) {
        let value_count = Operator::value_input_count(Node::op(phi));
        if value_count == 2 {
            return;
        }
        rt::dcheck!(split_point < value_count);
        rt::dcheck!(split_point > 0);
        let rep = phi_representation_of(Node::op(phi));
        let left_input_count = split_point;
        let right_input_count = value_count.wrapping_sub(split_point);
        let left_input: *mut Node = if left_input_count == 1 {
            NodeProperties::get_value_input(phi, 0)
        } else {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                inputs = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            vector::reserve(&raw mut inputs, left_input_count as usize);
            for i in 0..left_input_count {
                vector::push_back(&raw mut inputs, NodeProperties::get_value_input(phi, i));
            }
            vector::push_back_copy(&raw mut inputs, left_control);
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), rep, left_input_count),
                vector::size(&raw const inputs) as i32,
                vector::data_mut(&raw mut inputs),
                false,
            )
        };
        let right_input: *mut Node = if right_input_count == 1 {
            NodeProperties::get_value_input(phi, split_point)
        } else {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                inputs = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            for i in split_point..value_count {
                vector::push_back(&raw mut inputs, NodeProperties::get_value_input(phi, i));
            }
            vector::push_back_copy(&raw mut inputs, right_control);
            TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), rep, right_input_count),
                vector::size(&raw const inputs) as i32,
                vector::data_mut(&raw mut inputs),
                false,
            )
        };
        let control = NodeProperties::get_control_input(phi, 0);
        Node::trim_input_count(phi, 3);
        Node::replace_input(phi, 0, left_input);
        Node::replace_input(phi, 1, right_input);
        Node::replace_input(phi, 2, control);
        NodeProperties::change_op(phi, CommonOperatorBuilder::phi(Self::common(this), rep, 2));
    }

    pub unsafe fn mark_control_deferred(this: *mut Self, mut control_node: *mut Node) {
        let mut new_branch_hint = BranchHint::None;
        let mut responsible_branch: *mut Node = ptr::null_mut();
        while responsible_branch.is_null() {
            match Node::opcode(control_node) {
                IrOpcodeValue::IfException => {
                    // if_exception projections are deferred by default.
                    return;
                }
                IrOpcodeValue::IfSuccess => {
                    control_node = NodeProperties::get_control_input(control_node, 0);
                }
                IrOpcodeValue::IfValue => {
                    let parameters = *if_value_parameters_of(Node::op(control_node));
                    if !matches!(parameters.hint(), BranchHint::False) {
                        NodeProperties::change_op(
                            control_node,
                            CommonOperatorBuilder::if_value(
                                Self::common(this),
                                parameters.value(),
                                parameters.comparison_order(),
                                BranchHint::False,
                            ),
                        );
                    }
                    return;
                }
                IrOpcodeValue::IfDefault => {
                    if !matches!(branch_hint_of(Node::op(control_node)), BranchHint::False) {
                        NodeProperties::change_op(
                            control_node,
                            CommonOperatorBuilder::if_default(Self::common(this), BranchHint::False),
                        );
                    }
                    return;
                }
                IrOpcodeValue::IfTrue => {
                    let branch = NodeProperties::get_control_input(control_node, 0);
                    let hint = branch_hint_of(Node::op(branch));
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
                    let hint = branch_hint_of(Node::op(branch));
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
                    while i < Operator::control_input_count(Node::op(control_node)) {
                        Self::mark_control_deferred(this, NodeProperties::get_control_input(control_node, i));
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
                    rt::dcheck!(1 == Operator::control_input_count(Node::op(control_node)));
                    control_node = NodeProperties::get_control_input(control_node, 0);
                }
            }
        }
        let hint = branch_hint_of(Node::op(responsible_branch));
        if hint == new_branch_hint {
            return;
        }
        NodeProperties::change_op(
            responsible_branch,
            CommonOperatorBuilder::branch(Self::common(this), new_branch_hint, BranchSemantics::Unspecified),
        );
    }

    /// Parameters.
    // DCHECK_NOT_NULL(target_parameter);
    pub unsafe fn target_parameter(this: *mut Self) -> *mut Node { (*this).target_parameter }

    // DCHECK_LT(index, parameter_count());
    pub unsafe fn parameter(this: *mut Self, index: usize) -> *mut Node {
        *NodeVector::index_mut(&raw mut (*this).parameters, index)
    }

    // ===========================================================================
    // The following utility methods deal with control flow, hence might switch
    // the current basic block or create new basic blocks for labels.

    /// Control flow.
    pub unsafe fn goto(this: *mut Self, label: *mut RawMachineLabel) {
        rt::dcheck!((*this).current_block != Schedule::end(Self::schedule(this)));
        Schedule::add_goto(Self::schedule(this), Self::current_block(this), Self::use_(this, label));
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn branch(
        this: *mut Self,
        condition: *mut Node,
        true_val: *mut RawMachineLabel,
        false_val: *mut RawMachineLabel,
        branch_hint: BranchHint,
    ) {
        rt::dcheck!((*this).current_block != Schedule::end(Self::schedule(this)));
        let branch = Self::make_node(
            this,
            CommonOperatorBuilder::branch(Self::common(this), branch_hint, BranchSemantics::Unspecified),
            1,
            &raw const condition,
        );
        let true_block = Schedule::new_basic_block(Self::schedule(this));
        let false_block = Schedule::new_basic_block(Self::schedule(this));
        Schedule::add_branch(Self::schedule(this), Self::current_block(this), branch, true_block, false_block);
        BasicBlock::add_node(
            true_block,
            Self::make_node(this, CommonOperatorBuilder::if_true(Self::common(this)), 1, &raw const branch),
        );
        Schedule::add_goto(Self::schedule(this), true_block, Self::use_(this, true_val));
        BasicBlock::add_node(
            false_block,
            Self::make_node(this, CommonOperatorBuilder::if_false(Self::common(this)), 1, &raw const branch),
        );
        Schedule::add_goto(Self::schedule(this), false_block, Self::use_(this, false_val));
        (*this).current_block = ptr::null_mut();
    }

    /// Add success / exception successor blocks and ends the current block ending
    /// in a potentially throwing call node.
    pub unsafe fn continuations(
        this: *mut Self,
        call: *mut Node,
        if_success: *mut RawMachineLabel,
        if_exception: *mut RawMachineLabel,
    ) {
        rt::dcheck!(!(*this).schedule.is_null());
        rt::dcheck!(!(*this).current_block.is_null());
        Schedule::add_call(
            Self::schedule(this),
            Self::current_block(this),
            call,
            Self::use_(this, if_success),
            Self::use_(this, if_exception),
        );
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn switch(
        this: *mut Self,
        index: *mut Node,
        default_label: *mut RawMachineLabel,
        case_values: *const i32,
        case_labels: *mut *mut RawMachineLabel,
        case_count: usize,
    ) {
        rt::dcheck!(Schedule::end(Self::schedule(this)) != (*this).current_block);
        let succ_count = case_count.wrapping_add(1);
        let switch_node =
            Self::make_node(this, CommonOperatorBuilder::switch(Self::common(this), succ_count), 1, &raw const index);
        let succ_blocks = Zone::allocate_array::<*mut BasicBlock>(Self::zone(this), succ_count);
        for i in 0..case_count {
            let case_value = *case_values.add(i);
            let case_block = Schedule::new_basic_block(Self::schedule(this));
            let case_node = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::if_value(Self::common(this), case_value, 0, BranchHint::None),
                switch_node,
            );
            Schedule::add_node(Self::schedule(this), case_block, case_node);
            Schedule::add_goto(Self::schedule(this), case_block, Self::use_(this, *case_labels.add(i)));
            *succ_blocks.add(i) = case_block;
        }
        let default_block = Schedule::new_basic_block(Self::schedule(this));
        let default_node = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_default(Self::common(this), BranchHint::None),
            switch_node,
        );
        Schedule::add_node(Self::schedule(this), default_block, default_node);
        Schedule::add_goto(Self::schedule(this), default_block, Self::use_(this, default_label));
        *succ_blocks.add(case_count) = default_block;
        Schedule::add_switch(Self::schedule(this), Self::current_block(this), switch_node, succ_blocks, succ_count);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn return_(this: *mut Self, value: *mut Node) {
        let mut values: [*mut Node; 2] = [Self::int32_constant(this, 0), value];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 1),
            2,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn return_with_v2(this: *mut Self, v1: *mut Node, v2: *mut Node) {
        let mut values: [*mut Node; 3] = [Self::int32_constant(this, 0), v1, v2];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 2),
            3,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn return_with_v2_and_v3(this: *mut Self, v1: *mut Node, v2: *mut Node, v3: *mut Node) {
        let mut values: [*mut Node; 4] = [Self::int32_constant(this, 0), v1, v2, v3];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 3),
            4,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn return_with_v2_and_v3_and_v4(
        this: *mut Self,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
        v4: *mut Node,
    ) {
        let mut values: [*mut Node; 5] = [Self::int32_constant(this, 0), v1, v2, v3, v4];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 4),
            5,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn return_i32(this: *mut Self, count: i32, vs: *mut *mut Node) {
        let values =
            rt::operator_new_array(rt::array_size::<*mut Node>(count.wrapping_add(1) as usize, 0)) as *mut *mut Node;
        *values.add(0) = Self::int32_constant(this, 0);
        for i in 0..count {
            *values.offset((i + 1) as isize) = *vs.offset(i as isize);
        }
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), count),
            count.wrapping_add(1),
            values,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
        if !values.is_null() {
            rt::operator_delete_array(values as *mut rt::c_void);
        }
    }

    pub unsafe fn pop_and_return(this: *mut Self, pop: *mut Node, value: *mut Node) {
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
        let _cmp = cmp_eq_impl_i32_lhs(CallDescriptor::parameter_slot_count(Self::call_descriptor(this)), 0);
        rt::check!(_cmp, v8_fatal, c"call_descriptor()->ParameterSlotCount() == 0");
        let mut values: [*mut Node; 2] = [pop, value];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 1),
            2,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn pop_and_return_with_v2(this: *mut Self, pop: *mut Node, v1: *mut Node, v2: *mut Node) {
        let mut values: [*mut Node; 3] = [pop, v1, v2];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 2),
            3,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn pop_and_return_with_v2_and_v3(
        this: *mut Self,
        pop: *mut Node,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
    ) {
        let mut values: [*mut Node; 4] = [pop, v1, v2, v3];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 3),
            4,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn pop_and_return_with_v2_and_v3_and_v4(
        this: *mut Self,
        pop: *mut Node,
        v1: *mut Node,
        v2: *mut Node,
        v3: *mut Node,
        v4: *mut Node,
    ) {
        let mut values: [*mut Node; 5] = [pop, v1, v2, v3, v4];
        let ret_ = Self::make_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 4),
            5,
            &raw mut values as *const *mut Node,
        );
        Schedule::add_return(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn abort_csa_dcheck(this: *mut Self, message: *mut Node) {
        Self::add_node_with_n1_operator(this, MachineOperatorBuilder::abort_csa_dcheck(Self::machine(this)), message);
    }

    pub unsafe fn debug_break(this: *mut Self) {
        Self::add_node(this, MachineOperatorBuilder::debug_break(Self::machine(this)));
    }

    pub unsafe fn unreachable(this: *mut Self) {
        let ret_ = Self::make_node(this, CommonOperatorBuilder::throw(Self::common(this)), 0, ptr::null());
        Schedule::add_throw(Self::schedule(this), Self::current_block(this), ret_);
        (*this).current_block = ptr::null_mut();
    }

    pub unsafe fn comment(this: *mut Self, msg: *const string) {
        let length = string::length(msg).wrapping_add(1);
        let zone_buffer = Zone::allocate_array::<i8>(Self::zone(this), length);
        mem_copy(zone_buffer as *mut rt::c_void, string::c_str_i8(msg) as *const rt::c_void, length);
        Self::add_node(this, MachineOperatorBuilder::comment(Self::machine(this), zone_buffer));
    }

    pub unsafe fn static_assert(this: *mut Self, value: *mut Node, source: *const i8) {
        Self::add_node_with_n1_operator(this, CommonOperatorBuilder::static_assert(Self::common(this), source), value);
    }

    /// Call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn call_n(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        rt::dcheck!(!CallDescriptor::needs_frame_state(call_descriptor));
        // +1 is for target.
        rt::dcheck!(input_count as i128 == CallDescriptor::parameter_count(call_descriptor).wrapping_add(1) as i128);
        Self::add_node_with_input_count(
            this,
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            input_count,
            inputs,
        )
    }

    /// Call a given call descriptor and the given arguments and frame-state.
    /// The call target and frame state are passed as part of the {inputs} array.
    pub unsafe fn call_n_with_frame_state(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        rt::dcheck!(CallDescriptor::needs_frame_state(call_descriptor));
        // +2 is for target and frame state.
        rt::dcheck!(input_count as i128 == CallDescriptor::parameter_count(call_descriptor).wrapping_add(2) as i128);
        Self::add_node_with_input_count(
            this,
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            input_count,
            inputs,
        )
    }

    /// Tail call a given call descriptor and the given arguments.
    /// The call target is passed as part of the {inputs} array.
    pub unsafe fn tail_call_n(
        this: *mut Self,
        call_descriptor: *mut CallDescriptor,
        input_count: i32,
        inputs: *const *mut Node,
    ) {
        // +1 is for target.
        rt::dcheck!(input_count as i128 == CallDescriptor::parameter_count(call_descriptor).wrapping_add(1) as i128);
        let tail_call = Self::make_node(
            this,
            CommonOperatorBuilder::tail_call(Self::common(this), call_descriptor),
            input_count,
            inputs,
        );
        Schedule::add_tail_call(Self::schedule(this), Self::current_block(this), tail_call);
        (*this).current_block = ptr::null_mut();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionDescriptorMode {
    HasFunctionDescriptor,
    NoFunctionDescriptor,
}

pub unsafe fn call_c_function_impl(
    rasm: *mut RawMachineAssembler,
    function: *mut Node,
    mut return_type: optional<MachineType>,
    args: initializer_list<pair<MachineType, *mut Node>>,
    caller_saved_regs: bool,
    mode: SaveFPRegsMode,
    no_function_descriptor: FunctionDescriptorMode,
) -> *mut Node {
    let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
        RawMachineAssembler::zone(rasm),
        if return_type.to_bool() { 1i32 } else { 0i32 } as usize,
        args.size(),
    );
    if return_type.to_bool() {
        SignatureBuilder::add_return(&raw mut builder, *optional::deref_mut(&raw mut return_type));
    }
    for arg in rt::each(args.begin(), args.end()) {
        SignatureBuilder::add_param(&raw mut builder, (*arg).first);
    }
    let caller_saved_fp_regs = caller_saved_regs && matches!(mode, SaveFPRegsMode::Save);
    let mut flags = <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags);
    if caller_saved_regs {
        Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::CallerSavedRegisters);
    }
    if caller_saved_fp_regs {
        Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::CallerSavedFPRegisters);
    }
    if !matches!(no_function_descriptor, FunctionDescriptorMode::HasFunctionDescriptor) {
        Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::NoFunctionDescriptor);
    }
    let call_descriptor = Linkage::get_simplified_c_descriptor(
        RawMachineAssembler::zone(rasm),
        SignatureBuilder::get(&raw const builder),
        flags,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
    );
    rt::object!(
        SmallVector<*mut Node, 10>,
        nodes = <SmallVector<*mut Node, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(
            args.size().wrapping_add(1),
            rt::zeroed!(allocator<*mut Node>)
        )
    );
    *SmallVector::index_mut(nodes, 0) = function;
    transform_node(
        args.begin(),
        args.end(),
        next(SmallVector::begin_mut(nodes), 1),
        |arg: pair<MachineType, *mut Node>| arg.second,
    );
    let common = RawMachineAssembler::common(rasm);
    RawMachineAssembler::add_node_with_input_count(
        rasm,
        CommonOperatorBuilder::call(common, call_descriptor),
        SmallVector::size(nodes) as i32,
        SmallVector::begin_mut(nodes),
    )
}

impl RawMachineAssembler {
    pub unsafe fn call_c_function_with_args(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        call_c_function_impl(
            this,
            function,
            return_type,
            args,
            false,
            SaveFPRegsMode::Ignore,
            FunctionDescriptorMode::HasFunctionDescriptor,
        )
    }

    pub unsafe fn call_c_function_without_function_descriptor(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        call_c_function_impl(
            this,
            function,
            optional::from_value_ref(return_type),
            args,
            false,
            SaveFPRegsMode::Ignore,
            FunctionDescriptorMode::NoFunctionDescriptor,
        )
    }

    pub unsafe fn call_c_function_with_caller_saved_registers(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list<pair<MachineType, *mut Node>>,
    ) -> *mut Node {
        call_c_function_impl(
            this,
            function,
            optional::from_value_ref(return_type),
            args,
            true,
            mode,
            FunctionDescriptorMode::HasFunctionDescriptor,
        )
    }

    pub unsafe fn use_(this: *mut Self, label: *mut RawMachineLabel) -> *mut BasicBlock {
        (*label).used = true;
        Self::ensure_block(this, label)
    }

    pub unsafe fn ensure_block(this: *mut Self, label: *mut RawMachineLabel) -> *mut BasicBlock {
        if (*label).block.is_null() {
            (*label).block = Schedule::new_basic_block(Self::schedule(this));
        }
        (*label).block
    }

    pub unsafe fn bind(this: *mut Self, label: *mut RawMachineLabel) {
        rt::dcheck!((*this).current_block.is_null());
        rt::dcheck!(!(*label).bound);
        (*label).bound = true;
        (*this).current_block = Self::ensure_block(this, label);
        BasicBlock::set_deferred((*this).current_block, (*label).deferred);
    }

    pub unsafe fn inside_block(this: *mut Self) -> bool { !(*this).current_block.is_null() }

    pub unsafe fn is_at_start(this: *const Self) -> bool {
        if (*this).current_block != Schedule::start((*this).schedule) {
            return false;
        }
        for node in rt::values(BasicBlock::begin_mut((*this).current_block), BasicBlock::end_mut((*this).current_block))
        {
            if matches!(Node::opcode(node), IrOpcodeValue::Call)
                || matches!(Node::opcode(node), IrOpcodeValue::Allocate)
                || matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw)
            {
                return false;
            }
        }
        true
    }

    // DCHECK(current_block);
    pub unsafe fn current_block(this: *mut Self) -> *mut BasicBlock { (*this).current_block }

    pub unsafe fn phi_i32(
        this: *mut Self,
        rep: MachineRepresentation,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        let buffer = Zone::allocate_array::<*mut Node>(Self::zone(this), input_count.wrapping_add(1) as usize);
        copy::<_, _, *const *mut Node>(inputs, inputs.offset(input_count as isize), buffer);
        *buffer.offset(input_count as isize) = TFGraph::start(Self::graph(this));
        Self::add_node_with_input_count(
            this,
            CommonOperatorBuilder::phi(Self::common(this), rep, input_count),
            input_count.wrapping_add(1),
            buffer,
        )
    }

    pub unsafe fn append_phi_input(this: *mut Self, phi: *mut Node, new_input: *mut Node) {
        let op = Node::op(phi);
        let new_op = CommonOperatorBuilder::resize_merge_or_phi(Self::common(this), op, Node::input_count(phi));
        Node::insert_input(phi, Self::zone(this), Node::input_count(phi).wrapping_sub(1), new_input);
        NodeProperties::change_op(phi, new_op);
    }

    // ===========================================================================
    // The following generic node creation methods can be used for operators that
    // are not covered by the above utility methods. There should rarely be a need
    // to do that outside of testing though.

    pub unsafe fn add_node_with_input_count(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        rt::dcheck!(!(*this).schedule.is_null());
        rt::dcheck!(!(*this).current_block.is_null());
        let node = Self::make_node(this, op, input_count, inputs);
        Schedule::add_node(Self::schedule(this), Self::current_block(this), node);
        node
    }

    pub unsafe fn make_node(
        this: *mut Self,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Node,
    ) -> *mut Node {
        // The raw machine assembler nodes do not have effect and control inputs,
        // so we disable checking input counts here.
        TFGraph::new_node_unchecked(Self::graph(this), op, input_count, inputs, false)
    }
}

impl RawMachineLabel {
    pub unsafe fn destroy(this: *mut Self) {}
}
